//! Turbochargers: any number of shafts between shared collectors and one
//! charge volume.
//!
//!   shaft    J dw/dt   = T_turbine - T_compressor - T_bearing + T_electric
//!   duct     L/A dm/dt = p_compressor(m, w) - p_charge
//!   charge   V/(g R T) dp/dt = sum(m) - m_plate - m_blow-off
//!
//! The last two are Greitzer's compression system.  Nothing in here knows
//! about "flutter": close the plate on a spinning wheel without a blow-off
//! valve and the flow is pushed left of the surge line, where the map's slope
//! is positive; the flow then reverses, the charge pipes empty backwards
//! through the wheel, the flow returns, and so on until the shaft has slowed.

use super::compressor::{Compressor, SurgeLine};
use super::electric::Motor;
use super::rotor_voice::RotorVoice;
use super::turbine::Turbine;
use super::valves::{Jet, Poppet};
use crate::engine_estimate::EngineEstimate;
use crate::maths::*;
use std::f64::consts::PI;
use v2_base::dsp::Rng;
use v2_base::{Bus, Cfg, Rig, P_ATM, T_AMB};

/// Flow coefficient the wheel is chosen for at the redline: between best
/// efficiency (~0.11) and choke (~0.165), as car makers do for size and lag.
const PHI_RATED: f64 = 0.145;
/// Mechanical efficiency of the shaft at the sizing point.
const ETA_MECH: f64 = 0.95;
/// The hot side is sized to balance 14 % before the engine speed at which the
/// cfg wants full boost: a pull arrives there later than steady state, and a
/// turbine too small costs nothing the wastegate cannot give back.
const SPOOL_MARGIN: f64 = 0.86;
/// Turbine power re what the wheel then takes, anywhere on the way up at that
/// speed.  Without a surplus a shaft creeps up for ever; with 1.25 (range
/// 1.15-1.4) it goes from half to full boost in one to two seconds.
const SURPLUS: f64 = 1.25;
/// Most turbine inlet pressure re charge pressure at rated power.  Production
/// petrol engines run 1.2-1.8; beyond that the burnt gas stays in the
/// cylinders and the engine knocks.
const MOST_BACK: f64 = 1.6;
/// MGU-H power at the shaft (kW).  Unlimited by the rules; 60-100 reported.
const MGU_H_KW: f64 = 80.0;
/// Motor of an electrically assisted road turbo (kW), 48 V: 5-10.
const E_TURBO_KW: f64 = 6.0;
/// Samples between two steps of the air in the pipes and of the valves: at 12
/// kHz their fastest motion (the pipes' ~30 Hz, a surge's millisecond) is
/// still slow.  Must divide SLOW.
const TICK: usize = 4;
/// Tip speed (m/s) below which a wheel is treated as a mere obstacle.
const U_SLOW: f64 = 25.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlowOff {
    None,
    Recirculating,
    Atmospheric,
}

struct Unit {
    comp: Compressor,
    turb: Turbine,
    /// share of this turbine's throat at each collector
    feed: [f64; 4],
    /// 1/J (1/kg m^2), bearing drag (Nm s), duct A/L (m), rho01 D2^2 (kg/m)
    per_inertia: f64,
    drag: f64,
    a_over_l: f64,
    /// burst speed: no wheel is run beyond ~720 m/s at its tip
    w_max: f64,
    rho_d2: f64,
    /// rad/s, kg/s
    w: f64,
    m: f64,
    voice: RotorVoice,
}

pub struct TurboSet {
    units: Vec<Unit>,
    est: EngineEstimate,
    /// absolute charge pressure the ecu may ask for, over 0..1.25 redline
    limit: [f64; 33],
    surge: SurgeLine,
    /// 1 / (rho D2^2 a) of all the wheels at work (s/kg), and the share of the
    /// boost asked for that keeps them right of the surge line
    per_wheel: f64,
    clear: f64,
    flow: Glide,
    collectors: usize,
    per_volume: f64,
    intercooler: f64,
    /// second shaft of a sequential pair joins between these speeds
    staged: Option<(f64, f64)>,
    stage: Glide,
    /// the boost controller follows the pedal (torque-based ecu); otherwise
    /// it is a spring that knows only pressure
    by_wire: bool,
    p: f64,
    t: f64,
    /// what the wheels delivered last sample (kg/s)
    inflow: f64,
    /// widest opening of the gate at one collector (m^2)
    gate_max: f64,
    gate: Vec<Poppet>,
    /// opening per atm of error; a gate large beside its turbine acts sooner
    gate_gain: f64,
    gate_external: bool,
    p3_mean: [Glide; 4],
    /// the controller's last look: gate opening, pressure wanted, and the
    /// pressure left in front of the wheels
    gate_cmd: f64,
    target: f64,
    /// ... and the pressure its motor, if it has one, works towards
    motor_aim: f64,
    motor_trim: Glide,
    p01: f64,
    beat: usize,
    /// per collector: sums of flow, p3, T3, p4 since the last look
    hot: [[f32; 4]; 4],
    /// T4/T3 at the last look
    t_left: f64,
    motor_w: f64,
    /// d/dt of the flow through the inlet's mouth (kg/s^2) and the charge
    /// pressure, drawn from tick to tick
    accel: f32,
    accel_step: f32,
    p_out: f32,
    p_step: f32,
    integral: f64,
    /// dp/dt of the charge with the engine's strokes smoothed out (Pa/s)
    rate: Glide,
    /// flow out of the charge pipes now (kg/s), and the plenum pressure (Pa)
    /// now and as late as the gas crate's flow is
    drawn: f64,
    plenum_now: Glide,
    plenum_late: Glide,
    plenum_later: f64,
    demand: Glide,
    t_ratio: Glide,
    blow_off: BlowOff,
    vent: Poppet,
    vent_area: f64,
    vent_flow: [Glide; 2],
    vent_jet: Jet,
    motor: Option<Motor>,
    motor_kw: f64,
    motor_share: f64,
    stall: Glide,
    hiss: SweepBand,
    hiss_hz: Glide,
    hiss_f: Ramp,
    hiss_in: Ramp,
    hiss_case: Ramp,
    rng: Rng,
    dt: f64,
    sr: f64,
}

