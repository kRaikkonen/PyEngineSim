//! Everything that travels through metal.
//!
//! ```text
//! FORCES      crank.rs     gas, inertia, side thrust, balance, torque
//!             impacts.rs   piston slap, valves, injectors, chain
//!             chamber.rs   the charge sloshing when it burns too fast
//!             drives.rs    gear teeth, pumps, starter, shift clunk
//!             belt.rs      alternator, cooling fan
//! STRUCTURES  casting.rs   block, head, crank: the modes they excite
//!             covers.rs    cam covers, sump, front cover, intake shell
//!             exhaust.rs   header tubes, pipe, silencer, shield, hangers
//!             gearcase.rs  gearbox and axle
//! OUT         radiate.rs   surface velocity -> Pa at 1 m
//!             mounts.rs    rigid body on rubber -> N on the body
//! ```
//!
//! size.rs holds what the cfg leaves unsaid, material.rs the elastic data,
//! modal.rs the resonator bank, pulse.rs the shape of a knock.

mod belt;
mod casting;
mod chamber;
mod covers;
pub mod crank;
mod drives;
mod exhaust;
mod gearcase;
mod impacts;
pub mod material;
pub mod modal;
mod mounts;
pub mod pulse;
pub mod radiate;
pub mod size;

use casting::{At, Inputs, Seat, DIPOLE, FACE, MONOPOLE, OUTPUTS};
use v2_base::bus::FACES;
use v2_base::dsp::{Biquad, Pole, Rng};
use v2_base::{Bus, Cfg, Rig, MAX_CYL};

pub struct Metal {
    n: usize,
    crank: crank::Crank,
    impacts: impacts::Impacts,
    drives: drives::Drives,
    belt: belt::Belt,
    chambers: chamber::Chambers,
    knocks: pulse::Knocks,
    ports: Inputs,
    at: impacts::Targets,
    force: Vec<f32>,
    casting: modal::Bank,
    seen: [f32; OUTPUTS],
    covers: covers::Covers,
    shells: exhaust::Shells,
    port_of: [usize; MAX_CYL],
    gearcase: gearcase::Gearcase,
    mounts: mounts::Mounts,
    shake: f32,
    dipole: Biquad,
    monopole: radiate::Monopole,
    sides: [radiate::Monopole; FACES],
    mean_torque: Pole,
    wake: f64,
    wake_step: f64,
}

/// Counts and tunings, for reports and tests.
#[derive(Clone, Debug)]
pub struct Anatomy {
    pub casting_modes: usize,
    pub cover_modes: usize,
    pub exhaust_modes: usize,
    pub gearcase_modes: usize,
    pub bounce_hz: f64,
    pub roll_hz: f64,
    /// one piston assembly, kg
    pub reciprocating: f64,
}

