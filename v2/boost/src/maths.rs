//! Small shared pieces: shapes, nozzle flow, sound power, a sweepable filter.

use std::f64::consts::PI;

pub const R_AIR: f64 = 287.0;
pub const GAMMA: f64 = 1.4;
pub const CP_AIR: f64 = 1005.0;
/// burnt gas at 900-1300 K
pub const GAMMA_EX: f64 = 1.33;
pub const CP_EX: f64 = 1150.0;
pub const RHO0: f64 = 1.185;
pub const C0: f64 = 346.0;
/// Reciprocals of constants the machines divide by at every sample.
pub const PER_C0: f64 = 1.0 / C0;
pub const PER_ATM: f64 = 1.0 / v2_base::P_ATM;
pub const PER_CPT: f64 = 1.0 / (CP_AIR * v2_base::T_AMB);

// The platform's libm costs ~100 ns a call on the Windows GNU target, and the
// machines need a dozen per sample.  These are exact to better than 1e-7.

/// x^y for x > 0.
#[inline]
pub fn pow(x: f64, y: f64) -> f64 {
    // log2: exponent, and atanh series of the mantissa in sqrt(1/2)..sqrt 2
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m > std::f64::consts::SQRT_2 {
        m *= 0.5;
        e += 1;
    }
    let t = (m - 1.0) / (m + 1.0);
    let t2 = t * t;
    let ln = 2.0 * t * (1.0 + t2 * (1.0 / 3.0 + t2 * (0.2 + t2 * (1.0 / 7.0 + t2 / 9.0))));
    let l = (e as f64 + ln * std::f64::consts::LOG2_E) * y;
    // 2^l: integer part into the exponent, a polynomial for the rest
    let l = l.clamp(-1000.0, 1000.0);
    let k = (l + if l >= 0.0 { 0.5 } else { -0.5 }) as i64;
    let r = (l - k as f64) * std::f64::consts::LN_2;
    let p = 1.0 + r * (1.0 + r * (0.5 + r * (1.0 / 6.0 + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r * (1.0 / 720.0 + r / 5040.0))))));
    p * f64::from_bits(((k + 1023) as u64) << 52)
}

/// (sin, cos) of any moderate angle.
#[inline]
pub fn sin_cos(x: f64) -> (f64, f64) {
    let q = x * std::f64::consts::FRAC_2_PI;
    let k = (q + if q >= 0.0 { 0.5 } else { -0.5 }) as i64;
    let r = (q - k as f64) * std::f64::consts::FRAC_PI_2;
    let r2 = r * r;
    let s = r * (1.0 - r2 / 6.0 * (1.0 - r2 / 20.0 * (1.0 - r2 / 42.0 * (1.0 - r2 / 72.0))));
    let c = 1.0 - r2 / 2.0 * (1.0 - r2 / 12.0 * (1.0 - r2 / 30.0 * (1.0 - r2 / 56.0 * (1.0 - r2 / 90.0))));
    match k & 3 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// `x` brought into 0..`turn`, for a step that is small beside `turn`.
#[inline]
pub fn wrap(x: f64, turn: f64) -> f64 {
    if x >= turn {
        if x < 2.0 * turn { x - turn } else { x.rem_euclid(turn) }
    } else {
        x
    }
}

/// 0 below `a`, 1 above `b`, smooth between (works for a > b, mirrored).
#[inline]
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    // written as a product: with constant edges the division folds away
    let t = ((x - a) * (1.0 / (b - a))).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Any number the neighbours hand over, made safe.
#[inline]
pub fn sane(x: f32, lo: f64, hi: f64, or: f64) -> f64 {
    if x.is_finite() { (x as f64).clamp(lo, hi) } else { or }
}

/// First-order glide, one sample at a time.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    pub y: f64,
    a: f64,
}

impl Glide {
    pub fn new(y: f64, tau: f64, sr: f64) -> Glide {
        Glide { y, a: 1.0 - (-1.0 / (tau * sr)).exp() }
    }
    #[inline]
    pub fn to(&mut self, x: f64) -> f64 {
        self.y += self.a * (x - self.y);
        self.y
    }
}

/// Samples between two looks at things that change slowly (levels of tones,
/// controller).  What they give is drawn as straight lines, never as steps.
pub const SLOW: usize = 8;

/// A value looked at every SLOW samples and gliding in between.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ramp {
    pub y: f32,
    d: f32,
}

impl Ramp {
    #[inline]
    pub fn aim(&mut self, x: f64) {
        self.d = (x as f32 - self.y) * (1.0 / SLOW as f32);
    }
    #[inline]
    pub fn go(&mut self) -> f32 {
        self.y += self.d;
        self.y
    }
}

/// Isentropic nozzle: mass flow per area, times sqrt(R T) / p0, for the
/// pressure ratio `r` = p_out / p0.
#[inline]
pub fn nozzle(r: f64, gamma: f64) -> f64 {
    if r >= 1.0 {
        return 0.0;
    }
    let crit = if gamma > 1.36 { 0.5283 } else { 0.5404 };
    let r = r.max(crit);
    let a = pow(r, 1.0 / gamma);
    // r^(2/g) - r^((g+1)/g)
    (2.0 * gamma / (gamma - 1.0) * (a * a - a * r)).max(0.0).sqrt()
}

