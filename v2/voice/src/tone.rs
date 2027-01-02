//! The mixing desk: how much the sound is balanced like a record.
//!
//! 0 is the pressure at the ear as physics has it.  Held against a phone's
//! recording of a real Aventador that is right within some 4 dB a third octave,
//! and it is not what one likes to listen to: nearly all of it lies between 500
//! and 1000 Hz, and a room plays it 30 dB quieter than it was, where the ear hears
//! far less of the bottom (ISO 226: some 10 dB at 60 Hz).
//!
//! The older voice, the one that is liked, is balanced otherwise, and always the
//! same way: over 16 cars of every kind and three parts of the speed range its
//! third octaves stand off ours by one curve, +-5 dB from car to car.  1 is that
//! curve: bottom up, the middle down, the top up (held at +11 dB above 5 kHz,
//! where the older voice has up to +19: that much would bring the gas's hiss
//! forward).
//!
//! What is left of the distance differs from car to car.  The older voice has the
//! same share of its sound in each octave whatever car it plays (+-1 to 3 dB over
//! 20 of them); ours are +-4 to 9 dB apart, a Golf all boom and an RS3 with next to
//! nothing above 1 kHz.  So each car also gets a balance of its own, octave by
//! octave (`balance`), worked out from its silent run and kept beside its
//! loudness.  It is the car's as it was built: what is changed on it is heard.
//!
//! That one curve is wrong for an engine that fires 400 times a second and more.
//! Brought to the same shares as a Golf, a V12 gets a boom out of its half orders
//! and a hard top, and sounds like neither the real one nor the older voice.  In
//! recordings its balance goes with its firing frequency (`HOWL`), so there the
//! curve is left out, and the car's own balance brings it to that.  In between, the
//! two are mixed (`Desk`).
//!
//! Nothing here adds a tone: it only weighs the ones that are there.

use crate::View;
use v2_base::dsp::Biquad;
use v2_base::{Cfg, Kind, Rig};

/// high-pass (Hz); low shelf (Hz, dB, Q); bell (Hz, dB, Q); high shelf (Hz, dB,
/// Q); all over (dB)
type Curve = [f64; 11];
/// least squares to the mean difference; 1.5 dB rms outside, 2.5 in the cabin
const OUTSIDE: Curve = [38.0, 200.0, 13.8, 0.9, 980.0, -11.5, 0.56, 1500.0, 11.0, 0.7, 0.2];
const CABIN: Curve = [38.0, 156.0, 11.8, 0.9, 512.0, -7.5, 0.59, 1500.0, 14.0, 0.7, -2.0];
/// where the high-pass waits while nothing is asked of it
const OFF_HZ: f64 = 4.0;
/// samples between two steps of a change
const STEP: u32 = 32;

pub const BANDS: usize = 8;
/// gain of each octave (dB), per view
pub type Balance = [[f64; BANDS]; 3];
const CENTRE: [f64; BANDS] = [63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];
/// A-weighting there (IEC 61672), dB
const A_WEIGHT: [f64; BANDS] = [-26.2, -16.1, -8.6, -3.2, 0.0, 1.2, 1.0, -1.1];
/// Share of the sound in each octave in the older voice, dB, flat out between 35
/// and 95 % of the redline: mean of 20 cars from behind (+-1.1 to 2.9), of 10 in
/// the cabin (+-1.5 to 6).  It has no place at the engine bay: as from behind.
const LIKED: [[f64; BANDS]; 2] = [
    [-22.9, -8.2, -8.0, -7.4, -9.7, -6.2, -11.3, -19.9],
    [-20.9, -5.8, -7.6, -7.7, -10.3, -9.9, -15.0, -24.2],
];
/// The same in recordings of engines that howl, against pitch: dB per octave from
/// four octaves below the firing frequency to five above it, every half octave.  Full
/// load between 40 and 100 % of the redline: a Murcielago in Gran Turismo 7 (recorded
/// from the real car; stock and racing exhaust) and The Crew Motorfest, an LFA in
/// Gran Turismo 7 (both exhausts).  They lie +-3.2 dB round it from behind and +-4.0
/// in the cabin.  From behind, seven real cars recorded at full load (v2/REFERENCE.md,
/// 4d) come to the same within 2 dB from two octaves under the note to two above.
/// In the cabin they do not: that row is what a game gives, and it holds for a car
/// without a roof.
const HOWL: [[f64; 19]; 2] = [
    [-36.7, -37.9, -34.5, -24.3, -19.5, -14.6, -10.7, -6.6, -4.6, -3.5, -5.0, -6.6, -9.4, -14.5, -19.0, -26.1, -30.1, -29.7, -26.7],
    [-34.9, -36.3, -35.4, -28.4, -22.6, -15.7, -11.9, -9.0, -5.9, -5.7, -5.8, -4.5, -5.5, -9.6, -14.2, -20.3, -24.0, -24.5, -23.9],
];
/// Inside a closed car: the middle of an LFA, an FXX K, a Murcielago and an M3 (E92)
/// recorded by who sat in them at full load, +-3 dB round it (+-5 above 4 kHz).  Seats,
/// trim and glass take the top: an octave and a half above the note 5 dB less than in the
/// game, two and a half above it 7; and the octave under the note, the body, is 4 dB
/// stronger.  Two octaves under the note and deeper only the engine's own lines
/// count: what lies between them there, 4 to 9 dB more, is the road and the wind.
const ROOF: [f64; 19] =
    [-40.0, -40.0, -32.4, -30.7, -25.4, -9.8, -8.0, -5.4, -4.5, -3.9, -5.2, -9.2, -12.9, -16.4, -20.2, -26.8, -34.1, -44.0, -51.0];
