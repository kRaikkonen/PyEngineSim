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
//! physics makes of it.  Single firings that stand over the ceiling are met by a
//! limiter that sees them 3 ms ahead and forgets them within a tenth of a second:
//! nothing that was loud a while ago makes the car quieter now.
//!
//! A car that has been worked on is run silently too, and held against itself as
//! it was built: of what it got louder, a good part is heard, less and less of it
//! the louder it gets; of what it got quieter, half.  A straight pipe is
//! therefore louder than the silencer it replaced at every speed, idle included.

use crate::scene::{Ears, LAYERS};
use crate::tone::{balance, Balance, Desk, Shares, Tone, BANDS};
use crate::{Core, View};
use v2_base::dsp::Biquad;
use v2_base::{Cfg, Drive, Rig};

/// K-weighted level of one ear at the loudest moment of full load, dB re full
/// scale: with both ears -11.5 LUFS there and about -14 on the average of full
/// load, where music sits; the decibel under it is room for a louder exhaust
const FULL_DBFS: f64 = -14.5;
/// share of a physical difference between engine speeds that stays
const KEEP: f64 = 0.5;
/// idle under full load as played, whatever the share says
const IDLE_UNDER: (f64, f64) = (15.0, 20.0);
/// where full load is listened to, share of the redline, and how far the speed
/// glides each way meanwhile: one resonance hit or missed does not set the level
pub const LISTEN: [f64; 3] = [0.35, 0.65, 0.88];
const GLIDE: f64 = 0.12;
/// highest peak full load may reach before the limiter: it has 1.5 dB to do at
/// the single highest firing of a stock car
const PEAK: f64 = 1.1;
/// the same for a car that was made louder: 5 dB
const PEAK_MOD: f64 = 1.65;
/// A worked-on car is played louder than stock by MORE.0 (1 - exp(-x / MORE.1))
/// for x dB that it is: 2.6 for 4, 4.5 for 8, 5.9 for 12; quieter by half of
/// it, LESS at most.
const MORE: (f64, f64) = (9.0, 12.0);
const LESS: f64 = 6.0;
/// The limiter: where it holds, how far it looks ahead (s), how long it takes to
/// let go (s).
const HOLD_AT: f32 = 0.92;
const AHEAD: f64 = 0.003;
const LET_GO: f64 = 0.08;
const POINTS: usize = 64;
/// numbers in a calibration row: 4 speeds, [tone][point][view] x 2, [view][octave]
pub const ROW: usize = 52 + 3 * BANDS;

/// Loudness at one operating point and place: K-weighted level of its loudest
/// tenth of a second (dB re 1 Pa) and the unweighted peak (Pa).
#[derive(Clone, Copy, Debug, Default)]
pub struct Loud {
    pub db: f64,
    pub peak: f64,
}

