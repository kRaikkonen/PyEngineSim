//! Turbulence: the small unsteady part of a flow loss or of a jet.
//!
//! Nothing here runs by itself.  A `Turbulence` is a unit-rms random signal
//! with the spectrum of a separated flow (a broad hump at Strouhal ~0.2,
//! falling on both sides); whoever owns it multiplies it by a mean pressure
//! loss or a mass flow of the same instant, so it breathes with the pulses
//! and stops when the gas stops.

use crate::thermo::Glide;

pub struct Turbulence {
    rng: u64,
    /// normalised corner (2 pi f / sr) of the hump, gliding
    a: Glide,
    gain: Glide,
    lp1: f64,
    lp2: f64,
    hp: f64,
    sr: f64,
}

impl Turbulence {
    pub fn new(seed: u64, sr: f64) -> Turbulence {
        let mut t = Turbulence {
            rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            a: Glide::new(0.1),
            gain: Glide::new(1.0),
            lp1: 0.0,
            lp2: 0.0,
            hp: 0.0,
            sr,
        };
        t.control(800.0, 1.0);
        t.control(800.0, 1.0);
        t
    }

    /// Put the hump at `hz`; `n` samples until the next call.
    pub fn control(&mut self, hz: f64, n: f64) {
        let a = (2.0 * std::f64::consts::PI * hz / self.sr).clamp(1e-3, 0.6);
        self.a.aim(a, n);
        // two poles at `a` and a zero-pole pair at a/4 on uniform noise
        // (variance 1/3): the rms over the range is 0.228 sqrt(a) (1 + 0.47 a)
        self.gain.aim(1.0 / (0.228 * a.sqrt() * (1.0 + 0.47 * a)), n);
    }

    #[inline(always)]
    pub fn step(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        let x = (self.rng >> 32) as u32 as i32 as f64 * (1.0 / 2147483648.0);
        let a = self.a.step();
        self.lp1 += a * (x - self.lp1);
        self.lp2 += a * (self.lp1 - self.lp2);
        self.hp += 0.25 * a * (self.lp2 - self.hp);
        (self.lp2 - self.hp) * self.gain.step()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unit_rms_everywhere() {
        for hz in [150.0, 600.0, 2000.0, 4500.0] {
            let mut t = Turbulence::new(3, 48000.0);
            t.control(hz, 1.0);
            t.control(hz, 1.0);
            let n = 400_000;
            let s: f64 = (0..n).map(|_| t.step().powi(2)).sum();
            let rms = (s / n as f64).sqrt();
            assert!((0.9..1.1).contains(&rms), "{hz} Hz: rms {rms}");
        }
    }
}
