//! Metal meeting metal inside the engine: pistons crossing their clearance,
//! the crank crossing its bearings', valves landing, tappets taking up lash, injector needles, the timing drive.
//! Every knock has a time (its event on the crank), a momentum (mass times
//! approach speed) and a contact time.

use crate::crank::Forces;
use crate::pulse::{wrap, Knocks};
use crate::size::{valve_mass, Size};
use v2_base::dsp::Rng;
use v2_base::{Body, Bus, Cfg, Kind, Rig, MAX_CYL};

/// Where a knock lands: indices into the block's force inputs.
#[derive(Clone, Copy, Debug)]
pub struct Targets {
    pub tick: usize,
    pub liner: usize,
    pub main_x: usize,
    pub main_z: usize,
    pub front: usize,
    pub gearbox: usize,
    /// two joints of the exhaust: at the headers, along the pipe
    pub joint: usize,
}

struct Valves {
    /// momentum per valve per (rad/s of crank) when it lands
    momentum: f64,
    contact: f64,
    /// each valve of the group: when (s x rad/s = rad of crank) and how hard
    each: Vec<[(f64, f64); 3]>,
    count: usize,
    last: [f32; MAX_CYL],
}

/// One injection event, repeated every cycle.
struct Shot {
    at: f64,
    /// how long the needle stays up: s at idle, s more at full load
    hold: (f64, f64),
    open: f64,
    close: f64,
}

pub struct Impacts {
    n: usize,
    sr: f64,
    slap: Option<Crossing>,
    bearing: Option<Crossing>,
    valves: Vec<Valves>,
    shots: Vec<Shot>,
    needle: Vec<f64>,
    /// rotary: momentum per (rad/s) of an apex seal crossing the waist
    seal: f64,
    chain: Option<Chain>,
    last_phase: [f64; MAX_CYL],
    rng: Rng,
}

/// Something held by a load that changes sides: a piston in its bore, a crank
/// throw in its bearing.  It leaves one wall, crosses the gap and lands on the
/// other.
struct Crossing {
    mass: Vec<f64>,
    /// clearance cold, and the share of it that warm metal closes (m)
    gap: f64,
    closes: f64,
    /// share of the momentum that gets through the oil
    dry: f64,
    contact: f64,
    last: [f32; MAX_CYL],
    /// smoothed slope of the load (N/s) over some four samples of 48 kHz
    slope: [f32; MAX_CYL],
    follow: f32,
    /// each pair wears its own clearance
    fit: Vec<f64>,
}

impl Crossing {
    /// Takes this sample's loads; bit k is set where pair k has just changed
    /// sides, and `was` holds the loads before.
    #[inline]
    fn turned(&mut self, load: &[f32; MAX_CYL], sr: f32) -> (u32, [f32; MAX_CYL]) {
        let was = self.last;
        let mut any = 0u32;
        for i in (0..self.mass.len()).step_by(4) {
            for k in i..(i + 4).min(MAX_CYL) {
                let d = load[k] - was[k];
                self.slope[k] += self.follow * (d * sr - self.slope[k]);
                any |= ((load[k] > 0.0) != (was[k] > 0.0)) as u32;
            }
        }
        self.last = *load;
        if any == 0 {
            return (0, was);
        }
        ((0..MAX_CYL).fold(0, |m, k| m | (((load[k] > 0.0) != (was[k] > 0.0)) as u32) << k), was)
    }
    /// The blow (seconds from now, N.s) of pair k, whose load went from
    /// `before` to `n`.
    #[inline]
    fn blow(&self, k: usize, before: f32, n: f32, warm: f64, om: f64, sr: f64) -> Option<(f64, f64)> {
        let slope = self.slope[k] as f64;
        // it crosses under a force growing as S' t: gap = S' t^3 / 6m
        let (m, rise) = (self.mass[k], slope.abs().max(1.0));
        let gap = self.gap * (1.0 - self.closes * warm) * self.fit[k];
        let t = (6.0 * m * gap / rise).cbrt();
        if t * om > 1.0 {
            // a radian later it would long have been pushed back
            return None;
        }
        let v = (0.5 * rise * t * t / m).min(1.5);
        Some((t - (n / (n - before)) as f64 / sr, self.dry * m * v * slope.signum()))
    }
}

