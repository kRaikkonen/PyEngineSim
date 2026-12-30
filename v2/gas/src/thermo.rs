//! Gas properties and the one orifice law every opening in the engine uses.

pub const R_GAS: f64 = 287.0;
/// stoichiometric air : fuel by mass (petrol; diesel 14.5 is close enough)
pub const AFR: f64 = 14.7;
/// lower heating value, J/kg
pub const LHV: f64 = 43.5e6;

/// Ratio of specific heats of the charge.  A fit through air / burnt gas
/// tables: 1.40 at 300 K, 1.33 at 1000 K, 1.27 at 2600 K (dissociation
/// included, which is why it falls below the frozen-composition value).
#[inline(always)]
pub fn gamma(t: f64) -> f64 {
    1.21 + 0.19 / (1.0 + (t - 300.0).max(-100.0) * (1.0 / 1100.0))
}

/// Critical flow function and pressure ratio of a nozzle.
#[derive(Clone, Copy, Debug)]
pub struct Nozzle {
    pub psi: f64,
    pub rc: f64,
}
/// gamma 1.33 / gamma 1.40
pub const HOT: Nozzle = Nozzle { psi: 0.6726, rc: 0.5404 };
pub const COLD: Nozzle = Nozzle { psi: 0.6847, rc: 0.5283 };

/// Mass flow (>= 0) through an opening of effective area `cda` between two
/// sides that each GIVE under flow: the upstream pressure is `pu - zu m`, the
/// downstream one `pd + zd m` (absolute Pa; a duct end has z = c/A, a small
/// volume z = gamma R T dt / V).  Solving the opening together with what it
/// is connected to is what keeps valves quiet and unconditionally stable.
///
/// Isentropic nozzle flow with the subsonic branch as Stodola's ellipse
/// (within 1 % of St. Venant), which makes the coupled problem a quadratic.
#[inline(always)]
pub fn orifice(nz: Nozzle, cda: f64, rt: f64, pu: f64, zu: f64, pd: f64, zd: f64) -> f64 {
    let d = pu - pd;
    if d <= 0.0 || cda <= 0.0 {
        return 0.0;
    }
    let g = cda * nz.psi / rt.sqrt();
    // choked: m = g pu / (1 + g zu), if that leaves pd' <= rc pu'
    let give = 1.0 + g * zu;
    if pd * give + zd * g * pu <= nz.rc * pu {
        return g * pu / give;
    }
    // m^2 (1 - rc)^2 / g^2 = (pu' - pd') (e pu' + pd')
    let e = 1.0 - 2.0 * nz.rc;
    let z = zu + zd;
    let s = pu * e + pd;
    let w = zd - e * zu;
    let q = 1.0 - nz.rc;
    let a = q * q + g * g * z * w;
    let b = g * (z * s - d * w);
    let ds = d * s;
    2.0 * ds * g / (b + (b * b + 4.0 * a * ds).sqrt())
}

/// Sine and cosine of an angle in degrees (>= 0), good to 3e-9.
#[inline(always)]
pub fn sin_cos_deg(x: f64) -> (f64, f64) {
    let q = (x * (1.0 / 90.0) + 0.5) as i64;
    let r = (x - 90.0 * q as f64) * (std::f64::consts::PI / 180.0);
    let r2 = r * r;
    let s = r * (1.0 - r2 / 6.0 * (1.0 - r2 / 20.0 * (1.0 - r2 / 42.0 * (1.0 - r2 / 72.0))));
    let c = 1.0 - r2 / 2.0 * (1.0 - r2 / 12.0 * (1.0 - r2 / 30.0 * (1.0 - r2 / 56.0 * (1.0 - r2 / 90.0))));
    match q & 3 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// log2 and 2^x for x > 0, good to about 1e-4: for heat transfer
/// correlations, which are not known to better than 10 %.
#[inline(always)]
pub fn log2_fast(x: f32) -> f32 {
    let bits = x.to_bits() as i32;
    let e = ((bits >> 23) - 127) as f32;
    let m = f32::from_bits(((bits & 0x007f_ffff) | 0x3f80_0000) as u32);
    // log2 on 1..2 through the odd series of (m - sqrt2)/(m + sqrt2)
    let t = (m - std::f32::consts::SQRT_2) / (m + std::f32::consts::SQRT_2);
    let t2 = t * t;
    e + 0.5 + t * (2.885_39 + t2 * (0.961_8 + t2 * 0.577))
}
#[inline(always)]
pub fn exp2_fast(x: f32) -> f32 {
    let p = x.clamp(-120.0, 120.0) + 128.0;
    let i = p as i32;
    let f = p - i as f32;
    let q = 1.0 + f * (0.693_147 + f * (0.240_227 + f * (0.055_504 + f * (0.009_618 + f * 0.001_504))));
    f32::from_bits(((i - 1) << 23) as u32) * q
}

#[inline(always)]
pub fn pow_fast(x: f64, y: f32) -> f64 {
    exp2_fast(y * log2_fast(x as f32)) as f64
}
/// e^x
#[inline(always)]
pub fn exp_fast(x: f64) -> f64 {
    exp2_fast(x as f32 * std::f32::consts::LOG2_E) as f64
}

/// A value that is recomputed at the control rate and moves in a straight
/// line in between, so that no update ever makes a step.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    pub v: f64,
    d: f64,
    to: f64,
}

