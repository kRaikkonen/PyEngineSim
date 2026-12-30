//! A better stand-in engine than base's FakeEngine for judging levels: a
//! single-zone cycle with a Wiebe burn (and a diesel's premixed spike), cycle
//! and cylinder scatter, and plausible sound pressure in ports and pipes.
//! Plus the analysis: spectrum, dB(A), third octaves, engine orders.
#![allow(dead_code)]

use std::f64::consts::PI;
use v2_base::dsp::{Pole, Rng};
use v2_base::*;
use v2_metal::Metal;

pub struct Bench {
    pub cfg: Cfg,
    pub rig: Rig,
    pub bus: Bus,
    pub metal: Metal,
    pub sr: f64,
    pub coolant: f64,
    /// multiplies the burn (0 = motored)
    pub fired: f64,
    p: Vec<f64>,
    v: Vec<f64>,
    burn: Vec<f64>,
    cyl: Vec<f64>,
    rng: Rng,
    hp: [Pole; 3],
    lp: [Pole; 3],
    /// each collector's own pressure: high-pass, low-pass
    merge: [(Pole, Pole); 4],
}

pub fn car(key: &str) -> Cfg {
    Cfg::from_fleet(&testkit::fleet(), key).unwrap()
}

impl Bench {
    pub fn new(cfg: Cfg, sr: f64) -> Bench {
        let rig = Rig::new(&cfg);
        let metal = Metal::new(&cfg, &rig, sr);
        let mut rng = Rng::new(7);
        let n = rig.n;
        Bench {
            metal,
            sr,
            coolant: 90.0,
            fired: 1.0,
            p: vec![P_ATM; n],
            v: vec![0.0; n],
            burn: vec![1.0; n],
            cyl: (0..n).map(|_| 1.0 + 0.025 * rng.gauss()).collect(),
            rng,
            hp: [Pole::hz(15.0, sr); 3],
            lp: [Pole::hz(1500.0, sr), Pole::hz(900.0, sr), Pole::hz(300.0, sr)],
            merge: [(Pole::hz(15.0, sr), Pole::hz(1500.0, sr)); 4],
            bus: Bus::default(),
            cfg,
            rig,
        }
    }
    fn volume(&self, k: usize, deg: f64) -> f64 {
        let c = &self.cfg.cylinders[k];
        let l = 0.5 * c.stroke / c.rod_length;
        let a = deg.to_radians();
        let x = 0.5 * ((1.0 - a.cos()) + (1.0 - (1.0 - (l * a.sin()).powi(2)).sqrt()) / l);
        self.rig.swept[k] * (1.0 / (c.compression_ratio - 1.0) + x)
    }
    /// fills the bus for one sample, without the metal
    pub fn gas(&mut self, rpm: f64, load: f64) {
        let b = &mut self.bus;
        b.drive.rpm = rpm as f32;
        b.drive.pedal = load as f32;
        b.drive.coolant_c = self.coolant as f32;
        b.omega = (rpm * PI / 30.0) as f32;
        b.crank_deg = (b.crank_deg + rpm * 6.0 / self.sr).rem_euclid(720.0);
        b.ecu.throttle = load.max(0.03) as f32;
        let diesel = self.rig.diesel;
        let full = P_ATM * (1.0 + self.cfg.boost_bar);
        let p_in = if diesel { P_ATM + load * (full - P_ATM) } else { 0.32 * P_ATM + load * (full - 0.32 * P_ATM) };
        b.gas.p_plenum = p_in as f32;
        let (adv, dur) = if diesel { (4.0, 60.0) } else { (self.cfg.spark_advance_deg, 60.0) };
        let mut exhaust = [0.0f64; 4];
        let mut suck = 0.0;
        for k in 0..self.rig.n {
            let ph = (self.bus.crank_deg - self.rig.fire_deg[k]).rem_euclid(720.0);
            let v = self.volume(k, ph);
            let v0 = if self.v[k] > 0.0 { self.v[k] } else { v };
            self.v[k] = v;
            let mut heat = 0.0;
            let mut p = self.p[k];
            let since = if ph > 360.0 { ph - 720.0 } else { ph };
            if ph >= 580.0 || ph < 140.0 {
                if since < -adv - 5.0 {
                    // scatter is large at idle, small at full load
                    self.burn[k] = (self.cyl[k] * (1.0 + (0.12 - 0.10 * load) * self.rng.gauss())).max(0.2);
                }
                let wiebe = |d: f64| {
                    let x = ((d + adv) / dur).clamp(0.0, 1.5);
                    let slow = 1.0 - (-5.0 * x.powi(3)).exp();
                    if diesel {
                        // premixed: a third at idle, 6 % at full load, in 6 deg
                        let y = ((d + adv - 3.0) / 6.0).clamp(0.0, 1.0);
                        let share = 0.06 + 0.24 * (1.0 - load);
                        share * (1.0 - (-5.0 * y.powi(3)).exp()) + (1.0 - share) * slow
                    } else {
                        slow
                    }
                };
                let dth = rpm * 6.0 / self.sr;
                let m = p_in * self.volume(k, 540.0) / (287.0 * 340.0);
                let afr = if diesel { 22.0 + 50.0 * (1.0 - load) } else { 13.5 };
                let q = m / afr * 43e6 * 0.80 * self.burn[k] * self.fired;
                let dq = q * (wiebe(since) - wiebe(since - dth));
                heat = dq * self.sr;
                p = p * (v0 / v).powf(1.33) + 0.31 * dq / v;
            } else if ph < 370.0 {
                p += (1.08 * P_ATM - p) * (1.0 - (-rpm * 6.0 / self.sr / 22.0).exp());
            } else {
                p += (p_in - p) * (1.0 - (-rpm * 6.0 / self.sr / 15.0).exp());
            }
            self.p[k] = p;
            let bump = |a: f64, b: f64| if ph > a && ph < b { ((ph - a) / (b - a) * PI).sin().powi(2) } else { 0.0 };
            let c = &mut self.bus.gas.cyl[k];
            c.phase_deg = ph as f32;
            c.p = p as f32;
            c.volume = v as f32;
            c.heat = heat as f32;
            c.lift_ex = bump(130.0, 370.0) as f32;
            c.lift_in = bump(350.0, 590.0) as f32;
            // choked-ish flow through a quarter of the bore area, into a port
            // whose wave impedance is c/A
            let blow = if ph > 130.0 && ph < 370.0 { (p - P_ATM).max(0.0) * c.lift_ex as f64 * 0.35 } else { 0.0 };
            c.p_port_ex = (P_ATM + blow) as f32;
            exhaust[self.rig.collector_of(k).min(3)] += blow;
            suck += c.lift_in as f64 * p_in * 0.06;
        }
        let g = &mut self.bus.gas;
        let mut all = 0.0;
        for (i, (hp, lp)) in self.merge.iter_mut().enumerate() {
            // where its runners meet the area is about that of two of them
            g.ac_header[i] = 0.6 * hp.hp(lp.lp(exhaust[i] as f32));
            all += exhaust[i];
        }
        let quiet = if self.cfg.is_turbo() { 0.25 } else { 0.45 };
        let h = self.hp[1].hp(self.lp[1].lp(all as f32)) * quiet;
        g.ac_pipe = [h, h, 0.0, 0.0];
        g.ac_silencer = 0.4 * h;
        g.ac_plenum = self.hp[2].hp(self.lp[2].lp(suck as f32));
    }
    pub fn step(&mut self, rpm: f64, load: f64) -> MetalOut {
        self.gas(rpm, load);
        self.metal.step(&mut self.bus);
        self.bus.metal
    }
    /// `settle` seconds thrown away, `2^17`-ish samples kept
    pub fn hold(&mut self, rpm: f64, load: f64, settle: f64, keep: usize) -> Vec<MetalOut> {
        for _ in 0..(settle * self.sr) as usize {
            self.step(rpm, load);
        }
        (0..keep).map(|_| self.step(rpm, load)).collect()
    }
    /// top gear and the road speed that goes with it
    pub fn drive(&mut self, gear: i32, rpm: f64) {
        self.bus.drive.gear = gear;
        let r = self.cfg.gear_ratios[(gear.max(1) as usize - 1).min(self.cfg.gear_ratios.len() - 1)];
        self.bus.drive.speed = if gear == 0 { 0.0 } else { (rpm * PI / 30.0 / r / self.cfg.final_drive * self.cfg.wheel_radius) as f32 };
    }
}

