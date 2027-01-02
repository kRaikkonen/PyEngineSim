//! The car cfg: one entry of docs/presets.json (or a configs/engines/*.json).
//!
//! Only HARDWARE is read.  The cfg also carries numbers that were fitted for
//! the old synthesiser -- `exhaust_tone`, `heat_release_k`, `order_profile`,
//! `mouth_formant`, `itb_flow*`, `trumpet_paths`, `phys_voice`, `gear_grain`,
//! `header_unequal_deg`, `turbo_lag`, `ve_*`, `torque_scale` -- and V2
//! does not look at them: a car sounds like itself through its hardware.
//!
//! The other way round, `cam_*`, `header_layout` and `header_equal` are read
//! by V2 alone.  They say what the valve gear and the headers really are where
//! the older `variable_valve`, `valve_lift` and `header_type` are only labels
//! (and sometimes wrong ones); sources stand beside the numbers in
//! engine_sim/presets.py, `_VALVE_GEAR` and `_HEADERS`.  Not given = a rule.
//! So do `silencer_layout`, `bank_joint`, `header_spread_mm`, `bank_offset_m`,
//! `manifold_offset_m`, `gearbox_place`, `whine_lines`, `heard_like` and `real_*` (`_SILENCERS`,
//! `_AS_BUILT`).  A `real_*` figure takes the place of the field
//! of that name that the classic keeps reading: see `Cfg::as_built`.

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
            /// the player's own pipes (design.rs); None = the car's
            pub exhaust_design: Option<crate::design::Design>,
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
                let mut c = Cfg {
                    name: j.get("name").and_then(|v| v.str()).unwrap_or("?").to_string(),
                    cylinders,
                    gear_ratios: j.get("gear_ratios").and_then(|v| v.arr())
                        .map(|a| a.iter().filter_map(|v| v.num()).collect())
                        .unwrap_or_else(|| vec![3.45, 2.10, 1.42, 1.03, 0.82]),
                    diesel: j.get("diesel").and_then(|v| v.boolean()),
                    exhaust_design: None,
                    $($n: j.get(stringify!($n)).and_then(|v| v.num()).unwrap_or($nd),)*
                    $($b: j.get(stringify!($b)).and_then(|v| v.boolean()).unwrap_or($bd),)*
                    $($t: j.get(stringify!($t)).and_then(|v| v.str()).unwrap_or($td).to_string(),)*
                };
                c.as_built();
                c.exhaust_design = match j.get("exhaust_design") {
                    None | Some(Json::Null) => None,
                    Some(d) => Some(crate::design::Design::from_json(d, c.cats()).map_err(|e| format!("exhaust_design: {e}"))?),
                };
                Ok(c)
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
        header_unequal_phys_deg = -1.0, header_unequal_m = 0.0, header_equality = -1.0,
        header_equal = -1.0,
        cam_in_phase_deg = -1.0, cam_ex_phase_deg = -1.0,
        cam_in_lift_mm = 0.0, cam_ex_lift_mm = 0.0,
        cam_in_dur_deg = 0.0, cam_ex_dur_deg = 0.0,
        cam_in_centre_deg = 0.0, cam_ex_centre_deg = 0.0,
        cam_in_low_lift_mm = 0.0, cam_ex_low_lift_mm = 0.0,
        cam_in_low_dur_deg = 0.0, cam_ex_low_dur_deg = 0.0,
        cam_switch_rpm = 0.0, cam_switch_load = 0.0,
        valves_per_cyl = 4.0, throttle_bore_mm = 0.0, vtec_rpm = 0.0,
        wall_thickness_mm = 0.0, cat_cells_cpsi = 400.0, intake_runner_m = 0.3,
        real_power_kw = 0.0,
        header_spread_mm = 0.0, bank_offset_m = 0.0, manifold_offset_m = -1.0, real_sound_channel_lo_hz = 0.0,
        real_sound_channel_hi_hz = 0.0, real_muffler_valve_rpm = 0.0, real_intake_port2_rpm = 0.0,
    }
    flag {
        hot_v = false, flex_pipe = false, anti_lag = false, bov_flutter = false,
        electric_turbo = false, turbo_ball_bearing = false, prechamber_ignition = false,
        mgu_h = false, open_cockpit = false, individual_throttle = false,
        balance_shaft = false, integrated_manifold = false, is_rotary = false,
        is_w = false, is_radial = false, has_gpf = false, has_cat = true, straight_cut = false,
        real_ball_bearing = false, real_no_balance = false, real_balance = false, real_flap = false, real_no_flap = false,
        real_no_cat = false, real_plenum = false,
    }
    text {
        gearbox_type = "dct", muffler_type = "reflective", silencer_layout = "", bank_joint = "", gearbox_place = "", heard_like = "", whine_lines = "", wastegate = "internal",
        induction = "na", induction_subtype = "", turbo_layout = "", bov = "",
        intake_filter = "airbox", exhaust_grouping = "bank", engine_layout = "front",
        header_type = "auto", header_layout = "", cam_switch = "", valvetrain = "dohc", variable_valve = "", injection = "port",
        valve_lift = "fixed", cam_profile = "stock", crank_plane = "",
        wall_material = "steel", block_material = "aluminium", piston_material = "aluminium",
    }
}

