//! The sheet-metal of the exhaust: header tubes, collectors, main pipe,
//! silencer shell, heat shield, and the whole system swinging on its hangers.
//!
//! What shakes a pipe wall:
//!  * sound pressure inside.  A perfectly round tube would only stretch, and
//!    by nothing; real tubes come out of the bender 2-5 % oval, and an oval
//!    tube is blown rounder: generalised force p pi (n^2-1) eps R w L.  The
//!    sound inside is itself a wave as long as the tube or shorter; only where
//!    its phase runs along with the wall's half-waves does it push: `Fit`.
//!  * the pulse turning a bend pushes on it with p A sqrt 2.
//!  * the head it is bolted to.
//!  * its own heat: a wall that grows or shrinks sticks in flanges and slip
//!    joints and lets go with a tick.
//! Gauge, diameter, modulus at running temperature and density set the pitch
//! of every mode; that is all that makes titanium sound like titanium.

use crate::casting::At;
use crate::impacts::Targets;
use crate::material::{Material, ALUMINIUM, GREY_IRON};
use crate::modal::{plate_hz, ring_hz, Bank, Builder};
use crate::pulse::Knocks;
use crate::radiate::{gain, plate_sigma, sphere_radius, tube_sigma, Monopole};
use crate::size::Size;
use std::f64::consts::PI;
use v2_base::dsp::{Pole, Rng};
use v2_base::{Body, Bus, Cfg, Rig, MAX_CYL, P_ATM};

/// inputs: sound pressure at each port, in 4 collectors, 4 pipes, silencer;
/// acceleration of 4 head stations and of the pipe's front end; shield knocks
const PORT: usize = 0;
const COLL: usize = MAX_CYL;
const PIPE: usize = COLL + 4;
const BOX: usize = PIPE + 4;
const HEAD: usize = BOX + 1;
const FRONT: usize = HEAD + 4;
const SHIELD: usize = FRONT + 1;
const INPUTS: usize = SHIELD + 1;
/// outputs: header sound, pipe sound, pipe velocity at the hangers, header
/// velocity where the shield sits
const OUTPUTS: usize = 4;

#[derive(Clone, Copy)]
struct Tube {
    mat: Material,
    h: f64,
    r: f64,
    len: f64,
    /// speed of sound in the gas inside (m/s)
    inside: f64,
    /// What a bend does to the pitch of its oval modes.  Flattening a curved
    /// tube also stretches it (von Karman): at a wall of 1-1.6 mm, bent to 2-4
    /// radii, they sit 1.2-1.8 times higher than in the straight; 1 = straight.
    bent: f64,
}

impl Tube {
    /// How well the sound inside at `f` fits `m` half-waves of wall:
    /// |integral of sin(m pi x) e^{ikLx} over 0..1|, averaged over the phase in
    /// which the ends catch it.  1/2 where both run along together, falling
    /// away on either side.
    fn fit(&self, f: f64, m: usize) -> f64 {
        let mp = m as f64 * PI;
        let ratio = (2.0 * PI * f / self.inside * self.len / mp).powi(2);
        2f64.sqrt() / mp / ((1.0 - ratio).powi(2) + 8.0 * ratio / (mp * mp)).sqrt()
    }
}

/// Walls grow and shrink with the gas: strain piles up in flanges and slip
/// joints until one of them lets go.
struct Heat {
    /// wall temperature (K), headers and pipe
    wall: [f64; 2],
    /// strain waiting in the joints and what they will bear (m)
    held: [f64; 2],
    limit: [f64; 2],
    /// growth per kelvin (m/K)
    grow: [f64; 2],
    full: f64,
    /// it is looked at once in `EVERY` samples
    dt: f64,
    wait: usize,
    begun: bool,
    rng: Rng,
}

impl Heat {
    /// time constants (s) of a 1-1.6 mm wall: gas side at full flow, and
    /// outside to the air of the bay or the road
    const EVERY: usize = 64;
    const GAS: [f64; 2] = [25.0, 45.0];
    const AIR: [f64; 2] = [130.0, 100.0];

