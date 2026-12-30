//! The car cfg: one entry of docs/presets.json (or a configs/engines/*.json).
//!
//! Only HARDWARE is read.  The cfg also carries numbers that were fitted for
//! the old synthesiser -- `exhaust_tone`, `heat_release_k`, `order_profile`,
//! `mouth_formant`, `itb_flow*`, `trumpet_paths`, `phys_voice`, `gear_grain`,
//! `header_unequal_phys_deg`, `turbo_lag`, `ve_*`, `torque_scale` -- and V2
//! does not look at them: a car sounds like itself through its hardware.

use crate::json::Json;

#[derive(Clone, Debug)]
pub struct CylCfg {
    pub bore: f64,
    pub stroke: f64,
    pub rod_length: f64,
    pub compression_ratio: f64,
    /// crank angle (0..720) of this cylinder's firing TDC
    pub cycle_offset_deg: f64,
    /// cylinder axis tilt from vertical
    pub bank_angle_deg: f64,
}

macro_rules! cfg {
    (num { $($n:ident = $nd:expr),* $(,)? } flag { $($b:ident = $bd:expr),* $(,)? } text { $($t:ident = $td:expr),* $(,)? }) => {
        /// Field meanings: engine_sim/engine.py (the dataclass comments).
        #[derive(Clone, Debug)]
        pub struct Cfg {
            pub name: String,
            pub cylinders: Vec<CylCfg>,
            pub gear_ratios: Vec<f64>,
            /// None = decide from the compression ratio (see `is_diesel`)
            pub diesel: Option<bool>,
            $(pub $n: f64,)* $(pub $b: bool,)* $(pub $t: String,)*
        }
        impl Cfg {
            pub fn from_json(j: &Json) -> Result<Cfg, String> {
                let cyl = j.get("cylinders").and_then(|c| c.arr()).ok_or("cfg has no cylinders")?;
                let mut cylinders = Vec::new();
                for c in cyl {
                    let f = |k: &str| c.get(k).and_then(|v| v.num());
                    cylinders.push(CylCfg {
                        bore: f("bore").ok_or("cylinder without bore")?,
                        stroke: f("stroke").ok_or("cylinder without stroke")?,
                        rod_length: f("rod_length").ok_or("cylinder without rod_length")?,
                        compression_ratio: f("compression_ratio").ok_or("cylinder without compression_ratio")?,
                        cycle_offset_deg: f("cycle_offset_deg").unwrap_or(0.0).rem_euclid(720.0),
                        bank_angle_deg: f("bank_angle_deg").unwrap_or(0.0),
                    });
                }
                if cylinders.is_empty() || cylinders.len() > crate::MAX_CYL {
                    return Err(format!("{} cylinders", cylinders.len()));
                }
                Ok(Cfg {
                    name: j.get("name").and_then(|v| v.str()).unwrap_or("?").to_string(),
                    cylinders,
                    gear_ratios: j.get("gear_ratios").and_then(|v| v.arr())
                        .map(|a| a.iter().filter_map(|v| v.num()).collect())
                        .unwrap_or_else(|| vec![3.45, 2.10, 1.42, 1.03, 0.82]),
                    diesel: j.get("diesel").and_then(|v| v.boolean()),
                    $($n: j.get(stringify!($n)).and_then(|v| v.num()).unwrap_or($nd),)*
                    $($b: j.get(stringify!($b)).and_then(|v| v.boolean()).unwrap_or($bd),)*
                    $($t: j.get(stringify!($t)).and_then(|v| v.str()).unwrap_or($td).to_string(),)*
                })
            }
        }
    };
}