/// Firing frequency at 88 % of the redline from which on an engine begins to be one of
/// those, and where it is one altogether (Hz): a flat six at 8000, a V12 at 6200.
const HOWLS: (f64, f64) = (400.0, 620.0);
/// Cars held against recordings of their own, mean over the speed range.  The
/// Aventador stands halfway between the curve above and the older voice, whose
/// Aventador is the one that is liked best.  From behind, the LFA is the mean of Gran
/// Turismo 7's and of one filmed from outside; the cabins of the first two are
/// the real ones.
const KNOWN: [(&str, [[f64; BANDS]; 2]); 3] = [
    ("lfa", [[-26.5, -16.1, -8.4, -4.9, -5.3, -8.4, -16.2, -27.3], [-22.9, -13.6, -6.7, -4.2, -5.9, -14.5, -22.0, -33.0]]),
    ("murcielago", [[-30.0, -16.7, -8.0, -4.2, -5.5, -9.3, -15.1, -23.9], [-30.3, -12.8, -6.7, -4.5, -5.4, -11.5, -19.0, -30.2]]),
    ("aventador", [[-24.0, -11.5, -8.5, -6.0, -7.6, -7.5, -13.0, -21.0], [-25.2, -8.6, -6.5, -5.3, -6.9, -9.5, -15.8, -25.8]]),
];
/// an octave is raised by this much at most: where a car has nothing, there would
/// be only the gas's hiss to bring up; lowered by twelve
const RAISE: [f64; BANDS] = [6.0, 8.0, 8.0, 8.0, 8.0, 8.0, 6.0, 4.0];
const LOWER: f64 = 12.0;
/// The same for an engine that howls.  What it has in the two lowest octaves is the
/// crank's own shake: brought up, that is a hum beside the note.
const RAISE_HOWL: [f64; BANDS] = [1.0, 1.0, 8.0, 8.0, 8.0, 8.0, 8.0, 6.0];
/// what a bell an octave wide does one and two octaves away, re its centre
const SPILL: [f64; 2] = [0.19, 0.037];

/// What a car's sound is brought to, and how much of the curve it is given on the
/// way there.
#[derive(Clone, Copy, Debug)]
pub struct Desk {
    curve: f64,
    want: [[f64; BANDS]; 2],
    raise: [f64; BANDS],
}

