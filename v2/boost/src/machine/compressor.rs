//! A centrifugal wheel as a map in dimensionless form.
//!
//!   Ma  = U2 / a01            tip Mach number
//!   phi = m / (rho01 D2^2 U2) flow coefficient
//!   psi = dh_is / U2^2        isentropic head coefficient
//!   lam = dh0  / U2^2         work coefficient (torque)
//!
//! One map serves every size: a bigger wheel passes D2^2 more air at the same
//! tip speed.  The numbers were checked against published automotive maps
//! (GT2860RS: 60 mm, PR 2 at ~112 krpm, 0.10 kg/s at the surge line, 0.27 at
//! choke; GT4294: 94 mm).

use crate::maths::*;
use v2_base::T_AMB;

/// peak head: 0.50-0.57 for backswept automotive wheels
const PSI_PEAK: f64 = 0.54;
/// head at zero flow: the centrifugal field alone, (1 - (r1/r2)^2) / 2 with
/// an inducer 0.58 of the exducer (RMS radius)
const PSI_SHUT: f64 = 0.33;
/// resistance of a stalled wheel to flow blown back through it.  Measured on
/// turbocharger wheels in surge as ~10 x the square of axial speed over tip
/// speed (5-15); the inducer's throat is 0.3 D2^2, which makes it 110 here
const K_REVERSE: f64 = 100.0;
/// extra loss beyond the choke line
const K_CHOKE: f64 = 40.0;

#[derive(Clone, Debug)]
pub struct Compressor {
    pub d2: f64,
    /// where it stalls, re the plain wheel's surge line (see `Compressor::map`)
    pub width: f64,
    /// full blades; as many splitters sit between them
    pub blades: usize,
}

impl Compressor {
    pub fn new(d2: f64, width: f64) -> Compressor {
        Compressor { d2, width, blades: blade_count(d2) }
    }
    /// Surge flow of this kind of wheel re an aftermarket one (GT28, GT42:
    /// 0.10 kg/s at PR 2 for 60 mm = 1).  A car maker buys a wide map for low
    /// revs: a KKK K03 (51 mm) holds PR 2 down to ~0.045 kg/s, which is 0.65,
    /// a K26 0.077 at 62 mm, 0.72.  Direct injection and an electric gate came
    /// with ported shrouds (0.55-0.7); older road turbos 0.7-0.85.
    pub fn map(named: bool, race: bool, modern: bool) -> f64 {
        if named || race {
            1.0
        } else if modern {
            0.62
        } else {
            0.75
        }
    }
    #[inline]
    pub fn phi_surge(&self, ma: f64) -> f64 {
        self.width * (0.02 + 0.032 * ma * ma)
    }
    #[inline]
    pub fn phi_choke(ma: f64) -> f64 {
        (0.19 - 0.025 * ma).max(0.09)
    }

    /// Head at zero flow.  The drop left of the peak is what a surge lives on;
    /// speed lines below a pressure ratio of ~1.1 are published flat right
    /// down to no flow, and a wheel that slow does not flutter.
    #[inline]
    fn shut(ma: f64) -> f64 {
        PSI_PEAK - (PSI_PEAK - PSI_SHUT) * smooth(0.20, 0.55, ma)
    }

    /// (psi, d psi / d phi).  Rising from shut-off to the surge line -- that
    /// slope is what makes the machine unstable there -- then falling to choke.
    #[inline]
    pub fn head(&self, phi: f64, ma: f64) -> (f64, f64) {
        let ps = self.phi_surge(ma);
        if phi < 0.0 {
            (Self::shut(ma) + K_REVERSE * phi * phi, 2.0 * K_REVERSE * phi)
        } else if phi < ps {
            let per = 1.0 / ps;
            let x = phi * per;
            let d = PSI_PEAK - Self::shut(ma);
            (PSI_PEAK - d + d * x * x * (3.0 - 2.0 * x), d * 6.0 * x * (1.0 - x) * per)
        } else {
            let pc = Self::phi_choke(ma).max(ps + 0.02);
            let per = 1.0 / (pc - ps);
            let s = (phi - ps) * per;
            let s15 = s * s.sqrt();
            let mut psi = PSI_PEAK * (1.0 - 0.55 * s * s15);
            let mut slope = -PSI_PEAK * 1.375 * s15 * per;
            if phi > pc {
                let o = phi - pc;
                psi -= K_CHOKE * o * o;
                slope -= 2.0 * K_CHOKE * o;
            }
            (psi, slope)
        }
    }

