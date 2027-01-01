//! Small tools.  Use them or don't.

use std::f64::consts::PI;

/// xorshift64*, seeded: every render is reproducible.
#[derive(Clone, Debug)]
pub struct Rng(u64, Option<f64>);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1, None)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// uniform 0..1
    pub fn uniform(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// white, -1..1 (variance 1/3)
    pub fn white(&mut self) -> f32 {
        (self.uniform() * 2.0 - 1.0) as f32
    }
    /// normal, mean 0, variance 1
    pub fn gauss(&mut self) -> f64 {
        if let Some(v) = self.1.take() {
            return v;
        }
        let r = (-2.0 * (1.0 - self.uniform()).ln()).sqrt();
        let a = 2.0 * PI * self.uniform();
        self.1 = Some(r * a.sin());
        r * a.cos()
    }
}

/// One-pole smoother / low-pass.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pole {
    pub y: f32,
    a: f32,
}

impl Pole {
    pub fn tau(seconds: f64, sr: f64) -> Pole {
        Pole { y: 0.0, a: (1.0 - (-1.0 / (seconds * sr).max(1e-9)).exp()) as f32 }
    }
    pub fn hz(fc: f64, sr: f64) -> Pole {
        Pole::tau(1.0 / (2.0 * PI * fc), sr)
    }
    #[inline]
    pub fn lp(&mut self, x: f32) -> f32 {
        self.y += self.a * (x - self.y);
        self.y
    }
    #[inline]
    pub fn hp(&mut self, x: f32) -> f32 {
        x - self.lp(x)
    }
}

/// Biquad, transposed direct form II (RBJ designs).
#[derive(Clone, Copy, Debug, Default)]
pub struct Biquad {
    pub b: [f32; 3],
    pub a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn rbj(f: f64, q: f64, sr: f64) -> (f64, f64) {
        let w = 2.0 * PI * (f / sr).clamp(1e-6, 0.499);
        (w.cos(), w.sin() / (2.0 * q))
    }
    fn norm(b: [f64; 3], a0: f64, a1: f64, a2: f64) -> Biquad {
        Biquad {
            b: [(b[0] / a0) as f32, (b[1] / a0) as f32, (b[2] / a0) as f32],
            a: [(a1 / a0) as f32, (a2 / a0) as f32],
            z: [0.0; 2],
        }
    }
    pub fn lowpass(f: f64, q: f64, sr: f64) -> Biquad {
        let (c, al) = Self::rbj(f, q, sr);
        Self::norm([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], 1.0 + al, -2.0 * c, 1.0 - al)
    }
    pub fn highpass(f: f64, q: f64, sr: f64) -> Biquad {
        let (c, al) = Self::rbj(f, q, sr);
        Self::norm([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0], 1.0 + al, -2.0 * c, 1.0 - al)
    }
    /// `db` at the centre, nothing far from it
    pub fn bell(f: f64, db: f64, q: f64, sr: f64) -> Biquad {
        let (c, al) = Self::rbj(f, q, sr);
        let a = 10f64.powf(db / 40.0);
        Self::norm([1.0 + al * a, -2.0 * c, 1.0 - al * a], 1.0 + al / a, -2.0 * c, 1.0 - al / a)
    }
    /// `db` below the corner, or above it (`high`)
    pub fn shelf(f: f64, db: f64, q: f64, high: bool, sr: f64) -> Biquad {
        let (c, al) = Self::rbj(f, q, sr);
        let a = 10f64.powf(db / 40.0);
        let (s, k) = (2.0 * a.sqrt() * al, if high { -1.0 } else { 1.0 });
        let (p, m) = (a + 1.0, k * (a - 1.0));
        Self::norm([a * (p - m * c + s), k * 2.0 * a * (k * m - k * p * c), a * (p - m * c - s)], p + m * c + s, -2.0 * k * (k * m + k * p * c), p + m * c - s)
    }
    /// unity gain at the centre
    pub fn bandpass(f: f64, q: f64, sr: f64) -> Biquad {
        let (c, al) = Self::rbj(f, q, sr);
        Self::norm([al, 0.0, -al], 1.0 + al, -2.0 * c, 1.0 - al)
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}
