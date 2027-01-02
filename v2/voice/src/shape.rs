//! Filters whose response is GIVEN (a transmission loss, a screen, a
//! directivity) and has to be realised cheaply: a chain of four first-order
//! shelves, their corners and steps fitted to the wanted magnitude from 50 Hz to
//! 12.7 kHz.  Smooth curves only, which is what panels, edges and air do away from
//! their modes.

use std::f64::consts::PI;

/// where the shelves start from (Hz), and the points that set them there
const CORNER: [f64; 4] = [100.0, 400.0, 1600.0, 6200.0];
const POINT: [f64; 5] = [50.0, 200.0, 800.0, 3200.0, 12_000.0];
/// ... and from there least squares over this many thirds of an octave from 50 Hz up
const THIRDS: usize = 25;
/// what lies this much under the loudest need not be met as closely (dB)
const DEEP: f64 = 24.0;

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub(crate) b0: [f32; 4],
    pub(crate) b1: [f32; 4],
    pub(crate) a1: [f32; 4],
    z: [f32; 4],
}

impl Shape {
    /// `mag(f)`: wanted amplitude ratio at f Hz.
    pub fn fit(mag: impl Fn(f64) -> f64, sr: f64) -> Shape {
        let db = |f: f64| 20.0 * mag(f).max(1e-6).log10();
        let at: [f64; THIRDS] = std::array::from_fn(|i| (50.0 * 2f64.powf(i as f64 / 3.0)).min(0.42 * sr));
        let want = at.map(db);
        let top = want.iter().cloned().fold(f64::MIN, f64::max);
        let weight = want.map(|w| 10f64.powf((w - top + DEEP).min(0.0) / 20.0));
        let cos = at.map(|f| (2.0 * PI * f / sr).cos());
        let off = |x: &[f64; 9]| -> [f64; THIRDS] {
            let c = Self::corners(x, sr);
            std::array::from_fn(|i| weight[i] * (want[i] - Self::level(&c, cos[i])))
        };
        let sum = |e: &[f64; THIRDS]| e.iter().map(|e| e * e).sum::<f64>();
        let mut x = Self::start(POINT.map(|f| db(f.min(0.42 * sr))), sr);
        let mut e = off(&x);
        // Levenberg and Marquardt
        let mut stiff = 1e-2;
        for _ in 0..40 {
            let slope: [[f64; THIRDS]; 9] = std::array::from_fn(|j| {
                let mut y = x;
                y[j] += 0.01;
                let o = off(&y);
                std::array::from_fn(|i| (e[i] - o[i]) / 0.01)
            });
            let mut m = [[0.0; 10]; 9];
            for j in 0..9 {
                for k in 0..9 {
                    m[j][k] = (0..THIRDS).map(|i| slope[j][i] * slope[k][i]).sum();
                }
                m[j][j] += stiff * (m[j][j] + 1e-3);
                m[j][9] = (0..THIRDS).map(|i| slope[j][i] * e[i]).sum();
            }
            let Some(d) = solve(m) else { break };
            let mut y = x;
            for j in 0..9 {
                y[j] += d[j];
            }
            (1..5).for_each(|j| y[j] = y[j].clamp(-36.0, 36.0));
            (5..9).for_each(|j| y[j] = y[j].clamp(5.0, (0.4 * sr).log2()));
            let o = off(&y);
            let (now, new) = (sum(&e), sum(&o));
            if new < now {
                (x, e) = (y, o);
                stiff = (stiff * 0.3).max(1e-7);
                if now - new < 1e-4 * now || new < 1e-3 {
                    break;
                }
            } else {
                stiff *= 10.0;
                if stiff > 1e6 {
                    break;
                }
            }
        }
        let c = Self::corners(&x, sr);
        Shape { b0: c.map(|c| c[0] as f32), b1: c.map(|c| c[1] as f32), a1: c.map(|c| c[2] as f32), z: [0.0; 4] }
    }

    /// Shelves at the fixed corners through the five points: gain and steps in dB,
    /// then the corners in octaves of 1 Hz.
    fn start(want: [f64; 5], sr: f64) -> [f64; 9] {
        let mut x = [0.0; 9];
        x[0] = want[0];
        (1..5).for_each(|k| x[k] = want[k] - want[k - 1]);
        (5..9).for_each(|k| x[k] = CORNER[k - 5].min(0.4 * sr).log2());
        let cos = POINT.map(|f| (2.0 * PI * f.min(0.42 * sr) / sr).cos());
        let level = |x: &[f64; 9]| {
            let c = Self::corners(x, sr);
            cos.map(|w| Self::level(&c, w))
        };
        for _ in 0..12 {
            let base = level(&x);
            let mut m = [[0.0; 6]; 5];
            for j in 0..5 {
                let mut y = x;
                y[j] += 0.1;
                let d = level(&y);
                (0..5).for_each(|i| m[i][j] = (d[i] - base[i]) / 0.1);
                m[j][5] = want[j] - base[j];
            }
            let Some(dx) = solve(m) else { break };
            for j in 0..5 {
                x[j] += dx[j].clamp(-8.0, 8.0);
                if j > 0 {
                    x[j] = x[j].clamp(-36.0, 36.0);
                }
            }
        }
        x
    }

