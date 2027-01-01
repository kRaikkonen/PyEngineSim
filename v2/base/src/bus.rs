//! The signals the modules exchange, one sample at a time.
//!
//! UNITS.  Everything is SI.  Everything AUDIBLE in the open air is handed to
//! the listener as the sound pressure it would make at 1 m in free field, in
//! pascal (a source strength, Pa.m).  Everything that reaches the listener
//! through solid contact is handed over as a FORCE on the body, in newton.
//! Nobody normalises, compresses or "voices" his own output: levels are
//! physical, and only the output stage (voice/) knows about playback.

use crate::{MAX_CYL, MAX_TIPS};

/// What the world asks of the engine.  Written by the caller at any time; the
/// glue ramps rpm, pedal and speed per sample before anyone sees them.
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub rpm: f32,
    /// accelerator pedal 0..1
    pub pedal: f32,
    /// 0 = neutral, negative = reverse
    pub gear: i32,
    /// road speed (m/s)
    pub speed: f32,
    /// 1 = clutch fully engaged
    pub clutch: f32,
    /// ignition and injection on
    pub ignition: bool,
    /// the caller's own torque cut (gear change, traction control)
    pub cut: bool,
    /// ... and that it is the caller's own rev limiter
    pub limit: bool,
    pub coolant_c: f32,
}

impl Default for Drive {
    fn default() -> Self {
        Drive { rpm: 0.0, pedal: 0.0, gear: 0, speed: 0.0, clutch: 1.0, ignition: true, cut: false, limit: false, coolant_c: 90.0 }
    }
}

/// What the ECU commands one cylinder; latched by the gas side when that
/// cylinder's intake valve closes, so a command always concerns whole cycles.
#[derive(Clone, Copy, Debug)]
pub struct CycleCmd {
    /// injected fuel re what this charge needs at `lambda` (0 = cut)
    pub fuel: f32,
    /// false: the charge is not lit in the cylinder (fuel may burn later, in
    /// the exhaust)
    pub spark: bool,
    pub spark_adv_deg: f32,
    pub lambda: f32,
}

impl Default for CycleCmd {
    fn default() -> Self {
        CycleCmd { fuel: 1.0, spark: true, spark_adv_deg: 22.0, lambda: 1.0 }
    }
}

/// Written by boost::Ecu.
#[derive(Clone, Copy, Debug)]
pub struct EcuOut {
    pub cyl: [CycleCmd; MAX_CYL],
    /// throttle opening 0..1 as the open SHARE OF THE BORE'S AREA, not the
    /// plate's angle (idle and overrun air included)
    pub throttle: f32,
    /// exhaust flap 0 = shut (quiet path) .. 1 = open.  Cars without a flap: 1.
    pub exhaust_valve: f32,
    /// 0..1: cam phasing demand (overlap), 0 = parked
    pub vvt: f32,
    /// 0..1: high-lift cam engaged (two-stage), or continuous lift demand
    pub high_cam: f32,
}

impl Default for EcuOut {
    fn default() -> Self {
        EcuOut { cyl: [CycleCmd::default(); MAX_CYL], throttle: 0.0, exhaust_valve: 1.0, vvt: 0.0, high_cam: 0.0 }
    }
}

/// Written by boost::Boost.  Naturally aspirated: ambient and wide open.
#[derive(Clone, Copy, Debug)]
pub struct BoostOut {
    /// absolute pressure and temperature upstream of the throttle (a
    /// positive-displacement blower sits after it and reports the same way
    /// through `blower_pr`)
    pub p_charge: f32,
    pub t_charge: f32,
    /// pressure ratio of a blower mounted BETWEEN throttle and ports (1 = none)
    pub blower_pr: f32,
    /// effective nozzle area of the turbine each collector drives (m^2),
    /// INFINITY = no turbine in that collector's way
    pub turbine_area: [f32; 4],
    /// effective area of the wastegate beside it (m^2), and whether it dumps
    /// to its own screamer pipe instead of the downpipe
    pub wastegate_area: [f32; 4],
    pub wastegate_external: bool,
    /// temperature ratio across the turbine (work taken out), <= 1
    pub turbine_t_ratio: f32,
    /// shaft speeds (rad/s), for display and for metal
    pub shaft: [f32; 4],
    /// sources, Pa at 1 m:
    /// radiated from the intake mouth (compressor / blower tones, surge)
    pub at_intake: f32,
    /// radiated from the machine's own casing in the engine bay
    pub casing: f32,
    /// the blow-off valve's own jet, at Rig::vent_pos
    pub bov: f32,
    /// electric machines (MGU), in the bay
    pub electric: f32,
}

impl Default for BoostOut {
    fn default() -> Self {
        BoostOut {
            p_charge: crate::P_ATM as f32, t_charge: 298.0, blower_pr: 1.0,
            turbine_area: [f32::INFINITY; 4], wastegate_area: [0.0; 4], wastegate_external: false,
            turbine_t_ratio: 1.0, shaft: [0.0; 4], at_intake: 0.0, casing: 0.0, bov: 0.0, electric: 0.0,
        }
    }
}