impl Desk {
    pub fn new(cfg: &Cfg, rig: &Rig) -> Desk {
        let per_turn = if rig.kind == Kind::Rotary { rig.ports as f64 } else { 0.5 * rig.n as f64 };
        let hz = |share: f64| per_turn * share * cfg.redline_rpm.max(1.0) / 60.0;
        let u = ((hz(0.88) / HOWLS.0).log2() / (HOWLS.1 / HOWLS.0).log2()).clamp(0.0, 1.0);
        // (a turbine in the way takes the edge off: half as much one of them)
        let howls = u * u * (3.0 - 2.0 * u) * if cfg.is_turbo() { 0.5 } else { 1.0 };
        if let Some((_, want)) = KNOWN.iter().find(|(k, _)| *k == cfg.heard_like) {
            // (the older voice's Aventador is full below)
            let raise = if cfg.heard_like == "aventador" { RAISE } else { RAISE_HOWL };
            return Desk { curve: 0.0, want: *want, raise };
        }
        let want = std::array::from_fn(|v| {
            let howl = if v == 1 && !cfg.open_cockpit { &ROOF } else { &HOWL[v] };
            // the three speeds of the silent run, each alike
            let mut e = [0.0; BANDS];
            for share in crate::master::LISTEN {
                let one: [f64; BANDS] = CENTRE.map(|f| {
                    let x = (((f / hz(share)).log2() + 4.0) * 2.0).clamp(0.0, 17.999);
                    let (i, u) = (x as usize, x.fract());
                    10f64.powf((howl[i] + (howl[i + 1] - howl[i]) * u) / 10.0)
                });
                let all: f64 = one.iter().sum();
                (0..BANDS).for_each(|i| e[i] += one[i] / all / 3.0);
            }
            let pitch = e.map(|e| 10.0 * e.log10());
            let mix: [f64; BANDS] = std::array::from_fn(|i| LIKED[v][i] + (pitch[i] - LIKED[v][i]) * howls);
            // (half of each in decibels is a little less than a whole)
            let sum = |d: &[f64; BANDS]| 10.0 * d.iter().map(|d| 10f64.powf(d / 10.0)).sum::<f64>().log10();
            let lost = sum(&mix) - sum(&LIKED[v]) * (1.0 - howls) - sum(&pitch) * howls;
            mix.map(|d| d - lost)
        });
        let raise = std::array::from_fn(|i| RAISE[i] + (RAISE_HOWL[i] - RAISE[i]) * howls);
        Desk { curve: 1.0 - howls, want, raise }
    }
    fn wants(&self, view: View) -> &[f64; BANDS] {
        &self.want[(view == View::Cabin) as usize]
    }
}

impl Default for Desk {
    /// any ordinary car
    fn default() -> Desk {
        Desk { curve: 1.0, want: LIKED, raise: RAISE }
    }
}

/// One filter for `N` channels at a time (laid out so that they run abreast).
#[derive(Clone, Copy)]
struct Row<const N: usize> {
    b: [f32; 3],
    a: [f32; 2],
    z: [[f32; N]; 2],
}

impl<const N: usize> Row<N> {
    fn new() -> Row<N> {
        Row { b: [1.0, 0.0, 0.0], a: [0.0; 2], z: [[0.0; N]; 2] }
    }
    fn set(&mut self, n: Biquad) {
        (self.b, self.a) = (n.b, n.a);
    }
    #[inline(always)]
    fn run(&mut self, x: [f32; N]) -> [f32; N] {
        let mut y = [0.0; N];
        for i in 0..N {
            y[i] = self.b[0] * x[i] + self.z[0][i];
            self.z[0][i] = self.b[1] * x[i] - self.a[0] * y[i] + self.z[1][i];
            self.z[1][i] = self.b[2] * x[i] - self.a[1] * y[i];
        }
        y
    }
}

/// `N` channels, the even ones left.
pub struct Tone<const N: usize> {
    sr: f64,
    own: Balance,
    /// how much of the curve there is at 1
    curve: f64,
    /// what is wanted, and what is there: amounts per view
    goal: [f64; 3],
    now: [f64; 3],
    glide: f64,
    f: [Row<N>; 4],
    bank: [Row<N>; BANDS],
    /// the car has a balance of its own
    banked: bool,
    all: f32,
    count: u32,
    first: bool,
}