cfg! {
    num {
        flywheel_inertia = 0.35, redline_rpm = 7500.0, idle_rpm = 850.0,
        torque_limit_nm = 0.0, power_limit_kw = 0.0,
        spark_advance_deg = 22.0, burn_duration_deg = 55.0,
        starter_speed_rpm = 280.0, final_drive = 3.9, vehicle_mass = 1250.0,
        wheel_radius = 0.31, clutch_capacity = 340.0, tire_mu = 1.05, drag_cda = 0.0,
        exhaust_primary_m = 0.5, exhaust_total_m = 1.6, exhaust_radius_m = 0.022,
        exhaust_channels = 1.0, exhaust_openness = 0.85,
        muffler_volume_m3 = 0.003, muffler_neck_area_m2 = 0.002, muffler_neck_len_m = 0.08,
        tip_scale = 1.0, megaphone = 0.0, boost_bar = 0.0, intercooler_eff = 0.7,
        cabin_nr_db = 0.0, sound_channel_lo_hz = 0.0, sound_channel_hi_hz = 0.0,
        sound_channel_ducts = 3.0, sound_channel_d_mm = 50.0, sound_channel_len_m = 1.0,
        sound_channel_ear_m = 0.6, muffler_valve_rpm = 0.0, intake_port2_rpm = 0.0,
        blower_ratio = 0.0, turbo_spool_frac = 0.12, turbo_spool_width = 0.5,
        turbo_full_rpm = 0.0, seq_rpm_on = 0.0, seq_rpm_full = 0.0, turbo_size = 1.0,
        turbo_d2_mm = 0.0, charge_air_l = 0.0, pod_pipe_m = 0.0,
        hybrid_kw = 0.0, hybrid_base_rpm = 2200.0, mgu_whine = 0.0, upshift_rpm = 0.0,
        header_unequal_deg = 0.0, header_unequal_m = 0.0, header_equality = -1.0,
        valves_per_cyl = 4.0, throttle_bore_mm = 0.0, vtec_rpm = 0.0,
        wall_thickness_mm = 0.0, cat_cells_cpsi = 400.0, intake_runner_m = 0.3,
    }
    flag {
        hot_v = false, flex_pipe = false, anti_lag = false, bov_flutter = false,
        electric_turbo = false, turbo_ball_bearing = false, prechamber_ignition = false,
        mgu_h = false, open_cockpit = false, individual_throttle = false,
        balance_shaft = false, integrated_manifold = false, is_rotary = false,
        is_w = false, is_radial = false, has_gpf = false, has_cat = true, straight_cut = false,
    }
    text {
        gearbox_type = "dct", muffler_type = "reflective", wastegate = "internal",
        induction = "na", induction_subtype = "", turbo_layout = "", bov = "",
        intake_filter = "airbox", exhaust_grouping = "bank", engine_layout = "front",
        header_type = "auto", valvetrain = "dohc", variable_valve = "", injection = "port",
        valve_lift = "fixed", cam_profile = "stock", crank_plane = "",
        wall_material = "steel", block_material = "aluminium", piston_material = "aluminium",
    }
}

impl Cfg {
    pub fn parse(text: &str) -> Result<Cfg, String> {
        Cfg::from_json(&Json::parse(text)?)
    }
    /// One car of the fleet dump (docs/presets.json), by its key.
    pub fn from_fleet(fleet: &Json, key: &str) -> Result<Cfg, String> {
        Cfg::from_json(fleet.get(key).ok_or(format!("no car '{key}'"))?)
    }
    pub fn n(&self) -> usize {
        self.cylinders.len()
    }
    /// Swept volume as the cfg states it (m^3).  See Rig::swept for a rotary.
    pub fn displacement(&self) -> f64 {
        self.cylinders
            .iter()
            .map(|c| std::f64::consts::FRAC_PI_4 * c.bore * c.bore * c.stroke)
            .sum()
    }
    pub fn is_diesel(&self) -> bool {
        self.diesel
            .unwrap_or(self.cylinders[0].compression_ratio >= 14.5)
    }
    pub fn is_turbo(&self) -> bool {
        self.induction == "turbo"
    }
    pub fn is_supercharged(&self) -> bool {
        self.induction == "roots" || self.induction == "centrifugal"
    }
}