/// Mass flow through an area from (p0, t) into p (kg/s), one way.
#[inline]
pub fn nozzle_flow(area: f64, p0: f64, t: f64, p: f64) -> f64 {
    area * p0 / (R_AIR * t).sqrt() * nozzle(p / p0, GAMMA)
}

/// RMS sound pressure at 1 m, free field, of a source of `w` watt.
#[inline]
pub fn pa_at_1m(w: f64) -> f64 {
    (w.max(0.0) * PA2_PER_W).sqrt()
}
/// mean square pressure at 1 m per watt, free field
pub const PA2_PER_W: f64 = RHO0 * C0 / (4.0 * PI);

/// How much of a partial at `f` is rendered: full to 0.40 sr, none from
/// 0.46 sr.  What lies above Nyquist is not there, and nothing folds back.
#[inline]
pub fn rendered(f: f64, sr: f64) -> f64 {
    if f < 0.40 * sr {
        1.0
    } else {
        1.0 - smooth(0.40, 0.46, f / sr)
    }
}

/// Trapezoidal state-variable band-pass whose centre may move every sample.
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepBand {
    s1: f32,
    s2: f32,
}

impl SweepBand {
    /// unity at the centre
    #[inline]
    pub fn run(&mut self, x: f32, f_re_sr: f32, q: f32) -> f32 {
        let w = std::f32::consts::PI * f_re_sr.clamp(1e-4, 0.34);
        // tan(w), Pade; 0.3 % at the clamp
        let g = w * (15.0 - w * w) / (15.0 - 6.0 * w * w);
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.s2;
        let v1 = a1 * (self.s1 + g * v3);
        let v2 = self.s2 + g * v1;
        self.s1 = 2.0 * v1 - self.s1 + 1e-20;
        self.s2 = 2.0 * v2 - self.s2;
        k * v1
    }
    /// RMS of the output for white noise of RMS 1 at the input: the band's
    /// noise bandwidth, pi/2 f/Q, over Nyquist.
    #[inline]
    pub fn noise_gain(f_re_sr: f32, q: f32) -> f32 {
        (std::f32::consts::PI * f_re_sr.clamp(1e-4, 0.34) / q).min(1.0).sqrt()
    }
}

/// Three independent white samples (RMS 1) from one draw.
#[inline]
pub fn white3(rng: &mut v2_base::dsp::Rng) -> [f32; 3] {
    let u = rng.next();
    // uniform -1..1 has RMS 1/sqrt 3
    let f = |b: u64| ((b & 0x1F_FFFF) as f32 / 1_048_576.0 - 1.0) * 1.732_050_8;
    [f(u >> 43), f(u >> 22), f(u >> 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_maths_agree_with_libm() {
        for i in 1..4000 {
            let x = i as f64 * 0.0037;
            for y in [-0.248, 0.2857, 3.5, 0.714, 5.0] {
                assert!((pow(x, y) / x.powf(y) - 1.0).abs() < 1e-7, "{x}^{y}");
            }
            let (s, c) = sin_cos(x - 5.0);
            assert!((s - (x - 5.0).sin()).abs() < 1e-7 && (c - (x - 5.0).cos()).abs() < 1e-7);
        }
    }

    #[test]
    fn nozzle_matches_the_textbook() {
        // choked air: 0.6847; exhaust gas: 0.6726; nothing at equal pressure
        assert!((nozzle(0.1, 1.4) - 0.6847).abs() < 2e-3);
        assert!((nozzle(0.1, GAMMA_EX) - 0.6726).abs() < 3e-3);
        assert_eq!(nozzle(1.0, 1.4), 0.0);
        // r = 0.8, gamma 1.4: sqrt(7 (0.8^1.42857 - 0.8^1.71429)) = 0.5598
        let want = (7.0f64 * (0.8f64.powf(2.0 / 1.4) - 0.8f64.powf(2.4 / 1.4))).sqrt();
        assert!((nozzle(0.8, 1.4) - want).abs() < 1e-5);
    }

    #[test]
    fn sound_power_to_pressure() {
        // 1 W in free field: 94 dB SPL is 1 Pa, Lw 120 dB - 11 dB = 109 dB
        let db = 20.0 * (pa_at_1m(1.0) / 2e-5).log10();
        assert!((db - 109.1).abs() < 0.3, "{db}");
    }

    #[test]
    fn swept_band_passes_what_it_says() {
        let mut b = SweepBand::default();
        let mut rng = v2_base::dsp::Rng::new(3);
        let (mut e, n) = (0.0f64, 400_000);
        for _ in 0..n {
            let y = b.run(white3(&mut rng)[0], 0.05, 1.0);
            e += (y * y) as f64;
        }
        let got = (e / n as f64).sqrt();
        let want = SweepBand::noise_gain(0.05, 1.0) as f64;
        assert!((got / want - 1.0).abs() < 0.12, "{got} {want}");
    }
}