impl Metal {
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Metal {
        // each engine is one individual: castings, clearances and tooth errors
        // follow from its name
        let seed = cfg.name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x1000_0000_01b3));
        let mut rng = Rng::new(seed);
        let size = size::Size::new(cfg, rig);
        let crank = crank::Crank::new(cfg, rig, &size, sr, &mut rng);
        let seats: Vec<Seat> = crank
            .throws
            .iter()
            .map(|t| Seat { ux: t.ux, uz: t.uz, axial: t.axial, second_bank: rig.banks == 2 && t.ux > 0.0 })
            .collect();
        let mass: Vec<f64> = crank.throws.iter().map(|t| t.mass).collect();
        let ports = Inputs { n: rig.n };
        let at = impacts::Targets { tick: ports.tick(0), liner: ports.liner(0), main_x: ports.main_x(0), main_z: ports.main_z(0), front: ports.front(), gearbox: ports.count(), joint: ports.count() + 1 };
        let mut port_of = [0; MAX_CYL];
        for k in (0..rig.n).rev() {
            port_of[rig.port[k]] = k;
        }
        let body = radiate::sphere_radius(size.surface);
        let (casting, hosts) = casting::build(rig, &size, &seats, sr, &mut rng);
        Metal {
            n: rig.n,
            impacts: impacts::Impacts::new(cfg, rig, &size, &mass, sr, &mut rng),
            drives: drives::Drives::new(cfg, rig, &size, sr, &mut rng),
            belt: belt::Belt::new(cfg, rig, sr),
            chambers: chamber::Chambers::new(cfg, sr),
            knocks: pulse::Knocks::new(sr),
            force: vec![0.0; ports.count() + 3],
            ports,
            at,
            casting,
            seen: [0.0; OUTPUTS],
            covers: covers::Covers::new(cfg, rig, &size, &hosts, sr, &mut rng),
            shells: exhaust::Shells::new(cfg, rig, &size, sr, &mut rng),
            port_of,
            gearcase: gearcase::Gearcase::new(&size, rig.body, sr, &mut rng),
            mounts: mounts::Mounts::new(cfg, &size, rig.body, sr),
            // a shaking body, its velocity seen from any side: 1/sqrt 3
            shake: (radiate::gain(size.surface, 1.0) / 3f64.sqrt()) as f32,
            dipole: radiate::dipole(body, sr),
            monopole: radiate::Monopole::new(body, sr),
            sides: [radiate::Monopole::new(body, sr); FACES],
            mean_torque: Pole::tau(0.25, sr),
            wake: 0.0,
            wake_step: 1.0 / (0.06 * sr),
            crank,
        }
    }

    pub fn anatomy(&self) -> Anatomy {
        let (bounce_hz, roll_hz) = self.mounts.tuning();
        Anatomy {
            casting_modes: self.casting.len,
            cover_modes: self.covers.modes(),
            exhaust_modes: self.shells.modes(),
            gearcase_modes: self.gearcase.modes(),
            bounce_hz,
            roll_hz,
            reciprocating: self.crank.throws[0].mass,
        }
    }

    /// Every part's modes, pitch (Hz) and loss, for reports and tests.
    pub fn census(&self) -> Vec<(&'static str, Vec<(f64, f64)>)> {
        vec![
            ("casting", self.casting.list.clone()),
            ("covers", self.covers.list()),
            ("exhaust", self.shells.list()),
            ("gearcase", self.gearcase.list()),
        ]
    }
    /// A hammer: `momentum` N.s in `contact` s on the deck over cylinder `k`
    /// (`deck`), or on its main bearing from above.  For tests.
    pub fn hammer(&mut self, deck: bool, k: usize, momentum: f64, contact: f64) {
        self.knocks.strike(if deck { self.at.tick } else { self.at.main_z } + k, 0.0, momentum, contact);
    }
    /// The casting's velocities at its stations (`casting::At`), m/s.
    pub fn stations(&self) -> &[f32] {
        &self.seen[..casting::STATIONS]
    }

    /// One sample.  Reads drive, crank, ecu, boost, gas; writes bus.metal.
    pub fn step(&mut self, bus: &mut Bus) {
        // the engine's weight and torque come onto the springs over 60 ms, or
        // the first sample of a render would be a hammer blow
        self.wake = (self.wake + self.wake_step).min(1.0);
        let n = self.n;
        self.crank.step(bus, self.wake);
        let f = &self.crank.f;
        let ripple = f.torque as f32 - self.mean_torque.lp(f.torque as f32);

        self.impacts.step(bus, f, self.at, &mut self.knocks);
        let teeth = self.drives.step(bus, f.torque, ripple, self.at, &mut self.knocks);

        let p = &self.ports;
        self.force[p.gas(0)..p.gas(0) + n].copy_from_slice(&f.gas[..n]);
        self.force[p.main_x(0)..p.main_x(0) + n].copy_from_slice(&f.main_x[..n]);
        self.force[p.main_z(0)..p.main_z(0) + n].copy_from_slice(&f.main_z[..n]);
        self.force[p.liner(0)..p.liner(0) + n].copy_from_slice(&f.side[..n]);
        self.force[p.tick(0)..p.tick(0) + n].fill(0.0);
        self.chambers.add_to(&f.gas, &mut self.force[p.tick(0)..p.tick(0) + n]);
        self.force[p.end(0)..p.end(0) + 4].copy_from_slice(&f.ends);
        self.force[p.front()] = teeth.front;
        self.force[self.at.gearbox..].fill(0.0);
        self.shells.warm(bus, self.at, &mut self.knocks);
        self.knocks.add_to(&mut self.force);
        let knock = self.force[self.at.gearbox];
        let ticks = [self.force[self.at.joint], self.force[self.at.joint + 1]];

        self.casting.step(&self.force[..self.at.gearbox], &mut self.seen);
        let v = &self.seen;
        let (cover, intake) = self.covers.step(v, if bus.gas.ac_plenum.is_finite() { bus.gas.ac_plenum.clamp(-1e5, 1e5) } else { 0.0 });
        let felt = self.mounts.step(
            // a gear going in shoves the whole powertrain, too
            f.fx + knock as f64,
            f.fz,
            f.torque,
            (f.torque as f32 - ripple, bus.drive.gear),
            f.pitch,
            f.yaw,
            [v[At::MountL as usize], v[At::MountR as usize], v[At::Strut as usize]],
        );
        let rigid = self.shake * (0.8 * felt.vz + 0.6 * felt.vx) as f32;
        let (header, pipe, hanger) = self.shells.step(bus, &self.port_of, v, felt.outlet, ticks);
        let case = self.gearcase.step(teeth.gearbox, knock, teeth.axle, v[At::Rear as usize], teeth.song);

        let belt = self.belt.step(bus);
        let out = &mut bus.metal;
        out.block = self.dipole.run(rigid + v[DIPOLE]) + self.monopole.run(v[MONOPOLE]) + cover.iter().sum::<f32>() + belt;
        out.face = std::array::from_fn(|i| self.sides[i].run(v[FACE + i]) + cover[i]);
        out.face[v2_base::bus::FRONT] += belt;
        out.header_shell = header;
        out.pipe_shell = pipe;
        out.intake_shell = intake;
        out.gearbox = case;
        out.mount = [felt.left, felt.right];
        out.strut = felt.strut;
        out.hanger = hanger;
        out.torque_ripple = ripple;
    }
}