impl<const N: usize> Tone<N> {
    pub fn new(desk: &Desk, own: Balance, sr: f64) -> Tone<N> {
        let mut t = Tone {
            sr,
            own,
            curve: desk.curve,
            goal: [0.0; 3],
            now: [0.0; 3],
            glide: 1.0 - (-(STEP as f64) / (0.06 * sr)).exp(),
            f: [Row::new(); 4],
            bank: [Row::new(); BANDS],
            banked: own != [[0.0; BANDS]; 3],
            all: 1.0,
            count: 0,
            first: true,
        };
        t.build();
        t
    }
    /// `amount` 0..1 (up to 1.5), for a place of listening.
    #[inline]
    pub fn aim(&mut self, amount: f64, view: View) {
        self.goal = [0.0; 3];
        self.goal[view as usize] = amount;
        if self.first {
            self.first = false;
            self.now = self.goal;
            self.build();
        }
    }
    fn build(&mut self) {
        let (a, b) = (self.now[View::Chase as usize] + self.now[View::Bay as usize], self.now[View::Cabin as usize]);
        let w = a + b;
        // between two places the corners glide on a log scale, the gains add up
        let at = |i: usize| if w < 1e-9 { OUTSIDE[i] } else { ((OUTSIDE[i].ln() * a + CABIN[i].ln() * b) / w).exp() };
        let db = |i: usize| (OUTSIDE[i] * a + CABIN[i] * b) * self.curve;
        let hp = (OFF_HZ.ln() + (at(0) / OFF_HZ).ln() * w.min(1.0)).exp();
        self.f[0].set(Biquad::highpass(hp, std::f64::consts::FRAC_1_SQRT_2, self.sr));
        self.f[1].set(Biquad::shelf(at(1), db(2), at(3), false, self.sr));
        self.f[2].set(Biquad::bell(at(4), db(5), at(6), self.sr));
        self.f[3].set(Biquad::shelf(at(7), db(8), at(9), true, self.sr));
        if self.banked {
            for (i, q) in self.bank.iter_mut().enumerate() {
                let g: f64 = (0..3).map(|v| self.now[v] * self.own[v][i]).sum();
                q.set(Biquad::bell(CENTRE[i], g, std::f64::consts::SQRT_2, self.sr));
            }
        }
        self.all = 10f64.powf(db(10) / 20.0) as f32;
    }
    /// The same sound, balanced.  At 0 it comes out as it went in, to the bit.
    #[inline]
    pub fn run(&mut self, x: [f32; N]) -> [f32; N] {
        self.count += 1;
        if self.count >= STEP {
            self.count = 0;
            if (0..3).any(|i| (self.goal[i] - self.now[i]).abs() > 1e-6) {
                for i in 0..3 {
                    self.now[i] += self.glide * (self.goal[i] - self.now[i]);
                    if (self.goal[i] - self.now[i]).abs() < 1e-4 {
                        self.now[i] = self.goal[i];
                    }
                }
                self.build();
            }
        }
        if self.now == [0.0; 3] && self.goal == [0.0; 3] {
            return x;
        }
        let mut y = self.f.iter_mut().fold(x, |y, q| q.run(y));
        if self.banked {
            y = self.bank.iter_mut().fold(y, |y, q| q.run(y));
        }
        y.map(|y| y * self.all)
    }
    pub fn rest(&mut self) {
        self.first = true;
        for q in self.f.iter_mut().chain(&mut self.bank) {
            q.z = [[0.0; N]; 2];
        }
        self.build();
    }
}

/// How much of a sound lies in each octave.
pub struct Shares {
    f: [[[Biquad; 2]; 2]; BANDS],
    e: [f64; BANDS],
}

impl Shares {
    pub fn new(sr: f64) -> Shares {
        Shares { f: CENTRE.map(|f| [[Biquad::bandpass(f, std::f64::consts::SQRT_2, sr); 2]; 2]), e: [0.0; BANDS] }
    }
    /// `count`: not yet, while the filters settle.
    #[inline]
    pub fn run(&mut self, x: [f32; 2], count: bool) {
        for (f, e) in self.f.iter_mut().zip(&mut self.e) {
            for (q, x) in f.iter_mut().zip(x) {
                let y = q.iter_mut().fold(x, |y, q| q.run(y)) as f64;
                if count {
                    *e += y * y;
                }
            }
        }
    }
    /// of the A-weighted whole (they add up to 1)
    pub fn read(&self) -> [f64; BANDS] {
        let e: [f64; BANDS] = std::array::from_fn(|i| self.e[i] * 10f64.powf(A_WEIGHT[i] / 10.0) + 1e-30);
        let all: f64 = e.iter().sum();
        e.map(|e| e / all)
    }
}

