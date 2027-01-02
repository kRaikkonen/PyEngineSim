//! Loudness: what a room takes from an engine, given back.
//!
//! 0 is the pressure at the ear as physics has it, and at the place behind a
//! sports car at full throttle that is some 105 dB.  A room plays it at 75, and there
//! the ear is another one: beside the same 1 kHz it hears 12 dB less at 50 Hz, 6 less
//! at 200 and 5 less at 12 kHz.  By how much has been measured and is a standard (ISO
//! 226:2003, normal equal-loudness-level contours).  1 is the difference between its
//! contours for 105 and for 75 phon; the standard ends at 90, above that its formula is
//! carried on.
//!
//! One curve for every car and every place.  It belongs to the listener and knows
//! nothing of the car.  There used to be a desk here that weighed each car's octaves
//! towards a balance that was liked, by up to 8 dB each: it made up for faults that were
//! in the physics (the ear stood in the quiet cone behind the pipes, see
//! `scene::CORNER_DEG`; `tail_pipe`, `road_rest`, `Exhaust::mouths`).  If a car lacks
//! something now, it is to be looked for in the car.
//!
//! Nothing here adds a tone: it only weighs the ones that are there.

use v2_base::dsp::Biquad;

/// The standard's difference to 0.1 dB between 31 Hz and 12 kHz: two low shelves and
/// a high one (Hz, dB, Q), and all over (dB)
const LOW: [[f64; 3]; 2] = [[68.0, 11.0, 0.43], [380.0, 7.1, 0.49]];
const HIGH: [f64; 3] = [10_750.0, 8.5, 0.74];
const ALL: f64 = -1.15;
/// Below this a small loudspeaker only flaps, and would be asked for 15 dB more of
/// it: a high-pass (Hz) ...
const FLAP_HZ: f64 = 30.0;
/// ... and where that waits while nothing is asked of it
const OFF_HZ: f64 = 4.0;
/// samples between two steps of a change
const STEP: u32 = 32;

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

/// `N` channels at once.
pub struct Tone<const N: usize> {
    sr: f64,
    /// what is wanted, and what is there
    goal: f64,
    now: f64,
    glide: f64,
    f: [Row<N>; 4],
    all: f32,
    count: u32,
    first: bool,
}