#[derive(Default)]
pub struct TurboSound {
    /// flow monopole and wheel noise at the inlet, Pa at 1 m before the filter
    pub mono: f32,
    pub wheel: f32,
    pub casing: f32,
    pub vent: f32,
    pub electric: f32,
}

impl TurboSet {
    pub fn new(c: &Cfg, rig: &Rig, est: &EngineEstimate, by_wire: bool, sr: f64) -> TurboSet {
        let mut rng = Rng::new(0x7ab0);
        let collectors = rig.collectors.len().clamp(1, 4);
        let layout = match (c.turbo_layout.as_str(), c.induction_subtype.as_str()) {
            ("", "sequential") => "sequential",
            ("", "twin") => "twin",
            ("", _) => "single",
            (l, _) => l,
        };
        let count = match layout {
            "quad" => 4,
            "twin" | "sequential" => 2,
            _ => 1,
        };
        let staged = (layout == "sequential").then(|| {
            let on = if c.seq_rpm_on > 0.0 { c.seq_rpm_on } else { 0.50 * est.redline };
            let full = if c.seq_rpm_full > 0.0 { c.seq_rpm_full } else { 0.57 * est.redline };
            (on, full.max(on + 100.0))
        });
        let race = c.straight_cut && !c.has_cat;
        // where full boost arrives, and how many shafts are working there: the
        // first of a sequential pair is there to have it well before the
        // second starts to turn
        let (rpm_full, sharing) = match staged {
            Some((on, _)) => (0.50 * on, 1.0),
            None => (full_boost_rpm(c, est), count as f64),
        };
        let rpm_full = rpm_full.clamp(0.12 * est.redline, 0.95 * est.redline);

        // --- wheel -----------------------------------------------------------
        let n = count as f64;
        let p_red = est.p_allowed(est.redline);
        let p_low = est.p_allowed(rpm_full);
        let kind = |d2: f64| Compressor::new(d2, Compressor::map(c.turbo_d2_mm > 0.0, race, by_wire && c.injection != "port"));
        let wheel_for = |rpm: f64, p: f64, phi: f64, shafts: f64| {
            let u = Compressor::tip_speed_for(p / (0.98 * P_ATM));
            let m = est.air(rpm, p, est.t_charge(p, c.intercooler_eff)) / shafts;
            (m / (RHO0 * u.max(120.0) * phi)).sqrt()
        };
        let (d2, size) = if c.turbo_d2_mm > 0.0 {
            (c.turbo_d2_mm * 1e-3, 1.0)
        } else {
            let rated = wheel_for(est.redline, p_red, PHI_RATED, n);
            // it must not surge where full boost arrives -- unless that would
            // make it choke long before the redline; then the ecu holds boost
            // down along the surge line instead (`limit`, below)
            let ma = Compressor::tip_speed_for(p_low / P_ATM) / C0;
            let quick = wheel_for(rpm_full, p_low, 1.1 * kind(0.05).phi_surge(ma), sharing);
            let choke = wheel_for(est.redline, p_red, 0.165, n);
            let size = c.turbo_size.clamp(0.5, 2.0);
            (rated.min(quick).max(choke) * size, size)
        };
        // another frame size brings its housing along: the same expansion
        // ratio over a throat of size^2 needs size^2 the flow
        let rpm_full = (rpm_full * size * size).clamp(0.12 * est.redline, 0.95 * est.redline);
        let comp = kind(d2);

        let surge = SurgeLine::new(&comp);
        let limit = std::array::from_fn(|i| {
            let rpm = est.redline * 1.25 * i as f64 / 32.0;
            let shafts = match staged {
                Some((on, _)) if rpm < on => 1.0,
                _ => n,
            };
            // walk down until the wheel holds what the engine then swallows
            let mut p = est.p_allowed(rpm);
            while p > P_ATM {
                let y = est.air(rpm, p, est.t_charge(p, c.intercooler_eff)) / shafts / (RHO0 * d2 * d2 * C0);
                if p / (0.98 * P_ATM) <= surge.pr_at(0.85 * y) {
                    break;
                }
                p -= 1e3;
            }
            p.max(P_ATM)
        });
        let limit_at = |rpm: f64| lookup(&limit, rpm / est.redline);

        // --- turbine ---------------------------------------------------------
        let rt = 0.46 * d2;
        let bearing = if c.turbo_ball_bearing { 0.5 } else { 1.0 };
        // journal bearings of a 50 mm rotor eat ~0.8 kW at 150 krpm (0.5-1.5);
        // drag torque per rad/s goes with size cubed
        let drag = 3.2e-6 * bearing * (d2 / 0.05).powi(3);
        let need = |rpm: f64, p: f64, shafts: f64| {
            let u = Compressor::tip_speed_for(p / (0.98 * P_ATM));
            let w = 2.0 * u / d2;
            let m = est.air(rpm, p, est.t_charge(p, c.intercooler_eff)) / shafts;
            let phi = m / (RHO0 * d2 * d2 * u);
            (m, m * u * u * comp.work(phi, u / C0) / ETA_MECH + drag * w * w, w)
        };
        // The balance has to close at every boost on the way up, not only at
        // the top: flow grows with boost, so a turbine that would HOLD 1.3 bar
        // can hang for ever at 0.3 (the "boost threshold").  The manifold is
        // still colder than it will be: that is when a driver wants it.
        let at = SPOOL_MARGIN * rpm_full;
        let top = limit_at(at).max(1.15 * P_ATM);
        let climb: Vec<(f64, f64, f64)> =
            (1..=10).map(|i| need(at, P_ATM + (top - P_ATM) * i as f64 / 10.0, sharing)).collect();
        let (t3, p4) = (est.t_exhaust(at) - est.t_unsettled(), est.p_behind(at));
        let (mut lo, mut hi) = (0.2e-4, 80e-4);
        for _ in 0..40 {
            let area = 0.5 * (lo + hi);
            let turb = Turbine { area, r: rt };
            let enough = climb.iter().all(|(m, power, w)| turb.power(est.exhaust(*m), t3, p4, *w) > SURPLUS * power);
            if enough {
                lo = area
            } else {
                hi = area
            }
        }
        // ... and it must not strangle the engine at the redline: the smallest
        // throat that makes the rated boost from no more than MOST_BACK times
        // that boost in front of it, the gate taking the rest
        let (m, power, w) = need(est.redline, limit_at(est.redline).max(1.15 * P_ATM), n);
        let (t3, p4) = (est.t_exhaust(est.redline), est.p_behind(est.redline));
        let er = (MOST_BACK * limit_at(est.redline).max(1.3 * P_ATM) / p4).max(1.2);
        let per_area = er * p4 / (R_AIR * t3).sqrt() * nozzle(1.0 / er, GAMMA_EX);
        let unit = Turbine { area: 1.0, r: rt }.torque(per_area, er * p4, t3, p4, w).0 * w;
        let rated = (power / unit.max(1.0)).min(est.exhaust(m) / per_area);
        let turb = Turbine { area: lo.max(rated), r: rt };

        // --- wastegate: whatever the turbines must not have ---------------------
        let spare = |rpm: f64, shafts: f64| {
            let (m, power, w) = need(rpm, limit_at(rpm).max(1.15 * P_ATM), shafts);
            let (t3, p4) = (est.t_exhaust(rpm), est.p_behind(rpm));
            let per_area = |er: f64| er * p4 / (R_AIR * t3).sqrt() * nozzle(1.0 / er, GAMMA_EX);
            let (mut lo, mut hi) = (1.01, 6.0);
            for _ in 0..40 {
                let er = 0.5 * (lo + hi);
                if turb.torque(turb.area * per_area(er), er * p4, t3, p4, w).0 * w < power {
                    lo = er
                } else {
                    hi = er
                }
            }
            (est.exhaust(m) / per_area(lo) - turb.area).max(0.0) * shafts
        };
        let mut gate_max = spare(est.redline, n);
        if let Some((on, _)) = staged {
            // the first shaft alone, just before it gets help
            gate_max = gate_max.max(spare(on, 1.0));
        }
        // room for cold days, 1.2 x redline and a hotter exhaust than assumed
        let gate_max = (1.8 * gate_max).max(0.3 * turb.area * n);

        // --- shafts ------------------------------------------------------------
        let units = (0..count)
            .map(|u| {
                let mut feed = [0.0; 4];
                if count >= collectors && staged.is_none() {
                    // each collector has its own turbine(s)
                    feed[u * collectors / count] = 1.0;
                } else {
                    for f in feed.iter_mut().take(collectors) {
                        *f = 1.0 / collectors as f64;
                    }
                }
                // no two housings are cast alike: 1 % on the throat
                let tol = 1.0 + 0.01 * (rng.uniform() * 2.0 - 1.0);
                // the column of air that swings in a surge: volute and hose
                // are ~0.6 D2 wide; from the wheel to the middle of the volume
                // (a front cooler and its two pipes) ~1.5 m, and the inlet
                // pipe comes on top
                let duct = PI / 4.0 * (0.6 * d2) * (0.6 * d2);
                let inlet = if c.intake_filter == "pod" { 0.3 + c.pod_pipe_m } else { 0.6 };
                Unit {
                    turb: Turbine { area: turb.area * tol, ..turb },
                    feed,
                    // compressor + turbine wheel + shaft, 1.7e-5 kg m^2 at 50 mm
                    // (1.2-3e-5).  Not quite d^5: big wheels have thinner hubs
                    per_inertia: 1.0 / (1.7e-5 * (d2 / 0.05).powf(4.5) * if c.mgu_h { 1.5 } else { 1.0 }),
                    w_max: 1440.0 / d2,
                    drag,
                    a_over_l: duct / (1.5 + inlet),
                    rho_d2: RHO0 * d2 * d2,
                    w: 200.0,
                    m: 0.0,
                    voice: RotorVoice::new(d2, comp.blades, &mut rng, sr),
                    comp: comp.clone(),
                }
            })
            .collect();

        // a petrol engine shuts its plate and needs a way out for the charge
        let blow_off = match c.bov.as_str() {
            _ if est.diesel => BlowOff::None,
            "none" => BlowOff::None,
            "atmo" => BlowOff::Atmospheric,
            "recirc" => BlowOff::Recirculating,
            _ if c.bov_flutter => BlowOff::None,
            _ => BlowOff::Recirculating,
        };
        // passes ~80 % of the rated flow at rated pressure
        let m_rated = est.air(est.redline, p_red, 320.0);
        let vent_area = 0.8 * m_rated * (R_AIR * 320.0f64).sqrt() / (0.6847 * p_red);

        let motor_kw = if c.mgu_h {
            MGU_H_KW
        } else if c.electric_turbo {
            E_TURBO_KW
        } else {
            0.0
        };
        let external = c.wastegate == "external";
        let looks = sr / SLOW as f64;
        let ticks = sr / TICK as f64;
        TurboSet {
            units,
            est: est.clone(),
            limit,
            surge,
            per_wheel: 1.0 / (RHO0 * d2 * d2 * C0),
            clear: 1.0,
            flow: Glide::new(0.0, 0.10, looks),
            collectors,
            per_volume: 1.0 / if c.charge_air_l > 0.0 { c.charge_air_l * 1e-3 } else { 2.0 * est.swept.max(5e-4) },
            intercooler: c.intercooler_eff.clamp(0.0, 0.95),
            staged,
            stage: Glide::new(if staged.is_some() { 0.0 } else { 1.0 }, 0.40, looks),
            by_wire,
            p: P_ATM,
            t: T_AMB,
            inflow: 0.0,
            gate_max: gate_max / collectors as f64,
            gate: (0..collectors).map(|_| Poppet::new(if external { 60.0 } else { 30.0 }, 0.6, ticks)).collect(),
            gate_gain: 1.35 * (turb.area * n / gate_max).clamp(0.4, 1.35),
            gate_external: external,
            p3_mean: [Glide::new(P_ATM, 0.05, ticks); 4],
            gate_cmd: 0.0,
            target: P_ATM,
            motor_aim: P_ATM,
            motor_trim: Glide::new(0.0, 0.30, looks),
            p01: P_ATM,
            beat: 0,
            hot: [[0.0; 4]; 4],
            t_left: 1.0,
            motor_w: 0.0,
            accel: 0.0,
            accel_step: 0.0,
            p_out: P_ATM as f32,
            p_step: 0.0,
            integral: 0.0,
            rate: Glide::new(0.0, 0.05, looks),
            drawn: 0.0,
            plenum_now: Glide::new(P_ATM, 0.003, looks),
            plenum_late: Glide::new(P_ATM, 0.05, looks),
            plenum_later: P_ATM,
            demand: Glide::new(0.0, 0.03, looks),
            t_ratio: Glide::new(1.0, 0.02, ticks),
            blow_off,
            vent: Poppet::new(30.0, 0.5, ticks),
            vent_area,
            // the gas in the valve's own passage has to get moving: ~2 ms
            vent_flow: [Glide::new(0.0, 0.0012, ticks); 2],
            vent_jet: Jet::default(),
            motor: (motor_kw > 0.0).then(|| Motor::on_shaft(motor_kw, sr)),
            motor_kw,
            motor_share: 0.0,
            stall: Glide::new(0.0, 0.002, looks),
            hiss: SweepBand::default(),
            hiss_hz: Glide::new(3000.0, 0.01, looks),
            hiss_f: Ramp::default(),
            hiss_in: Ramp::default(),
            hiss_case: Ramp::default(),
            rng,
            dt: 1.0 / sr,
            sr,
        }
    }

