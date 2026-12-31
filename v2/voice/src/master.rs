//! From pascal to a loudspeaker.
//!
//! Inside an Aventador there are 36 dB(A) between idle and full throttle, at a
//! road car's tail 25-40.  A room with a computer in it has 35-40 dB(A) of its
//! own, loudspeakers play an engine at some 70-75 without annoying anybody, and
//! an idle that is to be heard with its detail has to stand 15 over the room:
//! about 18 dB are there for what is 36 on the road.  Half (range 0.4-0.6) of
//! every physical difference between ENGINE SPEEDS is kept.
//!
//! A compressor would do it by turning the volume up and down with the sound,
//! which is audible as breathing and takes away the very thing that tells load
//! from lift.  So the gain here never looks at the sound that is playing.  It
//! depends on the engine speed alone, along a curve fixed when the car is
//! loaded:
//!
//!   * the car is run silently: idle, and full load gliding through the lower,
//!     middle and upper third of its range, and its loudness at each place of
//!     listening noted;
//!   * the loudest moment of the three is put at a fixed playback level, a little
//!     higher for a loud car than for a quiet one;
//!   * everything else lands half a dB lower for each dB it is physically lower,
//!     idle at least 15 and at most 20 (still audible).
//!
//! At any one speed, load and lift therefore differ by exactly what the
//! physics makes of it.  A safety trim learns, slowly and for good, if a car
//! still runs over the ceiling (a boost calibration that came out higher than
//! the silent run's); a soft clip catches what is left.

use crate::scene::{Ears, LAYERS};
use crate::{Core, View};
use v2_base::dsp::Biquad;
use v2_base::{Cfg, Drive, Rig};

/// K-weighted level of one ear at the loudest moment of full load, dB re full
/// scale: with both ears -10.5 LUFS there and about -13 on the average of full
/// load, where music sits (the crest of an engine, 9-13 dB, allows no more)
const FULL_DBFS: f64 = -13.5;
/// share of a physical difference between engine speeds that stays
const KEEP: f64 = 0.5;
/// idle under full load as played, whatever the share says
const IDLE_UNDER: (f64, f64) = (15.0, 20.0);
/// where full load is listened to, share of the redline, and how far the speed
/// glides each way meanwhile: one resonance hit or missed does not set the level
const LISTEN: [f64; 3] = [0.35, 0.65, 0.88];
const GLIDE: f64 = 0.12;
/// highest peak full load may reach before the trim
const PEAK: f64 = 0.7;
const POINTS: usize = 64;

/// Loudness at one operating point and place: K-weighted level of its loudest
/// tenth of a second (dB re 1 Pa) and the unweighted peak (Pa).
#[derive(Clone, Copy, Debug, Default)]
pub struct Loud {
    pub db: f64,
    pub peak: f64,
}

/// The silent run's result: [idle, 35 %, 65 %, 88 %][view].
#[derive(Clone, Debug)]
pub struct Calibration {
    pub rpm: [f64; 4],
    pub loud: [[Loud; 3]; 4],
}

/// BS.1770's weighting, for one channel: its two filters, from the analogue
/// figures behind the standard's 48 kHz coefficients, so at any rate.
pub struct KWeight {
    shelf: Biquad,
    hp: Biquad,
}

impl KWeight {
    pub fn new(sr: f64) -> KWeight {
        let k = (std::f64::consts::PI * 1681.974 / sr).tan();
        let (vh, vb, q) = (10f64.powf(3.999_84 / 20.0), 10f64.powf(3.999_84 / 20.0 * 0.499_667), 0.707_175);
        let a0 = 1.0 + k / q + k * k;
        let mut shelf = Biquad::default();
        shelf.b = [(vh + vb * k / q + k * k) / a0, 2.0 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0].map(|x| x as f32);
        shelf.a = [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0].map(|x| x as f32);
        KWeight { shelf, hp: Biquad::highpass(38.135, 0.5003, sr) }
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        self.hp.run(self.shelf.run(x))
    }
}

