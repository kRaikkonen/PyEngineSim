//! Teeth and pumps: gearbox, final drive, timing gears, oil pump, high-pressure
//! fuel pump, starter, and the clunk of a gear going in.
//!
//! A gear pair excites its bearings because the teeth are not perfect: the
//! transmission error (microns) times the mesh stiffness gives the force.  Its
//! shape is one ripple per tooth, uneven from tooth to tooth and swelling once
//! per turn with run-out; its size follows the torque the teeth carry, so it
//! breathes with the engine's own ripple.  A slack mesh is almost silent.

use crate::impacts::{geared_timing, pull, Targets};
use crate::pulse::{cos_turns, wrap, Knocks};
use crate::size::Size;
use std::f64::consts::PI;
use v2_base::dsp::{Biquad, Pole, Rng};
use v2_base::{Body, Bus, Cfg, Kind, Rig};

/// Mesh stiffness as the bearings feel it (N/m).  Teeth alone: 14 N/(mm um)
/// (ISO 6336) x 20-25 mm = 3e8; shafts and bearings in series halve it.
const K_MESH: f64 = 1.5e8;

/// What a car that is known for its whine (`Cfg::whine`) pushes a wall of its gearbox
/// with at 800 rad/s, N.  Two recordings of a Murcielago have a line at 19.5 times
/// crank speed in every gear: a wheel of 39 teeth at half crank speed.  Which one is
/// not known (a chain wheel, a pump's gear).  It comes out of the noise at 6000 rpm;
/// by 7300 it is 3-6 dB under the firing order in the cabin and 18 from behind.  Nothing
/// at the front of the engine is heard like that through a bulkhead, so it is put
/// where the cabin is next to it, in the box between the seats: a helical wheel's
/// thrust on the wall its bearing sits in.  The strength is the recordings'.
const SONG: f64 = 450.0;
const SONG_RISE: i32 = 3;

#[derive(Clone, Debug)]
struct Mesh {
    /// shaft position, turns
    turn: f64,
    teeth: f64,
    error: [f32; 256],
    ripple: f32,
    table: f32,
    lean: f32,
}

impl Mesh {
    /// `ripple`, `table`: transmission error per tooth passage and from tooth
    /// to tooth, amplitude in micrometres.
    fn new(teeth: f64, ripple: f64, table: f64, rng: &mut Rng) -> Mesh {
        Mesh {
            turn: rng.uniform(),
            teeth,
            error: std::array::from_fn(|_| rng.white()),
            ripple: (ripple * 1e-6 * K_MESH) as f32,
            table: (table * 1e-6 * K_MESH) as f32,
            lean: rng.uniform() as f32,
        }
    }
    /// `dturn` = shaft turns this sample; force in N
    #[inline]
    fn step(&mut self, dturn: f64) -> f32 {
        self.turn = wrap(self.turn + dturn);
        let x = self.turn * self.teeth;
        let i = x as usize;
        let fr = (x - i as f64) as f32;
        let teeth = self.teeth as usize;
        // turn < 1, so i < teeth but for rounding; no division needed
        let i = if i < teeth { i } else { 0 };
        let next = if i + 1 < teeth { i + 1 } else { 0 };
        let (a, b) = (self.error[i & 255], self.error[next & 255]);
        let blend = 0.5 - 0.5 * cos_turns(0.5 * fr);
        self.ripple * cos_turns(fr) * (1.0 + 0.3 * cos_turns(self.turn as f32 + self.lean)) + self.table * (a + (b - a) * blend)
    }
}

/// Forces of this sample, N.
#[derive(Clone, Copy, Debug, Default)]
pub struct Teeth {
    /// on the front of the block (timing gears, pumps)
    pub front: f32,
    /// on the gearbox bearings
    pub gearbox: f32,
    /// on the final drive's
    pub axle: f32,
    /// a wheel that sings: thrust on the wall that holds it
    pub song: f32,
}

