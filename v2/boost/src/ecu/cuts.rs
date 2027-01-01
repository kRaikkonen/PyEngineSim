//! Torque taken away on purpose: the rev limiter and the gear change.

use super::character::{Character, Limiter};
use crate::maths::*;
use v2_base::Cfg;

/// The limiter.  The caller holds the revs, so the bounce of a real engine --
/// power off, revs fall past the lower threshold, power on, revs climb -- is
/// run here on the engine's own inertia: a small relaxation oscillator whose
/// rhythm is torque over inertia, quick in neutral, slower in gear.
pub struct RevLimiter {
    kind: Limiter,
    redline: f64,
    /// rad/s^2 the engine gains (and, roughly, loses) free of load
    free_accel: f64,
    ratios: Vec<f64>,
    /// vehicle inertia seen by the wheel shaft / final drive^2
    vehicle: f64,
    engine_j: f64,
    torque: f64,
    bounce: f64,
    pub off: bool,
    dt: f64,
}

impl RevLimiter {
    pub fn new(ch: &Character, c: &Cfg, swept: f64, sr: f64) -> RevLimiter {
        // full-load torque: ~11 bar BMEP per bar of charge
        let torque = 11e5 * (1.0 + c.boost_bar) * swept / (4.0 * std::f64::consts::PI);
        let j = c.flywheel_inertia.max(0.01);
        RevLimiter {
            kind: ch.limiter,
            redline: c.redline_rpm,
            free_accel: torque / j,
            ratios: c.gear_ratios.clone(),
            vehicle: c.vehicle_mass * (c.wheel_radius / c.final_drive.max(0.5)).powi(2),
            engine_j: j,
            torque,
            bounce: 0.0,
            off: false,
            dt: 1.0 / sr,
        }
    }

    /// Share of cylinders to leave out now (0..1).
    #[inline]
    pub fn step(&mut self, rpm: f64, pedal: f64, gear: i32, clutch: f64) -> f64 {
        // starts just above the redline: at the redline itself the engine pulls
        let over = (rpm / self.redline - 1.003) / 0.017;
        if over <= 0.0 || pedal < 0.03 {
            self.off = false;
            self.bounce = 0.0;
            return 0.0;
        }
        let over = over.min(1.0);
        if self.kind == Limiter::Soft {
            return over.sqrt();
        }
        let j = match self.ratios.get((gear - 1).max(0) as usize) {
            Some(g) if gear > 0 && clutch > 0.5 => self.engine_j + self.vehicle / (g * g),
            _ => self.engine_j,
        };
        let accel = self.free_accel.min(self.torque / j).max(1.0);
        // band of 1.2 % of the redline to cross each way; a quarter of the
        // cycle is lost in the pipeline (sensor, coil, one engine cycle)
        let band = 0.012 * self.redline * std::f64::consts::PI / 30.0;
        let period = (2.0 * band / accel + 0.035).clamp(0.05, 0.25);
        self.bounce = wrap(self.bounce + self.dt / period, 1.0);
        // the further over, the longer it stays off
        self.off = self.bounce < 0.45 + 0.55 * over * over;
        if self.off { 1.0 } else { 0.0 }
    }
}

/// How this gearbox asks for less torque during a change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShiftStyle {
    /// overlapping clutches: spark drawn back, one cylinder in four dropped once
    Overlap,
    /// torque converter: spark only
    Slip,
    /// one clutch or a dog box on a race ecu: ignition off, fuel on
    Ignition,
    /// one clutch, road ecu: fuel off, plate shut
    Fuel,
    /// the driver's left foot: the plate shuts, the fuel follows
    Foot,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ShiftDemand {
    pub drop_share: f64,
    pub keep_fuel: bool,
    pub retard: f64,
    /// plate multiplier
    pub plate: f64,
}

pub struct ShiftCut {
    pub style: ShiftStyle,
    t: f64,
    after: f64,
    dt: f64,
    /// revs when the cut began
    from: f64,
}

impl ShiftCut {
    pub fn new(ch: &Character, c: &Cfg, sr: f64) -> ShiftCut {
        let style = match c.gearbox_type.as_str() {
            _ if ch.race => ShiftStyle::Ignition,
            "single" => ShiftStyle::Fuel,
            "at" => ShiftStyle::Slip,
            "manual" | "aircraft" => ShiftStyle::Foot,
            _ => ShiftStyle::Overlap,
        };
        ShiftCut { style, t: 0.0, after: 9.0, dt: 1.0 / sr, from: 0.0 }
    }

    /// Is the cut the caller's rev limiter?  If he does not say so: one that
    /// begins within 7 % of the redline and by which the revs have not come
    /// down 2 % after 25 ms is no gear change.
    #[inline]
    pub fn limits(&self, cut: bool, rpm: f64, redline: f64) -> bool {
        cut && self.t > 0.025 && self.from > 0.93 * redline && rpm > 0.98 * self.from
    }

    #[inline]
    pub fn step(&mut self, cut: bool, rpm: f64) -> ShiftDemand {
        if cut {
            if self.t == 0.0 {
                self.from = rpm;
            }
            self.t += self.dt;
            self.after = 0.0;
        } else {
            self.t = 0.0;
            self.after += self.dt;
        }
        // torque comes back over 60 ms with the spark still drawn back
        let back = (1.0 - self.after / 0.06).max(0.0);
        if !cut && back == 0.0 {
            return ShiftDemand { plate: 1.0, ..Default::default() };
        }
        let on = if cut { 1.0 } else { 0.0 };
        let hold = if cut { 1.0 } else { back };
        match self.style {
            ShiftStyle::Ignition => ShiftDemand { drop_share: on, keep_fuel: true, retard: 8.0 * hold, plate: 1.0 },
            // for the first 40 ms the injectors of the cylinders already
            // committed still feed: those charges go out unlit
            ShiftStyle::Overlap => {
                // The spark does most of it.  One cylinder in four is
                // left out for its next cycle as well: the short note of
                // these gearboxes.  Longer, or more of them, and the gaps, at
                // a fraction of the firing order, go through turbine and
                // silencers almost whole and bury everything else.
                let first = self.t < 0.016;
                ShiftDemand { drop_share: if first { 0.25 * on } else { 0.0 }, keep_fuel: true, retard: 20.0 * hold, plate: 1.0 }
            }
            ShiftStyle::Slip => ShiftDemand { drop_share: 0.0, keep_fuel: false, retard: 18.0 * hold, plate: 1.0 },
            ShiftStyle::Fuel => ShiftDemand {
                drop_share: smooth(0.0, 0.03, self.t) * on,
                keep_fuel: false,
                retard: 14.0 * hold,
                plate: 1.0 - 0.8 * on,
            },
            ShiftStyle::Foot => ShiftDemand { drop_share: 0.0, keep_fuel: false, retard: 6.0 * hold, plate: 1.0 - on },
        }
    }
}
