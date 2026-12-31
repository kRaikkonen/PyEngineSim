//! Turbulence: the small unsteady part of a flow loss or of a jet.
//!
//! Nothing here runs by itself.  A `Turbulence` is a unit-rms random signal
//! with the spectrum of a separated flow (a broad hump at Strouhal ~0.2,
//! falling on both sides); whoever owns it multiplies it by a mean pressure
//! loss or a mass flow of the same instant, so it breathes with the pulses
//! and stops when the gas stops.

use crate::thermo::{exp_fast, Glide};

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

/// Flow noise of a pipe system: white noise through two poles, mixed so that its
/// spectrum is that of a separated flow in a duct or of a free jet.
pub struct FlowNoise {
    rng: u64,
    /// both poles, as shares of the way gone per sample
    a: [Glide; 2],
    /// what comes out: gain x (first state + mix x second)
    gain: Glide,
    mix: f64,
    lp: [f64; 2],
    sr: f64,
}

/// Force of a separated flow on what stands in it (a bend, an edge, a chamber's
/// inlet), rms in an octave, re the mean loss K rho U^2 / 2 x area: SHED / St,
/// St = f D / Uc.  Nelson and Morfey (1981) found that the force follows the
/// drag.  The number is worked out with their formula for the sound power of
/// such a force above cut-on from the two sets of octave levels in Woods' and
/// Sound Research Laboratories' handbooks (both printed in the help pages of
/// Arup's Strutt): dampers of K = 0.25, 1, 4 give 0.030, 0.013, 0.0075, and
/// radiused bends (K = 0.25) 0.015-0.020, over St = 5-40.  0.01-0.03.
/// The middle, 0.016, makes a stock Golf R hiss at -11 dB re the whole near its
/// redline (limit -16): the lower end, because the parts here are silencer makers'
/// (flared, perforated), not ventilation dampers.
const SHED: f64 = 0.010;
/// Below this Strouhal number the density no longer rises: the largest eddies of
/// the separated flow, 0.2 of the constriction's own U / D, which is narrower
/// and faster than the duct.  The data scatter here.  Estimate, 0.3-1.
const SHED_FLAT: f64 = 0.6;
/// Two poles and a zero that keep within 1 dB of 1 / (0.6^3 + St^3) up to St 25.
const SHED_POLES: [f64; 2] = [0.53, 1.9];
const SHED_ZERO: f64 = 10.9;
/// Uc / U, the flow squeezed past the obstacle: 1 + sqrt(K) in the same handbooks,
/// 1.3-2 for the K = 0.1-1 of exhaust parts.
const SQUEEZE: f64 = 1.5;

/// A free jet's 1/3-octave power is highest at St = 0.4-0.8 and falls by 3-4 dB
/// per octave above it: density flat between these two and as f^-2 beyond.
const JET_POLES: [f64; 2] = [0.6, 0.15];

impl FlowNoise {
    pub fn new(seed: u64, sr: f64) -> FlowNoise {
        let z = Glide::new(0.0);
        FlowNoise { rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1, a: [z; 2], gain: z, mix: 0.0, lp: [0.0; 2], sr }
    }
    fn poles(&mut self, st: [f64; 2], rate: f64, n: f64) {
        for (a, s) in self.a.iter_mut().zip(st) {
            a.aim(1.0 - exp_fast(-(2.0 * std::f64::consts::PI * s * rate / self.sr).min(8.0)), n);
        }
        for v in &mut self.lp {
            if v.abs() < 1e-15 {
                *v = 0.0;
            }
        }
    }
    /// Mean speed `u` in a duct of diameter `d`.  `step` then gives the force re
    /// K rho U^2 / 2 x area, times `share`.
    pub fn shed(&mut self, u: f64, d: f64, share: f64, n: f64) {
        let rate = SQUEEZE * u / d;
        self.poles(SHED_POLES, rate, n);
        // An octave of a density c St^-3 holds 0.755 c St^-2; the input's
        // density is 2/3 / sr.
        let flat = SHED * SHED / 0.755 / (SHED_FLAT * SHED_FLAT * SHED_FLAT * rate);
        let g = share * (1.5 * self.sr * flat).sqrt();
        let r = SHED_POLES[1] / SHED_ZERO;
        self.gain.aim(g * r, n);
        self.mix = 1.0 / r - 1.0;
    }
    /// The same for a jet; `step` then gives a signal of unit rms.
    pub fn jet(&mut self, u: f64, d: f64, n: f64) {
        let rate = u / d;
        self.poles(JET_POLES, rate, n);
        // Pole p, then what a second at q p (q = 1/4) has not followed: variance
        // x a / (2 - a) / (1 + q) of the white input's 1/3
        let a = 1.0 - exp_fast(-(2.0 * std::f64::consts::PI * JET_POLES[0] * rate / self.sr).min(8.0));
        let g = (3.0 * (2.0 - a) / a * (1.0 + JET_POLES[1] / JET_POLES[0])).sqrt();
        self.gain.aim(g, n);
        self.mix = -1.0;
    }
    #[inline(always)]
    pub fn step(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        let x = (self.rng >> 32) as u32 as i32 as f64 * (1.0 / 2147483648.0);
        self.lp[0] += self.a[0].step() * (x - self.lp[0]);
        self.lp[1] += self.a[1].step() * (self.lp[0] - self.lp[1]);
        self.gain.step() * (self.lp[0] + self.mix * self.lp[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The jet is of unit rms, and the shed force has SHED / St in each octave.
    #[test]
    fn flow_noise_levels() {
        let sr = 48000.0;
        for (u, d) in [(20.0, 0.06), (60.0, 0.05), (110.0, 0.05), (110.0, 0.08)] {
            let mut t = FlowNoise::new(3, sr);
            t.jet(u, d, 1.0);
            t.jet(u, d, 1.0);
            let n = 400_000;
            let rms = ((0..n).map(|_| t.step().powi(2)).sum::<f64>() / n as f64).sqrt();
            assert!((0.85..1.15).contains(&rms), "jet {u} {d}: rms {rms}");
            t.shed(u, d, 1.0, 1.0);
            t.shed(u, d, 1.0, 1.0);
            let x: Vec<f64> = (0..n).map(|_| t.step()).collect();
            for f in [1000.0, 2000.0, 4000.0, 8000.0] {
                let st = f * d / (SQUEEZE * u);
                if !(1.0..25.0).contains(&st) {
                    continue;
                }
                // a few single lines, summed over blocks, stand for the octave
                let (m, mut p) = (4800, 0.0);
                for k in 0..8 {
                    let w = 2.0 * std::f64::consts::PI * f * (0.75 + 0.09 * k as f64) / sr;
                    for b in x.chunks_exact(m) {
                        let (mut c, mut s) = (0.0, 0.0);
                        for (i, v) in b.iter().enumerate() {
                            c += v * (w * i as f64).cos();
                            s += v * (w * i as f64).sin();
                        }
                        p += (c * c + s * s) * 2.0 / (m as f64 * sr) / (n / m) as f64 / 8.0;
                    }
                }
                let got = (p * f * 0.707).sqrt() * st;
                assert!((0.8 * SHED..1.25 * SHED).contains(&got), "shed {u} {d} at {f}: {got}");
            }
        }
    }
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