impl Glide {
    pub fn new(v: f64) -> Glide {
        Glide { v, d: 0.0, to: v }
    }
    /// Head for `to`, to be reached in `n` samples (one control period).
    #[inline(always)]
    pub fn aim(&mut self, to: f64, n: f64) {
        // start from the exact previous target: no rounding drift
        self.v = self.to;
        self.to = to;
        self.d = (to - self.v) / n;
    }
    #[inline(always)]
    pub fn step(&mut self) -> f64 {
        self.v += self.d;
        self.v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// St. Venant's exact mass flow.
    fn exact(g: f64, cda: f64, rt: f64, pu: f64, pd: f64) -> f64 {
        let rc = (2.0 / (g + 1.0)).powf(g / (g - 1.0));
        let r = (pd / pu).max(rc);
        cda * pu / rt.sqrt() * (2.0 * g / (g - 1.0) * (r.powf(2.0 / g) - r.powf((g + 1.0) / g))).sqrt()
    }

    #[test]
    fn orifice_law_matches_isentropic_flow() {
        for (nz, g) in [(HOT, 1.33), (COLD, 1.40)] {
            for i in 1..60 {
                let r = i as f64 / 60.0;
                let m = orifice(nz, 1e-4, 287.0 * 900.0, 2e5, 0.0, 2e5 * r, 0.0);
                let x = exact(g, 1e-4, 287.0 * 900.0, 2e5, 2e5 * r);
                assert!((m / x - 1.0).abs() < 0.012, "g {g} r {r}: {m} vs {x}");
            }
        }
    }

    #[test]
    fn orifice_small_pressure_is_bernoulli() {
        let rho = 1e5 / (287.0 * 300.0);
        let m = orifice(COLD, 1e-3, 287.0 * 300.0, 1e5 + 100.0, 0.0, 1e5, 0.0);
        let b = 1e-3 * (2.0f64 * rho * 100.0).sqrt();
        assert!((m / b - 1.0).abs() < 0.01, "{m} {b}");
    }

    #[test]
    fn orifice_with_impedances_solves_the_loop() {
        // whatever m comes back must satisfy the law at the pressures it makes
        for i in 0..200 {
            let k = i as f64 / 200.0;
            let (pu, pd) = (1.0e5 + 4e5 * k * k, 1.0e5);
            let (zu, zd) = (2e4 + 3e6 * k, 4e5);
            let m = orifice(HOT, 5e-4, 287.0 * 1100.0, pu, zu, pd, zd);
            let again = orifice(HOT, 5e-4, 287.0 * 1100.0, pu - zu * m, 0.0, pd + zd * m, 0.0);
            assert!((m - again).abs() < 1e-6 + 1e-6 * m, "{m} {again}");
        }
    }

    #[test]
    fn fast_pow() {
        for i in 0..400 {
            let x = 10f32.powf(i as f32 / 50.0);
            for y in [0.8f32, -0.55, 0.77] {
                let r = exp2_fast(y * log2_fast(x)) / x.powf(y);
                assert!((r - 1.0).abs() < 1e-3, "{x}^{y}: {r}");
            }
        }
    }

    #[test]
    fn sine_and_cosine() {
        for i in 0..5000 {
            let x = i as f64 * 0.4327;
            let ((s, c), (es, ec)) = (sin_cos_deg(x), x.to_radians().sin_cos());
            assert!((s - es).abs() < 3e-9 && (c - ec).abs() < 3e-9, "{x}");
        }
    }

    #[test]
    fn glide_lands() {
        let mut g = Glide::new(1.0);
        g.aim(3.0, 8.0);
        for _ in 0..8 {
            g.step();
        }
        assert!((g.v - 3.0).abs() < 1e-12);
    }
}
