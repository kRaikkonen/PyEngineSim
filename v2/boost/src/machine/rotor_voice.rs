//! What a spinning wheel says: blade tones, shaft-order "buzz-saw" tones of a
//! transonic inducer, and the 1x of its residual imbalance.
//!
//! Level: Bies & Hansen give the sound power of an unmuffled centrifugal
//! compressor inlet as 80 dB + 10 lg(kW), i.e. 1e-4 W per kW of shaft power,
//! for industrial machines around 300 m/s tip speed.  Sound power of blade
//! forces grows with U^5..U^6 and shaft power with U^3, hence (U/300)^2 on top.
//! Frequencies are those of the shaft as it turns, sample by sample.

use crate::maths::*;
use std::f64::consts::PI;
use v2_base::dsp::Rng;

/// W of sound at the open inlet per kW of shaft power at 300 m/s
const W_INLET: f64 = 1.0e-4;
/// ... and through the casing.  B&H: 0.8e-4 for bare industrial casings and
/// their pipework; a car's housing is a thick, small casting (1e-5..8e-5: the middle).
const W_CASING: f64 = 3.0e-5;
/// Share of the inlet's power in the blade tones (0.2-0.5 below sonic tips)
const TONE_SHARE: f64 = 0.30;
/// The blade tones of a car's wheel over those of B&H's industrial machine
/// (power).  Set by a recorded 2JZ with a 7675: its whistle stands 19-23 dB under
/// the third order at 5900-6200 rpm, 16 dB clear of what is round it; without
/// this ours stood 38 dB under it over the open bay.  In the inlet pipe it makes
/// some 135 dB, turbo inlets are measured at 130-150.  The rushing part, which
/// the recording does not have so loud, stays as it was.
const WHISTLE: f64 = 25.0;
/// ... through housing, charge pipes and hoses, of which B&H's 0.8e-4 has the
/// pipework and `W_CASING` has not (range 1-16).  The upper end, for every car alike: a
/// turbo is there to be heard, and from behind a road car it hardly is.
const WHISTLE_CASE: f64 = 16.0;
/// Residual imbalance of a 50 mm rotor, kg m (0.05-0.5 g mm): the first-order
/// whine of a road turbo, 1-3 kHz.  The upper half, so that it can be heard.
const IMBALANCE: f64 = 4.0e-7;

/// Steps of one turn in the table of a wheel's waveforms.  The highest tone,
/// twice the blade order, still has 70 steps to a period (28 on an aero
/// impeller); read with straight lines that is good to -60 dB.
const TURN: usize = 1024;

pub struct RotorVoice {
    blades: usize,
    /// rms pressure of 1 W at 1 m, times sqrt 2 for a sine's peak
    unit: f64,
    to_inlet: f32,
    to_casing: f32,
    /// over one turn: blade tone, splitter tone, the shaft orders below them
    /// (no two blades are alike), 1x
    turn: Vec<[f32; 4]>,
    /// 1x: Pa peak at 1 m per rad/s of shaft speed
    imbalance: f64,
    /// in steps of the table
    phase: f64,
    blade: Ramp,
    splitter: Ramp,
    saw: Ramp,
    shake: Ramp,
    /// slow amplitude wander: the inflow is turbulent
    wander: Glide,
    wander_gain: f64,
    /// steps per sample per rad/s
    step: f64,
    sr: f64,
}

pub struct RotorSound {
    pub inlet: f32,
    pub casing: f32,
}

