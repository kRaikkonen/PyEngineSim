//! Spring-loaded gas valves (wastegate, blow-off valve) and the jet that
//! leaves an open one.

use crate::maths::*;
use std::f64::consts::PI;

/// A poppet on a spring: second order, inelastic stops at 0 and 1.
#[derive(Clone, Copy, Debug)]
pub struct Poppet {
    pub x: f64,
    v: f64,
    w: f64,
    zeta: f64,
    dt: f64,
}

impl Poppet {
    pub fn new(hz: f64, zeta: f64, sr: f64) -> Poppet {
        Poppet { x: 0.0, v: 0.0, w: 2.0 * PI * hz, zeta, dt: 1.0 / sr }
    }
    #[inline]
    pub fn to(&mut self, want: f64) -> f64 {
        self.v += self.dt * self.w * (self.w * (want - self.x) - 2.0 * self.zeta * self.v);
        self.x += self.dt * self.v;
        if self.x <= 0.0 {
            self.x = 0.0;
            self.v = self.v.max(0.0);
        } else if self.x >= 1.0 {
            self.x = 1.0;
            self.v = self.v.min(0.0);
        }
        self.x
    }
}

/// Noise of a jet from `area` driven by p0 -> p.
/// Lighthill: acoustic efficiency ~1e-4 (Mj)^5 of the jet's mechanical power
/// (measured subsonic round jets: 0.5-1.2e-4), spectrum a broad hump at
/// Strouhal 0.2.
#[derive(Clone, Copy, Debug, Default)]
pub struct Jet {
    band: SweepBand,
    f: f32,
    level: f32,
    /// what the level grows by per sample until the next look
    rise: f32,
}

impl Jet {
    /// Every `every` samples: the mass flow (kg/s).
    #[inline]
    pub fn look(&mut self, area: f64, p0: f64, t0: f64, p: f64, sr: f64, every: usize) -> f64 {
        let open = area > 1e-9 && p0 > p;
        let (mut m, mut level) = (0.0, 0.0);
        if open {
            m = nozzle_flow(area, p0, t0, p);
            let u2 = 2.0 * CP_AIR * t0 * (1.0 - pow(p / p0, 0.2857));
            let u = u2.sqrt();
            let mach = u * PER_C0;
            // efficiency saturates past sonic speed
            let w = 1e-4 * (mach * mach * mach * mach * mach).min(4.0) * 0.5 * m * u2;
            let d = (4.0 * area / PI).sqrt();
            self.f = (0.2 * u / d / sr) as f32;
            level = pa_at_1m(w) as f32 / SweepBand::noise_gain(self.f, 0.5);
        }
        self.rise = (level - self.level) / every as f32;
        m
    }
    /// Pa at 1 m.
    #[inline]
    pub fn run(&mut self, white: f32) -> f32 {
        if self.level <= 0.0 && self.rise <= 0.0 {
            return 0.0;
        }
        self.level = (self.level + self.rise).max(0.0);
        self.band.run(white, self.f, 0.5) * self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choked_25_mm_vent_is_about_a_hundred_decibels() {
        let mut j = Jet::default();
        let mut rng = v2_base::dsp::Rng::new(1);
        let area = PI * 0.0125 * 0.0125;
        let (mut e, n) = (0.0, 96_000);
        let mut m = 0.0;
        for _ in 0..n {
            let mm = j.look(area, 2.0e5, 320.0, 1.013e5, 48e3, 1);
            let y = j.run(white3(&mut rng)[0]);
            e += (y * y) as f64;
            m = mm;
        }
        let db = 10.0 * (e / n as f64 / 4e-10).log10();
        // choked: m = 0.685 A p0 / sqrt(RT)
        assert!((m - 0.6847 * area * 2e5 / (287.0f64 * 320.0).sqrt()).abs() < 1e-3);
        assert!((102.0..114.0).contains(&db), "{db}");
    }

    #[test]
    fn poppet_settles() {
        let mut p = Poppet::new(40.0, 0.5, 48e3);
        for _ in 0..24_000 {
            p.to(0.4);
        }
        assert!((p.x - 0.4).abs() < 1e-6);
    }
}