    #[inline]
    fn step(&mut self, bus: &Bus, at: Targets, knocks: &mut Knocks) {
        self.wait = (self.wait + 1) % Heat::EVERY;
        if self.wait != 0 {
            return;
        }
        let gas = bus.gas.t_coll[0] as f64;
        let air = bus.gas.air as f64;
        if !(gas.is_finite() && air.is_finite()) {
            return;
        }
        if !self.begun {
            self.begun = true;
            let warm = bus.drive.coolant_c > 60.0;
            self.wall = if warm { [600.0, 430.0] } else { [290.0; 2] };
        }
        // turbulent heat transfer goes with flow^0.8; the square root of the
        // square root twice over is near enough and cheap
        let flow = (air / self.full).clamp(0.0, 1.5);
        let flow = flow.sqrt() * flow.sqrt().sqrt();
        for i in 0..2 {
            let hot = if i == 0 { gas } else { 0.72 * gas + 85.0 }.clamp(250.0, 1400.0);
            let rate = flow * (hot - self.wall[i]) / Heat::GAS[i] - (self.wall[i] - 310.0) / Heat::AIR[i];
            self.wall[i] += rate * self.dt;
            self.held[i] += rate * self.dt * self.grow[i];
            if self.held[i].abs() > self.limit[i] {
                // A joint keeps most of its grip: a tenth of the travel jumps,
                // a micron or two of a tube of 3e7 N/m, in 0.1 ms: some
                // 1.5 mN.s (estimate, 0.5-5)
                let j = 1.5e-3 * self.held[i].signum() * (0.4 + 1.2 * self.rng.uniform());
                knocks.strike(at.joint + i, 0.0, j, 0.12e-3);
                self.held[i] = 0.0;
                self.limit[i] = 1e-6 * (8.0 + 40.0 * self.rng.uniform());
            }
        }
    }
}

pub struct Shells {
    bank: Bank,
    force: [f32; INPUTS],
    mean: [Pole; MAX_CYL],
    last_head: [f32; 4],
    last_front: f32,
    last_header: f32,
    out: [f32; OUTPUTS],
    n: usize,
    sr: f32,
    hp: [Monopole; 2],
    shield: Option<Shield>,
    heat: Heat,
    /// acceleration of the headers' and the pipe's end per newton of a joint
    jerk: [f32; 2],
    pub hangers: Hangers,
}

/// A thin heat shield on its bolts: a spring-mass with a gap to the pipe on
/// either side.  Silent until the shaking exceeds the gap.
struct Shield {
    x: f64,
    v: f64,
    w2: f64,
    damp: f64,
    gap: f64,
    contact: f64,
    dt: f64,
    mass: f64,
}

/// The system as a rigid body on rubber, plus the pipe's own bending.
pub struct Hangers {
    x: f64,
    v: f64,
    flex: f64,
    mass: f64,
    k: f64,
    c: f64,
    k_front: f64,
    bend_area: f64,
    creep: f64,
    dt: f64,
    stiffen: Pole,
}

