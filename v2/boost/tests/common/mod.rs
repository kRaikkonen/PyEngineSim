//! A stand-in for the gas side: mean-value flow through the plate and the
//! cylinders, with the exhaust pulses put back.  It closes the loop
//! bus.gas -> Ecu, Boost -> bus.gas so that this crate can be judged alone.
//!
//! It is also the statement of what the crate expects of bus.gas:
//!   air        plate flow, lagging by one engine cycle
//!   p_plenum   pressure after a blower, before the ports (absolute, pulsating)
//!   p_coll     static pressure before the turbine, pulsating
//!   mdot_coll  flow leaving the collector: turbine + wastegate
//!   t_coll     1000-1250 K at full load, ~700 K idling or cut
#![allow(dead_code)]

use v2_base::{Bus, Cfg, Rig, P_ATM};
use v2_boost::{Boost, Ecu};

const R: f64 = 287.0;

fn psi(r: f64, g: f64) -> f64 {
    let crit = (2.0 / (g + 1.0)).powf(g / (g - 1.0));
    let r = r.clamp(crit, 1.0);
    (2.0 * g / (g - 1.0) * (r.powf(2.0 / g) - r.powf((g + 1.0) / g))).max(0.0).sqrt()
}

pub struct StandIn {
    pub rig: Rig,
    sr: f64,
    redline: f64,
    diesel: bool,
    plate_area: f64,
    v_plenum: f64,
    v_coll: f64,
    p_m: f64,
    /// what the silencer holds back at the redline (Pa)
    back: f64,
    p3: [f64; 4],
    t3: [f64; 4],
    air: f64,
    burnt: Vec<f64>,
    late: Vec<f64>,
    mass: Vec<f64>,
}

impl StandIn {
    pub fn new(c: &Cfg, rig: &Rig, sr: f64) -> StandIn {
        let v = rig.swept_total();
        // wide open the plate passes the full naturally aspirated flow with a
        // loss of ~3 %
        let m_na = 0.95 * 1.18 * v * c.redline_rpm / 120.0;
        StandIn {
            rig: rig.clone(),
            sr,
            redline: c.redline_rpm,
            diesel: c.is_diesel(),
            plate_area: m_na * (R * 298.0f64).sqrt() / (P_ATM * psi(0.97, 1.4)),
            v_plenum: 1.2 * v,
            v_coll: 0.4 * v / rig.collectors.len() as f64,
            p_m: P_ATM,
            back: 5e3 + 45e3 * (1.0 - c.exhaust_openness),
            p3: [P_ATM; 4],
            t3: [700.0; 4],
            air: 0.0,
            burnt: vec![0.0; rig.n],
            late: vec![0.0; rig.n],
            mass: vec![0.0; rig.n],
        }
    }