/// The silent run's result: [as it is, with the desk's tone][idle, 35 %, 65 %,
/// 88 %][view], and the car's own balance on that desk.
#[derive(Clone, Debug)]
pub struct Calibration {
    pub rpm: [f64; 4],
    pub loud: [[[Loud; 3]; 4]; 2],
    pub own: Balance,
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

/// What is heard at one operating point, from every place.
pub struct Take {
    x: Vec<[[f32; 2]; 3]>,
    /// samples before the part that counts
    lead: usize,
    sr: f64,
    desk: Desk,
}

/// One operating point, while the speed glides from `rpm.0` to `rpm.1`.
pub fn listen(cfg: &Cfg, rig: &Rig, sr: f64, rpm: (f64, f64), pedal: f64, settle: f64, listen: f64) -> Take {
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
    let (a, b) = ((settle * sr) as usize, (listen * sr) as usize);
    let warm = ((0.15 * sr) as usize).min(a);
    let mut x = Vec::with_capacity(warm + b);
    for n in 0..a + b {
        if n > a {
            d.rpm = (rpm.0 + (rpm.1 - rpm.0) * (n - a) as f64 / b as f64) as f32;
        }
        core.step(d);
        if n + warm >= a {
            x.push(ear.everywhere(&core.bus).map(|o| std::array::from_fn(|e| o.iter().map(|l| l[e]).sum())));
        }
    }
    Take { x, lead: warm, sr, desk: Desk::new(cfg, rig) }
}

impl Take {
    /// As it is, and through a desk with the car's balance `own`.
    pub fn loud(&self, own: &Balance) -> [[Loud; 3]; 2] {
        let moment = (0.1 * self.sr) as usize;
        let one = |v: usize, desk: bool| {
            let mut tone = Tone::<2>::new(&self.desk, *own, self.sr);
            tone.aim(if desk { 1.0 } else { 0.0 }, crate::VIEWS[v]);
            let mut k: [KWeight; 2] = std::array::from_fn(|_| KWeight::new(self.sr));
            let (mut sum, mut most, mut peak) = (0.0f64, 0.0f64, 0.0f64);
            for (n, x) in self.x.iter().enumerate() {
                let x = tone.run(x[v]);
                for e in 0..2 {
                    let y = k[e].run(x[e]) as f64;
                    if n >= self.lead {
                        sum += 0.5 * y * y;
                        peak = peak.max(x[e].abs() as f64);
                    }
                }
                if n >= self.lead && (n - self.lead) % moment == moment - 1 {
                    most = most.max(sum);
                    sum = 0.0;
                }
            }
            Loud { db: 10.0 * (most / moment as f64).max(1e-30).log10(), peak }
        };
        std::array::from_fn(|t| std::array::from_fn(|v| one(v, t == 1)))
    }
    /// Share of each octave on a desk that knows nothing of the car.
    pub fn shares(&self, v: usize) -> [f64; BANDS] {
        let mut tone = Tone::<2>::new(&self.desk, Balance::default(), self.sr);
        tone.aim(1.0, crate::VIEWS[v]);
        let mut s = Shares::new(self.sr);
        for (n, x) in self.x.iter().enumerate() {
            s.run(tone.run(x[v]), n >= self.lead);
        }
        s.read()
    }
}

/// Jobs side by side where there are threads; each is its own, so the result does
/// not depend on who finishes first.
fn abreast<T: Send, const N: usize>(job: impl Fn(usize) -> T + Sync) -> [T; N] {
    #[cfg(target_arch = "wasm32")]
    return std::array::from_fn(job);
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::scope(|s| {
        let job = &job;
        let jobs: [_; N] = std::array::from_fn(|i| s.spawn(move || job(i)));
        jobs.map(|j| j.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
    })
}

impl Calibration {
    /// `like`: the balance to play it with (the car as it was built), or its own.
    pub fn run(cfg: &Cfg, rig: &Rig, sr: f64, like: Option<&Balance>) -> Calibration {
        let top = cfg.redline_rpm;
        let rpm = [cfg.idle_rpm, LISTEN[0] * top, LISTEN[1] * top, LISTEN[2] * top];
        // a turbo needs its time to come up
        let settle = if cfg.is_turbo() { 2.2 } else { 0.7 };
        let takes: [Take; 4] = abreast(|i| {
            if i == 0 {
                return listen(cfg, rig, sr, (rpm[0], rpm[0]), 0.0, 0.7, 0.6);
            }
            let glide = (rpm[i] - GLIDE * top, rpm[i] + GLIDE * top);
            listen(cfg, rig, sr, glide, 1.0, settle, 0.5)
        });
        let own = like.copied().unwrap_or_else(|| {
            // full load only; each third of the range counts alike
            let s: [[[f64; BANDS]; 3]; 3] = abreast(|i| std::array::from_fn(|v| takes[i + 1].shares(v)));
            let desk = Desk::new(cfg, rig);
            std::array::from_fn(|v| balance(&desk, std::array::from_fn(|b| s.iter().map(|s| s[v][b]).sum::<f64>() / 3.0), crate::VIEWS[v]))
        });
        let got: [[[Loud; 3]; 2]; 4] = abreast(|i| takes[i].loud(&own));
        let loud = std::array::from_fn(|t| std::array::from_fn(|i| got[i][t]));
        Calibration { rpm, loud, own }
    }

    /// As one row of `ROW` numbers, to be kept beside the cfg: the speeds;
    /// loudness and peak, point by point, view by view, without and with the tone;
    /// the balance, view by view.
    pub fn row(&self) -> Vec<f64> {
        self.rpm.iter().copied().chain(self.loud.iter().flatten().flatten().flat_map(|l| [l.db, l.peak])).chain(self.own.iter().flatten().copied()).collect()
    }
    pub fn from_row(r: &[f64]) -> Option<Calibration> {
        if r.len() != ROW || r.iter().any(|x| !x.is_finite()) || r[52..].iter().any(|g| g.abs() > 30.0) {
            return None;
        }
        Some(Calibration {
            rpm: std::array::from_fn(|i| r[i]),
            loud: std::array::from_fn(|t| {
                std::array::from_fn(|i| {
                    std::array::from_fn(|v| {
                        let at = 4 + 24 * t + 6 * i + 2 * v;
                        Loud { db: r[at], peak: r[at + 1] }
                    })
                })
            }),
            own: std::array::from_fn(|v| std::array::from_fn(|b| r[52 + BANDS * v + b])),
        })
    }

    /// Playback gain (dB re 1 Pa = full scale) at the four points for a view.
    pub fn gains(&self, tone: usize, view: usize) -> [f64; 4] {
        let l: [Loud; 4] = std::array::from_fn(|i| self.loud[tone][i][view]);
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

    /// The same for this car after work was done on it, `self` being the car as it
    /// was built: half of what each point gained or lost is heard.
    pub fn gains_after(&self, now: &Calibration, tone: usize, view: usize) -> [f64; 4] {
        let (was, is) = (&self.loud[tone], &now.loud[tone]);
        let g = self.gains(tone, view);
        if (0..4).any(|i| !is[i][view].db.is_finite() || !is[i][view].peak.is_finite() || is[i][view].db < -60.0) {
            return g;
        }
        let mut g: [f64; 4] = std::array::from_fn(|i| {
            let more = is[i][view].db - was[i][view].db;
            g[i] - more + if more > 0.0 { MORE.0 * (1.0 - (-more / MORE.1).exp()) } else { (KEEP * more).max(-LESS) }
        });
        let above = |i: usize, g: f64| g + 20.0 * (is[i][view].peak.max(1e-9) / PEAK_MOD).log10();
        // here point by point: one that got much louder does not turn the others down
        for (i, x) in g.iter_mut().enumerate() {
            *x -= above(i, *x).max(0.0);
        }
        g
    }
    /// How much louder (dB) the worked-on car is played under load, from behind.
    pub fn louder(&self, now: &Calibration, tone: usize, view: usize) -> f64 {
        let (a, b) = (self.gains(tone, view), self.gains_after(now, tone, view));
        (1..4).map(|i| b[i] + now.loud[tone][i][view].db - a[i] - self.loud[tone][i][view].db).sum::<f64>() / 3.0
    }
}

/// Turns down ahead of a peak, in a straight line, and lets go slowly.  Leaves
/// everything under `HOLD_AT` alone, to the bit, and is `AHEAD` late.
struct Limiter {
    ring: Vec<Ears>,
    at: usize,
    /// gain the peaks seen so far ask for, and how long the last one still counts
    want: f32,
    stay: usize,
    give: f32,
    /// its running mean over the look-ahead
    past: Vec<f32>,
    sum: f64,
    now: f32,
}

impl Limiter {
    fn new(sr: f64) -> Limiter {
        let n = (AHEAD * sr).round().max(1.0) as usize;
        Limiter { ring: vec![Ears::default(); n], at: 0, want: 1.0, stay: 0, give: (1.0 - (-1.0 / (LET_GO * sr)).exp()) as f32, past: vec![1.0; n], sum: n as f64, now: 1.0 }
    }
    fn rest(&mut self) {
        self.ring.fill(Ears::default());
        self.past.fill(1.0);
        (self.sum, self.want, self.stay, self.now) = (self.past.len() as f64, 1.0, 0, 1.0);
    }
    /// The parts go in and come out; `mix` is their sum now.
    #[inline]
    fn run(&mut self, x: Ears, mix: [f32; 2]) -> Ears {
        let top = mix[0].abs().max(mix[1].abs());
        let ask = if top > HOLD_AT { HOLD_AT / top } else { 1.0 };
        if ask <= self.want {
            (self.want, self.stay) = (ask, self.ring.len());
        } else if self.stay > 0 {
            self.stay -= 1;
        } else {
            // (at least a step that the number can hold, or it would stop short of 1)
            self.want = (self.want + (self.give * (1.0 - self.want)).max(1e-6)).min(1.0);
        }
        self.sum += self.want as f64 - self.past[self.at] as f64;
        self.past[self.at] = self.want;
        let y = std::mem::replace(&mut self.ring[self.at], x);
        self.at = (self.at + 1) % self.ring.len();
        self.now = (self.sum / self.ring.len() as f64) as f32;
        let g = self.now;
        y.map(|l| l.map(|v| v * g))
    }
}

pub struct Master {
    /// dB against rpm, without and with the tone, per view; index = rpm / step
    curve: [[[f32; POINTS]; 3]; 2],
    tone: Tone<{ 2 * LAYERS }>,
    /// 0 as physics has it .. 1 the desk's tone
    pub amount: f32,
    step: f64,
    gain_db: [f32; 3],
    glide: f32,
    limiter: Limiter,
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
        m.curve = [[[0.0; POINTS]; 3]; 2];
        m.flat = true;
        m
    }
    pub fn new(cfg: &Cfg, cal: Option<&Calibration>, sr: f64) -> Master {
        let step = 1.3 * cfg.redline_rpm / (POINTS - 1) as f64;
        let at = cal.map(|c| c.rpm).unwrap_or([1.0, 2.0, 3.0, 4.0]);
        let curve = std::array::from_fn(|t| std::array::from_fn(|v| Master::curve(at, cal.map(|c| c.gains(t, v)).unwrap_or([-26.0; 4]), step)));
        // under the hearing range there is only cone travel: the lowest half
        // order that matters (a V8 idling at 700) is kept
        let hp = Biquad::highpass(18.0, std::f64::consts::FRAC_1_SQRT_2, sr);
        let desk = Desk::new(cfg, &Rig::new(cfg));
        let tau = |t: f64| (1.0 - (-1.0 / (t * sr)).exp()) as f32;
        Master {
            curve,
            tone: Tone::new(&desk, cal.map(|c| c.own).unwrap_or_default(), sr),
            amount: 0.0,
            step,
            gain_db: [-26.0; 3],
            glide: tau(0.08),
            limiter: Limiter::new(sr),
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

    fn curve(at: [f64; 4], g: [f64; 4], step: f64) -> [f32; POINTS] {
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
    }
    /// The car was worked on and has been run silently: play it beside the car it
    /// was.  Glides there.
    pub fn compare(&mut self, was: &Calibration, now: &Calibration) {
        for t in 0..2 {
            for v in 0..3 {
                self.curve[t][v] = Master::curve(was.rpm, was.gains_after(now, t, v), self.step);
            }
        }
    }

    /// Playback gains for a view and for the one being left, this sample.
    #[inline]
    pub fn gains(&mut self, rpm: f64, view: View, from: View) -> (f32, f32) {
        self.tone.aim(if self.flat { 0.0 } else { self.amount as f64 }, view);
        let x = (rpm / self.step).clamp(0.0, (POINTS - 1) as f64 - 1e-6);
        let i = x as usize;
        let u = (x - i as f64) as f32;
        let a = if self.first { 1.0 } else { self.glide };
        self.first = false;
        for v in 0..3 {
            let at = |c: &[f32; POINTS]| c[i] + (c[i + 1] - c[i]) * u;
            let (p, q) = (at(&self.curve[0][v]), at(&self.curve[1][v]));
            self.gain_db[v] += a * (p + (q - p) * self.amount - self.gain_db[v]);
        }
        let lin = |v: View| (self.gain_db[v as usize] * 0.115_129_25).exp();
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
        // part by part, so that the parts still add up to the whole
        let y = self.tone.run(std::array::from_fn(|i| x[i / 2][i % 2]));
        let x: Ears = std::array::from_fn(|l| [y[2 * l], y[2 * l + 1]]);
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
        let parts = self.limiter.run(parts, mix.map(|m| m * door));
        (std::array::from_fn(|e| ceiling(parts.iter().map(|l| l[e]).sum())), parts)
    }

    pub fn rest(&mut self) {
        self.hp = [[self.rest; 2]; LAYERS];
        self.tone.rest();
        self.limiter.rest();
        self.first = true;
        self.door = 0.0;
    }
    /// 0..1: how open the output is
    pub fn level(&self) -> f32 {
        self.door
    }
    /// What the limiter takes off now, dB (<= 0).
    pub fn trim_db(&self) -> f32 {
        20.0 * self.limiter.now.max(1e-6).log10()
    }
    /// Playback gain now, dB (1 Pa -> full scale).
    pub fn gain_db(&self, view: View) -> f32 {
        self.gain_db[view as usize]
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
        Calibration { rpm: [900.0, 3000.0, 5500.0, 8200.0], loud: [[l(idle), l(a), l(b), l(c)]; 2], own: Balance::default() }
    }

    #[test]
    fn idle_is_heard_and_the_top_has_room() {
        for (i, a, b, c) in [(62.0, 88.0, 94.0, 100.0), (80.0, 108.0, 116.0, 124.0), (70.0, 80.0, 86.0, 90.0)] {
            let k = cal(i, a, b, c);
            let g = k.gains(0, 0);
            let out = [i, a, b, c].iter().zip(g).map(|(l, g)| l - 94.0 + g).collect::<Vec<_>>();
            assert!((-20.0..=-11.4).contains(&out[3]), "{out:?}");
            assert!((14.9..20.1).contains(&(out[3] - out[0])), "{out:?}");
            assert!(out[0] <= out[1] && out[1] <= out[2] && out[2] <= out[3], "{out:?}");
            // half of a difference is left
            assert!((out[3] - out[1] - KEEP * (c - a)).abs() < 1e-6, "{out:?}");
        }
        // a car that booms in the middle is not turned up beyond its top
        let g = cal(60.0, 96.0, 100.0, 92.0).gains(0, 0);
        assert!(100.0 - 94.0 + g[2] <= -11.4 && 92.0 - 94.0 + g[3] < 100.0 - 94.0 + g[2]);
    }

    #[test]
    fn a_louder_exhaust_is_heard_louder_at_every_speed() {
        let was = cal(62.0, 88.0, 94.0, 100.0);
        for more in [-20.0, -6.0, 0.0, 4.0, 15.0] {
            let now = cal(62.0 + more, 88.0 + more, 94.0 + more, 100.0 + more);
            let d = was.louder(&now, 0, 0);
            let want = if more > 0.0 { 9.0 * (1.0 - (-more / 12.0f64).exp()) } else { (0.5 * more as f64).max(-6.0) };
            assert!((d - want).abs() < 1.5 && d * more >= 0.0, "{more}: {d:.1}, {want:.1}");
        }
        // one point far louder than the rest leaves the rest where it was
        let now = cal(62.0, 88.0, 118.0, 100.0);
        let (a, b) = (was.gains(0, 0), was.gains_after(&now, 0, 0));
        assert!((a[1] - b[1]).abs() < 1e-9 && (a[3] - b[3]).abs() < 1e-9 && b[2] < a[2]);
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
    fn the_limiter_sees_peaks_coming_and_forgets_them() {
        let sr = 48_000.0;
        let mut l = Limiter::new(sr);
        let n = l.ring.len();
        let wave = |i: usize| {
            let x = (i as f32 * 0.07).sin() * 0.5;
            // a second of firings twice as high as the ceiling
            if (20_000..68_000).contains(&i) && i % 400 < 20 { 2.0 } else { x }
        };
        let mut most = 0.0f32;
        for i in 0..150_000 {
            let x = wave(i);
            let mut e = Ears::default();
            e[0] = [x, x];
            let y = l.run(e, [x, x])[0][0];
            most = most.max(y.abs());
            if (n..19_000).contains(&i) || i > 120_000 {
                assert_eq!(y, wave(i - n), "{i}");
            } else if i > 68_000 + n + (0.1 * sr) as usize + 400 {
                // a tenth of a second after the last of them, most of it is back
                assert!((y - wave(i - n)).abs() < 0.3 * wave(i - n).abs() + 1e-6, "{i}");
            }
        }
        assert!(most <= HOLD_AT * 1.02, "{most}");
    }

    #[test]
    fn the_ceiling_is_a_ceiling() {
        assert_eq!(ceiling(0.5), 0.5);
        assert!(ceiling(40.0) <= 1.0 && ceiling(-40.0) >= -1.0);
        assert!(ceiling(0.95) > ceiling(0.9));
    }
}
