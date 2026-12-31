//! A test stand: an ecu, a turbocharger and a dynamometer simple enough to be
//! obviously right, so this crate can be run and measured on its own.  NOT
//! part of the voice.

use crate::thermo::{HOT, R_GAS};
use crate::Gas;
use v2_base::{Bus, Cfg, Rig, P_ATM};

pub struct Bench {
    pub cfg: Cfg,
    pub rig: Rig,
    pub gas: Gas,
    pub bus: Bus,
    pub sr: f64,
}

/// What a stretch of running gave.
#[derive(Default, Clone, Debug)]
pub struct Reading {
    /// net IMEP per chamber cycle (Pa), chamber by chamber
    pub imep: Vec<Vec<f64>>,
    pub gross_peak_p: f64,
    /// highest pressure in a port outside its valve (Pa, gauge)
    pub port_peak: f64,
    /// flow-weighted temperature out of the valves (K)
    pub t_port: f64,
    pub plenum: f64,
    pub t_plenum: f64,
    pub p_coll: f64,
    pub p_coll_max: f64,
    pub air: f64,
    /// sum of the tips, first tip alone, intake, screamer
    pub tips: Vec<f32>,
    pub tip0: Vec<f32>,
    pub intake: Vec<f32>,
    pub screamer: Vec<f32>,
}

impl Reading {
    pub fn mean_imep(&self) -> f64 {
        let all: Vec<f64> = self.imep.iter().flatten().cloned().collect();
        all.iter().sum::<f64>() / all.len().max(1) as f64
    }
    /// coefficient of variation of IMEP, cycle to cycle, mean of chambers
    pub fn cov(&self) -> f64 {
        let mut s = 0.0;
        for c in &self.imep {
            let n = c.len().max(1) as f64;
            let m = c.iter().sum::<f64>() / n;
            s += (c.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n).sqrt() / m.abs();
        }
        s / self.imep.len().max(1) as f64
    }
}

pub fn spl(x: &[f32]) -> f64 {
    let m = x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64;
    10.0 * (m.max(1e-20) / 4e-10).log10()
}

impl Bench {
    pub fn new(cfg: &Cfg, sr: f64) -> Bench {
        let rig = Rig::new(cfg);
        let gas = Gas::new(cfg, &rig, sr);
        Bench { cfg: cfg.clone(), rig, gas, bus: Bus::default(), sr }
    }
    pub fn car(key: &str, sr: f64) -> Bench {
        let fleet = v2_base::testkit::fleet();
        Bench::new(&Cfg::from_fleet(&fleet, key).expect(key), sr)
    }

    /// Total nozzle area (m^2) that holds `p` (absolute) before a turbine
    /// passing `m`.
    fn area_for(m: f64, p: f64) -> f64 {
        let r = (1.15 * P_ATM / p).max(HOT.rc);
        let x = (r - HOT.rc) / (1.0 - HOT.rc);
        m * (R_GAS * 1100.0).sqrt() / (HOT.psi * p * (1.0 - x * x).max(0.02).sqrt())
    }

    /// Settings a calibrated car would have at this speed and pedal.
    pub fn command(&mut self, rpm: f64, pedal: f64) {
        let c = &self.cfg;
        let b = &mut self.bus;
        b.drive.rpm = rpm as f32;
        b.drive.pedal = pedal as f32;
        b.omega = (rpm * std::f64::consts::PI / 30.0) as f32;
        let x = rpm / c.redline_rpm;
        let spool = ((x - 0.12) / 0.28).clamp(0.0, 1.0) * ((pedal - 0.3) / 0.6).clamp(0.0, 1.0);
        let mut boost = c.boost_bar * spool;
        if c.is_turbo() && c.power_limit_kw > 0.0 {
            // ... which lets the boost go once the air makes the rated power
            // (1.05 g/s per kW, as `Sizes::rated`)
            let free = P_ATM / (287.0 * 298.0) * self.rig.swept_total() * rpm / 120.0 * 0.95;
            boost = boost.min((c.power_limit_kw * 1.05e-3 / free - 1.0).max(0.0));
        }
        let pr = 1.0 + boost;
        if c.induction == "roots" {
            b.boost.blower_pr = pr as f32;
        } else if boost > 0.0 || c.is_turbo() || c.is_supercharged() {
            b.boost.p_charge = (P_ATM * pr) as f32;
            b.boost.t_charge = (298.0 * (1.0 + (pr.powf(0.286) - 1.0) / 0.72 * (1.0 - c.intercooler_eff))) as f32;
        }
        if c.is_turbo() {
            // nozzle for the flow at 45 % of redline; the gate takes the rest
            let n = self.gas.sizes.collectors.len();
            let flow = |x: f64, pr: f64| self.gas.sizes.rated / (1.0 + 0.75 * c.boost_bar) * pr.max(0.4) * x.max(0.1) / n as f64;
            let before = P_ATM * (1.3 + 0.9 * c.boost_bar);
            let turbine = Bench::area_for(flow(0.45, 1.0 + 0.75 * c.boost_bar), before);
            let all = Bench::area_for(flow(x, pr), P_ATM * (1.3 + 0.9 * boost));
            for i in 0..n.min(4) {
                b.boost.turbine_area[i] = turbine as f32;
                b.boost.wastegate_area[i] = if pedal > 0.3 { (all - turbine).max(0.0) as f32 } else { 0.0 };
            }
            b.boost.turbine_t_ratio = (1.0 - 0.1 * spool) as f32;
            b.boost.wastegate_external = c.wastegate == "external";
        }
        // a closed plate still gets the dashpot air that keeps the manifold
        // near 0.2 bar on the overrun
        // (a plate that rests at 8 degrees and turns to 86)
        let turn = (0.03 + 0.09 * x * (1.0 - pedal) + 0.97 * pedal.powf(1.5)).min(1.0);
        let phi = (8.0 + 78.0 * turn).to_radians();
        b.ecu.throttle = (0.005 + 0.98 * (1.0 - phi.cos() / 8f64.to_radians().cos()).max(0.0)) as f32;
        // the ecu's full-load line, and its light-load one
        b.ecu.vvt = (Cfg::phaser_at_full_load(c.one_cam(), x) * if pedal > 0.5 { 1.0 } else { 0.2 }) as f32;
        b.ecu.high_cam = if c.valve_lift == "continuous" { (0.02 + 0.98 * pedal) as f32 } else { (c.switched_by_load() || rpm > c.switch_rpm()) as u8 as f32 };
        if c.valve_lift == "continuous" {
            b.ecu.throttle = b.ecu.throttle.max(0.2);
        }
        // knock: a degree back per unit of compression over 12
        let knock = (c.cylinders[0].compression_ratio - 12.0).max(0.0);
        let (lambda, adv) = if self.rig.diesel {
            (5.0 - 3.6 * pedal, 6.0)
        } else if pedal > 0.6 {
            (if boost > 0.2 { 0.85 } else { 0.90 }, 22.0 - 8.0 * boost.min(2.0) - knock)
        } else {
            (1.0, 12.0 + 16.0 * x.min(0.8))
        };
        for k in &mut b.ecu.cyl {
            k.fuel = 1.0;
            k.spark = true;
            k.lambda = lambda as f32;
            k.spark_adv_deg = adv as f32;
        }
    }

