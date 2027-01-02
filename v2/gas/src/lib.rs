//! The gas side: cylinders, valves, exhaust and intake ducts.
//!
//! Per sample: waves arrive at every duct end; each chamber moves, burns and
//! exchanges gas with the ducts at its ports; the nodes scatter; the waves
//! depart.  Temperatures, mean flows and everything derived from them are
//! refreshed every `BLOCK` samples and glide in between.

pub mod afterfire;
pub mod bench;
pub mod cams;
pub mod cylinder;
pub mod exhaust;
pub mod intake;
pub mod line;
pub mod net;
pub mod nodes;
pub mod noise;
pub mod shell;
pub mod sizes;
pub mod thermo;
pub mod warmth;

use cams::Valvetrain;
use cylinder::{Build, Chamber, Common, Geometry, Side};
use exhaust::Exhaust;
use intake::Intake;
use sizes::Sizes;
use v2_base::dsp::Rng;
use v2_base::{Bus, Cfg, Kind, Rig, MAX_CYL, P_ATM, T_AMB};

/// Samples between control updates.
const BLOCK: usize = 128;

/// One chamber and where it belongs.
struct Unit {
    chamber: Chamber,
    port: usize,
    /// shaft angle of its firing TDC, within `period`
    fires: f64,
    /// sine and cosine of that angle on the chamber's own scale
    turn: (f64, f64),
    /// cfg cylinder it reports as (a piston); a rotor's chamber reports as
    /// whichever event it is nearest to
    slot: usize,
}

pub struct Gas {
    units: Vec<Unit>,
    train: Valvetrain,
    pub exhaust: Exhaust,
    pub intake: Intake,
    pub sizes: Sizes,
    rotary: bool,
    fire: Vec<f64>,
    /// shaft angle over 2160 deg (whole cycles of pistons and rotors)
    turns: u32,
    last_deg: Option<f64>,
    count: usize,
    /// flow-weighted exhaust temperature per port: m T and m, leaky
    heat: Vec<[f64; 2]>,
    /// the same, summed since the last control update
    blown: Vec<[f64; 2]>,
    port_t: Vec<f64>,
    ex_side: Vec<Side>,
    in_side: Vec<Side>,
    m_ex: Vec<f64>,
    m_in: Vec<f64>,
    fuel: Vec<f64>,
    air: Vec<f64>,
    /// per collector, what the valves deliver: m T and m
    hot: Vec<[f64; 2]>,
    stroke: f64,
    burn_deg: f64,
    diesel: bool,
    mean_a: f64,
    /// water-cooled port wall (K)
    port_wall: f64,
    dt: f64,
    #[cfg(target_arch = "x86_64")]
    wide: bool,
}

