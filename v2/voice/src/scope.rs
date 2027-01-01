//! The last two turns of the crank as the voice itself worked them out, for a
//! page that draws the engine: one row per 2.8 degrees of cylinder 0.

use v2_base::Bus;
use v2_gas::Gas;

pub const ROWS: usize = 256;
/// pressure bar absolute, volume cc, intake and exhaust valve lift mm, intake
/// and exhaust valve flow g/s (in, out), flow out of all tail pipes g/s, gas
/// temperature K.  Rotaries: chamber 0, lifts are the open share of the port x 10.
pub const COLUMNS: usize = 8;

pub struct Scope {
    rows: Box<[[f32; COLUMNS]; ROWS]>,
    last: usize,
}

impl Default for Scope {
    fn default() -> Self {
        Scope { rows: Box::new([[0.0; COLUMNS]; ROWS]), last: ROWS }
    }
}

impl Scope {
    #[inline]
    pub fn step(&mut self, bus: &Bus, gas: &Gas) {
        let c = &bus.gas.cyl[0];
        let at = (c.phase_deg * (ROWS as f32 / 720.0)) as usize % ROWS;
        if at == self.last {
            return;
        }
        let [ex, inl] = gas.lift_mm();
        let row = [
            c.p * 1e-5, c.volume * 1e6, c.lift_in * inl as f32, c.lift_ex * ex as f32,
            c.mdot_in * 1e3, c.mdot_ex * 1e3, (gas.exhaust.blown() * 1e3) as f32, c.t,
        ];
        if row.iter().all(|x| x.is_finite()) {
            // at very high speed a sample may pass two rows
            let n = (at + ROWS - self.last % ROWS) % ROWS;
            for k in 0..n.clamp(1, 4) {
                self.rows[(at + ROWS - k) % ROWS] = row;
            }
        }
        self.last = at;
    }
    pub fn rows(&self) -> &[[f32; COLUMNS]; ROWS] {
        &self.rows
    }
}
