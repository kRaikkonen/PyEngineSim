//! For tests and for working on one crate before the others exist: the fleet
//! dump, and a plain textbook cylinder that fills the bus plausibly.
//! NOT part of the voice.

use crate::*;

/// docs/presets.json, found from the crate's own place in the repository.
pub fn fleet() -> Json {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/presets.json");
    Json::parse(&std::fs::read_to_string(p).expect(p)).expect("presets.json")
}

/// The cars every module is checked on, one per kind of engine.
pub const CHECK: [&str; 16] = [
    "a3", "rs3", "2", "gdb", "2jzst", "gt3", "audiv8", "8", "4", "lfax", "aven", "veyron", "7", "sf25", "rx7", "merlin",
];

/// Advances the crank and writes a textbook four-stroke cycle into bus.gas
/// (polytropic compression, a Wiebe burn, an exponential blow-down) and a
/// plausible ecu / boost state for `load` 0..1.
pub struct FakeEngine {
    pub rig: Rig,
    cr: Vec<f64>,
    ratio: Vec<f64>,
    sr: f64,
}

impl FakeEngine {
    pub fn new(cfg: &Cfg, sr: f64) -> FakeEngine {
        FakeEngine {
            rig: Rig::new(cfg),
            cr: cfg.cylinders.iter().map(|c| c.compression_ratio).collect(),
            ratio: cfg.cylinders.iter().map(|c| c.stroke * 0.5 / c.rod_length).collect(),
            sr,
        }
    }
    pub fn step(&mut self, bus: &mut Bus, rpm: f64, load: f64) {
        bus.drive.rpm = rpm as f32;
        bus.drive.pedal = load as f32;
        bus.omega = (rpm * std::f64::consts::PI / 30.0) as f32;
        bus.crank_deg = (bus.crank_deg + rpm * 6.0 / self.sr).rem_euclid(720.0);
        bus.ecu.throttle = load.max(0.03) as f32;
        let p_in = P_ATM * (0.3 + 0.7 * load);
        bus.gas.p_plenum = p_in as f32;
        for k in 0..self.rig.n {
            let ph = (bus.crank_deg - self.rig.fire_deg[k]).rem_euclid(720.0);
            let vol = |deg: f64| {
                let a = deg.to_radians();
                let l = self.ratio[k];
                let x = 0.5 * ((1.0 - a.cos()) + (1.0 - (1.0 - (l * a.sin()).powi(2)).sqrt()) / l);
                self.rig.swept[k] * (1.0 / (self.cr[k] - 1.0) + x)
            };
            let v = vol(ph);
            let (p, t) = if ph >= 540.0 || ph < 140.0 {
                // closed: compression from BDC, heat added around TDC
                let since = if ph >= 540.0 { ph - 720.0 } else { ph };
                let x = ((since + 15.0) / 50.0).clamp(0.0, 1.0);
                let burnt = 1.0 - (-5.0 * x.powi(3)).exp();
                let p0 = p_in * (vol(540.0) / v).powf(1.32);
                (p0 * (1.0 + burnt * 3.0 * (v / vol(0.0)).powf(0.05)), 350.0 + 1900.0 * burnt)
            } else if ph < 360.0 {
                let p4 = p_in * 4.0 * (vol(540.0) / vol(140.0)).powf(1.32);
                (P_ATM + (p4 - P_ATM).max(0.0) * (-(ph - 140.0) / 25.0).exp(), 1100.0)
            } else {
                (p_in, 330.0)
            };
            let bump = |a: f64, b: f64| if ph > a && ph < b { ((ph - a) / (b - a) * std::f64::consts::PI).sin().powi(2) } else { 0.0 };
            let c = &mut bus.gas.cyl[k];
            c.phase_deg = ph as f32;
            c.p = p as f32;
            c.t = t as f32;
            c.volume = v as f32;
            c.lift_ex = bump(130.0, 370.0) as f32;
            c.lift_in = bump(350.0, 590.0) as f32;
            c.mdot_ex = (c.lift_ex as f64 * (p - P_ATM).max(0.0) * 2.0e-6 * self.rig.swept[k] / 5e-4) as f32;
        }
    }
}