    pub fn wheel_mm(&self) -> f64 {
        self.units[0].comp.d2 * 1e3
    }
    pub fn throat_cm2(&self) -> f64 {
        self.units.iter().map(|u| u.turb.area).sum::<f64>() * 1e4
    }
    pub fn gate_cm2(&self) -> f64 {
        self.gate_max * self.collectors as f64 * 1e4
    }
    /// Boost (Pa absolute) the controller aims for at full pedal.
    pub fn target_at(&self, rpm: f64) -> f64 {
        lookup(&self.limit, rpm / self.est.redline)
    }
    /// 0..1: how much of its share of the boost the set makes now.
    pub fn spooled(&self) -> f64 {
        ((self.p - P_ATM) / (self.est.p_rated - P_ATM).max(1e4)).clamp(0.0, 1.0)
    }

    /// Boost controller, every SLOW samples.
    fn control(&mut self, rpm: f64, pedal: f64, drawn: f64, stiffness: f64, rest: f64) {
        let dt = self.dt * SLOW as f64;
        // at part load the gate stands open to save fuel; an MGU-H lets the
        // wheel run down further, it can bring it back at once
        let least = if self.motor_kw > 20.0 { 0.05 } else { 0.15 };
        let ask = if self.by_wire { least + (1.0 - least) * smooth(0.2, 0.75, pedal) } else { 1.0 };
        let ask = self.demand.to(ask);
        let full = self.target_at(rpm);
        // a matched engine does not stall its compressor on a steady pull: where
        // it swallows less than the design said, the boost asked for comes down
        let shafts = if self.staged.is_some() { 1.0 + self.stage.y } else { self.units.len() as f64 };
        let y = self.flow.to(drawn).max(0.0) * self.per_wheel / shafts;
        let holds = self.surge.pr_at(0.85 * y).max(1.1);
        // once the flow has turned round it takes more: a surge, begun, goes on
        // at flows where it would not have started
        let gives_way = match pedal > 0.5 {
            true if self.units.iter().any(|u| u.m < 0.0) => -3.0,
            true if self.p / self.p01 > holds => -0.8,
            _ => 0.2,
        };
        self.clear = (self.clear + gives_way * dt).clamp(0.3, 1.0);
        let target = ((P_ATM + (full - P_ATM) * ask * self.clear) / rest).max(1.02 * P_ATM);
        let charging = self.inflow - drawn - self.vent_flow[1].y;
        // proportional + integral on the error, looking 0.15 s ahead
        let rate = self.rate.to((stiffness * charging).clamp(-2e6, 2e6)).clamp(-3e5, 3e5);
        let e = (self.p + 0.15 * rate - target) * PER_ATM;
        self.integral = (self.integral + 3.0 * e * dt).clamp(0.0, 1.0);
        if self.p < 0.8 * target {
            self.integral *= 1.0 - 4.0 * dt;
        }
        // an MGU-H harvests what a wastegate would throw away
        self.gate_cmd = if self.motor_kw > 20.0 {
            smooth(1.04, 1.12, self.p / target)
        } else {
            (self.gate_gain * e + self.integral).clamp(0.0, 1.0)
        };
        self.target = target;
        // a motor could spin the wheel up faster than the engine's appetite
        // grows: its speed is held short of the surge line
        self.motor_aim = target.min(self.p01 * (1.0 + (holds - 1.0) * self.clear));
        if let Some((on, full)) = self.staged {
            // the second shaft is spun up beforehand on gas the first can
            // spare, i.e. as long as boost holds
            let spare = smooth(0.88, 0.98, self.p / target)
                * smooth(0.65 * on, on, rpm)
                // and held below the speed of the working one: joining faster
                // than that would throw its surplus into the pipes
                * smooth(0.95, 0.75, self.units[1].w / self.units[0].w.max(1.0));
            self.stage.to((0.08 + 0.92 * smooth(on, full, rpm)).max(spare));
        }
        // the filter and its duct lose ~3 % at rated flow
        let m_rated = 1.2 * self.est.p_rated / P_ATM * self.est.swept * self.est.redline / 120.0;
        self.p01 = P_ATM * (1.0 - 0.03 * (drawn / m_rated).clamp(0.0, 1.5).powi(2));
    }