/// Everything that reaches the air, summed at 1 m.
pub fn airborne(m: &MetalOut) -> f32 {
    m.block + m.header_shell + m.pipe_shell + m.intake_shell + m.gearbox
}

pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    assert!(n.is_power_of_two());
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let a = -2.0 * PI / len as f64;
        let tw: Vec<(f64, f64)> = (0..len / 2).map(|k| ((a * k as f64).cos(), (a * k as f64).sin())).collect();
        for s in (0..n).step_by(len) {
            for (k, (wr, wi)) in tw.iter().enumerate() {
                let (i, q) = (s + k, s + k + len / 2);
                let (xr, xi) = (re[q] * wr - im[q] * wi, re[q] * wi + im[q] * wr);
                (re[q], im[q]) = (re[i] - xr, im[i] - xi);
                re[i] += xr;
                im[i] += xi;
            }
        }
        len *= 2;
    }
}

/// Power per bin (mean square; sums to the signal's), Hann window.
pub fn spectrum(x: &[f32]) -> Vec<f64> {
    let n = x.len();
    let mut re: Vec<f64> =
        x.iter().enumerate().map(|(i, v)| *v as f64 * (0.5 - 0.5 * (2.0 * PI * i as f64 / n as f64).cos())).collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    let k = 2.0 / (n as f64 * n as f64 * 0.375);
    (0..n / 2).map(|i| (re[i] * re[i] + im[i] * im[i]) * k).collect()
}

