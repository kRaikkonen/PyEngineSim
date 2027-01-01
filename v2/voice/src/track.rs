//! From the caller's updates (10-120 a second, never quite evenly spaced) to
//! one value per sample.
//!
//! A plain smoother would either show the stairs or lag.  This one is a
//! critically damped second-order tracker that also carries the RATE at which
//! the updates have been moving, and keeps going at that rate until the next
//! one arrives: a steady climb is followed with no lag and no stairs, a step
//! is rounded over some 10-25 ms, as the updates are quick or slow.

#[derive(Clone, Copy, Debug)]
pub struct Track {
    x: f64,
    v: f64,
    dt: f64,
    /// the last update and how long ago it came (s)
    last: f64,
    since: f64,
    /// smoothed increment and interval of the updates; their ratio is the rate
    inc: f64,
    every: f64,
    rate: f64,
    /// updates since it last stood still
    run: u32,
    /// follow the rate (rpm, speed) or only the value (a pedal, which has
    /// stops and is moved in jabs)
    ahead: bool,
    quick: f64,
    snap: bool,
}

/// Updates further apart than this are separate events, not a movement.
const REST: f64 = 0.25;

impl Track {
    pub fn new(ahead: bool, quick: f64, sr: f64) -> Track {
        Track {
            x: 0.0, v: 0.0, dt: 1.0 / sr, last: 0.0, since: 1.0, inc: 0.0, every: 1.0 / 60.0,
            rate: 0.0, run: 0, ahead, quick, snap: true,
        }
    }
    /// The next update is taken as it is, without a glide.
    pub fn snap_next(&mut self) {
        self.snap = true;
    }
    pub fn set(&mut self, target: f64) {
        if self.snap {
            self.snap = false;
            (self.x, self.v, self.last, self.inc, self.rate) = (target, 0.0, target, 0.0, 0.0);
            self.since = 1.0;
            return;
        }
        // a repeated value is not news: the app's audio blocks ask more often
        // than its physics moves
        if target == self.last {
            return;
        }
        if self.since > REST {
            // how often this caller's numbers move is remembered: one that
            // writes every audio block is not waited for as a slow one
            self.inc = 0.0;
            self.every = self.every.min(1.0 / 60.0);
            self.run = 0;
        } else {
            // increment and interval averaged alike, so that a 60 Hz movement
            // polled at 94 Hz still gives its true rate
            // (and the first of a movement taken as it is)
            self.run += 1;
            let k = if self.run == 1 { 1.0 } else { 0.4 };
            self.inc += k * (target - self.last - self.inc);
            self.every += k * (self.since.max(self.dt) - self.every);
        }
        self.rate = if self.ahead { self.inc / self.every } else { 0.0 };
        self.last = target;
        self.since = 0.0;
    }
    /// One sample on; returns the value.
    #[inline]
    pub fn step(&mut self) -> f64 {
        self.since += self.dt;
        let mut goal = self.last;
        let mut rate = 0.0;
        if self.rate != 0.0 {
            // carried on for as long as the next update may still be under way
            let until = 1.7 * self.every;
            if self.since < until {
                goal += self.rate * self.since;
                rate = self.rate;
            } else {
                self.rate = 0.0;
                self.inc = 0.0;
            }
        }
        // what moves on (rpm) is smoothed over the stairs of its updates; a pedal
        // has the throttle plate behind it, which does that
        let stairs = if self.ahead { 0.45 } else { 0.15 };
        let wn = 1.0 / self.quick.max(stairs * self.every).min(0.05);
        self.v += self.dt * (wn * wn * (goal - self.x) + 2.0 * wn * (rate - self.v));
        self.x += self.dt * self.v;
        self.x
    }
    pub fn value(&self) -> f64 {
        self.x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worst error and the strength of the update line in the tracked rate,
    /// for a true ramp of 4000 a second sampled at `phys` Hz, asked for at
    /// `poll` Hz.
    fn ramp(phys: f64, poll: f64) -> (f64, f64) {
        let sr = 48_000.0;
        let mut t = Track::new(true, 0.003, sr);
        let truth = |s: f64| 2000.0 + 4000.0 * s;
        t.set(2000.0);
        let (mut next, mut worst) = (0.0, 0.0f64);
        let mut dev = Vec::new();
        for n in 0..(sr as usize) {
            let s = n as f64 / sr;
            if s >= next {
                t.set(truth((s * phys + 1e-6).floor() / phys));
                next += 1.0 / poll;
            }
            let y = t.step();
            if s > 0.4 {
                worst = worst.max((y - truth(s)).abs());
                dev.push(y - truth(s));
            }
        }
        let m = dev.iter().sum::<f64>() / dev.len() as f64;
        let rms = (dev.iter().map(|d| (d - m) * (d - m)).sum::<f64>() / dev.len() as f64).sqrt();
        (worst, rms)
    }

    #[test]
    fn a_climb_shows_no_stairs_and_no_lag() {
        for (phys, poll) in [(10.0, 10.0), (30.0, 94.0), (60.0, 60.0), (60.0, 94.0), (120.0, 94.0)] {
            let (worst, ripple) = ramp(phys, poll);
            // the stair itself would be 4000/phys high; the update's own age
            // (up to a poll and a frame) is the only lag left
            let age = 4000.0 * (1.0 / phys + 1.0 / poll);
            assert!(worst < age, "{phys}/{poll}: {worst:.1} rpm off (age {age:.0})");
            // where the two clocks differ, an update's moment is unknown to one
            // poll; that wander is in the data and may stay, the stairs not
            let stair = 4000.0 / phys / 12f64.sqrt();
            let wander = if phys == poll { 0.0 } else { 4000.0 / poll / 12f64.sqrt() };
            assert!(ripple < 0.08 * stair + 1.05 * wander, "{phys}/{poll}: ripple {ripple:.2} of {stair:.1} + {wander:.1}");
        }
    }

    #[test]
    fn a_step_arrives_and_stays() {
        let sr = 48_000.0;
        let mut t = Track::new(true, 0.003, sr);
        t.set(1000.0);
        for _ in 0..4800 {
            t.step();
        }
        t.set(6000.0);
        let mut top: f64 = 0.0;
        for n in 0..9600 {
            let y = t.step();
            top = top.max(y);
            if n == (0.04 * sr) as usize {
                assert!(y > 1000.0 + 0.85 * 5000.0, "{y}");
            }
        }
        assert!(top < 6000.0 + 1.0, "overshoot {top}");
        assert!((t.value() - 6000.0).abs() < 1.0);
    }
}