/// Crank sprocket and chain (or timing belt): a link lands on every tooth.
struct Chain {
    teeth: f64,
    links: Vec<f64>,
    turn: f64,
    link: usize,
    mass: f64,
}

impl Impacts {
    pub fn new(cfg: &Cfg, rig: &Rig, size: &Size, mass: &[f64], sr: f64, rng: &mut Rng) -> Impacts {
        let n = rig.n;
        let piston = rig.kind != Kind::Rotary;
        let mut fit = |spread: f64| (0..n).map(|_| 1.0 + spread * rng.white() as f64).collect::<Vec<f64>>();
        let follow = (1.0 - (-48_000.0 / (4.0 * sr)).exp()) as f32;
        let slap = piston.then(|| Crossing {
            mass: mass.to_vec(),
            // Skirt clearance at 20 C: 0.5 per mille of the bore for a cast
            // road piston, 0.8 for the forged ones of race and high-boost
            // engines (0.03-0.12 mm in Ricardo's DOT-HS-805-832, fig. 14-15).
            gap: size.bore * if size.race || cfg.boost_bar > 1.2 { 0.8e-3 } else { 0.5e-3 },
            // warm, the skirt has grown into 55 % of it
            closes: 0.55,
            // the oil film gives way slowly and takes half (range 0.3-0.7)
            dry: 0.5,
            // half period of a 0.4 kg piston on its skirt (~5e7 N/m)
            contact: 0.28e-3 * size.bore / 0.086,
            last: [0.0; MAX_CYL],
            slope: [0.0; MAX_CYL],
            follow,
            fit: fit(0.3),
        });
        // Main and big-end bearings: 0.8 per mille of a 0.6 bore pin, about
        // 45 um (aluminium housings open up as they warm).  What crosses is the
        // throw with its share of webs and rods, some five piston sets' weight
        // in a road crank.  A full oil film a millimetre long has to be squeezed
        // out first: a fifth gets through (estimate, range 0.1-0.35).
        let bearing = piston.then(|| Crossing {
            mass: mass.iter().map(|m| 5.0 * m).collect(),
            gap: 0.52e-3 * size.bore,
            closes: if size.metal.rho < 5000.0 { -0.3 } else { 0.0 },
            dry: 0.2,
            // 2.5 kg on a bearing seat of ~2e8 N/m, film included
            contact: 0.35e-3 * size.bore / 0.086,
            last: [0.0; MAX_CYL],
            slope: [0.0; MAX_CYL],
            follow,
            fit: fit(0.3),
        });
        let mut valves = Vec::new();
        if piston {
            // Seating speed at the redline: 0.4 m/s for a road cam's closing
            // ramp (0.2-0.5 published), 0.55 for a race profile; it goes with
            // rpm because the ramp is so many mm per degree.
            let v = 0.40
                * match cfg.cam_profile.as_str() {
                    "mild" => 0.8,
                    "hot" => 1.15,
                    "race" => 1.4,
                    _ => 1.0,
                };
            let per = cfg.valves_per_cyl.max(2.0);
            for intake in [false, true] {
                let count = if intake { (per / 2.0).ceil() } else { (per / 2.0).floor() } as usize;
                let m = valve_mass(size.bore, per, size.race, &cfg.valvetrain) * if intake { 1.0 } else { 0.85 };
                valves.push(Valves {
                    momentum: m * v / size.omega_max,
                    contact: 0.13e-3 * (m / 0.09).powf(0.33),
                    // lash and cam grinding: +-1.5 deg and +-25 % valve to valve
                    each: (0..n)
                        .map(|_| std::array::from_fn(|_| (0.026 * (1.0 + rng.white() as f64), 1.0 + 0.25 * rng.white() as f64)))
                        .collect(),
                    count: count.clamp(1, 3),
                    last: [0.0; MAX_CYL],
                });
            }
        }
        // Needle and armature, 5-10 g at 0.5-1 m/s: 5 mN.s on a petrol direct
        // injector bolted to the head.  A port injector's 3 g sit in O-rings on
        // a rail: a quarter arrives.  Carburettors and mechanical injection
        // have nothing that snaps.
        let shot = |deg: f64, hold: (f64, f64), j: f64| Shot { at: deg / 720.0, hold, open: 0.6 * j, close: j };
        let scale = (size.bore / 0.085).powi(2);
        let shots = match cfg.injection.as_str() {
            "direct" | "dual" => vec![shot(430.0, (0.5e-3, 3.0e-3), 5.0e-3)],
            "piezo" => vec![shot(430.0, (0.3e-3, 1.2e-3), 6.0e-3), shot(560.0, (0.2e-3, 0.4e-3), 4.0e-3)],
            // common rail: pilot, main; twice the pressure, faster needles
            "diesel" => vec![
                shot(696.0, (0.25e-3, 0.0), 7.0e-3 * scale),
                shot(716.0, (0.5e-3, 1.6e-3), 9.0e-3 * scale),
            ],
            "port" => vec![shot(300.0, (1.8e-3, 9.0e-3), 0.9e-3)],
            _ => vec![],
        };
        // Trucks, aero engines and very fast race engines time their cams by
        // gears (see drives.rs); everything else by chain or belt.
        let chain = (piston && !geared_timing(rig, size)).then(|| {
            let teeth = 22.0;
            Chain {
                teeth,
                // about 120 links, none quite alike; prime to the sprocket, so
                // the pattern does not repeat every turn
                links: (0..121).map(|_| 0.45 + 1.1 * rng.uniform()).collect(),
                turn: 0.0,
                link: 0,
                mass: 0.8e-3 * (size.bore / 0.086),
            }
        });
        Impacts {
            n,
            sr,
            slap,
            bearing,
            valves,
            shots,
            needle: (0..n).map(|_| 1.0 + 0.2 * rng.white() as f64).collect(),
            // An apex seal (5 g) is flung over the housing's waist twice per
            // chamber and changes sides in its groove: 1.5 m/s at 8000 rpm.
            seal: if piston { 0.0 } else { 5.0e-3 * 1.5 / 840.0 },
            chain,
            last_phase: [f64::NAN; MAX_CYL],
            rng: Rng::new(rng.next()),
        }
    }