    /// `rest`: pressure ratio another machine after this one contributes.
    pub fn step(&mut self, bus: &mut Bus, rest: f64) -> TurboSound {
        let rpm = sane(bus.drive.rpm, 0.0, 30e3, 0.0);
        let pedal = sane(bus.drive.pedal, 0.0, 1.0, 0.0);
        let p_plenum = sane(bus.gas.p_plenum, 2e3, 1e6, P_ATM);
        let look = self.beat == 0;
        let tick = self.beat % TICK == 0;
        self.beat = (self.beat + 1) % SLOW;
        for (c, sum) in self.hot.iter_mut().enumerate().take(self.collectors) {
            // the wheel's inertia sees no more than the mean over a look
            sum[0] += bus.gas.mdot_coll[c];
            sum[1] += bus.gas.p_coll[c];
            sum[2] += bus.gas.t_coll[c];
            sum[3] += bus.gas.p_down[c];
        }
        let noise = white3(&mut self.rng);
        if tick {
            self.air_and_shafts(bus, look, rpm, pedal, p_plenum, rest, noise[1]);
        }

        // --- sound ------------------------------------------------------------------
        let mut out = TurboSound::default();
        for u in &mut self.units {
            let s = u.voice.run(u.w);
            out.wheel += s.inlet;
            out.casing += s.casing;
        }
        let hiss = self.hiss.run(noise[0], self.hiss_f.go(), 0.7);
        out.wheel += hiss * self.hiss_in.go();
        out.casing += hiss * self.hiss_case.go();
        self.accel += self.accel_step;
        out.mono = self.accel * (0.25 / std::f32::consts::PI);
        match self.blow_off {
            // back in the inlet pipe half of it runs on towards the wheel
            // ... and some gets out through the valve's plastic body and the
            // rubber hoses, right into the engine bay (-15 dB, estimate 15-30)
            BlowOff::Recirculating => {
                let jet = self.vent_jet.run(noise[2]);
                out.wheel += std::f32::consts::FRAC_1_SQRT_2 * jet;
                out.casing += 0.178 * jet;
            }
            // the valve's body and trumpet hide a third of the jet
            BlowOff::Atmospheric => out.vent = 0.7 * self.vent_jet.run(noise[2]),
            BlowOff::None => {}
        }
        if let Some(m) = &mut self.motor {
            out.electric = m.sound(self.motor_w, self.motor_share.abs());
        }
        self.p_out += self.p_step;
        bus.boost.p_charge = self.p_out;
        out
    }

