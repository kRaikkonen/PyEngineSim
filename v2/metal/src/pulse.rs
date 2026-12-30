//! Knocks: one short push per collision, placed between samples.
//!
//! A contact lasts half a period of (moving mass, contact stiffness); the
//! force is taken as sin^2 over that time, area = the momentum handed over.
//! Sub-sample placement matters: rounding a valve's closing to the sample grid
//! would jitter it by 0.9 deg of crank at 7000 rpm and turn tappets to hiss.

/// cos(2 pi x), x >= 0 in turns; parabola with one refinement, error < 0.1 %.
#[inline]
pub fn cos_turns(x: f32) -> f32 {
    let x = x + 0.25;
    let x = x - ((x + 0.5) as i32) as f32;
    let y = 8.0 * x - 16.0 * x * x.abs();
    0.225 * (y * y.abs() - y) + y
}

#[derive(Clone, Copy, Debug, Default)]
struct Knock {
    /// 0..1 through the contact; negative = still on its way
    x: f32,
    dx: f32,
    peak: f32,
    target: u16,
}

/// x in turns, at most one turn outside 0..1 (much cheaper than fmod)
#[inline]
pub fn wrap(x: f64) -> f64 {
    if x < 0.0 {
        x + 1.0
    } else if x >= 1.0 {
        x - 1.0
    } else {
        x
    }
}

/// Fixed-size pool; `add_to` writes the forces of this sample into the targets.
#[derive(Clone, Debug)]
pub struct Knocks {
    pool: Vec<Knock>,
    dt: f64,
}

impl Knocks {
    pub fn new(sr: f64) -> Knocks {
        Knocks { pool: Vec::with_capacity(512), dt: 1.0 / sr }
    }
    /// `delay` seconds from now (may be a fraction of a sample), momentum in
    /// N.s, contact time in s.
    pub fn strike(&mut self, target: usize, delay: f64, momentum: f64, contact: f64) {
        // a contact shorter than three samples cannot be drawn without aliasing
        let t = contact.max(3.0 * self.dt);
        if self.pool.len() < self.pool.capacity() && momentum.is_finite() && momentum != 0.0 {
            self.pool.push(Knock {
                x: (-delay / t) as f32,
                dx: (self.dt / t) as f32,
                peak: (2.0 * momentum / t) as f32,
                target: target as u16,
            });
        }
    }
    #[inline]
    pub fn add_to(&mut self, force: &mut [f32]) {
        let mut i = 0;
        while i < self.pool.len() {
            let k = &mut self.pool[i];
            if k.x > 0.0 {
                force[k.target as usize] += k.peak * 0.5 * (1.0 - cos_turns(k.x));
            }
            k.x += k.dx;
            if k.x >= 1.0 {
                self.pool.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }
}
