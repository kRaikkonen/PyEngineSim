//! The engine as a rigid body on its mounts, and the force that reaches the
//! body of the car.
//!
//! Five motions, each on its own spring (a mounting laid out round the torque
//! axis decouples them, which is what designers aim for): up-down, across,
//! roll about the crank, pitch, yaw.  Roll takes the torque reaction; pitch
//! and yaw the couples of threes, fives, sixes in V.
//!
//! Rubber is stiffer the faster it is worked: k0 at a hertz, about 1.6-2.2 k0
//! at 100 Hz and up (a hydraulic mount does the same more sharply).  Above a
//! few hundred hertz the bracket's own resonance helps vibration through.
//!
//! And it is stiffer the harder it is leant on.  Pulling in gear, the engine
//! pushes back against its mounts with crank torque times every ratio that sits
//! in the same casing; past a kilonewton or two the rubber runs into its snubber
//! and passes three or four times as much.  That is the hard edge a cabin takes
//! on under load, and why it is gone when the throttle closes.

use crate::size::Size;
use std::f64::consts::PI;
use v2_base::dsp::{Biquad, Pole};
use v2_base::{Body, Cfg};

/// What a mount is bolted to gives, too: 5-10 kN/mm at a car body's brackets, which
/// is why a mount is meant to be ten times softer.  Rubber at its stop is not, and a
/// third of what its 3.5 kN/mm would pass on is lost there.
const BRACKET: f64 = 8e6;

/// One motion: m x'' + c x' + k (1 + stiffening) x = F
#[derive(Clone, Copy, Debug)]
struct Dof {
    x: f64,
    v: f64,
    m: f64,
    k: f64,
    /// how much stiffer a quick push finds the rubber
    stiffer: f64,
    c: f64,
    creep: f64,
    a_creep: f64,
}

/// Rubber and its bracket, one behind the other.
#[derive(Clone, Copy, Debug)]
struct Series {
    /// stiffness of both at rest re the bracket's: 0 = bolted to something solid
    give: f64,
}

impl Series {
    /// Stiffness of both, re at rest, when the rubber is `h` times as stiff as it was.
    #[inline]
    fn stiff(self, h: f64) -> f64 {
        h / (1.0 - self.give + h * self.give)
    }
}

impl Dof {
    fn new(m: f64, k: f64, stiffer: f64, damping: f64, corner: f64, sr: f64) -> Dof {
        Dof {
            x: 0.0,
            v: 0.0,
            m,
            k,
            stiffer,
            c: 2.0 * damping * (k * m).sqrt(),
            creep: 0.0,
            a_creep: 1.0 - (-2.0 * PI * corner / sr).exp(),
        }
    }
    /// `hard`: how much stiffer than at rest the load has made the rubber; returns
    /// the force in the spring
    #[inline]
    fn step(&mut self, f: f64, hard: f64, on: Series, dt: f64) -> f64 {
        self.creep += self.a_creep * (self.x - self.creep);
        let (slow, quick) = (on.stiff(hard), on.stiff(hard * (1.0 + self.stiffer)));
        let s = self.k * (slow * self.x + (quick - slow) * (self.x - self.creep)) + self.c * self.v;
        self.v += (f - s) / self.m * dt;
        self.x += self.v * dt;
        s
    }
    pub fn hz(&self) -> f64 {
        (self.k / self.m).sqrt() / (2.0 * PI)
    }
}