/// One operating point, heard from every place, while the speed glides from
/// `rpm.0` to `rpm.1`.
pub fn measure(cfg: &Cfg, rig: &Rig, sr: f64, rpm: (f64, f64), pedal: f64, settle: f64, listen: f64) -> [Loud; 3] {
    let _quiet = crate::NoDenormals::new();
    let mut core = Core::new(cfg, rig, sr);
    let mut ear = crate::listener::Listener::new(cfg, rig, sr);
    let gear = if pedal > 0.0 { cfg.gear_ratios.len().min(3) } else { 0 };
    let speed = if gear > 0 {
        rpm.0 * std::f64::consts::PI / 30.0 / (cfg.gear_ratios[gear - 1] * cfg.final_drive) * cfg.wheel_radius
    } else {
        0.0
    };
    let mut d = Drive { rpm: rpm.0 as f32, pedal: pedal as f32, gear: gear as i32, speed: speed as f32, ..Drive::default() };
    let mut k: [[KWeight; 2]; 3] = std::array::from_fn(|_| std::array::from_fn(|_| KWeight::new(sr)));
    let mut sum = [0.0f64; 3];
    let mut most = [0.0f64; 3];
    let mut peak = [0.0f64; 3];
    let (a, b) = ((settle * sr) as usize, (listen * sr) as usize);
    let warm = (0.15 * sr) as usize;
    let moment = (0.1 * sr) as usize;
    for n in 0..a + b {
        if n > a {
            d.rpm = (rpm.0 + (rpm.1 - rpm.0) * (n - a) as f64 / b as f64) as f32;
        }
        core.step(d);
        if n + warm < a {
            continue;
        }
        let o = ear.everywhere(&core.bus);
        for v in 0..3 {
            for e in 0..2 {
                let x: f32 = o[v].iter().map(|l| l[e]).sum();
                let y = k[v][e].run(x) as f64;
                if n >= a {
                    sum[v] += 0.5 * y * y;
                    peak[v] = peak[v].max(x.abs() as f64);
                }
            }
        }
        if n >= a && (n - a) % moment == moment - 1 {
            for v in 0..3 {
                most[v] = most[v].max(sum[v]);
                sum[v] = 0.0;
            }
        }
    }
    std::array::from_fn(|v| Loud { db: 10.0 * (most[v] / moment as f64).max(1e-30).log10(), peak: peak[v] })
}

impl Calibration {
    pub fn run(cfg: &Cfg, rig: &Rig, sr: f64) -> Calibration {
        let top = cfg.redline_rpm;
        let rpm = [cfg.idle_rpm, LISTEN[0] * top, LISTEN[1] * top, LISTEN[2] * top];
        // a turbo needs its time to come up
        let settle = if cfg.is_turbo() { 2.2 } else { 0.7 };
        let mut loud = [[Loud::default(); 3]; 4];
        // four cars at once; each run is its own, so the result does not
        // depend on who finishes first
        std::thread::scope(|s| {
            let jobs: Vec<_> = (0..4)
                .map(|i| {
                    s.spawn(move || {
                        if i == 0 {
                            return measure(cfg, rig, sr, (rpm[0], rpm[0]), 0.0, 0.7, 0.6);
                        }
                        let glide = (rpm[i] - GLIDE * top, rpm[i] + GLIDE * top);
                        measure(cfg, rig, sr, glide, 1.0, settle, 0.5)
                    })
                })
                .collect();
            for (i, j) in jobs.into_iter().enumerate() {
                if let Ok(l) = j.join() {
                    loud[i] = l;
                }
            }
        });
        Calibration { rpm, loud }
    }

    /// As one row of 28 numbers, to be kept beside the cfg: the speeds, then
    /// loudness and peak, point by point, view by view.
    pub fn row(&self) -> Vec<f64> {
        self.rpm.iter().copied().chain(self.loud.iter().flatten().flat_map(|l| [l.db, l.peak])).collect()
    }
    pub fn from_row(r: &[f64]) -> Option<Calibration> {
        if r.len() != 28 || r.iter().any(|x| !x.is_finite()) {
            return None;
        }
        Some(Calibration {
            rpm: std::array::from_fn(|i| r[i]),
            loud: std::array::from_fn(|i| std::array::from_fn(|v| Loud { db: r[4 + 6 * i + 2 * v], peak: r[5 + 6 * i + 2 * v] })),
        })
    }

    /// Playback gain (dB re 1 Pa = full scale) at the four points for a view.
    pub fn gains(&self, view: usize) -> [f64; 4] {
        let l: [Loud; 4] = std::array::from_fn(|i| self.loud[i][view]);
        // nothing there, or nonsense: 1 Pa plays at -26 dBFS
        if l[1..].iter().any(|x| !x.db.is_finite() || !x.peak.is_finite() || x.db < -60.0) {
            return [-26.0; 4];
        }
        let top = l[1..].iter().fold(f64::MIN, |m, x| m.max(x.db));
        let full = FULL_DBFS + (0.12 * (top + 94.0 - 112.0)).clamp(-2.0, 2.0);
        let mut g = [0.0; 4];
        for i in 0..4 {
            let mut under = KEEP * (top - l[i].db);
            if i == 0 {
                under = if l[0].db.is_finite() { under.clamp(IDLE_UNDER.0, IDLE_UNDER.1) } else { IDLE_UNDER.0 };
            }
            g[i] = full - under - l[i].db;
        }
        // the top must fit under the ceiling; the rest moves with it, so that
        // the differences stay.  (An idle that coughs must not turn full load
        // down: it is held under the ceiling by itself.)
        let above = |i: usize, g: f64| g + 20.0 * (l[i].peak.max(1e-9) / PEAK).log10();
        let over = (1..4).map(|i| above(i, g[i])).fold(0.0, f64::max);
        g[0] -= (above(0, g[0]) - over).max(0.0);
        g.map(|x| x - over)
    }
}