/// `bends`: bending modes; `ovals`: (waves round the section, half-waves along);
/// `drive`: the pressure input; `base`: what shakes its ends; `out`: which sound
/// it makes; `side`: its velocity at the hangers and at the shield.
#[allow(clippy::too_many_arguments)]
fn tube_modes(b: &mut Builder, t: Tube, bends: &[usize], ovals: &[(usize, usize)], drive: usize, base: &[(usize, f64)], out: (usize, &Monopole), side: [f64; 2], rng: &mut Rng) {
    let area = PI * t.r * t.r;
    let skin = 2.0 * PI * t.r * t.len;
    let line = 2.0 * PI * t.r * t.h * t.mat.rho;
    // clamped at the flange, held at the collector: beta L = 3.93, 7.07 ...
    for m in bends {
        let bl = (*m as f64 + 0.25) * PI;
        // a bent tube is shorter between its nodes and softer round the bend;
        // the two roughly cancel: +-10 %
        let f = bl * bl / (2.0 * PI * t.len * t.len) * t.mat.c_bar() * t.r / 2f64.sqrt() * (1.0 + 0.10 * rng.white() as f64);
        let mass = 0.5 * line * t.len;
        let mut s = [0.0; INPUTS];
        s[drive] = area * 2f64.sqrt() * (0.6 + 0.4 * rng.uniform()) / *m as f64;
        for (i, w) in base {
            // 1.57 for a tube shaken bodily; gasket and flange weight let half
            // of it through (range 0.3-0.8)
            s[*i] = -w * mass * 0.8 / *m as f64;
        }
        let mut o = [0.0; OUTPUTS];
        let sign = if rng.white() > 0.0 { 1.0 } else { -1.0 };
        o[out.0] = sign * 0.5 * gain(skin, tube_sigma(f, t.r, 1)) / out.1.at(f);
        o[2] = side[0] / *m as f64;
        o[3] = side[1];
        // bending works the flange, its gasket and the slip joints, which an
        // oval mode does not: 0.04-0.1
        b.add(f, t.mat.eta * 2.5, mass, &s, &o);
    }
    for (n, m) in ovals {
        // the ends hold the section round: axial half-waves stiffen it
        let ring = ring_hz(t.mat.c_plate(), t.h, t.r, *n);
        let k = *m as f64 * PI * t.r / t.len / *n as f64;
        let shell = t.mat.c_plate() / (2.0 * PI * t.r) * k * k;
        // hand-fitted tube: +-12 % from one to the next
        let f = (ring * ring + shell * shell).sqrt() * t.bent * (1.0 + 0.12 * rng.white() as f64);
        let mass = line * t.len * 0.25 * (1.0 + 1.0 / (n * n) as f64);
        // ovality of a mandrel-bent, welded tube: 2-5 % of the radius in the
        // bends, under 1 % between them, so 2.5 % over all; higher orders of
        // the section's error are smaller
        let eps = 0.025 * (2.0 / *n as f64).powi(2) * (0.7 + 0.6 * rng.uniform());
        let mut s = [0.0; INPUTS];
        s[drive] = PI * (n * n - 1) as f64 * eps * t.r * t.len * t.fit(f, *m);
        let mut o = [0.0; OUTPUTS];
        let sign = if rng.white() > 0.0 { 1.0 } else { -1.0 };
        o[out.0] = sign * 0.5 * gain(skin, tube_sigma(f, t.r, *n)) / out.1.at(f);
        b.add(f, t.mat.eta, mass, &s, &o);
    }
}

