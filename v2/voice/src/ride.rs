//! A short drive for the offline renderer: a driver with a script, and a car
//! that answers him.  The engine's torque is a plain estimate from swept
//! volume, boost and the cfg's limits; the car is a mass with gears, drag and
//! tyres that can only push so hard.  It exists to give the voice an rpm that
//! moves the way the car's would; it is not part of the voice.

use std::f64::consts::PI;
use v2_base::{Body, Cfg, Drive, Rig};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Off,
    Start,
    Idle,
    Blip,
    PullAway,
    Full,
    Shift,
    Overrun,
    Downshift,
    Settle,
    Stop,
}

impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Part::Off => "off",
            Part::Start => "start",
            Part::Idle => "idle",
            Part::Blip => "blip",
            Part::PullAway => "pullaway",
            Part::Full => "full",
            Part::Shift => "shift",
            Part::Overrun => "overrun",
            Part::Downshift => "downshift",
            Part::Settle => "settle",
            Part::Stop => "stop",
        }
    }
}

/// The car's side of it.
pub struct Plant {
    v_swept: f64,
    bmep: f64,
    top: f64,
    idle: f64,
    j: f64,
    torque_cap: f64,
    power_cap: f64,
    boost_max: f64,
    turbo: bool,
    pub boost: f64,
    ratios: Vec<f64>,
    fin: f64,
    r: f64,
    mass: f64,
    drag: f64,
    grip: f64,
    prop: bool,
}

impl Plant {
    pub fn new(c: &Cfg, rig: &Rig) -> Plant {
        let race = c.straight_cut && !c.has_cat;
        let cap = |x: f64| if x > 0.0 { x } else { f64::INFINITY };
        Plant {
            v_swept: rig.swept_total(),
            // brake mean effective pressure at the torque peak, unboosted:
            // 11.5 bar for a good road engine, 14 for a racing one
            bmep: if race { 14.0e5 } else { 11.5e5 },
            top: c.redline_rpm,
            idle: c.idle_rpm,
            j: c.flywheel_inertia,
            torque_cap: cap(c.torque_limit_nm),
            power_cap: cap(c.power_limit_kw) * 1e3,
            boost_max: c.boost_bar,
            turbo: c.is_turbo(),
            boost: 0.0,
            ratios: c.gear_ratios.clone(),
            fin: c.final_drive,
            r: c.wheel_radius,
            mass: c.vehicle_mass,
            drag: 0.6 * if c.drag_cda > 0.0 { c.drag_cda } else { 0.68 },
            grip: c.tire_mu * c.vehicle_mass * 9.81 * 0.6,
            prop: rig.body == Body::Aircraft,
        }
    }
    /// Torque at the crank, Nm (negative on the overrun).
    fn torque(&self, rpm: f64, pedal: f64) -> f64 {
        let x = rpm / self.top;
        let shape = (1.0 - 0.75 * (x - 0.65) * (x - 0.65)).max(0.3);
        let per = self.v_swept / (4.0 * PI);
        let full = (self.bmep * shape * (1.0 + 0.85 * self.boost) * per)
            .min(self.torque_cap)
            .min(self.power_cap / (rpm * PI / 30.0).max(1.0));
        // rubbing and pumping, 1.3 bar at idle to 2.5 at the top
        let drag = (1.3e5 + 1.2e5 * x) * per;
        // a plate passes most of the air early in its travel at low speed
        let air = 1.0 - (1.0 - pedal).powf(1.0 + 1.5 * (1.0 - x).max(0.0));
        full * air - drag * (1.0 - air)
    }
    fn ratio(&self, gear: usize) -> f64 {
        self.ratios[gear - 1] * self.fin
    }
    fn rpm_in(&self, gear: usize, v: f64) -> f64 {
        v / self.r * self.ratio(gear) * 30.0 / PI
    }
    fn spool(&mut self, rpm: f64, pedal: f64, dt: f64) {
        let want = self.boost_max * pedal * ((rpm / self.top - 0.12) / 0.3).clamp(0.0, 1.0);
        let tau = if !self.turbo { 0.03 } else if want > self.boost { 0.45 } else { 0.15 };
        self.boost += (want - self.boost) * (dt / tau).min(1.0);
    }
    /// Acceleration with the clutch shut in `gear`.
    fn push(&self, gear: usize, v: f64, pedal: f64, brake: f64) -> f64 {
        let k = self.ratio(gear);
        let t = self.torque(self.rpm_in(gear, v), pedal);
        let f = (t * k * 0.9 / self.r).min(self.grip);
        let m = self.mass + self.j * (k / self.r).powi(2);
        (f - self.drag * v * v - 0.014 * self.mass * 9.81) / m - brake
    }
}