pub struct Master {
    /// dB against rpm, per view; index = rpm / step
    curve: [[f32; POINTS]; 3],
    step: f64,
    gain_db: [f32; 3],
    glide: f32,
    /// the learned trim, dB (<= 0)
    trim: f32,
    learn: f32,
    forget: f32,
    hp: [[Biquad; 2]; LAYERS],
    rest: Biquad,
    pub layer: [f32; LAYERS],
    layer_now: [f32; LAYERS],
    pub volume: f32,
    volume_now: f32,
    /// 0 / 1: silent / playing
    pub open: bool,
    door: f32,
    door_step: f32,
    first: bool,
    /// plays pascals as they are: no trim, no ceiling
    flat: bool,
}

impl Master {
    pub fn flat(cfg: &Cfg, sr: f64) -> Master {
        let mut m = Master::new(cfg, None, sr);
        m.curve = [[0.0; POINTS]; 3];
        m.flat = true;
        m
    }
    pub fn new(cfg: &Cfg, cal: Option<&Calibration>, sr: f64) -> Master {
        let step = 1.3 * cfg.redline_rpm / (POINTS - 1) as f64;
        let curve = std::array::from_fn(|v| {
            let g = cal.map(|c| c.gains(v)).unwrap_or([-26.0; 4]);
            let at = cal.map(|c| c.rpm).unwrap_or([1.0, 2.0, 3.0, 4.0]);
            std::array::from_fn(|i| {
                let r = i as f64 * step;
                let j = (0..3).rev().find(|j| r >= at[*j]);
                let y = match j {
                    None => g[0],
                    Some(_) if r >= at[3] => g[3],
                    Some(j) => {
                        let u = (r - at[j]) / (at[j + 1] - at[j]).max(1.0);
                        g[j] + (g[j + 1] - g[j]) * u
                    }
                };
                y as f32
            })
        });
        // under the hearing range there is only cone travel: the lowest half
        // order that matters (a V8 idling at 700) is kept
        let hp = Biquad::highpass(18.0, std::f64::consts::FRAC_1_SQRT_2, sr);
        let tau = |t: f64| (1.0 - (-1.0 / (t * sr)).exp()) as f32;
        Master {
            curve,
            step,
            gain_db: [-26.0; 3],
            glide: tau(0.08),
            trim: 0.0,
            learn: (60.0 / sr) as f32,
            forget: tau(120.0),
            hp: [[hp; 2]; LAYERS],
            rest: hp,
            layer: [1.0; LAYERS],
            layer_now: [1.0; LAYERS],
            volume: 1.0,
            volume_now: 1.0,
            open: true,
            door: 0.0,
            door_step: (1.0 / (0.05 * sr)) as f32,
            first: true,
            flat: false,
        }
    }

    /// Playback gains for a view and for the one being left, this sample.
    #[inline]
    pub fn gains(&mut self, rpm: f64, view: View, from: View) -> (f32, f32) {
        let x = (rpm / self.step).clamp(0.0, (POINTS - 1) as f64 - 1e-6);
        let i = x as usize;
        let u = (x - i as f64) as f32;
        let a = if self.first { 1.0 } else { self.glide };
        self.first = false;
        for v in 0..3 {
            let c = &self.curve[v];
            self.gain_db[v] += a * (c[i] + (c[i + 1] - c[i]) * u - self.gain_db[v]);
        }
        let lin = |v: View| ((self.gain_db[v as usize] + self.trim) * 0.115_129_25).exp();
        let g = lin(view);
        (g, if from == view { g } else { lin(from) })
    }

