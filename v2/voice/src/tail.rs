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
//! Hz-1.6 kHz are 1.4-1.9 dB rms off the solution; before, with one guessed image
//! under the bumper, 5.3-6.0, and at 500 Hz 14-17 dB too low.  No cfg says what a
//! car's tail looks like, so every road car gets this one.  Held against two
//! solved cars it was not made from, a low wide one and a tall short one, it is
//! 3.1-4.1 off (before: 4.2-7.5), while those cars themselves are 2.4-2.6 from
//! the mean of the three.  A recorded Supra agrees: its order 6 stays within 2-6
//! dB from 400 to 640 Hz, where there used to be a hole of 25.
//! Some returns can be named: 0.26-0.4 m floor and road once more; 0.65 m the
//! near open side of the slit (turned over, as at any open end); 1.3-1.4 m the
//! far edge of the bumper's face (turned over).  Axle and wheels (solved with and
//! without them) come in from 1.2 m on, most of it at 1.8-2.4 m, never over 0.2.
//!
//! No energy is made: a source of given flow beside hard faces works against
//! more pressure below some 150 Hz (the +3 dB of any loudspeaker in a front
//! as wide as a car, 1.7 m: 115 / 1.7 = 67 Hz); nothing is fed back.
//!
//! Nothing for single-seaters, trucks with stacks or aircraft: no bumper there.

use crate::scene::{mouth, one_pole, C_AIR};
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
            (0.03, 0.181), (0.26, 0.159), (0.40, 0.343), (0.65, -0.357), (1.03, 0.315), (1.38, -0.425), (1.50, 0.182),
            (2.02, -0.167), (2.55, -0.206), (2.85, -0.247), (2.96, 0.112), (3.23, 0.108), (3.51, -0.131), (3.73, 0.129),
        ],
        [
            (0.03, 0.191), (0.26, 0.156), (0.40, 0.357), (0.65, -0.331), (1.02, 0.278), (1.37, -0.452), (1.49, 0.207),
            (1.77, 0.154), (2.06, -0.141), (2.58, -0.143), (2.86, -0.260), (3.30, 0.113), (3.53, -0.103), (3.80, 0.174),
        ],
    ],
    [
        [
            (0.03, 0.183), (0.42, 0.318), (0.60, -0.407), (0.77, 0.266), (0.97, 0.257), (1.11, 0.277), (1.28, -0.505),
            (1.52, 0.315), (1.76, -0.198), (1.96, -0.237), (2.21, -0.289), (3.00, 0.192), (3.34, -0.091), (3.56, 0.100),
        ],
        [
            (0.04, 0.204), (0.42, 0.321), (0.60, -0.410), (0.77, 0.282), (0.97, 0.267), (1.10, 0.232), (1.28, -0.506),
            (1.50, 0.385), (1.77, -0.189), (1.95, -0.309), (2.18, -0.202), (2.72, 0.129), (2.96, 0.181), (3.71, -0.098),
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
/// Estimate, 0.4-0.8, and in there the recordings chose: with all of it a recorded
/// Aventador is 3-8 dB brighter above 1 kHz than ours, with half 0-4 (rms over six
/// octaves 4.5 -> 3.0 dB; without a tail 4.9).
const KEEPS: f64 = 0.5;

pub struct Tail {
    /// the mouth to the side: less of a beam's top than straight behind it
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
        Some(Tail { shape: Shape::fit(|f| mouth(f, radius, 0.0), sr), lp: 0.0, a: one_pole(ROUGH_HZ, sr), back })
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
    use crate::scene::{Scene, EXHAUST};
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
        ("a3", 0, [-1.1, -3.3, -2.5, -2.5, -5.3, -5.8, -5.8, -6.6, -9.2, -6.9, -6.2]),
        ("audiv8", 0, [-1.2, -1.3, -5.6, -7.4, -4.4, -7.8, -6.1, -5.8, -7.9, -5.6, -7.3]),
        ("audiv8", 1, [-1.1, -3.3, -2.5, -2.5, -5.3, -5.8, -5.8, -6.6, -9.2, -6.9, -6.2]),
    ];

    #[test]
    fn a_tail_sounds_as_the_wave_equation_has_it() {
        let at = [100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0, 1000.0];
        for (car, tip, want) in SOLUTION {
            for sr in [24_000.0, 48_000.0, 96_000.0] {
                let y = click(car, tip, sr);
                // the ear favours its own side (scene.rs, width 0.45), which
                // the solution's bare point does not: -1.1 dB for the far mouth
                let x = if tip == 0 && car == "audiv8" { -0.9 } else { 0.1 };
                let own = 20.0 * (1.0 + 0.45 * x / (3.05f64.powi(2) + 1.17f64.powi(2) + x * x).sqrt()).log10();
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
        let sr = 48_000.0;
        for car in ["a3", "aven"] {
            let y = click(car, 0, sr);
            let e: Vec<f64> = y.iter().map(|v| v[0] * v[0] + v[1] * v[1]).collect();
            let from = e.iter().position(|v| *v > 1e-3 * e.iter().cloned().fold(0.0, f64::max)).unwrap();
            let part = |a: f64, b: f64| -> f64 { e[from + (a * 1e-3 * sr) as usize..(from + (b * 1e-3 * sr) as usize).min(e.len())].iter().sum() };
            let late = 10.0 * (part(5.0, 11.0) / part(0.0, 5.0)).log10();
            println!("{car}: 5-11 ms {late:.1} dB re the first 5");
            // the solution: -7 to -10 with everything hard
            assert!((-20.0..-7.0).contains(&late), "{late}");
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