/// One cylinder, as the gas side solved it this sample.
#[derive(Clone, Copy, Debug, Default)]
pub struct CylState {
    /// 0..720, 0 = firing TDC
    pub phase_deg: f32,
    pub p: f32,
    pub t: f32,
    pub volume: f32,
    /// mass flow OUT through the exhaust valve (kg/s, negative = backflow)
    pub mdot_ex: f32,
    /// mass flow IN through the intake valve (kg/s)
    pub mdot_in: f32,
    /// valve lifts re their peak, 0..1
    pub lift_ex: f32,
    pub lift_in: f32,
    /// static pressure in the ports just outside the valves (Pa absolute)
    pub p_port_ex: f32,
    pub p_port_in: f32,
    /// rate of heat release (W)
    pub heat: f32,
}

/// Written by gas::Gas.
#[derive(Clone, Copy, Debug)]
pub struct GasOut {
    pub cyl: [CylState; MAX_CYL],
    /// each Rig::tips mouth, Pa at 1 m (tone and flow noise together)
    pub tip: [f32; MAX_TIPS],
    /// an external wastegate's screamer pipe, at Rig::vent_pos
    pub screamer: f32,
    /// the intake mouth, Pa at 1 m
    pub intake: f32,
    /// manifold (plenum) pressure and temperature, absolute
    pub p_plenum: f32,
    pub t_plenum: f32,
    /// before each turbine (or at each collector): pressure, temperature,
    /// flow towards the turbine
    pub p_coll: [f32; 4],
    pub t_coll: [f32; 4],
    pub mdot_coll: [f32; 4],
    /// after the turbine
    pub p_down: [f32; 4],
    /// air drawn through the intake mouth (kg/s), smoothed over a cycle
    pub air: f32,
    /// ACOUSTIC pressure (mean removed) inside: each collector's headers, the
    /// main pipe, the silencer, the plenum.  This is what shakes their walls.
    pub ac_header: [f32; 4],
    pub ac_pipe: [f32; 4],
    pub ac_silencer: f32,
    pub ac_plenum: f32,
}

impl Default for GasOut {
    fn default() -> Self {
        let p = crate::P_ATM as f32;
        GasOut {
            cyl: [CylState { p, t: 300.0, volume: 1e-4, p_port_ex: p, p_port_in: p, ..Default::default() }; MAX_CYL],
            tip: [0.0; MAX_TIPS], screamer: 0.0, intake: 0.0, p_plenum: p, t_plenum: 300.0,
            p_coll: [p; 4], t_coll: [300.0; 4], mdot_coll: [0.0; 4], p_down: [p; 4], air: 0.0,
            ac_header: [0.0; 4], ac_pipe: [0.0; 4], ac_silencer: 0.0, ac_plenum: 0.0,
        }
    }
}

/// Sides of the engine a listener can tell apart (in the engine's own frame: the
/// crank points forward, LEFT and RIGHT as seen by its driver).
pub const FACES: usize = 5;
pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const TOP: usize = 2;
pub const SUMP: usize = 3;
pub const FRONT: usize = 4;

/// Written by metal::Metal.
#[derive(Clone, Copy, Debug, Default)]
pub struct MetalOut {
    // --- through the air, Pa at 1 m ---------------------------------------
    /// block, head, covers, sump (at Rig::engine_pos)
    pub block: f32,
    /// What of `block` leaves from each side; it is all in `block` already.  The
    /// rest, block - sum(face), is the engine shaking as a whole.
    pub face: [f32; FACES],
    /// the exhaust's walls: headers (at the engine) and pipe + silencer shell
    /// (at Rig::exhaust_mid)
    pub header_shell: f32,
    pub pipe_shell: f32,
    /// intake manifold / airbox walls (at the engine)
    pub intake_shell: f32,
    /// gearbox and final drive (at Rig::gearbox_pos)
    pub gearbox: f32,
    // --- through solid contact, N on the body ------------------------------
    /// engine mounts, left and right of the crank axis, vertical
    pub mount: [f32; 2],
    /// torque strut / gearbox mount, fore-aft
    pub strut: f32,
    /// exhaust hangers, vertical
    pub hanger: f32,
    /// instantaneous crank torque ripple (Nm, mean removed), for whoever wants it
    pub torque_ripple: f32,
}

/// Everything one sample carries.  Order of work each sample (voice/):
/// ecu -> boost -> gas -> metal -> listener.  A module reads what the others
/// wrote, its own upstream neighbours' values from the previous sample where
/// the order says so.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bus {
    pub drive: Drive,
    /// crank angle 0..720, deg, and shaft speed, rad/s (both per sample)
    pub crank_deg: f64,
    pub omega: f32,
    pub ecu: EcuOut,
    pub boost: BoostOut,
    pub gas: GasOut,
    pub metal: MetalOut,
}
