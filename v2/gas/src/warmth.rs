//! What the exhaust's lines carry, and what cooling does to it.
//!
//! Gas that cools shrinks.  Along a pipe whose gas goes from 1100 to 700 K the
//! same MASS passes every section in the mean, but a third of the VOLUME is
//! gone.  A sound is too quick for that: the heat the wall takes is carried
//! to it by the turbulence, and the turbulence follows the flow no faster than
//! it is renewed, a few times per U / D.  Quicker changes of the flow are
//! passed on as volume, whatever the density.
//!
//! So the exhaust counts its flow in kg/s at `T_REF`: F = m T / T_REF, which is
//! volume flow at a fixed density, and also the flow of heat m cp T.  Every node
//! is exact in it for sound AND for the mean, whatever the temperatures on its
//! two sides: through a joint, a throttling and a merge of hot with cold the
//! heat flow is continuous (the mass flow of a sound is not).  An admittance is
//! A c / (gamma R T_REF), a volume's compliance V / (gamma R T_REF): hot gas is
//! light, not soft.  What the wall takes is taken out in the lines by `Cool`,
//! so that the mean mass flow stays the same from port to mouth.
//!
//! Held against a fine-grid solution of the Euler equations with heat loss,
//! tools/v2_euler.py: from 1071 to 579 K a pulse arrives 0.9 dB weaker below the
//! rate the heat transfer follows and 1.7 dB stronger above it.  With mass
//! passed on at all frequencies (as it was here) it is 0.9 dB weaker throughout.
//!
//! What this leaves out.  Between the two limits the turbulence would follow
//! partly, up to 0.5-3 U / D (rad/s; 10-60 Hz at full flow).  There the true loss is
//! up to 2 dB larger than here.  It is left out on purpose: a cold wall that
//! follows the flow LATE drives the lowest note of a pipe (Bosscha's tube), the
//! phase is not known, and with the simple lag at 0.5 U / D the headers of an F1
//! engine held a note of 97 Hz for ever at a tenth of rated flow, which no real
//! one does (tests/warmth.rs, no_steady_flow_sings).

use crate::thermo::{gamma, Glide, R_GAS};
use v2_base::P_ATM;

/// Temperature the exhaust's flow is counted at (K).  Free: only the units of
/// the flow depend on it.
pub const T_REF: f64 = 900.0;

/// gamma R T_REF: what a compliance V / c^2 becomes.
pub fn c2_ref(t: f64) -> f64 {
    gamma(t) * R_GAS * T_REF
}

/// Rate at which the wall's share follows the flow: the gas in a line, 5-20 bores
/// long, is replaced at 0.05-0.2 U / D ...
const HEAT_RATE: f64 = 0.1;
/// ... within these (rad/s).  With next to no flow 20 already lets two headers
/// ring for seconds, 4 none; above 20 it would no longer be pedal and revs but
/// sound; at 4 throughout, a turbo's manifold lost 20 kPa for 0.2 s after a lift.
const HEAT_LIMITS: [f64; 2] = [4.0, 20.0];

/// Volume that goes missing in a line because the gas cools there.
#[derive(Clone, Copy, Debug)]
pub struct Cool {
    /// half the flow lost, re the flow in the middle of the line
    k: Glide,
    a: Glide,
    /// one over the mean pressure (1/Pa)
    ip: Glide,
    /// p+ - p- the heat transfer has followed to (Pa)
    h: f64,
}

impl Default for Cool {
    fn default() -> Cool {
        Cool { k: Glide::new(0.0), a: Glide::new(0.0), ip: Glide::new(1.0 / P_ATM), h: 0.0 }
    }
}

impl Cool {
    /// Control rate: temperatures at which the heat flow enters and leaves, mean
    /// speed, bore, mean gauge pressure, `n` samples to the next call.
    #[allow(clippy::too_many_arguments)]
    pub fn aim(&mut self, t_in: f64, t_out: f64, u: f64, bore: f64, p: f64, sr: f64, n: f64) {
        self.ip.aim(1.0 / (P_ATM + p).max(0.2 * P_ATM), n);
        if self.h.abs() < 1e-9 {
            self.h = 0.0;
        }
        let r = (HEAT_RATE * u.abs() / bore).clamp(HEAT_LIMITS[0], HEAT_LIMITS[1]);
        self.a.aim(r / (sr + r), n);
        self.k.aim((t_in - t_out) / (t_in + t_out), n);
    }
    /// What both waves lose on their way through the line (Pa), given the two that
    /// arrive.  A volume sink S in a pipe of admittance Y sends -S / (2 Y) each way.
    #[inline(always)]
    pub fn step(&mut self, at_a: f64, at_b: f64) -> f64 {
        self.h += self.a.step() * (at_b - at_a - self.h);
        // What is lost goes with the density: a wall cannot shrink a vacuum.  It
        // matters after a lift, when `h` still knows the flow of a moment ago.
        self.k.step() * self.h * ((P_ATM + at_a + at_b) * self.ip.step()).max(0.0)
    }
}
