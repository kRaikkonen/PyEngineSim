//! From the machine to the open air through the filter.
//!
//! Two kinds of sound come up the inlet: flow that changes (a monopole at the
//! mouth: p = dm/dt / 4 pi r) and the wheel's own noise.  An airbox is a
//! Helmholtz low-pass in front of the first and a wall in front of the second;
//! a cone filter on a short pipe lets nearly everything out and rings in its
//! quarter wave.

use crate::maths::C0;
use v2_base::dsp::{Biquad, Pole};
use v2_base::{Body, Cfg, Rig};

pub struct InletPath {
    pod: bool,
    low: Biquad,
    ring: Biquad,
    /// pressure share that gets past the box at mid and high frequency
    leak: f32,
    paper: Pole,
}

impl InletPath {
    pub fn new(c: &Cfg, rig: &Rig, sr: f64) -> InletPath {
        let pod = c.intake_filter == "pod";
        let race = (c.straight_cut && !c.has_cat) || rig.body == Body::Formula;
        // box volume ~3.5 displacements, at least 5 l; snorkel ~70 mm x 0.4 m,
        // growing with the engine
        let litres = (rig.swept_total() * 1e3).max(0.8);
        let vol = (3.5 * litres).max(5.0) * 1e-3;
        let snorkel = 3.8e-3 * (litres / 2.0).powf(0.8);
        let f0 = C0 / (2.0 * std::f64::consts::PI) * (snorkel / (vol * 0.45)).sqrt();
        // insertion loss of box + duct above its resonance: 18-25 dB on a road
        // car (18: see `rotor_voice::W_CASING`), ~12 dB for a race airbox (a duct
        // with a filter in it)
        let leak = if pod {
            0.55
        } else if race {
            0.25
        } else {
            0.126
        };
        let pipe = if c.pod_pipe_m > 0.0 { c.pod_pipe_m } else { 0.25 };
        InletPath {
            pod,
            low: Biquad::lowpass(if race { 1.6 * f0 } else { f0 }, 0.9, sr),
            ring: Biquad::bandpass(C0 / (4.0 * (pipe + 0.05)), 2.5, sr),
            leak,
            // filter medium: a gentle loss above ~5 kHz
            paper: Pole::hz(5000.0, sr),
        }
    }

    /// `mono`: mass-flow monopole at the mouth (Pa at 1 m); `wheel`: noise as
    /// it would radiate from the bare inlet (Pa at 1 m).
    #[inline]
    pub fn run(&mut self, mono: f32, wheel: f32) -> f32 {
        let w = self.paper.lp(wheel) * self.leak;
        if self.pod {
            mono + 1.2 * self.ring.run(mono) + w
        } else {
            self.low.run(mono) + self.leak * mono + w
        }
    }
}