impl Shells {
    pub fn new(cfg: &Cfg, rig: &Rig, size: &Size, sr: f64, rng: &mut Rng) -> Shells {
        let (mat, usual) = Material::exhaust(&cfg.wall_material);
        let gauge = if cfg.wall_thickness_mm > 0.0 { cfg.wall_thickness_mm } else { usual } * 1e-3;
        // Primary bore: about 0.21 of the cylinder's (36 mm on an 86), never
        // wider than the system it feeds.
        let primary = (0.215 * size.bore).min(1.05 * cfg.exhaust_radius_m).max(0.012);
        let sound = |kelvin: f64| (1.33 * 287.0 * kelvin).sqrt();
        // gas side 750-950 C; walls run cooler: 650 at the head, 350 along the
        // floor, a turbo engine's manifold 750
        let hot = if cfg.is_turbo() { 750.0 } else { 650.0 };
        // Turbo road cars hang the turbine on a cast manifold, 4.5 mm thick; a
        // manifold cast into the head leaves only the turbine's flange.
        let cast = cfg.is_turbo() && !size.race && cfg.wall_material == "steel";
        let r = Tube {
            mat: if cast { GREY_IRON.hot(hot) } else { mat.hot(hot) },
            h: if cast { 4.5e-3 } else { gauge },
            r: primary,
            len: if cfg.integrated_manifold { 0.08 } else { cfg.exhaust_primary_m.clamp(0.08, 1.2) },
            inside: sound(1100.0),
            bent: 1.0,
        };
        let header_skin = 2.0 * PI * r.r * r.len * rig.ports as f64;
        let drawn = cfg.exhaust_design.as_ref().filter(|_| !rig.stubs);
        let pipes = (cfg.exhaust_channels.round() as usize).clamp(1, 2).min(rig.collectors.len().max(1));
        let runs = if rig.stubs { 0 } else { pipes };
        let run_len = (cfg.exhaust_total_m - cfg.exhaust_primary_m).max(0.3);
        let pipe = Tube { mat: mat.hot(350.0), h: if cast { usual * 1e-3 } else { gauge }, r: cfg.exhaust_radius_m.max(0.015), len: run_len, inside: sound(800.0), bent: 1.0 };
        // the player's own pipe: length, bore, sheet and metal
        let runs = drawn.map_or(runs, |d| d.paths.len());
        let run_len = drawn.map_or(run_len, |d| d.paths.iter().map(|p| p.length()).sum::<f64>() / runs as f64);
        let (pipe_mat, pipe) = match drawn {
            None => (mat, pipe),
            Some(d) => {
                let m = Material::exhaust(&d.material).0;
                (m, Tube { mat: m.hot(350.0), h: d.wall, r: d.radius, len: run_len, ..pipe })
            }
        };
        // the largest can: gas volume, wool in it
        let can = match drawn {
            None => (cfg.muffler_volume_m3, cfg.muffler_type == "absorptive"),
            Some(d) => d
                .boxes
                .iter()
                .map(|b| (PI / 4.0 * b.diameter * b.diameter * b.length, b.kind == v2_base::design::BoxType::Perforated))
                .fold((0.0, false), |a, b| if b.0 > a.0 { b } else { a }),
        };
        let hp = [
            Monopole::new(sphere_radius(header_skin.max(0.02)), sr),
            Monopole::new(sphere_radius((2.0 * PI * pipe.r * pipe.len).max(0.05)), sr),
        ];

        let mut b = Builder::new(sr, INPUTS, OUTPUTS);
        // an aero engine's stubs sit in slip joints on their own cylinders
        let bolted = if rig.body == Body::Aircraft { 0.4 } else { 1.0 };
        let runners: Vec<(usize, Tube)> = (0..rig.ports.min(MAX_CYL))
            // no two runners are bent alike
            .map(|p| (p, Tube { len: r.len * (1.0 + 0.12 * rng.white() as f64), h: r.h * (1.0 + 0.04 * rng.white() as f64), ..r }))
            .collect();
        let share = 1.0 / rig.ports as f64;
        for (p, t) in &runners {
            let k = (0..rig.n).find(|k| rig.port[*k] == *p).unwrap_or(0);
            let head = HEAD + 2 * rig.bank[k].min(1) + (rig.axial[k] < 0.0) as usize;
            tube_modes(&mut b, *t, &[1, 2], &[], PORT + p, &[(head, bolted)], (0, &hp[0]), [0.0, share], rng);
        }
        // Round the section it is two tubes: the straight run and the bend.
        // (Modes that hear the same inputs lie together: see modal.rs.)
        for (p, t) in &runners {
            let half = Tube { len: 0.5 * t.len, ..*t };
            let bend = Tube { bent: 1.5 + 0.3 * rng.white() as f64, ..half };
            // a cast one is short and stiff: its higher ovals are out of hearing
            let straight: &[(usize, usize)] = match rig.ports {
                _ if cast => &[(2, 1)],
                0..=5 => &[(2, 1), (2, 2), (3, 1)],
                7 | 8 => &[(2, 1), (2, 2)],
                // ten and more unlike runners are a dense enough choir
                _ => &[(2, 1)],
            };
            tube_modes(&mut b, half, &[], straight, PORT + p, &[], (0, &hp[0]), [0.0; 2], rng);
            tube_modes(&mut b, bend, &[], &[(2, 1)], PORT + p, &[], (0, &hp[0]), [0.0; 2], rng);
        }
        // The merge: primaries formed into one mouth and a cone behind it, a
        // short, wide, double-welded piece; a turbine housing where there is a
        // turbine.  The pressure in it belongs to all of them.
        for (c, feeds) in rig.collectors.iter().enumerate().take(if rig.stubs { 0 } else { 4 }) {
            let mouth = (feeds.len().min(4) as f64).sqrt() * r.r;
            let t = Tube {
                h: if cast { 6.0e-3 } else { 1.2 * r.h },
                r: 0.5 * (mouth + cfg.exhaust_radius_m.max(0.015)),
                len: if cast { 0.12 } else { 0.20 },
                ..r
            };
            tube_modes(&mut b, t, &[], if cast || rig.ports > 8 { &[(2, 1), (3, 1)] } else { &[(2, 1), (2, 2), (3, 1)] }, COLL + c, &[], (0, &hp[0]), [0.0, 0.0], rng);
        }
        // A flex joint lets the engine move without the pipe; without one the
        // downpipe passes nearly everything.
        let through = if cfg.flex_pipe || cfg.is_turbo() { 0.12 } else { 0.5 };
        // a pipe split in two hears the one in front of it
        let feed = |c: usize| c.min(rig.collectors.len().max(1) - 1);
        for c in 0..runs {
            let t = Tube { len: pipe.len * (1.0 + 0.05 * rng.white() as f64), ..pipe };
            // long spans: many bending modes, the low ones felt on the hangers
            let side = [0.7 / runs as f64, 0.0];
            tube_modes(&mut b, t, &[1, 2, 3, 4], &[], PIPE + feed(c), &[(FRONT, through)], (1, &hp[1]), side, rng);
            // The section's own modes stop at every bend, bracket and weld,
            // some 40-80 cm apart, and each length has its own: front pipe,
            // catalyst's ends, link pipe and tail are not of one bore (+-15 %)
            // and every other piece is a bend.
            let lengths = (t.len / 0.45).round().clamp(1.0, 3.0);
            for i in 0..lengths as usize {
                let t = Tube {
                    len: t.len / lengths * (1.0 + 0.2 * rng.white() as f64),
                    r: t.r * (1.0 + 0.15 * rng.white() as f64),
                    bent: if i % 2 == 1 { 1.5 + 0.3 * rng.white() as f64 } else { 1.0 },
                    ..t
                };
                tube_modes(&mut b, t, &[], &[(2, 1), (2, 2)], PIPE + feed(c), &[], (1, &hp[1]), side, rng);
            }
        }
        // Silencer: an oval can L ~ 2 D, its flats carry the pressure; outer
        // skin 1.0-1.2 mm (titanium 0.8), packing or a second wrap damps it.
        if runs > 0 && can.0 > 2e-4 {
            let d = (can.0 / (2.0 * PI / 4.0)).cbrt().clamp(0.08, 0.40);
            let (a, w) = (2.0 * d, 1.1 * d);
            let h = if pipe_mat.rho < 5000.0 { 0.9e-3 } else { 1.2e-3 };
            let hot = pipe_mat.hot(250.0);
            // glass packing pressed against the skin (0.06-0.2); an empty can
            // has its seams, spot welds and baffles (0.03-0.06)
            let eta = if can.1 { 0.11 } else { 0.045 };
            for face in 0..2 {
                // the second face, but for the seam and the brackets on it, is
                // the first one's twin; its top two add nothing
                let all = [(1usize, 1usize), (2, 1), (3, 1), (1, 2), (3, 2), (5, 1)];
                for (m, n) in all.into_iter().take(6 - 2 * face) {
                    let f = plate_hz(hot.c_plate(), h, a, w, m, n, 1.6 * d) * (1.0 + 0.12 * rng.white() as f64);
                    let mass = hot.rho * h * a * w / 4.0;
                    let odd = if m % 2 == 1 && n % 2 == 1 { 1.0 } else { 0.25 };
                    let mut s = [0.0; INPUTS];
                    s[BOX] = odd * 4.0 / (PI * PI * (m * n) as f64) * a * w;
                    let mut o = [0.0; OUTPUTS];
                    let sign = if face == 0 || odd == 1.0 { 1.0 } else { -1.0 };
                    o[1] = sign * 0.5 * gain(a * w, plate_sigma(f, a, w, m, n)) / hp[1].at(f);
                    b.add(f, eta, mass, &s, &o);
                }
            }
        }
        // Road cars wrap the manifold and the catalyst in two plies of 0.3 mm
        // embossed sheet, rubbing on each other (loss 0.05-0.15); race cars
        // leave them bare or taped.
        let shielded = cfg.has_cat && !size.race && rig.body == Body::Car;
        if shielded {
            let (a, w) = (0.24, 0.13);
            for (m, n) in [(1usize, 1usize), (2, 1), (3, 1), (1, 2), (2, 2), (3, 2)] {
                let f = plate_hz(ALUMINIUM.c_plate(), 0.6e-3, a, w, m, n, 0.10) * (1.0 + 0.1 * rng.white() as f64);
                let mass = ALUMINIUM.rho * 0.6e-3 * a * w / 4.0;
                let mut s = [0.0; INPUTS];
                s[SHIELD] = 0.3 + 0.5 * rng.uniform();
                let mut o = [0.0; OUTPUTS];
                o[0] = 0.5 * gain(a * w, plate_sigma(f, a, w, m, n)) / hp[0].at(f);
                b.add(f, 0.10, mass, &s, &o);
            }
        }
        let shield = shielded.then(|| {
            // Three bolts hold it at 150-250 Hz.  It buzzes where the engine's
            // shaking finds that note, not all day long.
            let w = 2.0 * PI * 200.0 * (1.0 + 0.2 * rng.white() as f64);
            Shield { x: 0.0, v: 0.0, w2: w * w, damp: 0.06 * w, gap: 0.35e-3, contact: 3e5, dt: 1.0 / sr, mass: 0.15 }
        });

        // 5-8 kg/m of pipe, catalyst and a silencer that weighs with its size
        let line = 2.0 * PI * pipe.r * pipe.h * pipe.mat.rho;
        let mass = (runs.max(1) as f64 * line * run_len * 1.4
            + if drawn.map_or(cfg.has_cat, |d| d.cat) { 6.0 } else { 0.0 }
            + 900.0 * can.0.min(0.03) * (pipe.mat.rho / 7850.0))
            .max(3.0);
        // hung for 12 Hz (8-15 usual); a single-seater's pipes are braced
        let w = 2.0 * PI * if size.stressed { 45.0 } else { 12.0 };
        let hangers = Hangers {
            x: 0.0,
            v: 0.0,
            flex: 0.0,
            mass,
            k: mass * w * w,
            c: 0.2 * mass * w,
            k_front: through * 6e4,
            bend_area: if runs > 0 { PI * pipe.r * pipe.r * 2f64.sqrt() } else { 0.0 },
            creep: (-2.0 * PI * 6.0 / sr).exp(),
            dt: 1.0 / sr,
            stiffen: Pole::hz(80.0, sr),
        };
        // air at the redline, 1.2 kg/m3 at the boost it is built for
        let full = 1.2 * rig.swept_total() * cfg.redline_rpm / 120.0 * (1.0 + cfg.boost_bar);
        let heat = Heat {
            wall: [290.0; 2],
            held: [0.0; 2],
            limit: [12e-6, 20e-6],
            // 17e-6 per kelvin for stainless, half of that for titanium; a
            // tenth of the length's growth has to go through a joint, the rest
            // is taken by the bends
            grow: [(r.len, mat), (run_len, pipe_mat)].map(|(l, mat)| 0.1 * l * if mat.rho < 5000.0 { 9e-6 } else { 17e-6 } * rig.ports.min(6) as f64),
            full: full.max(1e-3),
            dt: Heat::EVERY as f64 / sr,
            wait: 0,
            begun: false,
            rng: Rng::new(rng.next()),
        };
        // a couple of runners move with their flange; a metre of pipe with a clamp
        let line_of = |t: &Tube| 2.0 * PI * t.r * t.h * t.mat.rho;
        let jerk = [0.5 / (line_of(&r) * r.len), 1.0 / (line_of(&pipe) * through)].map(|a| a as f32);
        Shells {
            heat,
            jerk,
            bank: b.build(),
            force: [0.0; INPUTS],
            mean: [Pole::hz(12.0, sr); MAX_CYL],
            last_head: [0.0; 4],
            last_front: 0.0,
            last_header: 0.0,
            out: [0.0; OUTPUTS],
            n: rig.ports.min(MAX_CYL),
            sr: sr as f32,
            hp,
            shield,
            hangers,
        }
    }

