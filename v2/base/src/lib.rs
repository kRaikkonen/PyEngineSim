//! V2's common ground: the cfg, the layout, the bus.  FROZEN: a change here
//! goes through the integrator, because every other crate leans on it.

pub mod bus;
pub mod cfg;
pub mod design;
pub mod dsp;
pub mod json;
pub mod rig;
pub mod testkit;

pub use bus::{BoostOut, Bus, CycleCmd, CylState, Drive, EcuOut, GasOut, MetalOut};
pub use cfg::{Cfg, CylCfg};
pub use json::Json;
pub use rig::{Body, Kind, Rig, Tip};

pub const MAX_CYL: usize = 16;
pub const MAX_TIPS: usize = 12;
pub const P_ATM: f64 = 101_325.0;
pub const T_AMB: f64 = 298.0;