    /// Every TICK samples: valves, the air in the pipes, the shafts.
    #[allow(clippy::too_many_arguments)]
    fn air_and_shafts(&mut self, bus: &mut Bus, look: bool, rpm: f64, pedal: f64, p_plenum: f64, rest: f64, white: f32) {
        let dt = self.dt * TICK as f64;
        let stiffness = GAMMA * R_AIR * self.t * self.per_volume;
        if look {
            // `air` is a mean over a cycle and more; an engine draws in step
            // with its plenum pressure.  Taken late, the draw would feed the
            // pipes' own resonance (~28 Hz) instead of damping it.
            let air = sane(bus.gas.air, -0.5, 5.0, 0.0);
            let late = self.plenum_late.to(p_plenum);
            let per_cycle = (SLOW as f64 * self.dt * rpm * (1.0 / 120.0)).min(1.0);
            self.plenum_later += per_cycle * (late - self.plenum_later);
            self.drawn = air * (self.plenum_now.to(p_plenum) / self.plenum_later).clamp(0.2, 3.0);
            self.control(rpm, pedal, self.drawn, stiffness, rest);
        }
        let drawn = self.drawn;
        let (gate_cmd, open) = (self.gate_cmd, self.stage.y);

        // --- hot side ----------------------------------------------------------
        // per collector: flow per unit of throat, p3, T3, p4
        let mut hot = [(0.0, P_ATM, 300.0, P_ATM); 4];
        let mut arriving = 0.0;
        let mut throat = [0.0; 4];
        for (i, u) in self.units.iter().enumerate() {
            let k = if i > 0 { open } else { 1.0 };
            for c in 0..self.collectors {
                throat[c] += u.turb.area * u.feed[c] * k;
            }
        }
        for c in 0..self.collectors {
            let p3 = sane(bus.gas.p_coll[c], 2e4, 2e6, P_ATM);
            // the pulses push on the open valve's head
            let push = (p3 - self.p3_mean[c].to(p3)) * 1e-5 * if self.gate_external { 0.10 } else { 0.04 };
            let x = self.gate[c].to(gate_cmd + push * (4.0 * gate_cmd).min(1.0));
            let gate = self.gate_max * x;
            bus.boost.wastegate_area[c] = gate as f32;
            bus.boost.turbine_area[c] = throat[c].max(1e-6) as f32;
            if look {
                let mean = self.hot[c].map(|x| x * (1.0 / SLOW as f32));
                self.hot[c] = [0.0; 4];
                let m = sane(mean[0], 0.0, 10.0, 0.0);
                arriving += m;
                hot[c] = (
                    m / (throat[c] + gate).max(1e-7),
                    sane(mean[1], 2e4, 2e6, P_ATM),
                    sane(mean[2], 250.0, 1800.0, 300.0),
                    sane(mean[3], 5e4, 1e6, P_ATM),
                );
            }
        }
        for c in self.collectors..4 {
            bus.boost.turbine_area[c] = f32::INFINITY;
            bus.boost.wastegate_area[c] = 0.0;
        }
        bus.boost.wastegate_external = self.gate_external;

        // --- shafts and cold side ------------------------------------------------
        let p01 = self.p01;
        let (mut inflow, mut t_in, mut taken) = (0.0, 0.0, 0.0);
        let (mut bb_in, mut bb_case, mut stalled) = (0.0, 0.0, 0.0);
        // change of the flow through the mouth over this tick (kg/s)
        let mut change = 0.0;
        let mut fastest = 0.0f64;
        for (i, u) in self.units.iter_mut().enumerate() {
            let waiting = i > 0 && self.staged.is_some();
            let k = if waiting { open } else { 1.0 };
            let r2 = 0.5 * u.comp.d2;
            let tip = u.w * r2;
            let ma = tip * PER_C0;
            let ur = tip.max(U_SLOW);
            let phi = u.m / (u.rho_d2 * ur);
            let (mut psi, mut slope) = u.comp.head(phi, ma);
            let work = u.comp.work(phi, ma);
            // a wheel that hardly turns gives no head, only resistance
            if tip < U_SLOW {
                let s = (tip * (1.0 / U_SLOW)).powi(2);
                psi = s * psi - (1.0 - s) * 20.0 * phi * phi.abs();
                slope = s * slope - (1.0 - s) * 40.0 * phi.abs();
            }
            let x = (1.0 + psi * ur * ur * PER_CPT).max(0.6);
            let pc = p01 * x * x * x * x.sqrt();

            // before the second shaft joins, its check valve is shut and it
            // turns over against its own recirculation
            let against = if waiting { k * self.p + (1.0 - k) * (p01 + 0.8 * (pc - p01)) } else { self.p };
            // implicit in the falling part of the characteristic: it is stiff
            let stiff = (-slope).max(0.0) * 3.5 * pc * PER_CPT * ur / u.rho_d2;
            let g = u.a_over_l * dt;
            let dm = g * (pc - against) / (1.0 + g * stiff);
            // the check valve of a waiting shaft lets nothing back
            let most_back = if waiting { 0.0 } else { -0.1 * u.rho_d2 * C0 };
            u.m = (u.m + dm).clamp(most_back, 0.4 * u.rho_d2 * C0);
            inflow += u.m * k;
            t_in += u.m.max(0.0) * k * (T_AMB + work * tip * tip * (1.0 / CP_AIR));
            change += dm;

            if look {
                // blocked, it still churns the same air: a centrifugal wheel at
                // shut-off takes 35-50 % of its best-point torque (0.07)
                let ps = u.comp.phi_surge(ma);
                let blocked = (1.0 - phi.abs() / ps).max(0.0);
                let load = (u.m.abs() * work + 0.03 * blocked * blocked * u.rho_d2 * tip) * tip * r2;
                let mut torque = 0.0;
                for c in 0..self.collectors {
                    if u.feed[c] > 0.0 {
                        let (per_area, p3, t3, p4) = hot[c];
                        let m = per_area * u.turb.area * u.feed[c] * k;
                        let (tq, drop) = u.turb.torque(m, p3, t3, p4, u.w);
                        torque += tq;
                        taken += drop * m;
                    }
                }
                if self.motor_kw > 0.0 {
                    let w_want = Compressor::tip_speed_for(self.motor_aim / p01) / r2;
                    // a speed governor, trimmed by the pressure it gives.  The
                    // trim is slow: faster than the pipes can fill, the motor
                    // would drive their own resonance (~28 Hz)
                    let short = self.motor_trim.to((self.motor_aim - self.p) * PER_ATM);
                    let err = 25.0 * (w_want - u.w) / w_want + 5.0 * short;
                    // a road e-turbo only helps; an MGU-H also brakes
                    let floor = if self.motor_kw > 20.0 { -1.0 } else { 0.0 };
                    self.motor_share = err.clamp(floor, 1.0) * smooth(300.0, 1200.0, rpm);
                    torque += self.motor_share * self.motor_kw * 1e3 / u.w.max(2000.0);
                    self.motor_w = u.w;
                }
                // disc friction in the casings on top of the bearings
                let windage = 2.0e-3 * RHO0 * tip * tip * r2 * r2 * r2;
                let dw = (torque - load - u.drag * u.w - windage) * u.per_inertia;
                u.w = (u.w + dw * self.dt * SLOW as f64).clamp(0.0, u.w_max);

                // --- its voice
                let kw = load * u.w * 1e-3;
                // inducer tip at 0.72 of the exducer; axial speed through ~0.3 D2^2
                let cx = phi.abs() * ur * (1.0 / 0.30);
                let mrel = ((0.72 * tip).powi(2) + cx * cx).sqrt() * PER_C0;
                u.voice.look(u.w, tip, kw, mrel, white);
                let (a, b) = RotorVoice::broadband(tip, kw);
                // approaching the surge line the tip vortices break up ("whoosh")
                let near = 1.0 + 1.5 * smooth(1.5 * ps, ps, phi);
                bb_in += a * near * near;
                bb_case += b * near * near;
                // stalled or reversed: the lost work goes into turbulence
                if phi < ps {
                    let lost = (u.m.abs() + 0.1 * ps * u.rho_d2 * tip) * tip * tip * (work - psi).abs().min(1.5);
                    stalled += lost * smooth(ps, 0.5 * ps, phi);
                }
                fastest = fastest.max(u.w);
            }
        }
        // reported for all the gas that arrives, bypass included
        if look {
            self.t_left = if arriving > 1e-5 { (1.0 - taken / arriving).clamp(0.6, 1.0) } else { 1.0 };
        }
        bus.boost.turbine_t_ratio = self.t_ratio.to(self.t_left) as f32;

        // --- blow-off ----------------------------------------------------------
        if self.blow_off != BlowOff::None {
            // a diaphragm between charge pipe and plenum: cracks at 0.45 bar,
            // fully lifted 0.35 bar later
            let x = self.vent.to(((self.p - p_plenum - 0.45e5) * (1.0 / 0.35e5)).clamp(0.0, 1.0));
            let back = if self.blow_off == BlowOff::Recirculating { p01 } else { P_ATM };
            let m = self.vent_jet.look(self.vent_area * x, self.p, self.t, back, self.sr, TICK);
            let before = self.vent_flow[1].y;
            let half = self.vent_flow[0].to(m);
            let after = self.vent_flow[1].to(half);
            if self.blow_off == BlowOff::Recirculating {
                // what comes back into the inlet need not come through its mouth
                change -= after - before;
            }
        }

        // --- charge pipes ----------------------------------------------------------
        self.p = (self.p + stiffness * (inflow - drawn - self.vent_flow[1].y) * dt).clamp(0.2 * P_ATM, 9.0 * P_ATM);
        self.inflow = inflow;
        if inflow > 1e-5 {
            let hot_air = (t_in / inflow).clamp(250.0, 700.0);
            let into = hot_air - self.intercooler * (hot_air - T_AMB);
            let mass = GAMMA * self.p / stiffness;
            // pipes and cooler core hold heat: the air follows over ~3 fillings
            self.t += (into - self.t) * (inflow * dt * (1.0 / 3.0) / mass).min(1.0);
        }

        // --- levels of what is heard, and the way to the next tick ---------------
        if look {
            // a part of the lost power radiates.  A separated wheel is a dipole
            // at M ~0.5, which allows 1e-6..1e-3; the recorded 2JZ, whose flutter
            // is for 0.3 s as loud at 2-8 kHz as full load was, asks for the
            // upper half (at 5e-6 ours was 20-30 dB short).  In the inlet
            // pipe it makes some 145 dB; surge is measured at 150 and more
            let stall2 = 2e-4 * PA2_PER_W * self.stall.to(stalled);
            // tip-clearance noise is a hump at about half the blade frequency;
            // a stalled wheel's big eddies are slower
            let e2 = stall2 + bb_in;
            let share = stall2 / (e2 + 1e-12);
            let bpf = self.units[0].voice.blade_hz(fastest);
            let f = self.hiss_hz.to((0.5 * bpf).clamp(800.0, 7000.0) * (1.0 - 0.6 * share)) * self.dt;
            let per = 1.0 / SweepBand::noise_gain(f as f32, 0.7) as f64;
            self.hiss_f.aim(f);
            self.hiss_in.aim(e2.sqrt() * per);
            self.hiss_case.aim(bb_case.sqrt() * per);
        }
        // one tick late, straight lines between: nothing steps
        let per = 1.0 / TICK as f32;
        self.accel_step = ((change * self.sr * per as f64) as f32 - self.accel) * per;
        self.p_step = (self.p as f32 - self.p_out) * per;
        bus.boost.t_charge = self.t as f32;
        for (o, u) in bus.boost.shaft.iter_mut().zip(&self.units) {
            *o = u.w as f32;
        }
    }
}