pub struct Ride {
    pub plant: Plant,
    pub part: Part,
    pub rpm: f64,
    pub v: f64,
    pub gear: usize,
    pub pedal: f64,
    pub clutch: f64,
    pub cut: bool,
    pub ignition: bool,
    /// time in this part, and over all
    here: f64,
    pub t: f64,
    step: usize,
    first_gear: usize,
    shift_s: f64,
    clutch_shift: bool,
    top_shift: f64,
    from_rpm: f64,
    pub done: bool,
}

impl Ride {
    pub fn new(c: &Cfg, rig: &Rig) -> Ride {
        let plant = Plant::new(c, rig);
        // how long a shift interrupts the drive
        let (shift_s, clutch_shift) = match c.gearbox_type.as_str() {
            "dct" => (0.06, false),
            "single" => (0.11, false),
            "at" => (0.20, false),
            _ => (0.30, true),
        };
        let top = if c.upshift_rpm > 0.0 { c.upshift_rpm.min(0.97 * c.redline_rpm) } else { 0.97 * c.redline_rpm };
        let mut r = Ride {
            plant, part: Part::Off, rpm: 0.0, v: 0.0, gear: 0, pedal: 0.0, clutch: 1.0, cut: false,
            ignition: true, here: 0.0, t: 0.0, step: 0, first_gear: 1, shift_s, clutch_shift,
            top_shift: top, from_rpm: 0.0, done: false,
        };
        // a quick car starts its pull in second, a slow one in first, so that
        // three gears take 5 to 12 s
        if !r.plant.prop && r.plant.ratios.len() >= 4 && r.pull_time(2) < 9.0 {
            r.first_gear = 2;
        }
        r
    }

    fn pull_time(&mut self, g0: usize) -> f64 {
        let p = &mut self.plant;
        p.boost = p.boost_max;
        let mut v = 0.45 * p.top * PI / 30.0 / p.ratio(g0) * p.r;
        let mut t = 0.0;
        for g in g0..g0 + 3 {
            while p.rpm_in(g, v) < 0.97 * p.top && t < 60.0 {
                v += 0.01 * p.push(g, v, 1.0, 0.0).max(0.01);
                t += 0.01;
            }
        }
        p.boost = 0.0;
        t
    }

    fn enter(&mut self, p: Part) {
        self.part = p;
        self.here = 0.0;
        self.from_rpm = self.rpm;
    }

    /// The engine on its own inertia (clutch open), with an idle governor.
    fn free(&mut self, dt: f64) {
        let p = &self.plant;
        let load = if p.prop { p.torque(p.top, 1.0) * (self.rpm / p.top).powi(2) } else { 0.0 };
        let w = p.torque(self.rpm, self.pedal) - load;
        self.rpm += w / p.j * 30.0 / PI * dt;
        if self.pedal < 0.02 && self.ignition && self.rpm < 1.6 * p.idle {
            // the governor catches the fall
            self.rpm += dt * (w / p.j * -30.0 / PI + (p.idle - self.rpm) / 0.30);
        }
        self.rpm = self.rpm.clamp(0.0, 0.99 * p.top);
    }

    /// Clutch shut: the wheels carry the engine.
    fn coupled(&mut self, dt: f64, brake: f64) {
        self.v = (self.v + dt * self.plant.push(self.gear, self.v, self.pedal, brake)).max(0.0);
        self.rpm = self.plant.rpm_in(self.gear, self.v);
    }

    fn toward(x: &mut f64, goal: f64, rate: f64, dt: f64) {
        *x += (goal - *x).clamp(-rate * dt, rate * dt);
    }

