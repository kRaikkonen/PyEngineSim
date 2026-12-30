//! The hot side: a nozzle that turns pressure into shaft torque.
//!
//! The gas side sees `area` as an isentropic nozzle.  Here the same expansion
//! gives the torque, with the usual efficiency parabola over blade-speed ratio
//! U / C0 -- so a pulse that arrives finds the wheel at the wrong speed and
//! gives less than its enthalpy, which is what tames the ripple on the shaft.

use crate::maths::*;

/// peak total-to-static efficiency of a radial automotive turbine (0.65-0.75)
const ETA_PEAK: f64 = 0.70;
/// blade-speed ratio of the peak
const UC_BEST: f64 = 0.68;
/// (gamma - 1) / gamma for burnt gas
const KAPPA: f64 = 0.2481;

#[derive(Clone, Copy, Debug)]
pub struct Turbine {
    /// effective throat (m^2)
    pub area: f64,
    /// wheel tip radius (m)
    pub r: f64,
}

impl Turbine {
    /// (torque Nm, enthalpy drop fraction dT/T) for `m` kg/s expanding from
    /// (p3, t3) to p4 while the shaft turns at `w` rad/s.
    #[inline]
    pub fn torque(&self, m: f64, p3: f64, t3: f64, p4: f64, w: f64) -> (f64, f64) {
        let er = (p3 / p4).clamp(1.0, 8.0);
        let drop = 1.0 - pow(er, -KAPPA);
        let dh = CP_EX * t3 * drop;
        let c0 = (2.0 * dh + 1.0).sqrt();
        let per_c0 = 1.0 / c0;
        let uc = w * self.r * per_c0;
        // eta / uc, finite at standstill; overrun wheels churn (down to -0.2)
        let per_uc = (ETA_PEAK / UC_BEST) * (2.0 - uc * (1.0 / UC_BEST));
        let per_uc = if uc * per_uc < -0.2 { -0.2 / uc } else { per_uc };
        (m * dh * per_uc * self.r * per_c0, drop * (uc * per_uc).max(0.0))
    }

    /// Shaft power (W) from a steady flow `m` into `p4` at shaft speed `w`.
    pub fn power(&self, m: f64, t3: f64, p4: f64, w: f64) -> f64 {
        // the expansion ratio that drives `m` through the throat
        let want = m * (R_AIR * t3).sqrt() / (self.area * p4);
        let (mut lo, mut hi) = (1.0, 8.0);
        for _ in 0..40 {
            let er = 0.5 * (lo + hi);
            if er * nozzle(1.0 / er, GAMMA_EX) < want {
                lo = er
            } else {
                hi = er
            }
        }
        self.torque(m, lo * p4, t3, p4, w).0 * w
    }

    /// Throat that passes `m` and gives `power` watt at shaft speed `w`; the
    /// expansion ratio comes with it.
    pub fn size(m: f64, power: f64, t3: f64, p4: f64, w: f64, r: f64) -> (Turbine, f64) {
        let (mut lo, mut hi) = (1.01, 5.0);
        let t = Turbine { area: 1.0, r };
        for _ in 0..50 {
            let er = 0.5 * (lo + hi);
            if t.torque(m, er * p4, t3, p4, w).0 * w < power {
                lo = er
            } else {
                hi = er
            }
        }
        let p3 = lo * p4;
        let area = m * (R_AIR * t3).sqrt() / (p3 * nozzle(1.0 / lo, GAMMA_EX));
        (Turbine { area, r }, lo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_efficiency_where_it_should_be() {
        let t = Turbine { area: 5e-4, r: 0.025 };
        let (m, p3, t3, p4) = (0.1, 2.0e5, 1150.0, 1.05e5);
        let dh = CP_EX * t3 * (1.0 - (p3 / p4 as f64).powf(-0.2481));
        let w = UC_BEST * (2.0 * dh).sqrt() / t.r;
        let eta = t.torque(m, p3, t3, p4, w).0 * w / (m * dh);
        assert!((eta - ETA_PEAK).abs() < 1e-3, "{eta}");
        // torque at standstill: finite and positive
        assert!(t.torque(m, p3, t3, p4, 0.0).0 > 0.0);
        // and it is a brake when it overruns the gas
        assert!(t.torque(m, 1.02 * p4, t3, p4, 2.0 * w).0 < 0.0);
    }

    #[test]
    fn sizing_closes() {
        let (t, er) = Turbine::size(0.08, 9e3, 1100.0, 1.05e5, 12e3, 0.025);
        let p3 = er * 1.05e5;
        let m = t.area * p3 / (R_AIR * 1100f64).sqrt() * nozzle(1.0 / er, GAMMA_EX);
        assert!((m - 0.08).abs() < 1e-4);
        let (tq, _) = t.torque(m, p3, 1100.0, 1.05e5, 12e3);
        assert!((tq * 12e3 - 9e3).abs() < 40.0, "{}", tq * 12e3);
    }
}
