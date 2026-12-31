//! What kind of control the car has, read off its hardware.
//!
//! The cfg has no year and no calibration.  Both show in the hardware: a
//! carburettor means no fuel cut; direct injection or a cam phaser means a
//! torque-based ecu with an electric plate (about 1998 on); straight-cut gears
//! without a catalyst mean a race calibration.

use crate::maths::smooth;
use v2_base::{Body, Cfg, Kind, Rig};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FuelSystem {
    Carburettor,
    /// mechanical or early sequential injection, listed as "mech"
    Mechanical,
    Electronic,
    Diesel,
}

/// Why the car crackles on a closed throttle, if it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crackle {
    None,
    /// no overrun cut: the idle jets keep feeding cylinders that hold mostly
    /// burnt gas, some cycles do not light
    Carburettor,
    /// the calibrator put it there: a few cycles with late spark
    Calibrated,
    /// spill of a plain fuel cut and re-entry into an open pipe
    Incidental,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limiter {
    /// ignition, all cylinders at once, fuel stays on
    Hard,
    /// injectors, cylinder by cylinder, and the plate eases shut
    Soft,
}

#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub fuel: FuelSystem,
    /// electric plate, torque-based maps
    pub by_wire: bool,
    pub race: bool,
    pub overrun_cut: bool,
    pub crackle: Crackle,
    /// 0..1
    pub crackle_strength: f64,
    pub anti_lag: bool,
    pub limiter: Limiter,
    pub flap: bool,
    /// charge the idle control holds: air per cycle re the swept volume full
    /// of ambient air
    pub idle_fill: f64,
    /// cycle-to-cycle spark scatter at idle (deg), and share of idle cycles
    /// that burn badly or not at all
    pub idle_scatter: f64,
    pub idle_misfire: f64,
    pub phaser: bool,
    /// two sets of lobes, one or the other at work
    pub two_lobes: bool,
    pub lift_throttled: bool,
}

impl Character {
    pub fn new(c: &Cfg, rig: &Rig) -> Character {
        let fuel = if c.is_diesel() {
            FuelSystem::Diesel
        } else {
            match c.injection.as_str() {
                "carb" => FuelSystem::Carburettor,
                "mech" => FuelSystem::Mechanical,
                _ => FuelSystem::Electronic,
            }
        };
        let electronic = fuel == FuelSystem::Electronic;
        let race = c.straight_cut && !c.has_cat;
        let direct = matches!(c.injection.as_str(), "direct" | "dual" | "piezo");
        let formula = rig.body == Body::Formula;
        // (a lift switch alone is older than that: VTEC is of 1989)
        let modern = electronic && (direct || c.has_phaser() || formula);
        let open = c.exhaust_openness;
        let car = matches!(rig.body, Body::Car | Body::Formula);
        let litres = rig.swept_total() * 1e3;

        let (crackle, strength) = if !car || fuel == FuelSystem::Diesel {
            (Crackle::None, 0.0)
        } else if fuel == FuelSystem::Carburettor {
            // cars with a fair silencer swallow it
            (Crackle::Carburettor, 0.15 + 0.6 * smooth(0.75, 0.98, open))
        } else if race || !c.has_cat {
            (Crackle::Incidental, 0.45 * smooth(0.6, 0.95, open))
        } else if modern && c.boost_bar > 0.0 && direct {
            // the "sport exhaust" calibration of a boosted direct-injection
            // car; not on heavy cars or engines sold for their economy, and
            // tamed where a particulate filter must survive it
            let sport = smooth(0.45, 0.80, open)
                * smooth(2600.0, 1950.0, c.vehicle_mass)
                * smooth(1.2, 2.0, litres);
            let filter = if c.has_gpf { 0.6 } else { 1.0 };
            (Crackle::Calibrated, (0.95 * sport * filter).max(if c.anti_lag { 0.9 } else { 0.0 }))
        } else if modern {
            // naturally aspirated sports cars and port-injected turbos: only
            // the ones with an open exhaust
            (Crackle::Calibrated, 0.7 * smooth(0.80, 0.97, open))
        } else {
            (Crackle::Incidental, 0.35 * smooth(0.75, 0.98, open))
        };
        let crackle = if strength < 0.03 { Crackle::None } else { crackle };

        let flap = c.muffler_valve_rpm > 0.0
            || (modern && c.has_cat && car && !race && open >= 0.55 && c.vehicle_mass < 2300.0
                // small port-injected engines are from before they were common
                && litres > if direct { 1.9 } else { 3.0 });

        // An idling engine has to indicate what its friction, pumps and
        // alternator take: 1.3-1.8 bar gross IMEP warm.  At the 33-36 % a late
        // spark and so thin a charge give, that is 0.12-0.15 of a filling
        // (lambda 1 burns 3.0 MJ per kg of air).  Overlap lets burnt gas back,
        // such an engine burns worse and unevenly and needs more.
        let (idle_fill, idle_scatter, idle_misfire) = match c.cam_profile.as_str() {
            "mild" => (0.135, 0.8, 0.0),
            "hot" => (0.150, 2.8, 0.012),
            "race" => (0.152, 4.0, 0.030),
            _ => (0.142, 1.3, 0.001),
        };
        // a rotary's long flat chamber burns badly (it idles on 1.5 x the
        // air); valves that throttle save the pumping
        let idle_fill = idle_fill
            * if rig.kind == Kind::Rotary { 1.5 } else { 1.0 }
            * if c.valve_lift == "continuous" { 0.85 } else { 1.0 };
        let lift_throttled = c.valve_lift == "continuous";
        Character {
            fuel,
            by_wire: modern,
            race,
            overrun_cut: fuel != FuelSystem::Carburettor && rig.body != Body::Aircraft,
            crackle,
            crackle_strength: if crackle == Crackle::None { 0.0 } else { strength },
            anti_lag: c.anti_lag && c.is_turbo() && fuel != FuelSystem::Diesel,
            limiter: if race || !modern { Limiter::Hard } else { Limiter::Soft },
            flap,
            idle_fill,
            idle_scatter: if fuel == FuelSystem::Carburettor { idle_scatter + 0.7 } else { idle_scatter },
            idle_misfire: if fuel == FuelSystem::Carburettor { idle_misfire + 0.004 } else { idle_misfire },
            phaser: c.has_phaser(),
            two_lobes: c.switched_sides() != (false, false),
            lift_throttled,
        }
    }
}