struct Pump {
    /// strokes per crank turn, plunger area
    strokes: f64,
    area: f64,
    rail: (f64, f64),
    pressure: Pole,
}

pub struct Drives {
    sr: f64,
    ratios: Vec<f64>,
    kind: Body,
    straight: bool,
    clunk: f64,
    loose: bool,
    torque_max: f64,
    wheel: f64,
    final_drive: f64,
    timing: Option<Mesh>,
    song: Vec<Mesh>,
    oil: Mesh,
    ring: Mesh,
    input: Mesh,
    axle: Mesh,
    shafts: [Biquad; 2],
    active: i32,
    wanted: i32,
    fade: Pole,
    load: Pole,
    slow: Pole,
    swing: Pole,
    drag: Pole,
    pump: Option<Pump>,
    crank_turn: f64,
    cranking: bool,
    starter: Pole,
    idle_omega: f64,
    last_ripple: f32,
    gear_teeth: Vec<f64>,
}

impl Drives {
    pub fn new(cfg: &Cfg, rig: &Rig, size: &Size, sr: f64, rng: &mut Rng) -> Drives {
        let straight = cfg.straight_cut || rig.body == Body::Aircraft;
        // Transmission error: ground helical road gears 0.5-1.5 um, spur race
        // gears 2-8 um peak to peak; an automatic's planets share the load between them.
        let (ripple, table) = if straight {
            (1.5, 1.5)
        } else if cfg.gearbox_type == "at" {
            (0.18, 0.18)
        } else {
            (0.35, 0.35)
        };
        // Centre distance is fixed by the box, so the tooth sum is: ~62 for car
        // modules (2-2.75 mm on 75-90 mm centres).
        let ratios: Vec<f64> = cfg.gear_ratios.iter().map(|r| r.abs().max(0.2)).collect();
        let gear_teeth = ratios.iter().map(|r| (62.0 / (1.0 + r)).round().max(9.0)).collect();
        // Timing gears: ~40 teeth on the crank; the cams' uneven torque works
        // them.  0.8 um: ground gears.
        // A rotary has the phasing gears instead: 51 teeth on each rotor
        // walking round a fixed 34, 17 meshes per turn of the shaft, knocked to
        // and fro by the gas; coarse and loose.
        let timing = if rig.kind == Kind::Rotary {
            Some(Mesh::new(17.0, 1.0, 1.6, rng))
        } else {
            geared_timing(rig, size).then(|| Mesh::new(41.0, 0.5, 0.7, rng))
        };
        let newton = |n: f64| n / K_MESH * 1e6;
        let song = cfg.whine().iter().map(|(order, db)| {
            let n = SONG * 10f64.powf(db / 20.0);
            Mesh::new((2.0 * order).round(), newton(n), newton(0.1 * n), rng)
        }).collect();
        // A gerotor pump moves oil in 7-11 gulps a turn: +-8 % of 4.5 bar on
        // 10 cm2 is ~+-35 N, uneven lobe to lobe.
        let oil = Mesh::new(9.0, newton(20.0), newton(20.0), rng);
        let pump = match cfg.injection.as_str() {
            // Petrol: 10 mm plunger, 50 bar at idle to 200 at full load, three
            // or four lobes on the cam.  Diesel common rail: 8 mm, 300-1800.
            "direct" | "dual" | "piezo" => Some((2.0, 0.78e-4, (50e5, 200e5))),
            "diesel" => Some((1.5, 0.50e-4, (300e5, 1700e5))),
            _ => None,
        }
        .map(|(strokes, area, rail)| Pump { strokes, area, rail, pressure: Pole::tau(0.15, sr) });
        Drives {
            sr,
            ratios,
            kind: rig.body,
            straight,
            // Momentum of a gear going in (N.s): inertia of the driven shafts
            // (~2e-3 kg m2) times the speed step (30-60 rad/s) over the dogs'
            // radius (35 mm).  A synchro or a clutch pack spreads it out.
            clunk: match (cfg.gearbox_type.as_str(), cfg.straight_cut) {
                (_, true) => 1.6,
                ("single", _) => 0.9,
                ("manual", _) => 0.45,
                ("dct", _) => 0.20,
                _ => 0.08,
            },
            loose: cfg.gearbox_type == "manual" || cfg.straight_cut,
            torque_max: size.torque,
            wheel: cfg.wheel_radius.max(0.1),
            final_drive: cfg.final_drive.max(1.0),
            timing,
            song,
            oil,
            // starter pinion on the flywheel's ring gear, open and dry
            ring: Mesh::new(132.0, 1.0, 1.2, rng),
            input: Mesh::new(20.0, ripple, table, rng),
            axle: Mesh::new(13.0, 0.5 * ripple, 0.7 * table, rng),
            // Wheels ride on bent shafts and rolling bearings: above that
            // resonance (1-3 kHz) they stand still and the tooth force stays
            // inside the gear.
            shafts: [Biquad::lowpass(if straight { 2400.0 } else { 1700.0 }, 1.2, sr); 2],
            active: 0,
            wanted: 0,
            fade: Pole::tau(0.004, sr),
            load: Pole::tau(0.0015, sr),
            slow: Pole::tau(0.05, sr),
            swing: Pole::tau(0.05, sr),
            drag: Pole::tau(0.03, sr),
            pump,
            crank_turn: 0.0,
            cranking: false,
            starter: Pole::tau(0.012, sr),
            idle_omega: cfg.idle_rpm * PI / 30.0,
            last_ripple: 0.0,
            gear_teeth,
        }
    }

