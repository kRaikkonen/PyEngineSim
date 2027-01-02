//! What the car's own tail makes of the sound of a tail pipe.
//!
//! The mouth is no loudspeaker in free air.  It sits in a cut-out of the
//! bumper, over a slit 0.13-0.3 m high between floor and road, open at the
//! sides, with the rear axle and wheels a metre further in.  Its sound also
//! goes along the bumper's face and round its edges, up to the floor and down
//! to the road, under the car and back from floor step, axle and open sides.
//! `scene.rs` has the straight way and the one mirror in the road; the rest is
//! here: per ear a dozen returns, each with the way it is longer than the
//! straight one and the part of the straight sound's pressure it carries.
//!
//! Where the numbers come from: the wave equation solved in three dimensions
//! round a saloon made of boxes (tools/v2_tail.py); what is left after straight
//! way and mirror, written as returns (tools/v2_tail_fit.py).  Third octaves 80
//! Hz-1.6 kHz are 2.0-2.2 dB rms off the solution, without them 4.5-6.1.  No cfg
//! says what a car's tail looks like, so every road car gets this one.  Held
//! against two solved cars it was not made from, a low wide one and a tall short
//! one, it is 2.6-5.7 off (without: 3.1-8.0), while those cars themselves are
//! 1.7-3.1 from the mean of the three.  A recorded Supra agrees that there is no
//! deep hole: its order 6 stays within 2-6 dB from 400 to 640 Hz.
//! Some returns can be named: 0.3-0.5 m floor and road once more; 0.6 m the near
//! open side of the slit (turned over, as at any open end); 1.2-1.6 m the far
//! edge of the bumper's face (turned over).  Axle and wheels come in from there
//! on (solved with and without them, from straight behind).
//!
//! No energy is made: a source of given flow beside hard faces works against
//! more pressure below some 150 Hz (the +3 dB of any loudspeaker in a front
//! as wide as a car, 1.7 m: 115 / 1.7 = 67 Hz); nothing is fed back.
//!
//! Nothing for single-seaters, trucks with stacks or aircraft: no bumper there.

use crate::scene::{one_pole, tail_pipe_about, C_AIR};
use crate::shape::Shape;
use v2_base::rig::P3;
use v2_base::{Body, Rig};

/// returns per ear
pub const N: usize = 14;
/// (longer than the straight way by, m; part of its pressure)
type Row = [(f32, f32); N];

// @table (tools/v2_tail_fit.py --write)
/// mouth right / left; left / right ear
static RETURNS: [[Row; 2]; 2] = [
    [
        [
            (0.04, 0.133), (0.38, 0.406), (0.50, 0.189), (0.64, -0.270), (1.02, 0.281), (1.25, -0.135), (1.46, -0.204),
            (1.66, -0.168), (1.92, 0.176), (2.12, -0.190), (2.33, 0.134), (3.24, -0.153), (3.40, -0.151), (4.19, 0.105),
        ],
        [
            (0.04, 0.168), (0.36, 0.226), (0.44, 0.226), (0.63, -0.256), (0.89, -0.164), (0.99, 0.400), (1.23, -0.119),
            (1.46, -0.261), (1.95, 0.158), (2.08, -0.152), (3.21, -0.166), (3.37, -0.132), (3.78, 0.145), (4.19, 0.112),
        ],
    ],
    [
        [
            (0.07, 0.253), (0.32, 0.221), (0.43, 0.292), (0.57, -0.586), (0.72, 0.414), (0.85, 0.321), (1.08, -0.373),
            (1.21, 0.182), (1.59, -0.361), (1.74, -0.297), (2.16, -0.345), (2.42, 0.347), (3.03, 0.095), (4.19, 0.114),
        ],
        [
            (0.06, 0.333), (0.30, 0.129), (0.44, 0.204), (0.57, -0.594), (0.71, 0.554), (0.86, 0.253), (1.03, -0.286),
            (1.20, 0.182), (1.54, -0.390), (1.70, -0.177), (2.13, -0.124), (2.37, 0.286), (2.56, 0.095), (4.19, 0.102),
        ],
    ],
];
// @end

/// From here on the returns fall 6 dB per octave.  The boxes are smooth and
/// sharp-edged, a real underside is neither, and partly lined (estimate, 1-3
/// kHz; the solution itself ends at 2 kHz).
const ROUGH_HZ: f64 = 3000.0;
/// ... of the boxes as they were solved
#[cfg(test)]
const HARD_HZ: f64 = 1500.0;