/// Engine speed at which a full-throttle pull has full boost.
///
/// The cfg says it outright (`turbo_full_rpm`), or as onset + width in shares
/// of the redline.  A width of 0.5 is that field's default, written on 1.0 l
/// triples and rally cars alike, so there it is worked out from the hardware.
/// Direct injection blows through at low revs without losing fuel, and those
/// engines have full torque at 1500-2500 rpm (EA888, EA855, S58, M178: 0.25-
/// 0.37 of the redline); a phaser alone buys half of that (VR38, W16: 0.34-
/// 0.47); without either it is 0.45-0.6 (RB26, SR20, EJ20, XU8T).  More than
/// ~1.2 bar takes a turbine that comes later still.
fn full_boost_rpm(c: &Cfg, est: &EngineEstimate) -> f64 {
    if c.turbo_full_rpm > 0.0 {
        return c.turbo_full_rpm;
    }
    let width = if (c.turbo_spool_width - 0.5).abs() > 1e-6 {
        c.turbo_spool_width
    } else {
        let hardware = if matches!(c.injection.as_str(), "direct" | "dual" | "piezo") {
            0.18
        } else if !c.variable_valve.is_empty() {
            0.28
        } else {
            0.36
        };
        hardware + if est.diesel { 0.0 } else { 0.12 * (c.boost_bar - 1.2).max(0.0) }
    };
    (c.turbo_spool_frac + width) * est.redline
}

/// A table over 0..1.25 of the redline, straight between its points.
#[inline]
fn lookup(t: &[f64; 33], x: f64) -> f64 {
    let x = (x / 1.25 * 32.0).clamp(0.0, 31.999);
    let i = x as usize;
    t[i] + (t[i + 1] - t[i]) * (x - i as f64)
}