    /// Work coefficient: backsweep lowers it with flow; short of the surge
    /// line the tip recirculates and the wheel works on the same air again.
    #[inline]
    pub fn work(&self, phi: f64, ma: f64) -> f64 {
        let ps = self.phi_surge(ma);
        let r = if phi < ps { 1.0 - phi.max(0.0) / ps } else { 0.0 };
        (0.74 - phi.max(0.0)).max(0.3) + 0.35 * r * r
    }

    /// Tip speed that makes `pr` near the best point of the map.
    pub fn tip_speed_for(pr: f64) -> f64 {
        (CP_AIR * T_AMB * (pow(pr.max(1.0), 1.0 / 3.5) - 1.0) / (0.94 * PSI_PEAK)).sqrt()
    }
}

/// Six full and six splitter blades on a car's wheel, seven on the big ones,
/// sixteen plain vanes on a cast aero-engine impeller.
fn blade_count(d2: f64) -> usize {
    if d2 < 0.045 {
        5
    } else if d2 < 0.075 {
        6
    } else if d2 < 0.16 {
        7
    } else {
        16
    }
}

/// The highest pressure ratio a wheel holds at a given flow before it stalls:
/// the surge line, tabulated over y = m / (rho01 D2^2 a01).
#[derive(Clone, Debug)]
pub struct SurgeLine {
    pr: [f64; 48],
}

const Y_MAX: f64 = 0.2;

impl SurgeLine {
    pub fn new(wheel: &Compressor) -> SurgeLine {
        let mut pr = [1.0; 48];
        for (i, o) in pr.iter_mut().enumerate() {
            let y = Y_MAX * i as f64 / 47.0;
            let (mut lo, mut hi) = (0.0, 2.0);
            for _ in 0..40 {
                let ma = 0.5 * (lo + hi);
                if wheel.phi_surge(ma) * ma < y {
                    lo = ma
                } else {
                    hi = ma
                }
            }
            *o = (1.0 + 0.4 * PSI_PEAK * lo * lo).powf(3.5);
        }
        SurgeLine { pr }
    }
    #[inline]
    pub fn pr_at(&self, y: f64) -> f64 {
        let x = (y / Y_MAX * 47.0).clamp(0.0, 46.999);
        let i = x as usize;
        self.pr[i] + (self.pr[i + 1] - self.pr[i]) * (x - i as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::T_AMB;

    #[test]
    fn a_60_mm_wheel_does_what_its_published_map_says() {
        // GT2860RS at PR 2.0
        let c = Compressor::new(0.060, 1.0);
        let u = Compressor::tip_speed_for(2.0);
        let krpm = u / (std::f64::consts::PI * 0.060) * 60.0 / 1e3;
        assert!((100.0..122.0).contains(&krpm), "{krpm} krpm");
        let ma = u / (1.4 * R_AIR * T_AMB).sqrt();
        let scale = RHO0 * 0.060 * 0.060 * u;
        let surge = c.phi_surge(ma) * scale;
        let choke = Compressor::phi_choke(ma) * scale;
        assert!((0.07..0.12).contains(&surge), "surge {surge} kg/s");
        assert!((0.23..0.31).contains(&choke), "choke {choke} kg/s");
        // efficiency: best 0.72-0.80, poor at choke
        let eta = |phi: f64| c.head(phi, ma).0 / c.work(phi, ma);
        let best = (0..200).map(|i| eta(i as f64 * 1e-3)).fold(0.0, f64::max);
        assert!((0.72..0.82).contains(&best), "{best}");
        assert!(eta(Compressor::phi_choke(ma)) < 0.5);
    }

    #[test]
    fn the_characteristic_is_continuous() {
        for (ma, width) in [(0.1, 1.0), (0.6, 0.62), (1.0, 1.0), (1.4, 0.75)] {
            let c = Compressor::new(0.06, width);
            let at = |i: i32| c.head(i as f64 * 1e-4, ma);
            for i in -1000..3000 {
                let step = at(i + 1).0 - at(i).0;
                let slope = 0.5 * (at(i).1 + at(i + 1).1) * 1e-4;
                assert!((step - slope).abs() < 6e-5, "ma {ma} i {i}: {step} {slope}");
            }
        }
    }
}
