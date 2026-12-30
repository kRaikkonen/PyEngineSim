//! What the cfg does not state, decided once: engineering estimates that more
//! than one part of this crate needs.

use crate::material::Material;
use v2_base::{Body, Cfg, Kind, Rig};

#[derive(Clone, Debug)]
pub struct Size {
    pub metal: Material,
    pub bore: f64,
    pub stroke: f64,
    pub rod: f64,
    /// valve diameters and moving parts, pistons, gears: race hardware
    pub race: bool,
    /// the engine is a stressed member bolted to the tub (single-seaters)
    pub stressed: bool,
    pub transverse: bool,
    /// cylinders tied to the deck all round (else they stand free in the water)
    pub closed_deck: bool,
    /// oil in a tank: a flat ribbed pan instead of a bath
    pub dry_sump: bool,
    /// caps tied into a bedplate or cross-bolted: single-seaters and race engines,
    /// and road engines meant for more than about 8000 rpm
    pub bedplate: bool,
    /// engine length along the crank, height over all, width over all (m)
    pub length: f64,
    pub height: f64,
    pub width: f64,
    /// outer surface that radiates (m^2)
    pub surface: f64,
    pub engine_mass: f64,
    pub gearbox_mass: f64,
    pub gearbox_length: f64,
    /// peak torque the hardware is built for (Nm)
    pub torque: f64,
    pub omega_max: f64,
}

impl Size {
    pub fn new(c: &Cfg, rig: &Rig) -> Size {
        let k = &c.cylinders[0];
        let (bore, stroke, rod) = match rig.kind {
            // a 13B-family housing: 240 mm wide, 180 high per rotor
            Kind::Rotary => (0.100, 0.060, 0.100),
            _ => (k.bore, k.stroke, k.rod_length),
        };
        let formula = rig.body == Body::Formula;
        let race = (c.straight_cut && !c.has_cat) || formula;
        let span = rig.axial.iter().cloned().fold(f64::MIN, f64::max)
            - rig.axial.iter().cloned().fold(f64::MAX, f64::min);
        // bearings, timing case and flange beyond the outer bores
        let length = match rig.kind {
            Kind::Rotary => 0.13 * (rig.ports as f64 - 1.0) + 0.26,
            _ => span + 1.9 * bore,
        };
        let lean = (0..rig.n).map(|i| rig.bank_angle_deg[i].to_radians().sin().abs()).fold(0.0, f64::max);
        // crank axis to the top of the head: rod + throw + 0.4 B of piston and
        // about 1.5 B of head and cam gear
        let tower = rod + 0.5 * stroke + 1.9 * bore;
        let (height, width) = match rig.kind {
            Kind::Rotary => (0.34, 0.34),
            Kind::Radial => (2.0 * tower, 2.0 * tower),
            _ => {
                let up = tower * rig.bank_angle_deg[0].to_radians().cos();
                (up.max(2.2 * bore) + 0.5 * stroke + 0.09, (2.0 * tower * lean).max(3.2 * bore) + 0.4 * bore)
            }
        };
        let surface = 2.0 * (length * height + length * width + height * width) * 0.75;
        let litres = rig.swept_total() * 1e3 / if rig.kind == Kind::Rotary { 2.0 } else { 1.0 };
        // 100 Nm/l is a good naturally aspirated engine; boost adds in proportion
        let torque = 100.0 * litres * (1.0 + c.boost_bar);
        let gearbox_mass = match rig.body {
            Body::Truck => 270.0,
            Body::Aircraft => 0.1 * rig.engine_mass,
            // F1 cassettes ~ 40 kg; road boxes 40-110 kg, growing with torque
            Body::Formula => 40.0,
            Body::Car => (32.0 + 0.10 * torque).min(115.0) * if race { 0.8 } else { 1.0 },
        };
        // cfg has no "transverse": a front (or mid) engine of up to five in
        // line, or a narrow V, in a car whose final drive is integral
        let inline = rig.banks == 1 && rig.kind == Kind::Piston;
        let transverse = rig.body == Body::Car && inline && rig.n <= 5 && c.engine_layout != "rear" && c.gearbox_type != "at";
        let iron = matches!(c.block_material.as_str(), "cast_iron" | "cgi");
        // Iron blocks are cast closed; aluminium ones come out of a die open and
        // are only closed (or bridged) where much boost or a race asks for it.
        let closed_deck = iron || race || c.boost_bar > 1.2 || matches!(rig.body, Body::Truck | Body::Aircraft);
        let fast = c.redline_rpm > 8000.0;
        // A mid or rear engine that sits low and corners hard has its oil in a
        // tank; so has every race engine.
        let dry_sump = race || rig.body == Body::Aircraft || (c.engine_layout != "front" && fast && rig.banks == 2);
        Size {
            closed_deck,
            dry_sump,
            bedplate: race || fast,
            metal: Material::block(&c.block_material),
            bore,
            stroke,
            rod,
            race,
            stressed: formula,
            transverse,
            length,
            height,
            width,
            surface,
            engine_mass: rig.engine_mass,
            gearbox_mass,
            gearbox_length: if transverse || formula { 0.38 } else { 0.60 },
            torque,
            omega_max: c.redline_rpm * std::f64::consts::PI / 30.0,
        }
    }
    pub fn total_mass(&self) -> f64 {
        self.engine_mass + self.gearbox_mass
    }
}

/// Valve, spring and tappet mass that lands on the seat, kg (one valve).
/// A 34 mm steel valve weighs ~45 g and the retainer, a third of the spring
/// and the bucket about as much again.  Bigger ones are thinner: mass goes with
/// d^2.
pub fn valve_mass(bore: f64, valves: f64, race: bool, valvetrain: &str) -> f64 {
    let d = bore * if valves <= 2.5 { 0.50 } else if valves >= 4.5 { 0.34 } else { 0.39 };
    let one = 0.090 * (d / 0.034).powi(2) * if race { 0.6 } else { 1.0 };
    // rocker and pushrod follow the valve home, but their lash keeps most of
    // their weight off the seat
    one * match valvetrain {
        "ohv" => 1.3,
        "sohc" => 1.15,
        _ => 1.0,
    }
}