impl<const N: usize> Tone<N> {
    pub fn new(sr: f64) -> Tone<N> {
        let glide = 1.0 - (-(STEP as f64) / (0.06 * sr)).exp();
        let mut t = Tone { sr, goal: 0.0, now: 0.0, glide, f: [Row::new(); 4], all: 1.0, count: 0, first: true };
        t.build();
        t
    }
    /// `amount` 0..1 (up to 1.5).
    #[inline]
    pub fn aim(&mut self, amount: f64) {
        self.goal = amount;
        if self.first {
            self.first = false;
            self.now = amount;
            self.build();
        }
    }
    fn build(&mut self) {
        let (w, sr) = (self.now, self.sr);
        let hp = OFF_HZ * (FLAP_HZ / OFF_HZ).powf(w.min(1.0));
        self.f[0].set(Biquad::highpass(hp, std::f64::consts::FRAC_1_SQRT_2, sr));
        for (f, [hz, db, q]) in self.f[1..].iter_mut().zip(LOW) {
            f.set(Biquad::shelf(hz, w * db, q, false, sr));
        }
        self.f[3].set(Biquad::shelf(HIGH[0].min(0.45 * sr), w * HIGH[1], HIGH[2], true, sr));
        self.all = 10f64.powf(w * ALL / 20.0) as f32;
    }
    /// The same sound, as loud to the ear in every octave as it was out there.  At 0
    /// it comes out as it went in, to the bit.
    #[inline]
    pub fn run(&mut self, x: [f32; N]) -> [f32; N] {
        self.count += 1;
        if self.count >= STEP {
            self.count = 0;
            if (self.goal - self.now).abs() > 1e-6 {
                self.now += self.glide * (self.goal - self.now);
                if (self.goal - self.now).abs() < 1e-4 {
                    self.now = self.goal;
                }
                self.build();
            }
        }
        if self.now == 0.0 && self.goal == 0.0 {
            return x;
        }
        self.f.iter_mut().fold(x, |y, q| q.run(y)).map(|y| y * self.all)
    }
    pub fn rest(&mut self) {
        self.first = true;
        for q in &mut self.f {
            q.z = [[0.0; N]; 2];
        }
        self.build();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ISO 226:2003, table 1: Hz, exponent, transfer (dB), threshold (dB)
    const ISO: [[f64; 4]; 27] = [
        [31.5, 0.480, -23.0, 59.5], [40.0, 0.455, -19.1, 51.1], [50.0, 0.432, -15.9, 44.0], [63.0, 0.409, -13.0, 37.5],
        [80.0, 0.387, -10.3, 31.5], [100.0, 0.367, -8.1, 26.5], [125.0, 0.349, -6.2, 22.1], [160.0, 0.330, -4.5, 17.9],
        [200.0, 0.315, -3.1, 14.4], [250.0, 0.301, -2.0, 11.4], [315.0, 0.288, -1.1, 8.6], [400.0, 0.276, -0.4, 6.2],
        [500.0, 0.267, 0.0, 4.4], [630.0, 0.259, 0.3, 3.0], [800.0, 0.253, 0.5, 2.2], [1000.0, 0.250, 0.0, 2.4],
        [1250.0, 0.246, -2.7, 3.5], [1600.0, 0.244, -4.1, 1.7], [2000.0, 0.243, -1.0, -1.3], [2500.0, 0.243, 1.7, -4.2],
        [3150.0, 0.243, 2.5, -6.0], [4000.0, 0.242, 1.2, -5.4], [5000.0, 0.242, -2.1, -1.5], [6300.0, 0.245, -7.1, 6.0],
        [8000.0, 0.254, -11.2, 12.6], [10_000.0, 0.271, -10.7, 13.9], [12_500.0, 0.301, -3.1, 12.3],
    ];
    /// Sound pressure level of a tone that is as loud as `phon`.
    fn level_of(r: &[f64; 4], phon: f64) -> f64 {
        let a = 4.47e-3 * (10f64.powf(0.025 * phon) - 1.15) + (0.4 * 10f64.powf((r[3] + r[2]) / 10.0 - 9.0)).powf(r[1]);
        10.0 / r[1] * a.log10() - r[2] + 94.0
    }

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
    fn nothing_at_nought_and_the_standard_at_one() {
        // the standard's own example: 40 phon at 100 Hz and at 8 kHz
        assert!((level_of(&ISO[5], 40.0) - 64.4).abs() < 0.1 && (level_of(&ISO[24], 40.0) - 51.8).abs() < 0.1);
        for sr in [32_000.0, 48_000.0, 96_000.0] {
            let mut t = Tone::<2>::new(sr);
            t.aim(0.0);
            for i in 0..5000 {
                let x = [(i as f32 * 0.1).sin(), (i as f32 * 0.07).cos()];
                assert_eq!(t.run(x), x);
            }
            for amount in [0.5, 1.0] {
                for r in ISO.iter().filter(|r| r[0] >= 50.0 && r[0] < 0.3 * sr) {
                    let want = amount * ((level_of(r, 75.0) - 75.0) - (level_of(r, 105.0) - 105.0));
                    let mut t = Tone::<2>::new(sr);
                    t.aim(amount);
                    let got = level(&mut t, r[0], sr);
                    // The high-pass is in there as well: half a decibel at 50 Hz.  At a
                    // phone's 32 kHz the upper shelf runs into the end of the band.
                    let within = if sr < 40_000.0 { 0.9 } else { 0.6 };
                    assert!((got - want).abs() < within, "{} Hz at {sr}, {amount}: {got:.2}, the standard {want:.2}", r[0]);
                }
            }
        }
    }

    #[test]
    fn turning_it_is_not_heard_as_a_click() {
        let sr = 48_000.0;
        let mut t = Tone::<2>::new(sr);
        t.aim(0.0);
        let (mut last, mut most) = (0.0f32, 0.0f32);
        for i in 0..96_000 {
            if i == 30_000 { t.aim(1.0) }
            if i == 70_000 { t.aim(0.0) }
            let y = t.run([(i as f32 * 0.02).sin(); 2])[0];
            if i > 100 { most = most.max((y - last).abs()) }
            last = y;
        }
        // 153 Hz at 2.4 times the amplitude moves 0.048 a sample
        assert!(most < 0.06, "{most}");
    }
}