pub struct Mounts {
    z: Dof,
    x: Dof,
    roll: Dof,
    pitch: Dof,
    yaw: Dof,
    dt: f64,
    /// half the distance between left and right mounts, m
    half: f64,
    /// strut / gearbox mount: arm it takes roll on, and its share of the roll
    arm: f64,
    share: f64,
    /// distance of the gearbox mount from the centre of mass
    tail: f64,
    /// height of the crank below the centre of mass
    drop: f64,
    /// Nm at the mounts per Nm at the crank, by gear, over the kilonewtons
    /// (as Nm of roll) at which the rubber is twice as stiff; and the most it
    /// gets
    lean: Vec<f64>,
    snub: f64,
    hard: Pole,
    k_local: f64,
    k_strut: f64,
    /// how much stiffer a quick push finds them
    quick: f64,
    on: Series,
    flex: [f64; 3],
    leak: f64,
    bracket: [Biquad; 3],
    fast: [Pole; 3],
    /// where the downpipe leaves: (across, back) from the centre of mass
    outlet: (f64, f64),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Felt {
    pub left: f32,
    pub right: f32,
    pub strut: f32,
    /// rigid-body velocity up and across (m/s)
    pub vz: f64,
    pub vx: f64,
    /// velocity and displacement at the exhaust outlet, vertical
    pub outlet: (f64, f64),
}

impl Mounts {
    pub fn new(cfg: &Cfg, size: &Size, body: Body, sr: f64) -> Mounts {
        let m = size.total_mass();
        // Bounce, roll, pitch in Hz, how much stiffer at speed, damping ratio.
        // Road: 11 Hz, i.e. ~300 N/mm a mount (range 150-400; textbook bounce
        // 6-12, roll 8-15), 2.5 times that at 100 Hz (hydraulic 2-3, plain
        // rubber 1.4-2).  Race cars: solid or 90A polyurethane on a seam-
        // welded shell.  A single-seater's engine IS the chassis.
        let (bounce, roll, stiffer, zeta) = match body {
            Body::Formula => (140.0, 170.0, 0.2, 0.05),
            Body::Aircraft => (14.0, 12.0, 0.9, 0.08),
            Body::Truck => (9.0, 10.0, 1.2, 0.09),
            // (not a track car made from a road car down to its double clutch: with
            // these an FXX K had crank speed in its cabin 10 dB above a recorded one's)
            Body::Car if size.race && cfg.gearbox_type != "dct" => (32.0, 38.0, 0.6, 0.06),
            // A transverse four of 169 kg stands on 156 + 105 + 168 N/mm: 8.0 Hz
            // up and down, and rolls at 12.5-13.4 Hz (source: 2025,
            // extrica.com/article/24549, tables 2, 6 and 7).
            Body::Car if size.transverse => (8.0, 13.0, 1.5, 0.12),
            Body::Car => (11.0, 13.0, 1.5, 0.12),
        };
        // A transverse engine's roll is caught not by the fluid in the main
        // mounts but by the plain rubber of torque rods and stops, 1.5 times
        // its static rate at 100 Hz (source: US 6858675, comparative samples
        // 1.30-1.53; the damped compounds go to 2.5).
        let stiffer_roll = if body == Body::Car && size.transverse && !size.race { 0.5 } else { stiffer };
        let k = |hz: f64, m: f64| m * (2.0 * PI * hz).powi(2);
        // solid cylinder-ish: radii of gyration from the outline
        let gyr = ((size.height.powi(2) + size.width.powi(2)) / 12.0).sqrt() * 1.05;
        let whole = size.length + size.gearbox_length;
        let long = (whole * whole / 12.0 + gyr * gyr * 0.5).sqrt();
        let (i_roll, i_long) = (m * gyr * gyr, m * long * long);
        let corner = 60.0;
        let dof = |m: f64, hz: f64| Dof::new(m, k(hz, m), stiffer, zeta, corner, sr);
        let half = (0.5 * size.width + 0.06).clamp(0.22, 0.45);
        let transverse = size.transverse;
        // bracket and mount core: a few kg on the bracket's bending
        let f_br = if size.race { 620.0 } else { 430.0 } * (230.0 / m).powf(0.2);
        let k_mount = k(bounce, m) / 3.0;
        let (arm, share) = if transverse { (0.42, 0.6) } else { (0.35, 0.12) };
        // The final drive reacts on the same mounts wherever the gearbox and it
        // are one casting: every transverse and every mid or rear engine.
        let whole_drive = if transverse || cfg.engine_layout != "front" { cfg.final_drive.max(1.0) } else { 1.0 };
        // static load at which a road mount's stiffness has doubled, N (1-2.5 kN),
        // as roll torque.  Check: a transverse car's strut gains 385/1700 =
        // 0.23 N/mm per N here; US 9158868 gives 0.15 up to 7 kN, 0.25 above.
        let knee = 1700.0 * if transverse { arm / share } else { 2.0 * half };
        let lean = cfg.gear_ratios.iter().map(|g| g.abs().max(0.2) * whole_drive / knee).collect();
        Mounts {
            z: dof(m, bounce),
            x: dof(m, 0.8 * bounce),
            roll: Dof::new(i_roll, k(roll, i_roll), stiffer_roll, zeta, corner, sr),
            pitch: dof(i_long, 1.15 * bounce),
            yaw: dof(i_long, 0.95 * bounce),
            dt: 1.0 / sr,
            half,
            // a transverse engine's roll is caught fore-aft by a torque rod
            // half a metre from the axis; a longitudinal one leans on its
            // left and right mounts and only a little on the gearbox's
            arm,
            share,
            lean,
            // solid and polyurethane mounts have no soft travel to use up
            snub: match body {
                Body::Car if !size.race => 4.0,
                Body::Truck => 3.0,
                _ => 1.0,
            },
            hard: Pole::hz(4.0, sr),
            tail: 0.55 * whole,
            drop: 0.25 * size.height,
            k_local: k_mount,
            k_strut: 0.6 * k_mount,
            quick: 1.0 + stiffer,
            // (no car body under it, or no rubber to speak of: nothing to add)
            on: Series { give: if body == Body::Car && !size.race { k_mount / BRACKET } else { 0.0 } },
            flex: [0.0; 3],
            leak: (-2.0 * PI * 15.0 / sr).exp(),
            bracket: [1.0, 1.13, 0.84].map(|r| Biquad::bandpass(f_br * r, 7.0, sr)),
            fast: [Pole::hz(2500.0, sr); 3],
            outlet: (0.5 * size.width, 0.3 * size.length),
        }
    }