impl Cfg {
    /// The figures of the real car, where the classic's field says something
    /// else and has to go on saying it.
    fn as_built(&mut self) {
        if self.real_power_kw > 0.0 {
            self.power_limit_kw = self.real_power_kw;
        }
        for (own, real) in [
            (&mut self.sound_channel_lo_hz, self.real_sound_channel_lo_hz),
            (&mut self.sound_channel_hi_hz, self.real_sound_channel_hi_hz),
            (&mut self.muffler_valve_rpm, self.real_muffler_valve_rpm),
            (&mut self.intake_port2_rpm, self.real_intake_port2_rpm),
        ] {
            if real > 0.0 {
                *own = real;
            }
        }
        self.turbo_ball_bearing |= self.real_ball_bearing;
        self.individual_throttle &= !self.real_plenum;
        self.balance_shaft = (self.balance_shaft || self.real_balance) && !self.real_no_balance;
    }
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
    /// Which sides change lobes: (exhaust, intake).
    pub fn switched_sides(&self) -> (bool, bool) {
        match self.cam_switch.as_str() {
            "none" => (false, false),
            "ex" => (true, false),
            "in" => (false, true),
            "both" => (true, true),
            // Only the old label is there.  Blown engines switch the exhaust,
            // to keep one cylinder's blow-down out of the next one's overlap
            // (Honda K20C1, Audi EA855 evo, AMG M139); others both sides.
            _ if self.valve_lift == "two-stage" => (true, !self.is_turbo()),
            _ => (false, false),
        }
    }
    /// The two lobes are an economy one and a full one, chosen by load; not a
    /// low-speed one and a high-speed one.
    pub fn switched_by_load(&self) -> bool {
        self.cam_switch_load > 0.0 && self.cam_switch_rpm <= 0.0
    }
    /// Injection and plate run by a torque-based ecu (about 1998 on): direct
    /// injection or a cam phaser gives it away.
    pub fn modern_ecu(&self) -> bool {
        !self.is_diesel() && !matches!(self.injection.as_str(), "carb" | "mech") && (self.direct_injection() || self.has_phaser())
    }
    pub fn direct_injection(&self) -> bool {
        matches!(self.injection.as_str(), "direct" | "dual" | "piezo")
    }
    /// Catalysts in the exhaust.  (`has_cat` also says that a car had to pass its
    /// tests for the road; some of those are older than catalysts.)
    pub fn cats(&self) -> bool {
        self.has_cat && !self.real_no_cat
    }
    /// A flap in the exhaust: somebody who knows the car says so, or it is a modern
    /// sports car.  In an exhaust of the player's own there is one if he wants one.
    pub fn exhaust_flap(&self) -> bool {
        self.exhaust_design.as_ref().map_or_else(|| self.stock_flap(), |d| d.valve)
    }
    /// ... in the one the car was built with.
    pub fn stock_flap(&self) -> bool {
        let modern = self.modern_ecu() && self.has_cat && self.exhaust_openness >= 0.55 && self.vehicle_mass < 2300.0
            // small port-injected engines are from before they were common
            && self.displacement() * 1e3 > if self.direct_injection() { 1.9 } else { 3.0 };
        !self.real_no_flap && (self.real_flap || self.muffler_valve_rpm > 0.0 || modern)
    }
    /// Speed at which the big lobe takes over.
    pub fn switch_rpm(&self) -> f64 {
        if self.cam_switch_rpm > 0.0 {
            self.cam_switch_rpm
        } else if self.vtec_rpm > 0.0 {
            self.vtec_rpm
        } else if self.is_turbo() {
            // 3800 of 7000 on the one boosted engine with a published figure
            0.55 * self.redline_rpm
        } else {
            // 5800 / 8000 (C30A), 6100 / 8400 (B16B), 6000 / 8000 (K20A)
            0.73 * self.redline_rpm
        }
    }
    /// Range of the cam phasers, crank degrees: (exhaust, intake).  A label
    /// that only names a lift switch (VTEC) is not a phaser.
    pub fn phaser_range(&self) -> (f64, f64) {
        let named = self.valve_lift == "phasing" || !matches!(self.variable_valve.as_str(), "" | "VTEC" | "MIVEC");
        // Without a figure: 40 deg of authority on the intake and 20 on the
        // exhaust (40-60 and 20-50 published).
        let of = |given: f64, rule: f64| if given >= 0.0 { given.min(80.0) } else if named { rule } else { 0.0 };
        (of(self.cam_ex_phase_deg, 20.0), of(self.cam_in_phase_deg, 40.0))
    }
    /// One cam in the block works both sides: a phaser turns them together and
    /// cannot change the overlap.  It can only shift all of it, and it is
    /// shifted late from where it idles.
    pub fn one_cam(&self) -> bool {
        self.valvetrain == "ohv"
    }
    /// The phaser demand at full load, 0..1 of the travel, `x` = speed re
    /// redline.  Where the gas model makes its best torque: with a cam a side,
    /// 0.8 up to 0.55 of redline and 0.25 at redline (seven engines, gas
    /// example `cams`); with one cam, home, and 10 of 40 deg late at redline.
    pub fn phaser_at_full_load(one_cam: bool, x: f64) -> f64 {
        let t = ((x - 0.55) / 0.45).clamp(0.0, 1.0);
        let up = t * t * (3.0 - 2.0 * t);
        if one_cam { 0.25 * up } else { 0.80 - 0.55 * up }
    }
    pub fn has_phaser(&self) -> bool {
        let (ex, inl) = self.phaser_range();
        ex + inl > 0.0
    }
    /// What sings beside the exhaust in every gear: (order of crank speed, dB re the
    /// loudest).
    pub fn whine(&self) -> Vec<(f64, f64)> {
        self.whine_lines
            .split_whitespace()
            .filter_map(|w| {
                let (order, db) = w.split_once(':').unwrap_or((w, "0"));
                Some((order.parse().ok()?, db.parse().ok()?))
            })
            .filter(|(order, db): &(f64, f64)| (1.0..100.0).contains(order) && (-60.0..=0.0).contains(db))
            .collect()
    }
    /// Header as built: "4-1", "4-2-1", "log", "integrated" or "auto".
    pub fn header(&self) -> &str {
        if self.header_layout.is_empty() { &self.header_type } else { &self.header_layout }
    }
    pub fn in_head_manifold(&self) -> bool {
        self.header_layout == "integrated" || (self.header_layout.is_empty() && self.integrated_manifold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit;

    #[test]
    fn valve_gear_without_figures_goes_by_the_old_labels() {
        let mut c = Cfg::from_fleet(&testkit::fleet(), "a3").unwrap();
        (c.cam_switch, c.valve_lift, c.variable_valve) = (String::new(), "two-stage".into(), "VTEC".into());
        (c.cam_in_phase_deg, c.cam_ex_phase_deg, c.cam_switch_rpm, c.vtec_rpm) = (-1.0, -1.0, 0.0, 0.0);
        assert_eq!(c.switched_sides(), (true, false), "a boosted engine");
        assert!(!c.has_phaser());
        c.induction = "na".into();
        assert_eq!(c.switched_sides(), (true, true));
        assert_eq!(c.switch_rpm(), 0.73 * c.redline_rpm);
        c.vtec_rpm = 5000.0;
        assert_eq!(c.switch_rpm(), 5000.0);
        c.cam_switch_rpm = 5500.0;
        assert_eq!(c.switch_rpm(), 5500.0);
        c.valve_lift = "phasing".into();
        assert_eq!(c.phaser_range(), (20.0, 40.0));
        c.cam_ex_phase_deg = 0.0;
        assert_eq!(c.phaser_range(), (0.0, 40.0));
        assert_eq!(c.switched_sides(), (false, false));
    }

    #[test]
    fn a_figure_of_the_real_car_goes_before_the_classic_s() {
        let cyl = r#""cylinders":[{"bore":0.1,"stroke":0.1,"rod_length":0.15,"compression_ratio":10}]"#;
        let old = r#""power_limit_kw":100"#;
        let get = |more: &str| {
            let c = Cfg::parse(&format!("{{{cyl},{old}{more}}}")).unwrap();
            (c.power_limit_kw, c.turbo_ball_bearing)
        };
        assert_eq!(get(""), (100.0, false));
        assert_eq!(get(r#","real_power_kw":0.0"#), (100.0, false));
        assert_eq!(get(r#","real_power_kw":150,"real_ball_bearing":true"#), (150.0, true));
    }

    #[test]
    fn a_whine_is_read_line_by_line() {
        let mut c = Cfg::from_fleet(&testkit::fleet(), "a3").unwrap();
        assert!(c.whine().is_empty());
        c.whine_lines = "19.5 22:-8 nonsense 28.5:-6 900 3:5".into();
        assert_eq!(c.whine(), [(19.5, 0.0), (22.0, -8.0), (28.5, -6.0)]);
    }

    #[test]
    fn a_header_goes_by_its_new_field_first() {
        let mut c = Cfg::from_fleet(&testkit::fleet(), "a3").unwrap();
        (c.header_type, c.header_layout, c.integrated_manifold) = ("log".into(), String::new(), true);
        assert_eq!((c.header(), c.in_head_manifold()), ("log", true));
        c.header_layout = "4-1".into();
        assert_eq!((c.header(), c.in_head_manifold()), ("4-1", false));
    }
}