pub fn a_weight(f: f64) -> f64 {
    let f2 = f * f;
    let r = 12194f64.powi(2) * f2 * f2
        / ((f2 + 20.6f64.powi(2)) * ((f2 + 107.7f64.powi(2)) * (f2 + 737.9f64.powi(2))).sqrt() * (f2 + 12194f64.powi(2)));
    (1.2589 * r).powi(2)
}

pub fn db(p2: f64) -> f64 {
    10.0 * (p2.max(1e-30) / 4e-10).log10()
}

pub fn dba(x: &[f32], sr: f64) -> f64 {
    let s = spectrum(x);
    let df = sr / x.len() as f64;
    db(s.iter().enumerate().map(|(i, p)| p * a_weight(i as f64 * df)).sum())
}

/// mean square between two frequencies
pub fn band(s: &[f64], df: f64, lo: f64, hi: f64) -> f64 {
    s.iter().enumerate().filter(|(i, _)| (lo..hi).contains(&(*i as f64 * df))).map(|(_, p)| p).sum()
}

/// amplitude of one engine order in a signal at constant rpm (Goertzel over a
/// whole number of cycles)
pub fn order(x: &[f32], sr: f64, rpm: f64, order: f64) -> f64 {
    let f = rpm / 60.0 * order;
    let cycles = (x.len() as f64 / sr * rpm / 120.0).floor();
    let n = ((cycles * 120.0 / rpm) * sr).round() as usize;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, v) in x[..n].iter().enumerate() {
        let a = 2.0 * PI * f * i as f64 / sr;
        re += *v as f64 * a.cos();
        im += *v as f64 * a.sin();
    }
    2.0 * (re * re + im * im).sqrt() / n as f64
}