    /// `torque` on the crank and its ripple about the mean, Nm.
    #[inline]
    pub fn step(&mut self, bus: &Bus, torque: f64, ripple: f32, at: Targets, knocks: &mut Knocks) -> Teeth {
        let om = (bus.omega as f64).abs().min(3000.0);
        let turn = om / (2.0 * PI) / self.sr;
        let mut out = Teeth::default();
        // teeth never carry the engine's sharpest peaks: the flywheel stands
        // between; what is left is the ripple below ~100 Hz and the mean
        let carried = self.load.lp((torque / self.torque_max) as f32).abs().min(2.0);

        // --- timing gears and pumps -----------------------------------------
        if let Some(t) = &mut self.timing {
            let busy: f32 = bus.gas.cyl.iter().map(|c| pull(c.lift_in) + pull(c.lift_ex)).sum();
            out.front += t.step(turn) * (0.25 + 0.5 * busy + 0.5 * carried) * (om / 60.0).min(1.0) as f32;
        }
        if !self.song.is_empty() {
            let hard = (om / 800.0).min(1.3).powi(SONG_RISE) as f32;
            out.song = self.song.iter_mut().map(|m| m.step(0.5 * turn)).sum::<f32>() * hard;
        }
        // film pressure needs a few hundred rpm to build
        let oiled = (om / 60.0).min(1.0) as f32;
        out.front += self.oil.step(turn) * oiled;
        if let Some(p) = &mut self.pump {
            let throttle = bus.ecu.throttle.clamp(0.0, 1.0) as f64;
            let rail = p.pressure.lp((p.rail.0 + (p.rail.1 - p.rail.0) * throttle) as f32) as f64;
            let part = |x: f64| x - (x as i64) as f64;
            let before = part(self.crank_turn * p.strokes);
            let x = part((self.crank_turn + turn) * p.strokes);
            // the plunger is pushed for half of each stroke, then the spill
            // valve opens and the load drops: a sin^2 with a click at its end
            let push = if x < 0.5 { 0.5 - 0.5 * cos_turns(2.0 * x as f32) } else { 0.0 };
            out.front -= push * (p.area * rail) as f32 * oiled;
            if before < 0.5 && x >= 0.5 && om > 5.0 {
                knocks.strike(at.front, 0.0, 2.5e-3 * (rail / 100e5).sqrt(), 0.09e-3);
            }
        }
        self.crank_turn = 2.0 * wrap(0.5 * (self.crank_turn + turn));

        // --- starter ---------------------------------------------------------
        // Engaged from rest until the engine runs away from it.
        if om < 1.0 {
            self.cranking = bus.drive.ignition;
        } else if om > 0.6 * self.idle_omega || !bus.drive.ignition {
            self.cranking = false;
        }
        let on = self.starter.lp((self.cranking && om >= 1.0) as u8 as f32);
        if on > 1e-4 {
            // it works against each compression in turn
            let grind = (0.6 - 1.5 * ripple / self.torque_max as f32).clamp(0.15, 2.5);
            out.gearbox += self.ring.step(turn) * on * grind;
        }

        // --- gearbox -----------------------------------------------------------
        let gear = if self.kind == Body::Aircraft { 1 } else { bus.drive.gear };
        if gear != self.wanted {
            if gear != 0 {
                let speed = 0.4 + 0.6 * (om as f32 * PI as f32 / 1800.0).min(1.5) as f64;
                knocks.strike(at.gearbox, 0.004, self.clunk * speed, if self.straight { 0.6e-3 } else { 1.0e-3 });
                // the slack behind the dogs is taken up a moment later
                knocks.strike(at.gearbox, 0.017, -0.4 * self.clunk * speed, 2.2e-3);
            }
            self.wanted = gear;
        }
        let hold = self.fade.lp((self.wanted == self.active) as u8 as f32);
        if self.wanted != self.active && hold < 0.002 {
            self.active = self.wanted;
            let g = self.active.unsigned_abs() as usize;
            if g > 0 {
                self.input.teeth = self.gear_teeth[(g - 1).min(self.gear_teeth.len() - 1)];
            }
        }
        let clutch = if bus.drive.clutch.is_finite() { bus.drive.clutch.clamp(0.0, 1.0) } else { 1.0 };
        let driving = self.drag.lp(if self.active != 0 { clutch } else { 0.0 });
        // 0.06: oil drag alone keeps the free gears lightly in touch
        let grip = (0.06 + driving * (0.25 + 0.75 * carried)) * hold * (om / 40.0).min(1.0) as f32;
        let bite = self.input.step(turn) * grip;
        out.gearbox += self.shafts[0].run(bite);
        let road = bus.drive.speed as f64;
        let road = if road.is_finite() { road.abs().min(150.0) } else { 0.0 };
        let pinion = if self.active != 0 && self.kind != Body::Aircraft { road / self.wheel * self.final_drive } else { 0.0 };
        let g = self.ratios[(self.active.unsigned_abs().max(1) as usize - 1).min(self.ratios.len() - 1)] as f32;
        // the pinion carries the engine's torque times the gear
        let bite = driving * (0.15 + 0.35 * carried * g.min(3.0)) * hold * (pinion / 20.0).min(1.0) as f32;
        let bite = self.axle.step(pinion / (2.0 * PI) / self.sr) * bite;
        out.axle = self.shafts[1].run(bite);

        // --- rattle --------------------------------------------------------------
        // Free gears of a manual box, unloaded: when the crank's acceleration
        // changes sign they cross their 0.1 mm of backlash.
        let mean = self.slow.lp(torque as f32 / self.torque_max as f32).abs();
        let swing = self.swing.lp(ripple.abs()) as f64;
        let crossed = (ripple > 0.0) != (self.last_ripple > 0.0);
        self.last_ripple = ripple;
        if self.loose && crossed && mean < 0.12 && om > 20.0 && self.kind != Body::Aircraft {
            // 0.6 kg of gear at v = sqrt(2 a gap), 0.05 N.s for 150 Nm of
            // ripple on a 0.2 kg m2 flywheel; oil drag leaves about 0.3 of it
            let j = 0.3 * 0.05 * (swing / 150.0).sqrt() * (0.12 - mean as f64) / 0.12;
            knocks.strike(at.gearbox, 0.6e-3, j * if ripple > 0.0 { 1.0 } else { -1.0 }, 0.25e-3);
        }
        out
    }
}