/// What a real tail gives back of what the hard, smooth, square boxes do: bumper
/// skins are curved plastic, the floor is lined with felt and full of steps.
/// Estimate, 0.4-0.8.  The recordings hardly mind: eleven cars, from the firing note
/// to four octaves above it, are 2.9 dB rms off with none of it, 2.85 with half
/// and 3.0 with all.
const KEEPS: f64 = 0.5;

/// off the pipe's axis
const SIDEWAYS_DEG: f64 = 80.0;

pub struct Tail {
    /// what goes along the bumper and under the car leaves the mouth sideways
    shape: Shape,
    lp: f32,
    a: f32,
    /// samples ago and gain, per ear
    back: [[(u32, f32); N]; 2],
}

impl Tail {
    /// `straight`: per ear the straight way's delay (samples) and gain.
    pub fn new(rig: &Rig, s: P3, radius: f64, straight: [(f64, f64); 2], sr: f64) -> Option<Tail> {
        // only round a mouth that ends at the back, and low
        if rig.body != Body::Car || s[1] > -1.7 || s[2] > 0.75 || s[0].abs() > 1.0 {
            return None;
        }
        // the listener stands right of the middle: the two sides differ
        let side = &RETURNS[(s[0] < 0.0) as usize];
        let back = std::array::from_fn(|e| {
            std::array::from_fn(|k| {
                let (way, g) = side[e][k];
                ((straight[e].0 + way as f64 / C_AIR * sr).round() as u32, (straight[e].1 * g as f64 * KEEPS) as f32)
            })
        });
        Some(Tail { shape: Shape::fit(|f| tail_pipe_about(f, radius, SIDEWAYS_DEG.to_radians().cos()), sr), lp: 0.0, a: one_pole(ROUGH_HZ, sr), back })
    }
    pub fn reach(&self) -> usize {
        self.back.iter().flatten().map(|b| b.0 as usize).max().unwrap_or(0)
    }
    /// What goes into the ring for `read`.
    #[inline]
    pub fn feed(&mut self, raw: f32) -> f32 {
        self.lp += self.a * (self.shape.run(raw) - self.lp);
        self.lp
    }
    #[inline]
    pub fn read<const M: usize>(&self, ring: &[[f32; M]], at: usize, ch: usize, ear: usize) -> f32 {
        let mask = ring.len() - 1;
        self.back[ear].iter().map(|b| b.1 * ring[at.wrapping_sub(b.0 as usize) & mask][ch]).sum()
    }
    /// The boxes themselves, to be held against their solution.
    #[cfg(test)]
    pub fn harden(&mut self, sr: f64) {
        self.a = one_pole(HARD_HZ, sr);
        self.back.iter_mut().flatten().for_each(|b| b.1 /= KEEPS as f32);
    }
    pub fn clear(&mut self) {
        self.shape.clear();
        self.lp = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{dist, place, Scene, EXHAUST};
    use crate::View;
    use v2_base::{testkit, Bus, Cfg};

    fn click(car: &str, tip: usize, sr: f64) -> Vec<[f64; 2]> {
        let c = Cfg::from_fleet(&testkit::fleet(), car).unwrap();
        let r = Rig::new(&c);
        let mut s = Scene::new(&c, &r, View::Chase, sr);
        s.tails().for_each(|t| t.harden(sr));
        let mut b = Bus::default();
        (0..(0.012 * sr) as usize)
            .map(|i| {
                b.gas.tip[tip] = if i == 0 { 1.0 } else { 0.0 };
                s.step(&b)[EXHAUST].map(|x| x as f64)
            })
            .collect()
    }

    /// Mean level of a third octave, dB, right ear.
    fn third(y: &[[f64; 2]], q: f64, sr: f64) -> f64 {
        let e: f64 = (0..24)
            .map(|k| {
                let w = 2.0 * std::f64::consts::PI * q * 2f64.powf((k as f64 - 11.5) / 72.0) / sr;
                let (c, s) = y.iter().enumerate().fold((0.0, 0.0), |a, (n, v)| (a.0 + v[1] * (w * n as f64).cos(), a.1 + v[1] * (w * n as f64).sin()));
                c * c + s * s
            })
            .sum();
        10.0 * (e / 24.0).log10()
    }

    /// Third octaves of the numerical solution itself (dB re 1 Pa at the ear
    /// for 1 Pa at 1 m; printed by tools/v2_tail_fit.py), right ear.
    const SOLUTION: [(&str, usize, [f64; 11]); 3] = [
        ("a3", 0, [-1.5, -2.6, 0.4, -3.7, -6.1, -6.6, -5.5, -8.8, -8.2, -5.0, -3.8]),
        ("audiv8", 0, [-1.8, -0.9, -1.4, -8.8, -8.1, -5.3, -7.8, -9.1, -5.9, -6.4, -10.5]),
        ("audiv8", 1, [-1.5, -2.6, 0.4, -3.7, -6.1, -6.6, -5.5, -8.8, -8.2, -5.0, -3.8]),
    ];

    #[test]
    fn a_tail_sounds_as_the_wave_equation_has_it() {
        let at = [100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0, 1000.0];
        for (car, tip, want) in SOLUTION {
            for sr in [24_000.0, 48_000.0, 96_000.0] {
                let y = click(car, tip, sr);
                // the ear favours its own side (scene.rs), which the solution's
                // bare point does not
                let rig = Rig::new(&Cfg::from_fleet(&testkit::fleet(), car).unwrap());
                let (p, s) = (place(View::Chase, &rig), rig.tips[tip].pos);
                let side = ((s[0] - p.ear[0]) * p.look[1] - (s[1] - p.ear[1]) * p.look[0]) / dist(s, p.ear);
                let own = 20.0 * (1.0 + p.width * side).log10();
                let err: Vec<f64> = at.iter().zip(want).map(|(q, w)| third(&y, *q, sr) - own - w).collect();
                let rms = (err.iter().map(|e| e * e).sum::<f64>() / err.len() as f64).sqrt();
                println!("{car} {tip} {sr}: rms {rms:.1} dB {:?}", err.iter().map(|e| (e * 10.0).round() / 10.0).collect::<Vec<_>>());
                assert!(rms < 2.6, "{car} mouth {tip}: {rms:.1} dB off the solution");
                assert!(err.iter().all(|e| e.abs() < 5.5), "{car} mouth {tip}: {err:?}");
            }
        }
    }

    #[test]
    fn it_is_a_tail_and_not_a_room() {
        // What comes 5-11 ms after the first sound, below 1 kHz and with everything
        // hard: three solved cars have it 9.2-13.0 dB under the first 5 ms.
        let sr = 48_000.0;
        for (car, tip) in [("a3", 0), ("audiv8", 0), ("audiv8", 1), ("aven", 0)] {
            let y = click(car, tip, sr);
            let e = |v: &[f64; 2]| v[0] * v[0] + v[1] * v[1];
            let most = y.iter().map(e).fold(0.0, f64::max);
            let from = y.iter().position(|v| e(v) > 1e-3 * most).unwrap();
            // (Butterworth, fourth order)
            let mut low = [0.5412, 1.3066].map(|q| [v2_base::dsp::Biquad::lowpass(1000.0, q, sr); 2]);
            let y: Vec<[f64; 2]> = y.iter().map(|v| std::array::from_fn(|k| low.iter_mut().fold(v[k] as f32, |x, f| f[k].run(x)) as f64)).collect();
            let part = |a: f64, b: f64| -> f64 { y[from + (a * 1e-3 * sr) as usize..(from + (b * 1e-3 * sr) as usize).min(y.len())].iter().map(e).sum() };
            let late = 10.0 * (part(5.0, 11.0) / part(0.0, 5.0)).log10();
            println!("{car} mouth {tip}: 5-11 ms {late:.1} dB re the first 5");
            assert!((-16.0..-6.5).contains(&late), "{car} mouth {tip}: {late}");
        }
    }

    #[test]
    fn only_a_bumper_makes_a_tail() {
        let f = testkit::fleet();
        for (car, has) in [("a3", true), ("aven", true), ("7", false), ("sf25", false), ("merlin", false), ("pete", false)] {
            let c = Cfg::from_fleet(&f, car).unwrap();
            let r = Rig::new(&c);
            let t = Tail::new(&r, r.tips[0].pos, r.tips[0].radius, [(2.0, 0.3); 2], 48_000.0);
            assert_eq!(t.is_some(), has, "{car}");
        }
    }
}
