//! Electric machines: the magnetic pull of the poles goes round with the
//! rotor and squeezes the stator, 2 x pole pairs times per turn, and again
//! with the slots at 6 x pole pairs.
//!
//! Level: a traction motor radiates about 57 dB + 10 lg(kW) of sound power at
//! rated load in its housing (EV drive units: 75-85 dB for 100-150 kW).

use crate::maths::*;
use std::f64::consts::PI;
use v2_base::{Bus, Cfg};

pub struct Motor {
    kw: f64,
    /// shaft turns per crank turn (0: driven at its own speed)
    ratio: f64,
    pole_pairs: f64,
    base_rpm: f64,
    phase: f64,
    load: Glide,
    sr: f64,
}

impl Motor {
    /// The machine that drives the wheels with the engine.  A single-seater's
    /// MGU-K is geared up to 50 000 rpm at the engine's 15 000 (F1 rules) with
    /// few poles; a road hybrid's flat ring motor turns with the crank and has
    /// 8 pole pairs (range 6-10).
    pub fn road(c: &Cfg, sr: f64) -> Option<Motor> {
        if c.hybrid_kw <= 0.0 {
            return None;
        }
        let geared = c.mgu_whine > 0.0 || c.open_cockpit;
        Some(Motor {
            kw: c.hybrid_kw,
            ratio: if geared { 50.0 / 15.0 } else { 1.0 },
            pole_pairs: if geared { 3.0 } else { 8.0 },
            base_rpm: c.hybrid_base_rpm.max(300.0),
            phase: 0.0,
            load: Glide::new(0.0, 0.05, sr),
            sr,
        })
    }

    /// The MGU-H on a turbocharger's shaft (two pole pairs at 100 krpm).
    pub fn on_shaft(kw: f64, sr: f64) -> Motor {
        Motor { kw, ratio: 0.0, pole_pairs: 2.0, base_rpm: 1.0, phase: 0.0, load: Glide::new(0.0, 0.02, sr), sr }
    }

    /// Follows the crank: drives with the pedal, brakes (harvests) on a lift,
    /// is idle in neutral or with the clutch open.
    pub fn step_road(&mut self, bus: &Bus) -> f32 {
        let d = &bus.drive;
        let rpm = sane(d.rpm, 0.0, 30e3, 0.0);
        let pedal = sane(d.pedal, 0.0, 1.0, 0.0);
        let joined = if d.gear != 0 && d.ignition { sane(d.clutch, 0.0, 1.0, 1.0) } else { 0.0 };
        // constant torque below the base speed, constant power above
        let power = (rpm / self.base_rpm).min(1.0);
        let want = if pedal > 0.02 { pedal } else { 0.4 * smooth(0.5, 1.2, rpm / self.base_rpm) };
        self.sound(rpm * PI / 30.0 * self.ratio, want * power * joined)
    }

    /// `w` own shaft speed (rad/s), `share` of rated power now.
    pub fn sound(&mut self, w: f64, share: f64) -> f32 {
        let load = self.load.to(share.clamp(0.0, 1.0));
        self.phase = wrap(self.phase + w * self.pole_pairs / self.sr, 2.0 * PI);
        if load < 1e-4 {
            return 0.0;
        }
        let hz = w * self.pole_pairs / (2.0 * PI);
        let p = pa_at_1m(5.0e-7 * self.kw * load) * std::f64::consts::SQRT_2;
        let a = sin_cos(2.0 * self.phase).0 * rendered(2.0 * hz, self.sr) * 0.85;
        let b = sin_cos(6.0 * self.phase).0 * rendered(6.0 * hz, self.sr) * 0.5;
        (p * (a + b)) as f32
    }
}