    /// b0, b1, a1 of each shelf
    fn corners(x: &[f64; 9], sr: f64) -> [[f64; 3]; 4] {
        std::array::from_fn(|k| {
            let r = 10f64.powf(x[k + 1] / 40.0);
            // zero at fc/r, pole at fc*r: unity below, r^2 above
            let w = (PI * 2f64.powf(x[k + 5]).min(0.4 * sr) / sr).tan();
            let (wz, wp) = (w / r, w * r);
            let g = if k == 0 { 10f64.powf(x[0] / 20.0) } else { 1.0 } * wp / wz;
            [g * (1.0 + wz) / (1.0 + wp), g * (wz - 1.0) / (1.0 + wp), (wp - 1.0) / (1.0 + wp)]
        })
    }
    /// dB there
    fn level(c: &[[f64; 3]; 4], cos: f64) -> f64 {
        let m = |b0: f64, b1: f64| b0 * b0 + b1 * b1 + 2.0 * b0 * b1 * cos;
        10.0 * c.iter().map(|c| m(c[0], c[1]) / m(1.0, c[2])).product::<f64>().max(1e-30).log10()
    }

    /// Response in dB at f (for the fit and the tests).
    pub fn db(&self, f: f64, sr: f64) -> f64 {
        let w = 2.0 * PI * f / sr;
        let mut p = 0.0;
        for k in 0..4 {
            let m = |b0: f64, b1: f64| b0 * b0 + b1 * b1 + 2.0 * b0 * b1 * w.cos();
            p += 10.0 * (m(self.b0[k] as f64, self.b1[k] as f64) / m(1.0, self.a1[k] as f64)).log10();
        }
        p
    }

    #[inline]
    pub fn run(&mut self, mut x: f32) -> f32 {
        for k in 0..4 {
            let y = self.b0[k] * x + self.z[k];
            self.z[k] = self.b1[k] * x - self.a1[k] * y;
            x = y;
        }
        x
    }
    pub fn clear(&mut self) {
        self.z = [0.0; 4];
    }
}

/// Gauss and Jordan: `m` with the right side as its last column.
fn solve<const N: usize, const M: usize>(mut m: [[f64; M]; N]) -> Option<[f64; N]> {
    for i in 0..N {
        let p = (i..N).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        m.swap(i, p);
        if m[i][i].abs() < 1e-12 {
            return None;
        }
        for r in 0..N {
            if r != i {
                let k = m[r][i] / m[i][i];
                for c in i..M {
                    m[r][c] -= k * m[i][c];
                }
            }
        }
    }
    Some(std::array::from_fn(|i| m[i][M - 1] / m[i][i]))
}

/// A mass on a spring, driven by a force: H(s) = s / (s^2 + 2 z w s + w^2),
/// the velocity of a unit mass.  Double precision, because at 30 Hz and
/// 96 kHz single precision moves the pole.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mode {
    b: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
    pub w: f64,
    pub zeta: f64,
}

