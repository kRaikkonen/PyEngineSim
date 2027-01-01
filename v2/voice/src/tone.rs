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
//! Nothing here adds a tone: it only weighs the ones that are there.

use crate::View;
use v2_base::dsp::Biquad;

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
/// an octave is raised by this much at most: where a car has nothing, there would
/// be only the gas's hiss to bring up; lowered by twelve
const RAISE: [f64; BANDS] = [6.0, 8.0, 8.0, 8.0, 8.0, 8.0, 6.0, 4.0];
const LOWER: f64 = 12.0;
/// what a bell an octave wide does one and two octaves away, re its centre
const SPILL: [f64; 2] = [0.19, 0.037];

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
    pub fn new(own: Balance, sr: f64) -> Tone<N> {
        let mut t = Tone {
            sr,
            own,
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
        let db = |i: usize| OUTSIDE[i] * a + CABIN[i] * b;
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

/// What brings a car with these shares to the balance that is liked there.
pub fn balance(shares: [f64; BANDS], view: View) -> [f64; BANDS] {
    let liked = LIKED[(view == View::Cabin) as usize];
    let want: [f64; BANDS] = std::array::from_fn(|i| (liked[i] - 10.0 * shares[i].max(1e-12).log10()).clamp(-LOWER, RAISE[i]));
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
            let mut t = Tone::<2>::new(NONE, sr);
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
                let mut t = Tone::<2>::new(NONE, sr);
                t.aim(1.0, view);
                let y = level(&mut t, f, sr);
                assert!((y - want).abs() < 4.0, "{f} Hz at {sr}: {y:.1}, measured {want}");
            }
        }
    }

    #[test]
    fn turning_it_is_not_heard_as_a_click() {
        let sr = 48_000.0;
        let mut t = Tone::<2>::new(NONE, sr);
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
                let mut plain = Tone::new(NONE, sr);
                plain.aim(1.0, view);
                let mut s = Shares::new(sr);
                play(&mut plain, &mut s);
                let mut own = NONE;
                own[view as usize] = balance(s.read(), view);
                let mut t = Tone::new(own, sr);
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
}
