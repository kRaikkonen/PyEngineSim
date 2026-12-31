//! Thin things bolted to the casting: cam covers, sump, timing cover, intake
//! manifold.  They do not carry load; the casting shakes their edges and they
//! answer with their own plate modes.  In the moving frame of the edge a plate
//! feels its own inertia, -m Gamma a, so a cover needs only the acceleration
//! of what it is bolted to.  The intake manifold is also blown up and sucked
//! in by the pressure inside it.

use crate::casting::{head_side, At, STATIONS};
use crate::material::{Material, ALUMINIUM, MAGNESIUM, NYLON_GF, STEEL};
use crate::modal::{hands_back, plate_hz, Bank, Builder, Host};
use crate::radiate::{gain, plate_sigma, Monopole};
use crate::size::Size;
use v2_base::bus::{FACES, FRONT, SUMP};
use v2_base::dsp::Rng;
use v2_base::{Cfg, Kind, Rig};

/// inputs: acceleration of each station, then plenum pressure
const INPUTS: usize = STATIONS + 1;

struct Plate {
    mat: Material,
    h: f64,
    a: f64,
    b: f64,
    /// radius of curvature / depth of the pressing; INFINITY = flat
    curve: f64,
    /// how much of the casting's motion the joint lets through
    joint: f64,
    /// Loss a cycle of the part as fitted: gasket, bolts, oil against one side.
    /// 0.03-0.15, whatever the sheet is made of.
    loss: f64,
    on: Vec<(At, f64)>,
    /// inside pressure works on it
    blown: bool,
    count: usize,
    /// which side of the engine it sounds from (`INTAKE`: the manifold's own)
    out: usize,
}

const INTAKE: usize = FACES;

pub struct Covers {
    bank: Bank,
    last: [f32; STATIONS],
    force: [f32; INPUTS],
    out: [f32; FACES + 1],
    sr: f32,
    hp: [Monopole; FACES + 1],
}

impl Covers {
    pub fn new(cfg: &Cfg, rig: &Rig, size: &Size, hosts: &[Host], sr: f64, rng: &mut Rng) -> Covers {
        let mut plates = Vec::new();
        let heads = if rig.kind == Kind::Piston { rig.banks } else { 0 };
        let modern = matches!(cfg.injection.as_str(), "direct" | "dual" | "piezo") || cfg.valve_lift == "continuous";
        for b in 0..heads {
            let (f, r) = if b == 0 { (At::HeadLF, At::HeadLR) } else { (At::HeadRF, At::HeadRR) };
            // moulded covers came with direct injection; before that cast
            // aluminium, magnesium on race engines, pressed steel on pushrods
            let (mat, h) = match () {
                _ if size.race => (MAGNESIUM, 2.5e-3),
                _ if cfg.valvetrain == "ohv" => (STEEL, 1.2e-3),
                _ if modern => (NYLON_GF, 3.0e-3),
                _ => (ALUMINIUM, 3.0e-3),
            };
            let wide = if cfg.valvetrain == "ohv" { 1.5 } else { 2.1 } * size.bore;
            plates.push(Plate {
                mat,
                h,
                a: 0.92 * size.length,
                b: wide,
                curve: 0.25,
                // road covers sit on rubber; range 0.3-0.7 in their own band
                joint: if size.race || cfg.valvetrain == "ohv" { 0.7 } else { 0.4 },
                // a long soft gasket all the way round, race ones on O-rings
                // (range 0.05-0.12)
                loss: 0.08,
                on: vec![(f, 0.5), (r, 0.5)],
                blown: false,
                count: 14,
                out: head_side(heads == 2, b == 1),
            });
        }
        if rig.kind != Kind::Radial {
            // pressed steel on iron blocks and trucks, cast and ribbed elsewhere
            let pressed = size.metal.rho > 5000.0 || cfg.valvetrain == "ohv" && !size.race;
            let (mat, h) = if pressed { (STEEL, 1.6e-3) } else { (ALUMINIUM, if size.race { 3.0e-3 } else { 3.6e-3 }) };
            let wide = (2.4 * size.stroke).clamp(0.18, 0.40);
            // A dry sump is a shallow cast tray, bolted to every main cap and
            // cut into short fields by its pick-ups and ribs.  A wet one is a
            // deep box: two halves of floor and its walls.
            let fields = [
                (0.55 * size.length, wide, 9),
                (0.45 * size.length, wide, 9),
                (0.95 * size.length, 1.3 * size.stroke, 9),
            ];
            let tray = [(0.36 * size.length, 0.7 * wide, 8), (0.30 * size.length, 0.7 * wide, 8), (0.26 * size.length, 0.7 * wide, 8)];
            let h = if size.dry_sump { 1.25 * h } else { h };
            for (a, b, count) in if size.dry_sump { tray } else { fields } {
                plates.push(Plate {
                    mat,
                    h,
                    a,
                    b,
                    curve: 0.6,
                    // the rail does not move as one: half of what its mean
                    // does reaches the sheet (range 0.4-0.8)
                    joint: 0.5,
                    // foaming oil lies on it: bubbles pumped through 0.1 mm of
                    // it eat more than any gasket (range 0.08-0.2)
                    loss: 0.13,
                    on: vec![(At::SumpF, 0.6), (At::SumpR, 0.4)],
                    blown: false,
                    count,
                    out: SUMP,
                });
            }
        }
        plates.push(Plate {
            mat: ALUMINIUM,
            h: 3.0e-3,
            // bolts, ribs and the pulley boss leave free fields of about half
            // the cover's size
            a: 0.5 * size.height,
            b: (0.5 * size.width).min(0.19),
            curve: f64::INFINITY,
            joint: 0.7,
            loss: 0.05,
            on: vec![(At::Front, 1.0)],
            blown: false,
            count: 8,
            out: FRONT,
        });
        // Plenum: a shell about as big as the engine's displacement (individual
        // throttles: an airbox lid of the same size, moulded).
        let litres = rig.swept_total() * 1e3;
        let long = 0.85 * size.length;
        let round = (0.0012 * litres / long / std::f64::consts::PI).sqrt().clamp(0.03, 0.11);
        let race_box = cfg.individual_throttle || size.race;
        let (mat, h) = if modern || race_box { (NYLON_GF, 3.0e-3) } else { (ALUMINIUM, 3.5e-3) };
        plates.push(Plate {
            mat,
            h,
            a: long,
            b: std::f64::consts::PI * round,
            curve: round,
            // rubber-sealed or gasketed flange, propped by a soft bracket
            // (range 0.2-0.6)
            joint: 0.3,
            loss: 0.05,
            on: vec![(At::HeadLF, 0.5), (At::HeadLR, 0.5)],
            blown: true,
            count: 12,
            out: INTAKE,
        });

        let radius = |p: f64| crate::radiate::sphere_radius(p);
        let mut hp = [Monopole::new(radius(size.length * 0.3), sr); FACES + 1];
        hp[INTAKE] = Monopole::new(radius(2.0 * long * std::f64::consts::PI * round), sr);
        let mut b = Builder::new(sr, INPUTS, FACES + 1);
        for p in &plates {
            p.lay(&mut b, &hp, hosts, rng);
        }
        Covers { bank: b.build(), last: [0.0; STATIONS], force: [0.0; INPUTS], out: [0.0; FACES + 1], sr: sr as f32, hp }
    }