/// What brings a car with these shares to the balance that is wanted there.
pub fn balance(desk: &Desk, shares: [f64; BANDS], view: View) -> [f64; BANDS] {
    let liked = desk.wants(view);
    let want: [f64; BANDS] = std::array::from_fn(|i| (liked[i] - 10.0 * shares[i].max(1e-12).log10()).clamp(-LOWER, desk.raise[i]));
    // neighbouring bells spill into each other: take that off beforehand
    let mut g = want;
    for _ in 0..6 {
        let at = |i: isize| if (0..BANDS as isize).contains(&i) { g[i as usize] } else { 0.0 };
        g = std::array::from_fn(|i| {
            let k = i as isize;
            want[i] - SPILL[0] * (at(k - 1) + at(k + 1)) - SPILL[1] * (at(k - 2) + at(k + 2))
        });
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;

    const NONE: Balance = [[0.0; BANDS]; 3];

    fn level(t: &mut Tone<2>, f: f64, sr: f64) -> f64 {
        let (mut e, n) = (0.0, sr as usize);
        for i in 0..2 * n {
            let y = t.run([(2.0 * std::f64::consts::PI * f * i as f64 / sr).sin() as f32; 2])[0] as f64;
            if i >= n {
                e += y * y;
            }
        }
        10.0 * (2.0 * e / n as f64).log10()
    }

    #[test]
    fn nothing_at_nought_and_the_measured_curve_at_one() {
        for sr in [32_000.0, 48_000.0, 96_000.0] {
            let mut t = Tone::<2>::new(&Desk::default(), NONE, sr);
            t.aim(0.0, View::Chase);
            for i in 0..5000 {
                let x = [(i as f32 * 0.1).sin(), (i as f32 * 0.07).cos()];
                assert_eq!(t.run(x), x);
            }
            // the classic over ours, mean of 16 cars, from behind / in the cabin
            for (view, f, want) in [
                (View::Chase, 63.0, 12.0), (View::Chase, 100.0, 13.0), (View::Chase, 200.0, 3.0), (View::Chase, 500.0, -7.0),
                (View::Chase, 1000.0, -10.0), (View::Chase, 2540.0, 4.0), (View::Chase, 5000.0, 11.0),
                (View::Cabin, 80.0, 9.0), (View::Cabin, 400.0, -11.0), (View::Cabin, 800.0, -7.0), (View::Cabin, 2540.0, 10.0),
            ] {
                let mut t = Tone::<2>::new(&Desk::default(), NONE, sr);
                t.aim(1.0, view);
                let y = level(&mut t, f, sr);
                assert!((y - want).abs() < 4.0, "{f} Hz at {sr}: {y:.1}, measured {want}");
            }
        }
    }

    #[test]
    fn turning_it_is_not_heard_as_a_click() {
        let sr = 48_000.0;
        let mut t = Tone::<2>::new(&Desk::default(), NONE, sr);
        t.aim(0.0, View::Chase);
        let (mut last, mut most) = (0.0f32, 0.0f32);
        for i in 0..96_000 {
            if i == 30_000 { t.aim(1.0, View::Chase) }
            if i == 50_000 { t.aim(1.0, View::Cabin) }
            if i == 70_000 { t.aim(0.0, View::Cabin) }
            let y = t.run([(i as f32 * 0.02).sin(); 2])[0];
            if i > 100 { most = most.max((y - last).abs()) }
            last = y;
        }
        // 153 Hz at four times the amplitude moves 0.08 a sample
        assert!(most < 0.13, "{most}");
    }

    #[test]
    fn a_car_of_any_colour_comes_out_balanced() {
        // noise of three colours, 5-9 dB from what is liked: a boomy car, a dull one and
        // a shrill one
        let sr = 48_000.0;
        let desk = Desk::default();
        for view in [View::Chase, View::Cabin] {
            for (low, high) in [(9.0, -9.0), (4.0, -14.0), (15.0, -6.0)] {
                let noise = |i: usize| ((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66D).wrapping_mul(0xBF58_476D_1CE4_E5B9) as i64 as f64 / i64::MAX as f64;
                let play = |t: &mut Tone<2>, s: &mut Shares| {
                    let mut c = [Biquad::shelf(300.0, low, 0.7, false, sr), Biquad::shelf(1500.0, high - 12.0, 0.7, true, sr)];
                    for i in 0..96_000 {
                        let x = c.iter_mut().fold(noise(i) as f32, |y, q| q.run(y));
                        s.run(t.run([x; 2]), i > 20_000);
                    }
                };
                let mut plain = Tone::new(&desk, NONE, sr);
                plain.aim(1.0, view);
                let mut s = Shares::new(sr);
                play(&mut plain, &mut s);
                let mut own = NONE;
                own[view as usize] = balance(&desk, s.read(), view);
                let mut t = Tone::new(&desk, own, sr);
                t.aim(1.0, view);
                let mut after = Shares::new(sr);
                play(&mut t, &mut after);
                let off = |s: &Shares| -> f64 {
                    let liked = LIKED[(view == View::Cabin) as usize];
                    (s.read().iter().zip(liked).map(|(s, l)| (10.0 * s.log10() - l).powi(2)).sum::<f64>() / BANDS as f64).sqrt()
                };
                println!("{view:?} {low} {high}: {:.1} dB off, then {:.1}; {own:.0?}", off(&s), off(&after));
                // (not all the way: the white noise's top is beyond what may be lowered)
                assert!(off(&after) < 0.55 * off(&s), "{:.1}", off(&after));
            }
        }
    }

    fn desk_of(c: &Cfg) -> Desk {
        Desk::new(c, &Rig::new(c))
    }

    #[test]
    fn an_engine_that_howls_is_balanced_by_its_pitch() {
        let fleet = testkit::fleet();
        let car = |key: &str| Cfg::from_fleet(&fleet, key).unwrap();
        // ordinary cars: the curve, and the shares the older voice has
        for key in ["2", "a3", "8", "c7", "2jzst", "pete"] {
            let d = desk_of(&car(key));
            assert_eq!((d.curve, d.want, d.raise), (1.0, LIKED, RAISE), "{key}");
        }
        // twelve cylinders at 8200: nothing of it, no boom put in, and a middle that
        // stands out as recorded
        for key in ["enzo", "mf1", "7", "917"] {
            let d = desk_of(&car(key));
            println!("{key}: {:.1?}", d.want);
            assert_eq!(d.curve, 0.0, "{key}");
            for (w, l) in d.want.iter().zip(LIKED) {
                assert!(w[1] < l[1] - 6.0 && w[4] > l[4] + 3.0, "{key} {w:.1?}");
            }
            assert!(d.raise[0] < 1.5 && d.raise[1] < 1.5, "{key}: a hum out of nothing");
        }
        // a V8 at 9000 between the two
        let d = desk_of(&car("4"));
        assert!(d.curve > 0.1 && d.curve < 0.5, "{}", d.curve);
        // every one of them is a whole
        for key in fleet.keys() {
            for w in desk_of(&car(key)).want {
                let all = 10.0 * w.iter().map(|d| 10f64.powf(d / 10.0)).sum::<f64>().log10();
                assert!(all.abs() < 1.0, "{key}: {all:.2} dB in all");
            }
        }
    }

    #[test]
    fn no_two_nearly_equal_engines_are_treated_differently() {
        // a limit somewhere, and a car just past it, is how a Murcielago came to growl
        let mut c = Cfg::from_fleet(&testkit::fleet(), "enzo").unwrap();
        let mut last: Option<Desk> = None;
        for rpm in (2500..12_000).step_by(25) {
            c.redline_rpm = rpm as f64;
            let d = desk_of(&c);
            if let Some(l) = last {
                let step = d.want.iter().flatten().zip(l.want.iter().flatten()).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                assert!(step < 0.6 && (d.curve - l.curve).abs() < 0.04, "{rpm}: {step:.2} dB, {:.3}", d.curve - l.curve);
            }
            last = Some(d);
        }
    }

    #[test]
    fn cars_held_against_a_recording_of_their_own() {
        let fleet = testkit::fleet();
        for (key, like) in [("5", "lfa"), ("lfax", "lfa"), ("6", "murcielago"), ("aven", "aventador")] {
            let c = Cfg::from_fleet(&fleet, key).unwrap();
            assert_eq!(c.heard_like, like);
            let d = desk_of(&c);
            let known = KNOWN.iter().find(|k| k.0 == like).unwrap().1;
            assert_eq!((d.curve, d.want), (0.0, known), "{key}");
        }
        // and nobody names one there is not
        for key in fleet.keys() {
            let c = Cfg::from_fleet(&fleet, key).unwrap();
            assert!(c.heard_like.is_empty() || KNOWN.iter().any(|k| k.0 == c.heard_like), "{key}: {}", c.heard_like);
        }
    }
}
