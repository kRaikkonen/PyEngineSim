//! From the velocity of a surface to the sound pressure it makes at 1 m.
//!
//! Sound power W = rho c S sigma <v^2>; free field at 1 m: p^2 = rho c W/(4 pi).
//! Hence p = rho c sqrt(S sigma / 4 pi) v, with v the surface-rms velocity.
//! A sphere of the same surface has radius a = sqrt(S/4 pi), so this is the
//! pulsating sphere's far field, whose efficiency falls 6 dB/oct below ka = 1
//! (a first-order high-pass); a body that merely SHAKES pushes air from one
//! side to the other and loses 12 dB/oct below ka = sqrt 2 (second order).

use std::f64::consts::PI;
use v2_base::dsp::Biquad;

pub const RHO: f64 = 1.2;
pub const C: f64 = 343.0;

pub fn sphere_radius(surface: f64) -> f64 {
    (surface / (4.0 * PI)).sqrt()
}

/// Pa at 1 m per m/s of surface-rms velocity.
pub fn gain(surface: f64, sigma: f64) -> f64 {
    RHO * C * (surface * sigma / (4.0 * PI)).sqrt()
}

/// Radiation efficiency of a simply supported a x b plate vibrating in its
/// (m, n) mode at `f`: Wallace's (1972) low-frequency series, bent over to 1
/// near coincidence.  Odd-odd modes move net air, the others cancel.
pub fn plate_sigma(f: f64, a: f64, b: f64, m: usize, n: usize) -> f64 {
    let k = 2.0 * PI * f / C;
    let (ka, kb) = (k * a, k * b);
    let d = PI.powi(5) * (m * m * n * n) as f64;
    let s = match (m % 2 == 1, n % 2 == 1) {
        (true, true) => 32.0 * ka * kb / d,
        (true, false) => 8.0 * ka * kb.powi(3) / (3.0 * d),
        (false, true) => 8.0 * ka.powi(3) * kb / (3.0 * d),
        (false, false) => 2.0 * ka.powi(3) * kb.powi(3) / (15.0 * d),
    };
    let k_mode = PI * ((m as f64 / a).powi(2) + (n as f64 / b).powi(2)).sqrt();
    // below coincidence only edges and corners radiate, however large the plate
    let cap = if k < k_mode { (k / k_mode).powi(2).max(0.02) } else { 1.0 };
    (s / (1.0 + s)).min(cap)
}

/// A long tube of radius r, circumferential order n (1 = bending, 2 = oval):
/// sigma_n = 2/(pi ka |H'_n(ka)|^2), small-ka form bent over to 1.  Real pipes
/// have bends and welds that break the perfect cancellation: floor 0.002.
pub fn tube_sigma(f: f64, r: f64, n: usize) -> f64 {
    let ka = 2.0 * PI * f / C * r;
    let fact: f64 = (1..=n).map(|i| i as f64).product::<f64>() * 2f64.powi(n as i32);
    let s = 2.0 * PI * ka.powi(2 * n as i32 + 1) / (fact * fact);
    (s / (1.0 + s)).max(0.002)
}

/// First-order high-pass (bilinear): the pulsating body of a given size.
#[derive(Clone, Copy, Debug)]
pub struct Monopole {
    b: f32,
    a: f32,
    x: f32,
    y: f32,
    fc: f64,
}

impl Monopole {
    pub fn new(radius: f64, sr: f64) -> Monopole {
        let fc = C / (2.0 * PI * radius);
        let k = (PI * fc.min(0.45 * sr) / sr).tan();
        Monopole { b: (1.0 / (1.0 + k)) as f32, a: ((1.0 - k) / (1.0 + k)) as f32, x: 0.0, y: 0.0, fc }
    }
    #[inline]
    pub fn run(&mut self, v: f32) -> f32 {
        self.y = self.b * (v - self.x) + self.a * self.y;
        self.x = v;
        self.y
    }
    /// what this filter does to a mode at `f`, so that a mode whose own sigma
    /// already holds the loss is not charged twice
    pub fn at(&self, f: f64) -> f64 {
        let r = f / self.fc;
        r / (1.0 + r * r).sqrt()
    }
}

/// The oscillating sphere: H = s^2/(s^2 + 2 s + 2), s = j ka.
pub fn dipole(radius: f64, sr: f64) -> Biquad {
    let fc = C * 2f64.sqrt() / (2.0 * PI * radius);
    Biquad::highpass(fc.min(0.45 * sr), std::f64::consts::FRAC_1_SQRT_2, sr)
}
