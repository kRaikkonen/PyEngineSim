//! The crankshaft: an exact mean speed with the small unevenness the torque
//! pulses give it.

use v2_base::Bus;

pub struct Crank {
    deg: f64,
    /// ripple: speed (rad/s) and the angle it has gained (rad), both leaking
    /// back to zero so that the mean speed stays exactly the caller's
    w: f64,
    a: f64,
    inertia: f64,
    dt: f64,
}

/// Bound on the ripple, as a share of the mean speed.  Published cyclic
/// speed irregularity: 1-4 % at idle, up to ~10 % at the flywheel of a small
/// engine lugging; cranking is worse but short.
const MOST: f64 = 0.10;

impl Crank {
    pub fn new(flywheel_inertia: f64, sr: f64) -> Crank {
        Crank { deg: 0.0, w: 0.0, a: 0.0, inertia: flywheel_inertia.max(0.01), dt: 1.0 / sr }
    }
    /// Advance by one sample at `rpm`, with last sample's torque ripple (Nm).
    #[inline]
    pub fn step(&mut self, bus: &mut Bus, rpm: f64) {
        let mean = rpm.max(0.0) * std::f64::consts::PI / 30.0;
        // leaks well below the lowest order an engine has (a half): it is
        // 0.05 of a radian per radian, so the half order keeps 99.5 %
        let leak = 0.05 * mean + 2.0;
        let torque = bus.metal.torque_ripple as f64;
        let torque = if torque.is_finite() { torque } else { 0.0 };
        self.w += self.dt * (torque / self.inertia - leak * self.w);
        let most = MOST * mean;
        // bounded smoothly: 3 x the bound still bends, never clips
        let w = if most > 0.0 { most * (self.w / most).clamp(-20.0, 20.0).tanh() } else { 0.0 };
        self.w = self.w.clamp(-20.0 * most, 20.0 * most);
        let wa = w - leak * self.a;
        self.a += self.dt * wa;
        self.deg = (self.deg + mean.to_degrees() * self.dt).rem_euclid(720.0);
        bus.crank_deg = (self.deg + self.a.to_degrees()).rem_euclid(720.0);
        bus.omega = (mean + wa).max(0.0) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ripple_follows_the_torque_and_leaves_the_mean_alone() {
        let sr = 48_000.0;
        let j = 0.2;
        let mut c = Crank::new(j, sr);
        let mut b = Bus::default();
        let (rpm, amp) = (850.0, 120.0);
        let w0 = rpm * std::f64::consts::PI / 30.0;
        let (mut lo, mut hi, mut turned, mut last) = (1e9f64, 0f64, 0.0, 0.0);
        let secs = 20;
        for n in 0..secs * 48_000 {
            // a four: two pulses a turn
            b.metal.torque_ripple = (amp * (2.0 * b.crank_deg.to_radians()).sin()) as f32;
            c.step(&mut b, rpm);
            turned += (b.crank_deg - last + 360.0).rem_euclid(720.0) - 360.0;
            last = b.crank_deg;
            if n > 48_000 {
                lo = lo.min(b.omega as f64);
                hi = hi.max(b.omega as f64);
            }
        }
        // closed form: speed amplitude = T / (J * 2 w)
        let want = amp / (j * 2.0 * w0);
        let got = 0.5 * (hi - lo);
        assert!((got / want - 1.0).abs() < 0.12, "{got} vs {want}");
        let mean_rpm = turned / 6.0 / secs as f64;
        assert!((mean_rpm / rpm - 1.0).abs() < 1e-4, "{mean_rpm}");
    }

    #[test]
    fn bounded_whatever_comes() {
        let mut c = Crank::new(0.05, 48_000.0);
        let mut b = Bus::default();
        for (n, rpm) in (0..200_000).map(|n| (n, if n < 50_000 { 0.0 } else { 3000.0 })) {
            b.metal.torque_ripple = if n % 7 == 0 { f32::NAN } else { 5e4 };
            c.step(&mut b, rpm);
            let w0 = rpm * std::f64::consts::PI / 30.0;
            assert!(b.crank_deg.is_finite() && b.omega >= 0.0);
            assert!((b.omega as f64) <= w0 * 1.11 + 1e-6);
        }
    }
}