    /// One millisecond or so.
    pub fn advance(&mut self, dt: f64) {
        self.t += dt;
        self.here += dt;
        self.plant.spool(self.rpm, self.pedal, dt);
        let (idle, top) = (self.plant.idle, self.plant.top);
        let foot = |s: &mut Ride, goal: f64| Self::toward(&mut s.pedal, goal, 9.0, dt);
        match self.part {
            Part::Off => {
                if self.here > 0.3 {
                    self.enter(Part::Start);
                }
            }
            Part::Start => {
                // the starter turns it over for 0.7 s, then it catches,
                // flares and settles
                if self.here < 0.7 {
                    let beat = 1.0 + 0.12 * (2.0 * PI * 5.0 * self.here).sin();
                    let goal = (0.27 * idle).clamp(180.0, 280.0) * beat;
                    self.rpm += (goal - self.rpm) * (dt / 0.05);
                } else if self.here < 1.0 {
                    self.rpm += (1.5 * idle - self.rpm) * (dt / 0.10);
                } else {
                    self.rpm += (idle - self.rpm) * (dt / 0.35);
                    if self.here > 2.2 {
                        self.enter(Part::Idle);
                    }
                }
            }
            Part::Idle => {
                foot(self, 0.0);
                self.free(dt);
                if self.here > if self.step == 0 { 3.0 } else { 0.8 } {
                    if self.step < 2 {
                        self.step += 1;
                        self.enter(Part::Blip);
                    } else if self.step == 2 {
                        self.enter(Part::PullAway);
                    } else {
                        self.enter(Part::Stop);
                    }
                }
            }
            Part::Blip => {
                // a stab: open until the revs come, then shut
                let aim = if self.step == 1 { 0.45 } else { 0.65 } * top;
                let up = self.from_rpm >= 0.0;
                foot(self, if up { 0.8 } else { 0.0 });
                self.free(dt);
                if up && (self.rpm > aim || self.here > 1.5) {
                    self.from_rpm = -1.0;
                }
                if !up && (self.rpm < 1.25 * idle || self.here > 4.0) {
                    self.enter(Part::Idle);
                }
            }
            Part::PullAway if self.plant.prop => {
                foot(self, 0.35);
                self.free(dt);
                self.gear = 1;
                if self.here > 3.0 {
                    self.enter(Part::Full);
                }
            }
            Part::PullAway => {
                self.gear = self.gear.max(1);
                foot(self, 0.35);
                let wheel = self.plant.rpm_in(self.gear, self.v);
                if self.clutch < 1.0 || (self.gear == 1 && wheel < 1.3 * idle) {
                    // slipping: the engine held a little up, the car pulled
                    // along at a quarter g
                    let hold = (1.9 * idle).max(wheel);
                    self.rpm += (hold - self.rpm) * (dt / 0.12);
                    self.v += dt * 2.4;
                    self.clutch = (wheel / hold).clamp(0.15, 1.0);
                    if wheel >= 0.98 * hold {
                        self.clutch = 1.0;
                    }
                } else {
                    self.coupled(dt, 0.0);
                }
                let enough = self.rpm > 0.42 * top || self.here > 5.0;
                if self.clutch >= 1.0 && enough {
                    if self.gear < self.first_gear {
                        self.enter(Part::Shift);
                    } else {
                        self.enter(Part::Full);
                    }
                }
            }
            Part::Full if self.plant.prop => {
                foot(self, 1.0);
                self.free(dt);
                if self.here > 7.0 {
                    self.enter(Part::Overrun);
                }
            }
            Part::Full => {
                foot(self, 1.0);
                self.coupled(dt, 0.0);
                let last = self.gear >= (self.first_gear + 2).min(self.plant.ratios.len());
                if self.rpm > self.top_shift || self.here > 5.5 {
                    self.enter(if last { Part::Overrun } else { Part::Shift });
                }
            }
            Part::Shift => {
                let to = self.plant.rpm_in(self.gear + 1, self.v);
                let u = (self.here / self.shift_s).min(1.0);
                self.rpm = self.from_rpm + (to - self.from_rpm) * u * u * (3.0 - 2.0 * u);
                if self.clutch_shift {
                    self.clutch = if u < 1.0 { 0.0 } else { 1.0 };
                    Self::toward(&mut self.pedal, if u < 0.6 { 0.0 } else { 1.0 }, 14.0, dt);
                } else {
                    self.cut = u < 0.85;
                }
                if u >= 1.0 {
                    self.gear += 1;
                    (self.cut, self.clutch) = (false, 1.0);
                    let gentle = self.gear <= self.first_gear && self.v < 0.6 * self.top_shift * self.plant.r * PI / 30.0 / self.plant.ratio(self.gear);
                    self.enter(if gentle && self.gear < self.first_gear { Part::PullAway } else { Part::Full });
                }
            }
            Part::Overrun => {
                foot(self, 0.0);
                if self.plant.prop {
                    self.free(dt);
                    if self.here > 3.0 {
                        self.enter(Part::Settle);
                    }
                    return;
                }
                self.coupled(dt, 2.5);
                let first = self.step == 2;
                if first && (self.rpm < 0.55 * top || self.here > 3.5) && self.gear > 1 && self.plant.rpm_in(self.gear - 1, self.v) < 0.9 * top {
                    self.step = 3;
                    self.enter(Part::Downshift);
                } else if !first && (self.rpm < 0.35 * top || self.here > 3.0) {
                    self.enter(Part::Settle);
                }
            }
            Part::Downshift => {
                // clutch open, a stab of throttle, the lower gear
                let to = self.plant.rpm_in(self.gear - 1, self.v);
                let s = 0.28;
                let u = (self.here / s).min(1.0);
                self.clutch = 0.0;
                Self::toward(&mut self.pedal, if u < 0.6 { 0.6 } else { 0.0 }, 12.0, dt);
                self.rpm = self.from_rpm + (to - self.from_rpm) * u * u * (3.0 - 2.0 * u);
                self.v -= 2.0 * dt;
                if u >= 1.0 {
                    self.gear -= 1;
                    self.clutch = 1.0;
                    self.enter(Part::Overrun);
                }
            }
            Part::Settle => {
                // out of gear, rolling to a stop
                self.gear = if self.plant.prop { 1 } else { 0 };
                self.clutch = if self.plant.prop { 1.0 } else { 0.0 };
                foot(self, 0.0);
                self.free(dt);
                self.v = (self.v - 4.0 * dt).max(0.0);
                if self.here > 4.0 {
                    self.step = 9;
                    self.clutch = 1.0;
                    self.enter(Part::Idle);
                }
            }
            Part::Stop => {
                self.ignition = false;
                self.v = 0.0;
                self.rpm = (self.rpm - dt * (0.6 * idle + 1.6 * self.rpm)).max(0.0);
                if self.here > 1.6 {
                    self.done = true;
                }
            }
        }
    }