    /// `v`: casting velocities at its stations; `engine`: velocity and
    /// displacement of the engine as a rigid body where the downpipe leaves it.
    /// Returns header and pipe sound (Pa at 1 m) and hanger force (N).
    #[inline]
    pub fn step(&mut self, bus: &Bus, port_of: &[usize; MAX_CYL], v: &[f32], engine: (f64, f64), ticks: [f32; 2]) -> (f32, f32, f32) {
        let ok = |x: f32| if x.is_finite() { x.clamp(-1e6, 1e6) } else { 0.0 };
        for p in 0..self.n {
            self.force[PORT + p] = self.mean[p].hp(ok(bus.gas.cyl[port_of[p]].p_port_ex - P_ATM as f32));
        }
        for c in 0..4 {
            self.force[COLL + c] = ok(bus.gas.ac_header[c]);
            self.force[PIPE + c] = ok(bus.gas.ac_pipe[c]);
        }
        self.force[BOX] = ok(bus.gas.ac_silencer);
        for (i, s) in [At::HeadLF, At::HeadLR, At::HeadRF, At::HeadRR].into_iter().enumerate() {
            let now = v[s as usize] + engine.0 as f32;
            self.force[HEAD + i] = (now - self.last_head[i]) * self.sr;
            self.last_head[i] = now;
        }
        // a joint letting go jerks what hangs on it
        for i in [0, 2] {
            self.force[HEAD + i] += ticks[0] * self.jerk[0];
        }
        let front = v[At::Rear as usize] + engine.0 as f32;
        self.force[FRONT] = (front - self.last_front) * self.sr + ticks[1] * self.jerk[1];
        self.last_front = front;
        self.force[SHIELD] = match &mut self.shield {
            Some(s) => {
                let shake = (self.out[3] - self.last_header) * self.sr;
                self.last_header = self.out[3];
                s.step((self.force[HEAD] + shake) as f64)
            }
            None => 0.0,
        };
        self.bank.step(&self.force, &mut self.out);
        let bend = self.force[PIPE] + self.force[PIPE + 1];
        let hanger = self.hangers.step(bend as f64, engine.1, self.out[2] as f64);
        (self.hp[0].run(self.out[0]), self.hp[1].run(self.out[1]), hanger)
    }
    /// The walls' temperature, and the joints it works on.
    #[inline]
    pub fn warm(&mut self, bus: &Bus, at: Targets, knocks: &mut Knocks) {
        self.heat.step(bus, at, knocks);
    }
    pub fn list(&self) -> Vec<(f64, f64)> {
        self.bank.list.clone()
    }
    pub fn modes(&self) -> usize {
        self.bank.len
    }
}

impl Shield {
    #[inline]
    fn step(&mut self, base: f64) -> f32 {
        let base = base.clamp(-2e3, 2e3);
        let over = if self.x.abs() > self.gap { self.x - self.gap * self.x.signum() } else { 0.0 };
        // sheet on sheet: loses about half its speed each time it lands
        let push = if over != 0.0 { self.contact * over + 60.0 * self.v } else { 0.0 };
        self.v += (-base - self.w2 * self.x - self.damp * self.v - push / self.mass) * self.dt;
        self.x += self.v * self.dt;
        push as f32
    }
}

impl Hangers {
    /// gas pressure at the bends, engine displacement, pipe bending velocity
    #[inline]
    fn step(&mut self, p: f64, engine: f64, bending: f64) -> f32 {
        let f = p * self.bend_area + self.k_front * (engine - self.x);
        self.v += (f - self.k * self.x - self.c * self.v) / self.mass * self.dt;
        self.x += self.v * self.dt;
        self.flex = self.flex * self.creep + bending * self.dt;
        let x = self.x + self.flex;
        // rubber stiffens to about twice above ~80 Hz
        let fast = x - self.stiffen.lp(x as f32) as f64;
        (self.k * (x + fast) + self.c * self.v) as f32
    }
}