    pub fn step(&mut self, bus: &mut Bus, rpm: f64) {
        let dt = 1.0 / self.sr;
        bus.drive.rpm = rpm as f32;
        bus.omega = (rpm * std::f64::consts::PI / 30.0) as f32;
        bus.crank_deg = (bus.crank_deg + rpm * 6.0 * dt).rem_euclid(720.0);

        // plate, then blower, then plenum
        let (pc, tc) = (bus.boost.p_charge as f64, bus.boost.t_charge as f64);
        let pr = bus.boost.blower_pr as f64;
        let before = self.p_m / pr;
        let area = self.plate_area * bus.ecu.throttle as f64;
        let m_th = if pc >= before {
            area * pc / (R * tc).sqrt() * psi(before / pc, 1.4)
        } else {
            -area * before / (R * tc).sqrt() * psi(pc / before, 1.4)
        };
        let x = rpm / self.redline;
        let ve = 0.94 - 0.25 * (x - 0.7f64).powi(2);
        let (mut m_cyl, mut into) = (0.0, [0.0f64; 4]);
        let per_event = ve * self.p_m / (R * tc) * self.rig.swept_total() / self.rig.n as f64;
        for k in 0..self.rig.n {
            let ph = (bus.crank_deg - self.rig.fire_deg[k]).rem_euclid(720.0);
            let step = rpm * 6.0 * dt;
            // intake stroke: a half sine over 370..590
            if (370.0..590.0).contains(&ph) {
                let q = std::f64::consts::PI / 2.0 / 220.0 * ((ph - 370.0) / 220.0 * std::f64::consts::PI).sin();
                m_cyl += per_event * q * step / dt;
            }
            if ph >= 590.0 && ph < 590.0 + step {
                let c = &bus.ecu.cyl[k];
                self.mass[k] = per_event;
                let lean = (1.0 / c.lambda as f64).min(1.0);
                self.burnt[k] = if c.spark { c.fuel as f64 * lean } else { 0.0 };
                self.late[k] = ((22.0 - c.spark_adv_deg as f64) / 50.0).clamp(0.0, 1.0);
            }
            // blow-down and push-out: a sharp front, a long tail, 140..360
            if (140.0..360.0).contains(&ph) {
                let s = (ph - 140.0) / 220.0;
                let shape = (s / 0.09).min(1.0) * ((-s / 0.22).exp() + 0.55 * (std::f64::consts::PI * s).sin()) * (1.0 - s).min(0.1) * 10.0;
                let m = self.mass[k] * 1.06 * shape / (0.545 * 220.0) * step / dt;
                let col = self.rig.collector_of(k).min(3);
                into[col] += m;
                let full = if self.diesel { 930.0 } else { 1000.0 + 230.0 * x.clamp(0.0, 1.2).sqrt() };
                let t = 420.0 + (full - 420.0) * self.burnt[k].powf(0.6) * (1.0 + 0.25 * self.late[k]);
                self.t3[col] += (t - self.t3[col]) * (m * dt * R * self.t3[col] / (self.p3[col] * self.v_coll)).min(1.0);
            }
        }
        self.p_m = (self.p_m + 1.4 * R * tc / self.v_plenum * (m_th - m_cyl) * dt).clamp(2e3, 1e6);
        let cycle = (120.0 / rpm.max(200.0)).max(0.004);
        self.air += (m_th - self.air) * (dt / (0.5 * cycle)).min(1.0);

        for c in 0..self.rig.collectors.len().min(4) {
            let at = bus.boost.turbine_area[c] as f64;
            let at = if at.is_finite() { at } else { 3e-3 };
            let a = at + bus.boost.wastegate_area[c] as f64;
            let p4 = P_ATM + self.back * x * x;
            let t = self.t3[c];
            let m = if self.p3[c] > p4 { a * self.p3[c] / (R * t).sqrt() * psi(p4 / self.p3[c], 1.33) } else { 0.0 };
            self.p3[c] = (self.p3[c] + 1.33 * R * t / self.v_coll * (into[c] - m) * dt).clamp(5e4, 2e6);
            bus.gas.p_coll[c] = self.p3[c] as f32;
            bus.gas.t_coll[c] = t as f32;
            bus.gas.mdot_coll[c] = m as f32;
            bus.gas.p_down[c] = p4 as f32;
        }
        bus.gas.p_plenum = self.p_m as f32;
        bus.gas.t_plenum = tc as f32;
        bus.gas.air = self.air as f32;
    }
}

/// The whole loop for one car.
pub struct Car {
    pub cfg: Cfg,
    pub ecu: Ecu,
    pub boost: Boost,
    pub gas: StandIn,
    pub bus: Bus,
    pub sr: f64,
}

impl Car {
    pub fn new(cfg: &Cfg, sr: f64) -> Car {
        let rig = Rig::new(cfg);
        Car {
            ecu: Ecu::new(cfg, &rig, sr),
            boost: Boost::new(cfg, &rig, sr),
            gas: StandIn::new(cfg, &rig, sr),
            bus: Bus::default(),
            cfg: cfg.clone(),
            sr,
        }
    }
    #[inline]
    pub fn step(&mut self, rpm: f64, pedal: f64) {
        self.bus.drive.pedal = pedal as f32;
        self.gas.step(&mut self.bus, rpm);
        self.ecu.step(&mut self.bus);
        self.boost.step(&mut self.bus);
    }
    pub fn hold(&mut self, rpm: f64, pedal: f64, seconds: f64) {
        for _ in 0..(seconds * self.sr) as usize {
            self.step(rpm, pedal);
        }
    }
    /// Mean of `f` over the next `seconds`.
    pub fn mean(&mut self, rpm: f64, pedal: f64, seconds: f64, f: impl Fn(&Bus) -> f64) -> f64 {
        let n = (seconds * self.sr) as usize;
        let mut s = 0.0;
        for _ in 0..n {
            self.step(rpm, pedal);
            s += f(&self.bus);
        }
        s / n as f64
    }
    pub fn boost_bar(&self) -> f64 {
        (self.bus.boost.p_charge as f64 * self.bus.boost.blower_pr as f64 - P_ATM) / 1e5
    }
}

pub fn car(key: &str, sr: f64) -> Car {
    let fleet = v2_base::testkit::fleet();
    Car::new(&Cfg::from_fleet(&fleet, key).unwrap(), sr)
}

/// Level (dB re 20 uPa) of a signal.
pub fn db(x: &[f32]) -> f64 {
    let e = x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64;
    10.0 * (e / 4e-10 + 1e-12).log10()
}

/// Amplitude of one frequency, Hann window.
pub fn line(x: &[f32], f: f64, sr: f64) -> f64 {
    let n = x.len() as f64;
    let (mut c, mut s) = (0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        let w = 1.0 - (2.0 * std::f64::consts::PI * i as f64 / n).cos();
        let a = 2.0 * std::f64::consts::PI * f * i as f64 / sr;
        c += *v as f64 * w * a.cos();
        s += *v as f64 * w * a.sin();
    }
    2.0 * (c * c + s * s).sqrt() / n
}