    pub fn drive(&self) -> Drive {
        Drive {
            rpm: self.rpm as f32,
            pedal: self.pedal as f32,
            gear: self.gear as i32,
            speed: self.v as f32,
            clutch: self.clutch as f32,
            ignition: self.ignition,
            cut: self.cut,
            limit: false,
            coolant_c: 88.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;

    #[test]
    fn every_car_gets_through_the_script() {
        let fleet = testkit::fleet();
        for key in fleet.keys() {
            let c = Cfg::from_fleet(&fleet, key).unwrap();
            let rig = Rig::new(&c);
            let mut r = Ride::new(&c, &rig);
            let mut seen = Vec::new();
            let mut last = 0.0;
            while !r.done && r.t < 80.0 {
                r.advance(0.001);
                assert!(r.rpm.is_finite() && r.rpm <= 1.02 * c.redline_rpm, "{key}: {} rpm in {:?}", r.rpm, r.part);
                assert!((r.rpm - last).abs() < 0.12 * c.redline_rpm, "{key}: rpm jumps in {:?}: {last} -> {}", r.part, r.rpm);
                last = r.rpm;
                if seen.last() != Some(&r.part) {
                    seen.push(r.part);
                }
            }
            assert!(r.done, "{key} never finished: {seen:?}");
            assert!((18.0..48.0).contains(&r.t), "{key}: {:.0} s", r.t);
            let shifts = seen.iter().filter(|p| **p == Part::Shift).count();
            if rig.body != Body::Aircraft && c.gear_ratios.len() >= 3 {
                assert!(shifts >= 2, "{key}: {shifts} shifts");
            }
        }
    }
}
