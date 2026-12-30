//! Knock of the burning gas itself.  A burn that starts at one place faster
//! than sound can even out (a diesel's premixed spike above all) sets the gas
//! sloshing across the bore: first transverse mode, f = 0.586 c / B, 5-6 kHz
//! in a car, 3-4 in a truck.  The slosh pushes on the deck, not on the crank.
//! A smooth spark-ignited burn has next to nothing up there and stays silent.

use v2_base::dsp::Biquad;
use v2_base::{Cfg, MAX_CYL};

/// speed of sound in the burning charge at ~1900 K (m/s)
const C_BURNT: f64 = 850.0;
/// ring-down of the slosh: about twelve cycles
const Q: f64 = 12.0;
/// how one-sided the burn is: share of the pressure's own content at that
/// pitch that appears as slosh (range 0.05-0.3)
const UNEVEN: f64 = 0.12;

/// One band-pass a chamber, laid out for the vector unit.
pub struct Chambers {
    n: usize,
    b: [f32; MAX_CYL],
    a: [[f32; MAX_CYL]; 2],
    z: [[f32; MAX_CYL]; 2],
}

impl Chambers {
    pub fn new(cfg: &Cfg, sr: f64) -> Chambers {
        let mut all = Chambers { n: cfg.cylinders.len().min(MAX_CYL), b: [0.0; MAX_CYL], a: [[0.0; MAX_CYL]; 2], z: [[0.0; MAX_CYL]; 2] };
        for (k, c) in cfg.cylinders.iter().enumerate().take(MAX_CYL) {
            // no two chambers are quite as hot
            let f = 0.586 * C_BURNT / c.bore * (1.0 + 0.02 * ((k * 7) % 5) as f64);
            let b = Biquad::bandpass(f.min(0.4 * sr), Q, sr);
            // b1 = 0, b2 = -b0
            all.b[k] = b.b[0];
            (all.a[0][k], all.a[1][k]) = (b.a[0], b.a[1]);
        }
        all
    }
    /// adds each chamber's slosh to the forces on the deck
    #[inline]
    pub fn add_to(&mut self, gas: &[f32; MAX_CYL], deck: &mut [f32]) {
        let mut y = [0.0f32; MAX_CYL];
        let [z0, z1] = &mut self.z;
        let [a0, a1] = &self.a;
        for i in (0..self.n).step_by(4) {
            for k in i..(i + 4).min(MAX_CYL) {
                let x = self.b[k] * gas[k];
                y[k] = x + z0[k];
                z0[k] = z1[k] - a0[k] * y[k];
                z1[k] = -x - a1[k] * y[k];
            }
        }
        for (d, y) in deck.iter_mut().zip(y) {
            *d += (UNEVEN * Q) as f32 * y;
        }
    }
}