    #[inline]
    pub fn step(&mut self, bus: &Bus, f: &Forces, at: Targets, knocks: &mut Knocks) {
        let om = (bus.omega as f64).abs().min(3000.0);
        let sr = self.sr;
        let warm = ((bus.drive.coolant_c as f64 - 20.0) / 70.0).clamp(0.0, 1.0);
        if let Some(s) = &mut self.slap {
            let (turned, was) = s.turned(&f.side, sr as f32);
            for k in (0..self.n).filter(|k| turned >> k & 1 == 1) {
                if let Some((when, j)) = s.blow(k, was[k], f.side[k], warm, om, sr) {
                    knocks.strike(at.liner + k, when, j * (0.85 + 0.3 * self.rng.uniform()), s.contact);
                }
            }
        }
        if let Some(s) = &mut self.bearing {
            let (turned, was) = s.turned(&f.rod, sr as f32);
            for k in (0..self.n).filter(|k| turned >> k & 1 == 1) {
                if let Some((when, j)) = s.blow(k, was[k], f.rod[k], warm, om, sr) {
                    let j = j * (0.85 + 0.3 * self.rng.uniform());
                    let (ux, uz) = f.lean[k];
                    knocks.strike(at.main_x + k, when, j * ux, s.contact);
                    knocks.strike(at.main_z + k, when, j * uz, s.contact);
                }
            }
        }
        for (g, v) in self.valves.iter_mut().enumerate() {
            for k in 0..self.n {
                let c = &bus.gas.cyl[k];
                let lift = if g == 1 { c.lift_in } else { c.lift_ex };
                let before = std::mem::replace(&mut v.last[k], lift);
                // half a per cent of peak lift is the top of the lash ramp
                const RAMP: f32 = 0.005;
                let shut = before > RAMP && lift <= RAMP;
                let open = before <= RAMP && lift > RAMP;
                if !(shut || open) || om < 1.0 {
                    continue;
                }
                let part = ((lift - RAMP) / (lift - before)) as f64 / sr;
                for (lag, hard) in &v.each[k][..v.count] {
                    // opening only takes up the lash: tappet, no seat
                    let j = v.momentum * om * hard * if shut { 1.0 } else { -0.3 };
                    knocks.strike(at.tick + k, lag / om - part, -j, v.contact);
                }
            }
        }
        for k in 0..self.n {
            let phase = f.phase[k];
            let before = std::mem::replace(&mut self.last_phase[k], phase);
            let step = phase - before;
            // forward motion only; a wrap shows as a step near -1
            let step = if step < -0.5 { step + 1.0 } else { step };
            if !(step > 0.0 && step < 0.1) {
                continue;
            }
            if self.seal > 0.0 {
                if wrap(phase - 0.05) < step {
                    // the burn shoves the rotor to the other side of its phasing
                    // gear's 0.15 mm of play, at any speed
                    knocks.strike(at.front, 0.0, 0.02 * (0.7 + 0.6 * self.rng.uniform()), 0.3e-3);
                }
                for (waist, way) in [(0.20, 1.0), (0.70, -1.0)] {
                    let past = wrap(phase - waist);
                    if past < step {
                        let j = way * self.seal * om * (0.6 + 0.8 * self.rng.uniform());
                        knocks.strike(at.liner + k, -past / step / sr, j, 0.10e-3);
                    }
                }
            }
            if self.shots.is_empty() {
                continue;
            }
            let cmd = &bus.ecu.cyl[k];
            if !bus.drive.ignition || cmd.fuel <= 0.0 {
                continue;
            }
            for s in &self.shots {
                let past = wrap(phase - s.at);
                if past < step {
                    let late = past / step / sr;
                    let hold = s.hold.0 + s.hold.1 * bus.ecu.throttle.clamp(0.0, 1.0) as f64;
                    let j = self.needle[k] * (0.9 + 0.2 * self.rng.uniform());
                    knocks.strike(at.tick + k, -late, s.open * j, 0.08e-3);
                    knocks.strike(at.tick + k, hold - late, -s.close * j, 0.08e-3);
                }
            }
        }
        if let Some(c) = &mut self.chain {
            c.turn += om / (2.0 * std::f64::consts::PI) / sr * c.teeth;
            if c.turn >= 1.0 {
                let late = (c.turn - 1.0) / (om / (2.0 * std::f64::consts::PI) * c.teeth);
                c.turn = c.turn.fract();
                c.link = (c.link + 1) % c.links.len();
                // Cams pull the chain while they open valves and are pushed by
                // them while they close: the landing follows that tension.
                let busy: f32 = bus.gas.cyl[..self.n].iter().map(|c| pull(c.lift_in)).sum();
                let v = om * 0.008 * 0.25;
                let j = c.mass * v * c.links[c.link] * (0.5 + 2.0 * busy as f64 / (self.n as f64 * 0.12 + 0.2));
                knocks.strike(at.front, -late, j, 0.12e-3);
            }
        }
    }
}

/// How hard a cam is being turned: most half way up the flank.
#[inline]
pub fn pull(lift: f32) -> f32 {
    let x = lift.max(0.0).min(1.0);
    x * (1.0 - x)
}

pub fn geared_timing(rig: &Rig, size: &Size) -> bool {
    matches!(rig.body, Body::Truck | Body::Aircraft) || size.omega_max > 1150.0
}