impl RotorVoice {
    pub fn new(d2: f64, blades: usize, rng: &mut Rng, sr: f64) -> RotorVoice {
        let raw: Vec<(f64, f64)> = (1..blades)
            .map(|k| {
                // the scatter of blade angles puts more into the low orders
                let a = (0.4 + 0.6 * rng.uniform()) / (k as f64).sqrt();
                (a, 2.0 * PI * rng.uniform())
            })
            .collect();
        let e = raw.iter().map(|o| o.0 * o.0).sum::<f64>().sqrt().max(1e-9);
        let order = raw
            .iter()
            .flat_map(|o| [(o.0 / e * o.1.cos()) as f32, (o.0 / e * o.1.sin()) as f32])
            .collect::<Vec<f32>>();
        let turn = (0..=TURN)
            .map(|i| {
                let a = 2.0 * PI * i as f64 / TURN as f64;
                let b = blades as f64 * a;
                let orders = order.chunks(2).enumerate().map(|(k, o)| {
                    let (s, c) = ((k + 1) as f64 * a).sin_cos();
                    o[0] as f64 * c + o[1] as f64 * s
                });
                [b.cos() as f32, (b.cos() * b.sin()) as f32, orders.sum::<f64>() as f32, a.sin() as f32]
            })
            .collect();
        // force m e w^2 shakes a housing of ~3.5 kg and ~0.04 m^2 (at 50 mm):
        // v = F / (M w), W = rho c S v^2 / 2
        let s = d2 / 0.05;
        let v_per_w = IMBALANCE * s.powi(3) / (3.5 * s * s);
        let imbalance = pa_at_1m(0.5 * RHO0 * C0 * 0.04 * s * s) * v_per_w * std::f64::consts::SQRT_2;
        let tau = 1.0 / (2.0 * PI * 60.0);
        let looks = sr / SLOW as f64;
        RotorVoice {
            blades,
            unit: pa_at_1m(1.0) * std::f64::consts::SQRT_2,
            to_inlet: (W_INLET * WHISTLE).sqrt() as f32,
            to_casing: (W_CASING * WHISTLE_CASE).sqrt() as f32,
            turn,
            imbalance,
            phase: TURN as f64 * rng.uniform(),
            blade: Ramp::default(),
            splitter: Ramp::default(),
            saw: Ramp::default(),
            shake: Ramp::default(),
            wander: Glide::new(0.0, tau, looks),
            wander_gain: 0.12 * (2.0 * tau * looks).sqrt(),
            step: TURN as f64 * 0.5 / PI / sr,
            sr,
        }
    }

    pub fn blade_hz(&self, w: f64) -> f64 {
        self.blades as f64 * w * (0.5 / PI)
    }

    /// Every SLOW samples: `w` shaft speed, `u` tip speed, `kw` aerodynamic
    /// shaft power, `mrel` relative Mach number at the inducer tip.
    #[inline]
    pub fn look(&mut self, w: f64, u: f64, kw: f64, mrel: f64, white: f32) {
        let hz = w * (0.5 / PI);
        let gust = (1.0 + self.wander.to(white as f64) * self.wander_gain).max(0.0);
        let level = (kw.max(0.0) * (1.0 / 300.0f64).powi(2) * u * u + 1e-12).sqrt() * gust * TONE_SHARE.sqrt() * self.unit;
        let bpf = self.blade_hz(w);
        self.blade.aim(0.9 * level * rendered(bpf, self.sr));
        self.splitter.aim(2.0 * 0.43 * level * rendered(2.0 * bpf, self.sr));
        // a transonic inducer carries a shock on each blade; unequal shocks
        // make tones at every shaft order (starts at Mrel ~0.95)
        let buzz = smooth(0.95, 1.30, mrel);
        self.saw.aim(level * (0.03 + 1.2 * buzz).sqrt() * rendered(bpf - hz, self.sr));
        self.shake.aim(self.imbalance * w * smooth(200.0, 1200.0, hz) * rendered(hz, self.sr));
    }

    /// One sample at shaft speed `w`.
    #[inline]
    pub fn run(&mut self, w: f64) -> RotorSound {
        self.phase = wrap(self.phase + w * self.step, TURN as f64);
        let i = (self.phase as usize).min(TURN - 1);
        let (a, b, x) = (&self.turn[i], &self.turn[i + 1], (self.phase - i as f64) as f32);
        let gain = [self.blade.go(), self.splitter.go(), self.saw.go(), self.shake.go()];
        let v: [f32; 4] = std::array::from_fn(|k| gain[k] * (a[k] + x * (b[k] - a[k])));
        let tone = v[0] + v[1] + v[2];
        RotorSound { inlet: self.to_inlet * tone, casing: self.to_casing * tone + v[3] }
    }

    /// Mean square pressure (1 m, open inlet / casing) of the broadband part.
    #[inline]
    pub fn broadband(u: f64, kw: f64) -> (f64, f64) {
        let w = kw.max(0.0) * (1.0 / 300.0f64).powi(2) * u * u * (1.0 - TONE_SHARE);
        (W_INLET * PA2_PER_W * w, W_CASING * PA2_PER_W * w)
    }
}
