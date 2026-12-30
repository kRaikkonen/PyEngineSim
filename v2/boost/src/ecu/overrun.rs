//! Closed throttle above idle: when fuel stops, when it returns, and the
//! stray cycles in between that crackle in the exhaust.

use super::character::{Character, Crackle};
use crate::maths::*;
use v2_base::dsp::Rng;

pub struct Overrun {
    cut_in: f64,
    resume: f64,
    enabled: bool,
    /// time since the pedal was let go (s)
    pub closed_for: f64,
    /// share of the cylinders without fuel, 0..1
    pub cut: f64,
    active: bool,
    delay: f64,
    /// how hot and loaded the exhaust was just now, 0..1
    heat: f64,
    /// crackle: strength left, and time since the lift
    pops: Option<Pops>,
    kind: Crackle,
    strength: f64,
    anti_lag: bool,
    dt: f64,
}

struct Pops {
    energy: f64,
    t: f64,
    /// chance that the next firing follows the one before: they come in knots
    knot: f64,
}

/// What a stray cycle is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stray {
    /// lit 20-40 deg after TDC: still burning when the exhaust valve opens
    Late { adv: f64, fuel: f64 },
    /// not lit at all: the mixture goes out as it came in
    Unlit { fuel: f64 },
}

impl Overrun {
    pub fn new(ch: &Character, idle: f64, redline: f64, sr: f64) -> Overrun {
        // fuel off from 1.5 x idle, back at 1.25; race engines that idle at
        // thousands sooner
        let above = (0.5 * idle).clamp(300.0, 900.0).min(0.5 * redline);
        Overrun {
            cut_in: idle + above,
            resume: idle + 0.5 * above,
            enabled: ch.overrun_cut,
            closed_for: 0.0,
            cut: 0.0,
            active: false,
            delay: if ch.race { 0.06 } else { 0.25 },
            heat: 0.0,
            pops: None,
            kind: ch.crackle,
            strength: ch.crackle_strength,
            anti_lag: ch.anti_lag,
            dt: 1.0 / sr,
        }
    }

    /// `x` rpm re redline, `load` charge re ambient.
    #[inline]
    pub fn step(&mut self, rpm: f64, pedal: f64, x: f64, load: f64) {
        let closed = pedal < 0.02;
        if closed && self.closed_for == 0.0 && x > 0.3 && self.heat > 0.15 && self.kind != Crackle::None {
            self.pops = Some(Pops { energy: self.heat, t: 0.0, knot: 0.0 });
        }
        self.closed_for = if closed { self.closed_for + self.dt } else { 0.0 };
        if !closed {
            self.pops = None;
        }
        if let Some(p) = &mut self.pops {
            p.t += self.dt;
            if p.t > 6.0 || x < 0.22 {
                self.pops = None;
            }
        }
        let now = (load.min(1.6) * x).clamp(0.0, 1.0);
        self.heat += (now - self.heat) * self.dt / if now > self.heat { 0.5 } else { 0.7 };

        if !closed || rpm < self.resume {
            self.active = false;
        } else if self.enabled && self.closed_for > self.delay && rpm > self.cut_in {
            self.active = true;
        }
        // cylinder by cylinder in 0.12 s; back in 0.10 s, or 0.03 s when the
        // driver asks for torque
        let rate = if self.active { 1.0 / 0.12 } else if closed { -1.0 / 0.10 } else { -1.0 / 0.03 };
        self.cut = (self.cut + rate * self.dt).clamp(0.0, 1.0);
    }

    /// Torque is being faded out or in: 1 = spark fully drawn back.
    pub fn easing(&self) -> f64 {
        let leaving = if self.enabled && self.closed_for > 0.0 && !self.active { (self.closed_for / self.delay).min(1.0) } else { 0.0 };
        (0.6 * leaving).max(4.0 * self.cut * (1.0 - self.cut))
    }

    /// Anti-lag: fuel and air kept flowing for a few seconds after a lift.
    pub fn anti_lag_active(&self, x: f64) -> bool {
        self.anti_lag && self.closed_for > 0.03 && self.closed_for < 5.0 && x > 0.35
    }

    /// Extra air the calibration admits so that a stray cycle has something
    /// to burn (plate opening).
    pub fn extra_air(&self, x: f64) -> f64 {
        if self.anti_lag_active(x) {
            // ALS holds the plate 12-20 deg open: ~0.12 of its area
            return 0.12;
        }
        match (&self.pops, self.kind) {
            (Some(p), Crackle::Calibrated) => 0.045 * self.strength * pow(0.5, p.t / (0.693 * self.tau())),
            _ => 0.0,
        }
    }

    fn tau(&self) -> f64 {
        0.40 + 0.35 * self.strength
    }

    /// Asked once per firing, `dt` after the last one.
    pub fn stray(&mut self, dt: f64, x: f64, rng: &mut Rng) -> Option<Stray> {
        if self.anti_lag_active(x) {
            // every cycle is fired far too late, one in five not at all
            return Some(if rng.uniform() < 0.2 {
                Stray::Unlit { fuel: 0.6 + 0.4 * rng.uniform() }
            } else {
                Stray::Late { adv: -24.0 - 12.0 * rng.uniform(), fuel: 0.7 + 0.3 * rng.uniform() }
            });
        }
        let tau = self.tau();
        let p = self.pops.as_mut()?;
        if p.t < 0.05 {
            return None;
        }
        // 22 a second at full strength and heat, dying away; a carburettor
        // goes on at a tenth of that as long as the plate is shut
        let left = (-p.t / tau).exp();
        let left = if self.kind == Crackle::Carburettor { left.max(0.10) } else { left };
        let rate = 22.0 * self.strength * p.energy * left * smooth(0.22, 0.45, x);
        let hit = rng.uniform() < rate * dt || rng.uniform() < p.knot;
        p.knot = if hit { 0.35 * left * self.strength.sqrt() } else { p.knot * 0.4 };
        if !hit {
            return None;
        }
        // 0.2-0.6 of a closed plate's charge: some 100-300 J a cylinder
        let fuel = 0.2 + 0.4 * rng.uniform();
        let late = match self.kind {
            Crackle::Calibrated => 0.65,
            _ => 0.0,
        };
        Some(if rng.uniform() < late {
            Stray::Late { adv: -20.0 - 18.0 * rng.uniform(), fuel }
        } else {
            Stray::Unlit { fuel }
        })
    }
}
