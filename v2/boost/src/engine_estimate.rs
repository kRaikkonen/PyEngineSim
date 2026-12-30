//! What a turbocharger engineer knows of the engine before he picks a wheel:
//! how much air it takes, how hot its exhaust is, how much boost it may have.
//!
//! These are DESIGN numbers, used once to size the machines; while running,
//! everything comes from bus.gas.  If the gas side settles somewhere else the
//! wastegate absorbs it; only the engine speed where full boost arrives moves.

use crate::maths::*;
use v2_base::{Cfg, Kind, Rig, P_ATM, T_AMB};

#[derive(Clone, Debug)]
pub struct EngineEstimate {
    /// m^3 of charge displaced per 720 deg
    pub swept: f64,
    pub redline: f64,
    pub diesel: bool,
    pub rotary: bool,
    /// air : fuel by mass at full load
    afr: f64,
    /// absolute charge pressure the cfg asks for (Pa), before limits
    pub p_rated: f64,
    torque_limit: f64,
    power_limit: f64,
    /// Pa of BMEP per Pa of charge at best filling
    bmep: f64,
    /// 0 open pipe .. 1 fully silenced: pressure left behind the turbine
    restriction: f64,
}

impl EngineEstimate {
    pub fn new(c: &Cfg, rig: &Rig, by_wire: bool) -> EngineEstimate {
        let diesel = c.is_diesel();
        EngineEstimate {
            swept: rig.swept_total(),
            redline: c.redline_rpm.max(500.0),
            diesel,
            rotary: rig.kind == Kind::Rotary,
            afr: if diesel { 14.5 * 1.4 } else { 14.7 * 0.85 },
            p_rated: P_ATM + c.boost_bar.max(0.0) * 1e5,
            // only an electronic boost control can hold a rating; a spring
            // on the wastegate knows pressure, not torque
            torque_limit: if by_wire { c.torque_limit_nm } else { 0.0 },
            power_limit: if by_wire { c.power_limit_kw * 1e3 } else { 0.0 },
            // 10.5 at a compression of 10.5 (range 9.5-11.5), following the
            // Otto efficiency with an effective exponent of 0.3
            bmep: 10.5 * (1.0 - c.cylinders[0].compression_ratio.powf(-0.3)) / (1.0 - 10.5f64.powf(-0.3)),
            restriction: 1.0 - c.exhaust_openness.clamp(0.0, 1.0),
        }
    }

    /// Volumetric efficiency re the charge in the manifold at full load; a
    /// broad hump, 0.80 off idle, 0.96 at 70 % revs, 0.88 at the redline.
    pub fn ve(&self, rpm: f64) -> f64 {
        let x = rpm / self.redline;
        0.96 - 0.32 * (x - 0.7).powi(2) - 0.05 * smooth(0.7, 1.0, x)
    }

    /// Air (kg/s) at full load from a manifold at (p, t).
    pub fn air(&self, rpm: f64, p: f64, t: f64) -> f64 {
        self.ve(rpm) * p / (R_AIR * t) * self.swept * rpm / 120.0
    }

    pub fn exhaust(&self, air: f64) -> f64 {
        air * (1.0 + 1.0 / self.afr)
    }

    /// Full-load gas temperature before the turbine (K).  Petrol 1000-1230 K,
    /// diesel 780-930 K, a rotary ~100 K above a petrol piston engine.
    pub fn t_exhaust(&self, rpm: f64) -> f64 {
        let x = (rpm / self.redline).clamp(0.0, 1.2);
        if self.diesel {
            780.0 + 150.0 * x
        } else {
            980.0 + 250.0 * x.sqrt() + if self.rotary { 100.0 } else { 0.0 }
        }
    }

    /// Pressure behind the turbine at full load (Pa): a road system loses
    /// 0.2-0.4 bar at rated flow, an open one ~0.05.
    pub fn p_behind(&self, rpm: f64) -> f64 {
        let x = (rpm / self.redline).clamp(0.0, 1.2);
        P_ATM + (5e3 + 45e3 * self.restriction) * x * x
    }

    /// How much colder the gas is while the pedal has just gone down and the
    /// manifold's walls still have to follow (K).
    pub fn t_unsettled(&self) -> f64 {
        if self.diesel { 80.0 } else { 150.0 }
    }

    /// Charge temperature behind the intercooler for pressure `p`.
    pub fn t_charge(&self, p: f64, intercooler: f64) -> f64 {
        let rise = T_AMB * ((p / P_ATM).max(1.0).powf(0.2857) - 1.0) / 0.72;
        T_AMB + rise * (1.0 - intercooler)
    }

    /// Absolute manifold pressure at which the rated torque and power are
    /// reached; the ecu asks for no more than that.
    #[inline]
    pub fn p_allowed(&self, rpm: f64) -> f64 {
        if self.torque_limit <= 0.0 && self.power_limit <= 0.0 {
            return self.p_rated;
        }
        let w = (rpm * std::f64::consts::PI / 30.0).max(20.0);
        let mut t = f64::MAX;
        if self.torque_limit > 0.0 {
            t = self.torque_limit;
        }
        if self.power_limit > 0.0 {
            t = t.min(self.power_limit / w);
        }
        let per_pa = self.bmep * self.ve(rpm) / 0.96 * self.swept / (4.0 * std::f64::consts::PI);
        (t / per_pa).clamp(0.9 * P_ATM, self.p_rated)
    }
}
