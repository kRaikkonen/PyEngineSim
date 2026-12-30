//! The ecu, and every machine that compresses air or turns on current.
//!
//! `Ecu` turns the drive into commands for each cylinder, the plate, the cams
//! and the exhaust flap (bus.ecu).  `Boost` is the hardware between the air
//! filter and the throttle, or between throttle and ports, plus the turbine
//! side and the electric machines (bus.boost).
//!
//! What this crate takes from last sample's bus.gas (all SI):
//!   p_plenum          idle control, load for the maps, blow-off valve, bypass
//!   air               flow leaving the charge pipes through the plate
//!   p_coll, t_coll    turbine inlet state, may pulsate per sample
//!   mdot_coll         everything that leaves the collector, through turbine
//!                     AND wastegate; it is split here by their areas
//!   p_down            behind the turbine
//! The design numbers used to SIZE the turbines sit in `engine_estimate`.

mod ecu;
mod engine_estimate;
mod machine;
mod maths;

pub use ecu::character::{Character, Crackle, FuelSystem, Limiter};
pub use ecu::Ecu;
pub use engine_estimate::EngineEstimate;
pub use machine::compressor::Compressor;
pub use machine::turbine::Turbine;
pub use machine::Boost;
