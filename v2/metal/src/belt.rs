//! What the belt at the front turns and blows: alternator and cooling fan.
//! Small sounds, heard at idle beside an open bonnet and nowhere else; both go
//! straight into the air.  (A healthy ribbed belt is quieter than either, the
//! water pump and the steering pump likewise: left out.)

use crate::pulse::{cos_turns, wrap};
use std::f64::consts::PI;
use v2_base::dsp::{Biquad, Pole, Rng};
use v2_base::{Body, Bus, Cfg, Rig};

/// Six pairs of claw poles, rectified three-phase current: 36 pulls a turn.
const PULLS: f64 = 36.0;

enum Drive {
    /// by the crank through a viscous clutch that slips above this (turns/s)
    Viscous(f64),
    /// by a motor at one speed, when the thermostat asks
    Motor { on: bool, speed: Pole },
}

struct Fan {
    drive: Drive,
    blades: f64,
    /// Pa (rms, 1 m) at `full` turns/s
    loud: f32,
    full: f64,
    turn: f64,
    air: Biquad,
}

pub struct Belt {
    sr: f64,
    alternator: Option<(f64, f64, Biquad)>,
    fan: Option<Fan>,
    rng: Rng,
}

impl Belt {
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Belt {
        // racing engines carry neither on show: a small alternator behind, no fan
        let road = matches!(rig.body, Body::Car | Body::Truck) && !rig.stubs;
        let race = cfg.straight_cut && cfg.cam_profile == "race";
        // a mid-engined car has its radiator, and so its fans, elsewhere
        let old = rig.body == Body::Truck || cfg.injection == "carb" && rig.engine_pos[1] > 0.0;
        Belt {
            sr,
            // geared up 2.7 times, and 18000 a minute is what it stands
            alternator: (road && !race).then(|| {
                let ratio = (18_000.0 / cfg.redline_rpm.max(1000.0)).min(2.7);
                (ratio, 0.0, Biquad::bandpass(2600.0, 0.6, sr))
            }),
            fan: (road && !race).then(|| {
                let (drive, blades, db, full) = if old {
                    (Drive::Viscous(2500.0 / 60.0), 7.0, 74.0, 2500.0 / 60.0)
                } else {
                    (Drive::Motor { on: false, speed: Pole::tau(0.7, sr) }, 7.0, 68.0, 2300.0 / 60.0)
                };
                Fan { drive, blades, loud: 2e-5 * 10f32.powf(db / 20.0), full, turn: 0.0, air: Biquad::bandpass(700.0, 0.5, sr) }
            }),
            rng: Rng::new(0xB317),
        }
    }

    /// Pa at 1 m.
    #[inline]
    pub fn step(&mut self, bus: &Bus) -> f32 {
        let n = (bus.omega as f64).abs().min(3000.0) / (2.0 * PI);
        let mut out = 0.0;
        if let Some((ratio, turn, air)) = &mut self.alternator {
            let speed = n * *ratio;
            *turn = wrap(*turn + speed / self.sr);
            // The magnetic tone is 60-65 dB at 1 m from 2000 rpm of its own on
            // (estimate from makers' limits of 70-75 for all of it), strongest
            // where the stator rings; its two fans take over above, 75 dB at
            // 12000, as the 2.5th power of speed.
            let charging = (speed / 30.0).min(1.0) as f32;
            let tone = 0.035 * charging * (1.0 + 0.4 * cos_turns(*turn as f32));
            let x = (PULLS * *turn) as f32;
            out += tone * cos_turns(x - x.floor());
            let s = (speed / 200.0).min(2.0) as f32;
            out += air.run(self.rng.white()) * 0.55 * s * s * s.sqrt();
        }
        if let Some(f) = &mut self.fan {
            let speed = match &mut f.drive {
                Drive::Viscous(most) => {
                    let u = 1.1 * n / *most;
                    *most * u / (1.0 + u * u * u * u).sqrt().sqrt()
                }
                Drive::Motor { on, speed } => {
                    let c = bus.drive.coolant_c;
                    *on = c > if *on { 93.0 } else { 97.0 };
                    f.full * speed.lp(*on as u8 as f32) as f64
                }
            };
            if speed > 0.5 {
                f.turn = wrap(f.turn + speed / self.sr);
                let x = (f.blades * f.turn) as f32;
                let u = (speed / f.full) as f32;
                // the blades are set unevenly so that it does not hum
                let hum = cos_turns(x - x.floor()) * (0.6 + 0.4 * cos_turns(f.turn as f32));
                out += f.loud * u * u * u.sqrt() * (0.7 * hum + 5.5 * f.air.run(self.rng.white()));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;

    fn level(key: &str, rpm: f64, coolant: f32) -> f64 {
        let c = Cfg::from_fleet(&testkit::fleet(), key).unwrap();
        let mut b = Belt::new(&c, &Rig::new(&c), 48_000.0);
        let mut bus = Bus { omega: (rpm * PI / 30.0) as f32, ..Bus::default() };
        bus.drive.coolant_c = coolant;
        let n = 4 * 48_000;
        let e: f64 = (0..2 * n).map(|_| b.step(&bus) as f64).skip(n).map(|x| x * x).sum();
        10.0 * (e / n as f64 / 4e-10).max(1e-9).log10()
    }

    #[test]
    fn small_sounds_of_the_right_size() {
        let (idle, hot, fast) = (level("ek9", 850.0, 88.0), level("ek9", 850.0, 99.0), level("ek9", 6000.0, 88.0));
        println!("alternator {idle:.1} dB at idle, {fast:.1} at 6000; fan on {hot:.1}; clutch fan {:.1}", level("z28", 2500.0, 88.0));
        assert!((50.0..66.0).contains(&idle) && (66.0..72.0).contains(&hot) && (68.0..82.0).contains(&fast));
        assert!(level("f2007", 15_000.0, 110.0) < 0.0 && level("merlin", 2500.0, 110.0) < 0.0);
    }
}