fn name_seed(name: &str) -> u64 {
    // FNV-1a: two cars with the same block are still two engines
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

impl Gas {
    /// Radius of each tail pipe's mouth (m), in the order of the rig's.
    pub fn mouths(&self) -> Vec<f64> {
        self.exhaust.mouths()
    }
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Gas {
        let sizes = Sizes::new(cfg, rig);
        let train = Valvetrain::new(cfg, rig);
        let seed = name_seed(&cfg.name);
        let mut rng = Rng::new(seed);
        let rotary = rig.kind == Kind::Rotary;
        let geometry = |k: usize| {
            let c = &cfg.cylinders[k];
            let swept = rig.swept[k];
            Geometry {
                swept,
                clearance: swept / (c.compression_ratio - 1.0),
                lambda: if rotary { 0.0 } else { 0.5 * c.stroke / c.rod_length },
                bore: if rotary { 0.086 } else { c.bore },
                stroke: if rotary { 0.09 } else { c.stroke },
                // a rotor's long flat chamber has ~1.7 x the wall
                surface: if rotary { 1.7 } else { 1.0 },
            }
        };
        let mut units = Vec::new();
        let mut add = |k: usize, port: usize, fires: f64, slot: usize, i: usize| {
            let mut geo = geometry(k);
            // Production scatter between cylinders: compression +-1.5 %,
            // flow +-2 %, fuel +-1.5 %, knock-sensor trim +-1 deg.
            let mut s = |x: f64| x * rng.gauss().clamp(-2.0, 2.0);
            geo.clearance *= 1.0 + s(0.010);
            let build = Build { cd_ex: 1.0 + s(0.012), cd_in: 1.0 + s(0.012), fuel: 1.0 + s(0.010), spark_deg: s(0.7) };
            let chamber = Chamber::new(geo, build, &train, seed ^ ((i as u64 + 1) * 0x5851_F42D), sr);
            let turn = (fires * if rotary { 2.0 / 3.0 } else { 1.0 }).to_radians().sin_cos();
            units.push(Unit { chamber, port, fires, turn, slot });
        };
        if rotary {
            for p in 0..rig.ports {
                let k = sizes::port_cyl(rig, p);
                for j in 0..3 {
                    add(k, p, rig.fire_deg[k].rem_euclid(360.0) + 360.0 * j as f64, k, 3 * p + j);
                }
            }
        } else {
            for k in 0..rig.n {
                add(k, rig.port[k], rig.fire_deg[k], k, k);
            }
        }
        let exhaust = Exhaust::new(cfg, rig, &sizes, seed ^ 0xE4A, sr);
        let intake = Intake::new(cfg, rig, &sizes, seed ^ 0x17A, sr);
        let n_col = sizes.collectors.len();
        let side = Side { p: P_ATM, z: 0.0, t: T_AMB, air: 0.0, it: 1.0 / T_AMB };
        let mut stroke = cfg.cylinders[0].stroke;
        if rotary {
            stroke = 0.09;
        }
        Gas {
            units,
            train,
            exhaust,
            intake,
            sizes,
            rotary,
            fire: rig.fire_deg.clone(),
            turns: 0,
            last_deg: None,
            count: 0,
            heat: vec![[0.0; 2]; rig.ports],
            blown: vec![[0.0; 2]; rig.ports],
            port_t: vec![T_AMB; rig.ports],
            ex_side: vec![Side { it: 1.0 / warmth::T_REF, ..side }; rig.ports],
            in_side: vec![Side { air: 1.0, ..side }; rig.ports],
            m_ex: vec![0.0; rig.ports],
            m_in: vec![0.0; rig.ports],
            fuel: vec![0.0; n_col],
            air: vec![0.0; n_col],
            hot: vec![[0.0; 2]; n_col],
            stroke,
            burn_deg: cfg.burn_duration_deg.clamp(15.0, 120.0) * if cfg.prechamber_ignition { 0.75 } else { 1.0 },
            diesel: rig.diesel,
            mean_a: 1.0 - (-(BLOCK as f64) / (0.10 * sr)).exp(),
            port_wall: T_AMB,
            dt: 1.0 / sr,
            #[cfg(target_arch = "x86_64")]
            wide: std::arch::is_x86_feature_detected!("avx2"),
        }
    }

    /// Cycle angle 0..720 of a unit at a shaft angle.
    #[inline(always)]
    fn phase(&self, shaft: f64, fires: f64) -> f64 {
        let period = if self.rotary { 1080.0 } else { 720.0 };
        let mut d = shaft - fires;
        while d >= period {
            d -= period;
        }
        while d < 0.0 {
            d += period;
        }
        if self.rotary { d * (2.0 / 3.0) } else { d }
    }

    fn control(&mut self, bus: &Bus) {
        let n = BLOCK as f64;
        self.port_wall = 273.0 + bus.drive.coolant_c as f64 + 130.0;
        for (p, (h, b)) in self.heat.iter_mut().zip(&mut self.blown).enumerate() {
            for i in 0..2 {
                h[i] += self.mean_a * (b[i] / n - h[i]);
                b[i] = 0.0;
            }
            // out of the valve; at standstill, ambient
            let t = (h[0] + 1e-6 * T_AMB) / (h[1] + 1e-6);
            // The port and the valve's back take a good part of it: 80-120 K
            // at full flow, a third of the excess over the wall at idle.
            let share = (h[1] / (self.sizes.rated / self.port_t.len() as f64)).max(1e-3);
            let wall = T_AMB.max(self.port_wall).min(t);
            self.exhaust.net.source_t[p] = t;
            self.port_t[p] = wall + (t - wall) * thermo::exp_fast(-0.13 * thermo::pow_fast(share, -0.3));
        }
        self.exhaust.control(&self.port_t, &bus.boost, bus.ecu.exhaust_valve as f64, n);
        self.intake.control(&bus.boost, bus.drive.rpm as f64, n);
        for (p, s) in self.ex_side.iter_mut().enumerate() {
            let (t, air) = self.exhaust.back(p);
            s.t = t;
            s.air = air;
        }
        for (p, s) in self.in_side.iter_mut().enumerate() {
            s.t = self.intake.temperature(p);
        }
        for u in &mut self.units {
            u.chamber.control(n);
        }
    }

    /// One sample.  Reads drive, crank, ecu, boost; writes bus.gas.
    pub fn step(&mut self, bus: &mut Bus) {
        #[cfg(target_arch = "x86_64")]
        if self.wide {
            // SAFETY: `wide` is only set where the processor has AVX2.
            unsafe { self.step_wide(bus) };
            return;
        }
        self.advance(bus);
    }

    /// The same code compiled for eight lanes instead of four; the results
    /// are identical to the last bit.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn step_wide(&mut self, bus: &mut Bus) {
        self.advance(bus);
    }

    #[inline(always)]
    fn advance(&mut self, bus: &mut Bus) {
        if self.count == 0 {
            self.control(bus);
        }
        self.count = (self.count + 1) % BLOCK;

        // shaft angle, unwrapped
        let deg = if bus.crank_deg.is_finite() { bus.crank_deg.rem_euclid(720.0) } else { 0.0 };
        let first = self.last_deg.is_none();
        let last = self.last_deg.unwrap_or(deg);
        let mut fwd = deg - last;
        if fwd < -360.0 {
            fwd += 720.0;
            self.turns = (self.turns + 1) % 3;
        } else if fwd > 360.0 {
            fwd -= 720.0;
            self.turns = (self.turns + 2) % 3;
        }
        self.last_deg = Some(deg);
        let shaft = deg + 720.0 * self.turns as f64;
        if first {
            for i in 0..self.units.len() {
                let ph = self.phase(shaft, self.units[i].fires);
                self.units[i].chamber.place(ph);
            }
        }
        let omega = (bus.omega as f64).abs().min(4000.0);
        let turn = if self.rotary { fwd * (2.0 / 3.0) } else { fwd };

        self.exhaust.net.arrive();
        self.intake.net.arrive();
        for p in 0..self.m_ex.len() {
            let e = self.exhaust.port_end[p];
            let w = &self.exhaust.net.waves;
            self.ex_side[p].p = P_ATM + 2.0 * w.inc[e];
            self.ex_side[p].z = w.z[e];
            let e = self.intake.port_end[p];
            let w = &self.intake.net.waves;
            self.in_side[p].p = P_ATM + 2.0 * w.inc[e];
            self.in_side[p].z = w.z[e];
        }
        self.m_ex.fill(0.0);
        self.m_in.fill(0.0);
        self.fuel.fill(0.0);
        self.air.fill(0.0);
        self.hot.fill([0.0; 2]);

        let common = Common {
            train: &self.train,
            vvt: bus.ecu.vvt as f64,
            high: bus.ecu.high_cam as f64,
            dt: self.dt,
            piston_speed: self.stroke * omega / std::f64::consts::PI,
            // walls run ~95 K above the coolant
            t_wall: 273.0 + bus.drive.coolant_c as f64 + 95.0,
            burn_deg: self.burn_deg,
            diesel: self.diesel,
            ignition: bus.drive.ignition,
        };
        let (sin, cos) = thermo::sin_cos_deg(shaft * if self.rotary { 2.0 / 3.0 } else { 1.0 });
        let out = &mut bus.gas;
        for i in 0..self.units.len() {
            let u = &self.units[i];
            let phase = self.phase(shaft, u.fires);
            let (port, mut slot, mut deg) = (u.port, u.slot, phase);
            let mut shown = true;
            if self.rotary {
                // shaft degrees from the firing TDC, -540..540; a slot shows
                // the chamber that is within one turn of firing there
                let mut d = phase * 1.5;
                if d > 540.0 {
                    d -= 1080.0;
                }
                shown = d >= -360.0 && d < 360.0;
                let at = (shaft - d).rem_euclid(720.0);
                slot = self.fire.iter().position(|f| { let e = (f - at).rem_euclid(720.0); !(1.0..=719.0).contains(&e) }).unwrap_or(slot);
                deg = d.rem_euclid(720.0);
            }
            let cmd = &bus.ecu.cyl[slot.min(MAX_CYL - 1)];
            let u = &mut self.units[i];
            let (sf, cf) = u.turn;
            let f = u.chamber.step(phase, (sin * cf - cos * sf, cos * cf + sin * sf), turn, &common, cmd, &mut self.ex_side[port], &mut self.in_side[port]);
            self.m_ex[port] += f.push;
            self.m_in[port] += f.inl;
            if f.ex > 0.0 {
                let c = self.exhaust.collector[port];
                self.fuel[c] += f.ex * f.fuel;
                self.air[c] += f.ex * f.air;
                self.hot[c][0] += f.ex * f.t;
                self.hot[c][1] += f.ex;
                self.blown[port][0] += f.ex * f.t;
                self.blown[port][1] += f.ex;
            }
            if shown {
                let c = &u.chamber;
                let s = &mut out.cyl[slot];
                s.phase_deg = deg as f32;
                s.p = c.p as f32;
                s.t = c.t as f32;
                s.volume = c.v as f32;
                s.mdot_ex = f.ex as f32;
                s.mdot_in = f.inl as f32;
                s.lift_ex = c.lift_ex as f32;
                s.lift_in = c.lift_in as f32;
                s.p_port_ex = self.ex_side[port].p as f32;
                s.p_port_in = self.in_side[port].p as f32;
                s.heat = f.heat as f32;
            }
        }
        self.exhaust.step(&self.m_ex, &self.fuel, &self.air, &self.hot, &bus.boost);
        self.intake.step(&self.m_in, bus.ecu.throttle as f64, &bus.boost);
        self.exhaust.write(out);
        self.intake.write(out, 2.0 * 4.0 * std::f64::consts::PI / omega.max(20.0));
        self.exhaust.net.depart();
        self.intake.net.depart();
    }

    /// Use the plain build of `step` even where the processor has more.
    pub fn plain(&mut self) {
        #[cfg(target_arch = "x86_64")]
        {
            self.wide = false;
        }
    }

    /// Residual fraction and trapped air (kg) of a chamber's last cycle.
    pub fn trapped(&self, chamber: usize) -> (f64, f64) {
        (self.units[chamber].chamber.residual, self.units[chamber].chamber.trapped_air)
    }
    /// Peak valve lift, exhaust and intake (mm).
    pub fn lift_mm(&self) -> [f64; 2] {
        self.train.lift_mm
    }
    /// Exhaust cam later, intake cam earlier than parked (crank deg).
    pub fn cams_turned(&self, vvt: f64) -> [f64; 2] {
        self.train.turned(vvt)
    }
    pub fn chambers(&self) -> usize {
        self.units.len()
    }
}
