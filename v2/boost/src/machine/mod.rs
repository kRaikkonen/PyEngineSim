//! Compressors, blowers, valves and motors: everything behind bus.boost.

pub mod blower;
pub mod compressor;
pub mod electric;
pub mod inlet_path;
pub mod rotor_voice;
pub mod turbine;
pub mod turbo;
pub mod valves;

use crate::ecu::character::Character;
use crate::engine_estimate::EngineEstimate;
use crate::maths::smooth;
use blower::Blower;
use electric::Motor;
use inlet_path::InletPath;
use turbo::TurboSet;
use v2_base::{BoostOut, Bus, Cfg, Rig, P_ATM};

/// Boost (Pa) a twincharged engine's blower makes alone before the turbo
/// takes over: the Lancia Delta S4's Volumex gave ~0.5-0.7 bar.
const TWINCHARGE_BLOWER: f64 = 0.6e5;

pub struct Boost {
    turbo: Option<TurboSet>,
    blower: Option<Blower>,
    motor: Option<Motor>,
    path: InletPath,
}

impl Boost {
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Boost {
        // an add-on gate with its own spring does not listen to the ecu
        let by_wire = Character::new(cfg, rig).by_wire && cfg.wastegate != "external";
        let est = EngineEstimate::new(cfg, rig, by_wire);
        let boosted = cfg.boost_bar > 0.02;
        let twincharged = cfg.is_turbo() && cfg.induction_subtype == "twincharge";
        Boost {
            turbo: (cfg.is_turbo() && boosted).then(|| TurboSet::new(cfg, rig, &est, by_wire, sr)),
            blower: if cfg.is_supercharged() && boosted {
                Some(Blower::new(cfg, &est, cfg.boost_bar * 1e5, cfg.induction == "roots", sr))
            } else if twincharged && boosted {
                Some(Blower::new(cfg, &est, TWINCHARGE_BLOWER, true, sr))
            } else {
                None
            },
            motor: Motor::road(cfg, sr),
            path: InletPath::new(cfg, rig, sr),
        }
    }

    /// One sample.  Reads drive, ecu, last sample's gas; writes bus.boost.
    #[inline]
    pub fn step(&mut self, bus: &mut Bus) {
        if self.turbo.is_none() && self.blower.is_none() {
            bus.boost = BoostOut::default();
        }
        let (mut mono, mut wheel, mut casing) = (0.0, 0.0, 0.0);
        let (mut vent, mut electric) = (0.0, 0.0);
        let mut need = 1.0;
        if let Some(t) = &mut self.turbo {
            let rest = self.blower.as_ref().map_or(1.0, |b| b.pr());
            let s = t.step(bus, rest);
            mono += s.mono;
            wheel += s.wheel;
            casing += s.casing;
            vent = s.vent;
            electric += s.electric;
            // the turbo has it: the blower's clutch lets go
            need = 1.0 - smooth(0.35, 0.95, t.spooled());
        }
        if let Some(b) = &mut self.blower {
            let s = b.step(bus, need);
            // ahead of a twincharger's blower lie a cooler and a compressor wheel
            mono += s.mono * if self.turbo.is_some() { 0.2 } else { 1.0 };
            wheel += s.wheel;
            casing += s.casing;
        }
        if let Some(m) = &mut self.motor {
            electric += m.step_road(bus);
        }
        if self.turbo.is_some() || self.blower.is_some() {
            bus.boost.at_intake = self.path.run(mono, wheel);
        }
        bus.boost.casing = casing;
        bus.boost.bov = vent;
        bus.boost.electric = electric;
    }

    /// Bore of the compressor wheel (mm), turbine throat and wastegate (cm^2).
    pub fn sizes(&self) -> Option<(f64, f64, f64)> {
        self.turbo.as_ref().map(|t| (t.wheel_mm(), t.throat_cm2(), t.gate_cm2()))
    }

    /// Absolute charge pressure (Pa) asked for at full pedal at this speed.
    pub fn target(&self, rpm: f64) -> f64 {
        self.turbo.as_ref().map_or(P_ATM, |t| t.target_at(rpm))
    }
}