    /// Casting velocities at the stations and the plenum's sound pressure in;
    /// (engine covers by side, intake shell) in Pa at 1 m out.
    #[inline]
    pub fn step(&mut self, v: &[f32], plenum: f32) -> ([f32; FACES], f32) {
        for i in 0..STATIONS {
            self.force[i] = (v[i] - self.last[i]) * self.sr;
            self.last[i] = v[i];
        }
        self.force[STATIONS] = plenum;
        self.bank.step(&self.force, &mut self.out);
        (std::array::from_fn(|i| self.hp[i].run(self.out[i])), self.hp[INTAKE].run(self.out[INTAKE]))
    }
    pub fn list(&self) -> Vec<(f64, f64)> {
        self.bank.list.clone()
    }
    pub fn modes(&self) -> usize {
        self.bank.len
    }
}

impl Plate {
    fn lay(&self, b: &mut Builder, hp: &[Monopole; FACES + 1], hosts: &[Host], rng: &mut Rng) {
        // the lowest `count` modes, sorted by pitch
        let mut list = Vec::new();
        for m in 1..=8usize {
            for n in 1..=5usize {
                list.push((plate_hz(self.mat.c_plate(), self.h, self.a, self.b, m, n, if self.curve.is_finite() { self.curve } else { 1e9 }), m, n));
            }
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (f, m, n) in list.into_iter().take(self.count) {
            let f = f * (1.0 + 0.08 * rng.white() as f64);
            let mass = self.mat.rho * self.h * self.a * self.b / 4.0;
            // Gamma: 16/(pi^2 m n) for odd-odd; an edge that rocks still
            // reaches the even ones, at about a third
            let odd = |i: usize| if i % 2 == 1 { 1.0 } else { 0.33 };
            let reach = 1.62 * odd(m) * odd(n) / (m * n) as f64;
            let sign = if rng.white() > 0.0 { 1.0 } else { -1.0 };
            let mut s = [0.0; INPUTS];
            for (at, w) in &self.on {
                s[*at as usize] = -mass * reach * w * self.joint * (1.0 + 0.4 * rng.white() as f64);
            }
            if self.blown {
                // The sound inside is no uniform pressure once the plenum is
                // half a wave long (~450 Hz): it pushes a mode only as far as
                // its own waves along the shell fit the mode's.
                let mp = m as f64 * std::f64::consts::PI;
                let ratio = (2.0 * std::f64::consts::PI * f / 355.0 * self.a / mp).powi(2);
                let fit = 1.0 / ((1.0 - ratio).powi(2) + 8.0 * ratio / (mp * mp)).sqrt();
                // a closed shell takes uniform pressure mostly as hoop
                // stretch; what bends it is its flats and ribs: 0.3 of a flat
                // plate's 4/(pi^2 m n) a b
                s[STATIONS] = 0.3 * 0.405 * odd(m) * odd(n) / (m * n) as f64 * self.a * self.b * fit.min(1.0);
            }
            let mut o = [0.0; FACES + 1];
            let sigma = plate_sigma(f, self.a, self.b, m, n);
            o[self.out] = sign * 0.5 * gain(self.a * self.b, sigma) / hp[self.out].at(f);
            let own = self.mat.eta.max(self.loss);
            let grip = |shape: &[f64]| shape.iter().zip(&s).map(|(p, s)| p * s).sum::<f64>();
            b.add(f, own + hands_back(hosts, f, own, mass, &grip), mass, &s, &o);
        }
    }
}