    /// One sample at the commanded speed.
    pub fn tick(&mut self) {
        self.bus.crank_deg = (self.bus.crank_deg + self.bus.omega as f64 * 57.295779513 / self.sr).rem_euclid(720.0);
        self.gas.step(&mut self.bus);
    }

    pub fn settle(&mut self, seconds: f64) {
        for _ in 0..(seconds * self.sr) as usize {
            self.tick();
        }
    }

    pub fn read(&mut self, seconds: f64) -> Reading {
        let n = self.rig.n;
        let mut r = Reading { imep: vec![Vec::new(); n], ..Reading::default() };
        let mut work = vec![f64::NAN; n];
        let mut last: Vec<(f64, f64, f64)> = self.bus.gas.cyl[..n].iter().map(|c| (c.p as f64, c.volume as f64, c.phase_deg as f64)).collect();
        let (mut mt, mut mm) = (0.0, 0.0);
        let count = (seconds * self.sr) as usize;
        for _ in 0..count {
            self.tick();
            let g = &self.bus.gas;
            for k in 0..n {
                let c = &g.cyl[k];
                let (p, v, ph) = (c.p as f64, c.volume as f64, c.phase_deg as f64);
                let (p0, v0, ph0) = last[k];
                // a cycle runs from one mid gas exchange to the next
                if ph0 < 360.0 && ph >= 360.0 {
                    if work[k].is_finite() {
                        r.imep[k].push(work[k] / self.rig.swept[k]);
                    }
                    work[k] = 0.0;
                } else {
                    work[k] += 0.5 * (p + p0) * (v - v0);
                }
                last[k] = (p, v, ph);
                r.gross_peak_p = r.gross_peak_p.max(p);
                r.port_peak = r.port_peak.max(c.p_port_ex as f64 - P_ATM);
                if c.mdot_ex > 0.0 {
                    mt += (c.mdot_ex * c.t) as f64;
                    mm += c.mdot_ex as f64;
                }
            }
            r.plenum += g.p_plenum as f64 / count as f64;
            r.t_plenum += g.t_plenum as f64 / count as f64;
            r.p_coll += g.p_coll[0] as f64 / count as f64;
            r.p_coll_max = r.p_coll_max.max(g.p_coll[0] as f64);
            r.air += g.air as f64 / count as f64;
            r.tips.push(g.tip.iter().sum());
            r.tip0.push(g.tip[0]);
            r.intake.push(g.intake);
            r.screamer.push(g.screamer);
        }
        r.t_port = mt / mm.max(1e-12);
        r
    }

    /// Volumetric efficiency re the plenum, and mean residual fraction, of
    /// the last cycles.
    pub fn filling(&self, r: &Reading) -> (f64, f64) {
        let n = self.gas.chambers();
        let (mut air, mut xr) = (0.0, 0.0);
        for i in 0..n {
            let (x, a) = self.gas.trapped(i);
            air += a / n as f64;
            xr += x / n as f64;
        }
        (air / (r.plenum / (R_GAS * r.t_plenum) * self.rig.swept[0]), xr)
    }
}