impl Mode {
    pub fn new(f: f64, zeta: f64, sr: f64) -> Mode {
        let w = 2.0 * PI * f.min(0.45 * sr);
        let k = (w / (2.0 * sr)).tan();
        let a0 = 1.0 + 2.0 * zeta * k + k * k;
        Mode {
            // the peak is 1 / (2 z w)
            b: 2.0 * zeta * k / a0 / (2.0 * zeta * w),
            a1: 2.0 * (k * k - 1.0) / a0,
            a2: (1.0 - 2.0 * zeta * k + k * k) / a0,
            z1: 0.0,
            z2: 0.0,
            w,
            zeta,
        }
    }
    #[inline]
    pub fn run(&mut self, x: f64) -> f64 {
        let y = self.b * x + self.z1;
        self.z1 = self.z2 - self.a1 * y;
        self.z2 = -self.b * x - self.a2 * y;
        y
    }
    pub fn clear(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
    /// H(j w)
    pub fn at(&self, w: f64) -> Cx {
        let d = Cx(self.w * self.w - w * w, 2.0 * self.zeta * self.w * w);
        Cx(0.0, w).div(d)
    }
}

/// Just enough complex arithmetic to evaluate a transfer function.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cx(pub f64, pub f64);

impl Cx {
    pub fn mul(self, o: Cx) -> Cx {
        Cx(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    pub fn div(self, o: Cx) -> Cx {
        let n = o.0 * o.0 + o.1 * o.1;
        Cx((self.0 * o.0 + self.1 * o.1) / n, (self.1 * o.0 - self.0 * o.1) / n)
    }
    pub fn add(self, o: Cx) -> Cx {
        Cx(self.0 + o.0, self.1 + o.1)
    }
    pub fn scale(self, k: f64) -> Cx {
        Cx(self.0 * k, self.1 * k)
    }
    pub fn abs(self) -> f64 {
        self.0.hypot(self.1)
    }
}

/// One fixed reading point in a delay line, third-order Lagrange (flat to
/// 0.1 dB up to a fifth of the sample rate, -1 dB at 0.35).
#[derive(Clone, Copy, Debug, Default)]
pub struct Tap {
    pub(crate) n: usize,
    pub(crate) c: [f32; 4],
}

impl Tap {
    /// `delay` in samples, at least 1.
    pub fn new(delay: f64, gain: f64) -> Tap {
        let delay = delay.max(1.0);
        let n = delay.floor() as usize - 1;
        let d = delay - n as f64; // 1 .. 2: the middle interval of the four points
        let c = [
            -(d - 1.0) * (d - 2.0) * (d - 3.0) / 6.0,
            d * (d - 2.0) * (d - 3.0) / 2.0,
            -d * (d - 1.0) * (d - 3.0) / 2.0,
            d * (d - 1.0) * (d - 2.0) / 6.0,
        ];
        Tap { n, c: c.map(|v| (v * gain) as f32) }
    }
    pub fn reach(&self) -> usize {
        self.n + 4
    }
    /// `buf`: a ring of a power-of-two length, `at` the newest sample.
    #[inline]
    pub fn read<const M: usize>(&self, buf: &[[f32; M]], at: usize, ch: usize) -> f32 {
        let mask = buf.len() - 1;
        let i = at.wrapping_sub(self.n);
        self.c[0] * buf[i & mask][ch]
            + self.c[1] * buf[i.wrapping_sub(1) & mask][ch]
            + self.c[2] * buf[i.wrapping_sub(2) & mask][ch]
            + self.c[3] * buf[i.wrapping_sub(3) & mask][ch]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_meets_its_points() {
        // a mass law, a screen and a rising curve
        let curves: [Box<dyn Fn(f64) -> f64>; 3] = [
            Box::new(|f| 1.0 / (1.0 + (f / 300.0).powi(2)).sqrt()),
            Box::new(|f| 1.0 / (3.0 + 20.0 * f / 1500.0).sqrt()),
            Box::new(|f| 0.1 + f / 20_000.0),
        ];
        for sr in [24_000.0, 48_000.0, 96_000.0] {
            for c in &curves {
                let s = Shape::fit(c, sr);
                for f in [60.0, 200.0, 500.0, 1000.0, 3000.0, 8000.0] {
                    let e = s.db(f, sr) - 20.0 * c(f).log10();
                    assert!(e.abs() < 0.6, "sr {sr} f {f}: {e:.2} dB");
                }
            }
        }
    }

    #[test]
    fn a_mode_rings_at_its_pitch() {
        let sr = 48_000.0;
        let mut m = Mode::new(80.0, 0.05, sr);
        let w = 2.0 * PI * 80.0;
        let mut peak: f64 = 0.0;
        for n in 0..48_000 {
            let y = m.run((w * n as f64 / sr).sin());
            if n > 40_000 {
                peak = peak.max(y.abs());
            }
        }
        let want = 1.0 / (2.0 * 0.05 * w);
        assert!((peak / want - 1.0).abs() < 0.01, "{peak} vs {want}");
        assert!((m.at(w).abs() / want - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_tap_delays_by_a_fraction() {
        let mut ring = vec![[0.0f32; 1]; 256];
        let tap = Tap::new(37.4, 1.0);
        let w = 2.0 * PI * 1000.0 / 48_000.0;
        let mut worst: f64 = 0.0;
        for n in 0..2000usize {
            ring[n & 255][0] = (w * n as f64).sin() as f32;
            if n > 300 {
                let y = tap.read(&ring, n, 0) as f64;
                worst = worst.max((y - (w * (n as f64 - 37.4)).sin()).abs());
            }
        }
        assert!(worst < 1e-3, "{worst}");
    }
}