    /// Free force and couples on the engine (N, Nm), and the casting's own
    /// velocity at the three bosses.
    #[inline]
    pub fn step(&mut self, fx: f64, fz: f64, torque: f64, pull: (f32, i32), pitch: f64, yaw: f64, boss: [f32; 3]) -> Felt {
        let dt = self.dt;
        // `pull`: mean crank torque and the gear it goes through
        let g = pull.1.unsigned_abs() as usize;
        let lean = if g == 0 { 0.0 } else { self.lean.get(g - 1).or(self.lean.last()).copied().unwrap_or(0.0) * pull.0 as f64 };
        let hard = self.hard.lp((1.0 + lean * lean).min(self.snub) as f32) as f64;
        let hard = hard.max(1.0);
        // up-down and across work the same rubber, half of it in the loaded
        // direction
        let half = 0.5 + 0.5 * hard;
        let on = self.on;
        let sz = self.z.step(fz, half, on, dt);
        let sx = self.x.step(fx, half, on, dt);
        // torque reaction, and side force acting at crank height
        let sr = self.roll.step(-torque + fx * self.drop, hard, on, dt);
        let sp = self.pitch.step(pitch, half, on, dt);
        let sy = self.yaw.step(yaw, half, on, dt);
        // three supports carry the weight and bounce: 40/40/20
        let side = sr * (1.0 - self.share) / (2.0 * self.half);
        let nod = 0.5 * sp / self.tail;
        let mut f = [
            0.40 * sz + side + 0.5 * nod,
            0.40 * sz - side + 0.5 * nod,
            0.6 * sx + sr * self.share / self.arm + sy / self.tail,
        ];
        let quick = on.stiff(half * self.quick);
        for i in 0..3 {
            self.flex[i] = self.flex[i] * self.leak + boss[i] as f64 * dt;
            f[i] += self.flex[i] * quick * if i < 2 { self.k_local } else { self.k_strut };
        }
        let mut out = [0.0f32; 3];
        for i in 0..3 {
            let x = f[i] as f32;
            // bracket: +9 dB over a band at its resonance, isolating above
            out[i] = self.fast[i].lp(x + 1.8 * self.bracket[i].run(x));
        }
        Felt {
            left: out[0],
            right: out[1],
            strut: out[2],
            vz: self.z.v,
            vx: self.x.v,
            outlet: (
                self.z.v + self.roll.v * self.outlet.0 - self.pitch.v * self.outlet.1,
                self.z.x + self.roll.x * self.outlet.0 - self.pitch.x * self.outlet.1,
            ),
        }
    }
    /// bounce and roll frequency, Hz
    pub fn tuning(&self) -> (f64, f64) {
        (self.z.hz(), self.roll.hz())
    }
}