    /// Scaled layers in, playback samples out (and the layers as played).
    #[inline]
    pub fn play(&mut self, x: Ears) -> ([f32; 2], Ears) {
        let goal = if self.open { 1.0 } else { 0.0 };
        self.door += (goal - self.door).clamp(-self.door_step, self.door_step);
        self.volume_now += self.glide * (self.volume - self.volume_now);
        // raised cosine without the cosine
        let door = self.door * self.door * (3.0 - 2.0 * self.door) * self.volume_now;
        let mut mix = [0.0f32; 2];
        let mut parts = x;
        for l in 0..LAYERS {
            self.layer_now[l] += self.glide * (self.layer[l] - self.layer_now[l]);
            for e in 0..2 {
                let y = self.hp[l][e].run(x[l][e]) * self.layer_now[l];
                parts[l][e] = y * door;
                mix[e] += y;
            }
        }
        if self.flat {
            return (mix.map(|m| m * door), parts);
        }
        // the trim answers to the car, not to the listener's volume knob
        let top = mix[0].abs().max(mix[1].abs());
        if top > 0.95 {
            // some 60 dB a second for as long as a peak stands over the
            // ceiling: a handful of firings, then it is learnt
            self.trim -= self.learn * (top / 0.95 - 1.0).min(1.0);
            self.trim = self.trim.max(-24.0);
        } else {
            self.trim -= self.forget * self.trim;
        }
        (mix.map(|m| ceiling(m * door)), parts)
    }

    pub fn rest(&mut self) {
        self.hp = [[self.rest; 2]; LAYERS];
        self.first = true;
        self.door = 0.0;
    }
    /// 0..1: how open the output is
    pub fn level(&self) -> f32 {
        self.door
    }
    pub fn trim_db(&self) -> f32 {
        self.trim
    }
    /// Playback gain now, dB (1 Pa -> full scale).
    pub fn gain_db(&self, view: View) -> f32 {
        self.gain_db[view as usize] + self.trim
    }
}

/// Untouched to 0.8, never past 1.
#[inline]
pub fn ceiling(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.8 {
        x
    } else {
        (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh()).copysign(x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cal(idle: f64, a: f64, b: f64, c: f64) -> Calibration {
        let l = |db: f64| [Loud { db: db - 94.0, peak: 10f64.powf((db - 94.0 + 12.0) / 20.0) }; 3];
        Calibration { rpm: [900.0, 3000.0, 5500.0, 8200.0], loud: [l(idle), l(a), l(b), l(c)] }
    }

    #[test]
    fn idle_is_heard_and_the_top_has_room() {
        for (i, a, b, c) in [(62.0, 88.0, 94.0, 100.0), (80.0, 108.0, 116.0, 124.0), (70.0, 80.0, 86.0, 90.0)] {
            let k = cal(i, a, b, c);
            let g = k.gains(0);
            let out = [i, a, b, c].iter().zip(g).map(|(l, g)| l - 94.0 + g).collect::<Vec<_>>();
            assert!((-20.0..=-11.4).contains(&out[3]), "{out:?}");
            assert!((14.9..20.1).contains(&(out[3] - out[0])), "{out:?}");
            assert!(out[0] <= out[1] && out[1] <= out[2] && out[2] <= out[3], "{out:?}");
            // half of a difference is left
            assert!((out[3] - out[1] - KEEP * (c - a)).abs() < 1e-6, "{out:?}");
        }
        // a car that booms in the middle is not turned up beyond its top
        let g = cal(60.0, 96.0, 100.0, 92.0).gains(0);
        assert!(100.0 - 94.0 + g[2] <= -11.4 && 92.0 - 94.0 + g[3] < 100.0 - 94.0 + g[2]);
    }

    #[test]
    fn weighting_is_bs1770() {
        let sr = 48_000.0;
        // published: 0 dB near 1 kHz (+0.7 - 0.0), +4 dB at 10 kHz, -13.4 at 20..
        for (f, want, tol) in [(997.0, 0.69, 0.1), (10_000.0, 4.0, 0.2), (100.0, -1.1, 0.2), (25.0, -10.3, 1.0)] {
            let mut k = KWeight::new(sr);
            let mut e = 0.0;
            for n in 0..96_000 {
                let y = k.run((2.0 * std::f64::consts::PI * f * n as f64 / sr).sin() as f32) as f64;
                if n >= 48_000 {
                    e += y * y;
                }
            }
            let db = 10.0 * (2.0 * e / 48_000.0).log10();
            assert!((db - want).abs() < tol, "{f}: {db:.2}");
        }
    }

    #[test]
    fn the_ceiling_is_a_ceiling() {
        assert_eq!(ceiling(0.5), 0.5);
        assert!(ceiling(40.0) <= 1.0 && ceiling(-40.0) >= -1.0);
        assert!(ceiling(0.95) > ceiling(0.9));
    }
}
