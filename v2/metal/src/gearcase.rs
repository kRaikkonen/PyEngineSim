//! Gearbox and axle housing: ribbed plates of a few hundred square
//! centimetres, shaken through the bearings by the teeth and by the engine it
//! is bolted to.

use crate::material::{ALUMINIUM, MAGNESIUM};
use crate::modal::{plate_hz, Bank, Builder};
use crate::radiate::{gain, plate_sigma, sphere_radius, Monopole};
use crate::size::Size;
use std::f64::consts::PI;
use v2_base::dsp::Rng;
use v2_base::Body;

/// teeth on the bearings, knocks (dogs, backlash), acceleration of the flange,
/// final drive, thrust along a shaft
const INPUTS: usize = 5;

pub struct Gearcase {
    bank: Bank,
    hp: Monopole,
    last: f32,
    sr: f32,
}

impl Gearcase {
    pub fn new(size: &Size, body: Body, sr: f64, rng: &mut Rng) -> Gearcase {
        let big = if body == Body::Truck { 1.6 } else { (size.gearbox_mass / 55.0).cbrt().clamp(0.8, 1.4) };
        let mat = if size.race { MAGNESIUM } else { ALUMINIUM };
        let h = 4.5e-3 * big;
        let (a, w) = (0.24 * big, 0.17 * big);
        let hp = Monopole::new(sphere_radius(6.0 * a * w), sr);
        // a bearing seat gives by F/K, K ~ 4e8 N/m, and carries the wall along
        let seat = 4e8 * big * mat.e / 71e9;
        let mut b = Builder::new(sr, INPUTS, 1);
        // its own dice: the rest keeps its individual tuning
        let mut own = Rng::new(0x7457 ^ (size.length * 1e6) as u64);
        for _panel in 0..3 {
            let (a, w) = (a * (1.0 + 0.2 * rng.white() as f64), w * (1.0 + 0.2 * rng.white() as f64));
            for (m, n) in [(1usize, 1usize), (2, 1), (1, 2), (3, 1), (2, 2), (3, 2), (1, 3), (4, 1)] {
                // Ribs raise the pitch by about a quarter; the walls wrap round
                // the shafts, held at their rims less than a full shell would
                // be.  Lowest wall mode of a car's box: 1 kHz (range 0.7-1.5).
                let f = 1.25 * plate_hz(mat.c_plate(), h, a, w, m, n, 0.40 * big) * (1.0 + 0.08 * rng.white() as f64);
                let mass = 1.3 * mat.rho * h * a * w / 4.0;
                let odd = |i: usize| if i % 2 == 1 { 1.0 } else { 0.5 };
                let reach = 1.62 * odd(m) * odd(n) / (m * n) as f64;
                let ride = mass * (2.0 * PI * f).powi(2) / seat * reach;
                // walls beside a stiff flange follow a third to a half of it (0.3-0.8)
                let mut near = || 0.4 + 0.8 * rng.uniform();
                // A thrust bearing sits in a wall and pushes it square on, where the
                // mode may be anything from nothing to its full height
                let wall = own.white();
                let shape = [ride * near(), ride * near(), -mass * reach * 0.35, ride * near(), 0.6 * wall as f64];
                let sign = if near() > 0.8 { 1.0 } else { -1.0 };
                let out = sign * 0.5 * gain(a * w, plate_sigma(f, a, w, m, n)) / hp.at(f);
                // 0.04 of its own (oil, bolted flanges; range 0.03-0.08) and 0.06
                // for what it hands back to the engine: a one-way chain of two
                // sharp resonances would ring where a real pair splits apart
                b.add(f, 0.10, mass, &shape, &[out]);
            }
        }
        Gearcase { bank: b.build(), hp, last: 0.0, sr: sr as f32 }
    }
    #[inline]
    pub fn step(&mut self, teeth: f32, knock: f32, axle: f32, flange: f32, thrust: f32) -> f32 {
        let a = (flange - self.last) * self.sr;
        self.last = flange;
        let mut out = [0.0];
        self.bank.step(&[teeth, knock, a, axle, thrust], &mut out);
        self.hp.run(out[0])
    }
    pub fn list(&self) -> Vec<(f64, f64)> {
        self.bank.list.clone()
    }
    pub fn modes(&self) -> usize {
        self.bank.len
    }
}
