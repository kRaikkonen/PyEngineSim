//! The intake: runners, plenum and plate or a plate per runner, airbox or
//! pod, mouth.  Line direction: end a towards the engine side it was named
//! for in the builder below; mass flow into the engine is negative at a
//! valve end.

use crate::line::LineSpec;
use crate::net::{a, b, Feed, Net};
use crate::nodes::{Gate, Mouth};
use crate::sizes::Sizes;
use crate::thermo::COLD;
use v2_base::{BoostOut, Cfg, GasOut, Rig, P_ATM, T_AMB};

use std::f64::consts::PI;

pub struct Intake {
    pub net: Net,
    /// line end each PORT's valves see
    pub port_end: Vec<usize>,
    /// plenum junction, where there is one
    plenum: Option<usize>,
    airbox: usize,
    snorkel: usize,
    /// compressor between mouth and plate: the plate sees the charge pressure
    fed: bool,
    diesel: bool,
    /// opening last asked for, the plate area it means, the area now
    asked: f64,
    plate_to: f64,
    plate: f64,
    plate_a: f64,
    /// geometric area behind one plate
    bore: f64,
    port2: f64,
    draw: f64,
    draw_a: f64,
    air: f64,
    hp: f64,
    hp_a: f64,
    dt: f64,
    intercooler: f64,
    ratio: f64,
}

/// What the plate leaves open of its bore: the share asked for, up to the
/// shaft in the way, and never less than what leaks past a shut one.
pub fn plate_area(share: f64) -> f64 {
    (0.98 * share.clamp(0.0, 1.0)).max(0.001)
}

impl Intake {
    pub fn new(c: &Cfg, rig: &Rig, s: &Sizes, seed: u64, sr: f64) -> Intake {
        let mut net = Net::new(2, T_AMB, 0.5, sr);
        let cold = |length: f64, area: f64| LineSpec {
            length: length.max(0.03),
            area,
            wall_radius: (area / PI).sqrt(),
            roughness: 1.3,
            t0: T_AMB + 10.0,
            crest: 0.0,
        };
        let fed = c.is_turbo() || c.induction == "centrifugal";
        let each = s.rated / rig.ports as f64;
        // a steady-flow coefficient of a plate and its housing
        let plate = |a: Option<usize>, b: usize, i: u64| {
            let mut g = Gate::new(a, b, COLD, 0.01, seed ^ (i * 7919 + 13), sr);
            g.z_res = 346.0 / s.throttle_area;
            g
        };
        let mut port_end = Vec::new();
        let mut runners = Vec::new();
        let mut to_box = Vec::new();
        let mut plenum = None;
        // each runner a few millimetres off its neighbour
        let len = |p: usize| s.runner * (1.0 + 0.015 * (((p * 5 + 2) % 7) as f64 / 3.0 - 1.0));
        for p in 0..rig.ports {
            // a throttle body per cylinder sits about half-way up the tract
            let l = if s.itb { 0.55 * len(p) } else { len(p) };
            let r = net.line(&cold(l, s.runner_area), Feed::Given(0), each);
            port_end.push(a(r));
            runners.push(r);
        }
        if s.itb {
            for (p, r) in runners.iter().enumerate() {
                let up = if fed {
                    None
                } else {
                    // the trumpet, flared: a little wider than the bore
                    let t = net.line(&cold(0.45 * len(p) + 0.04, 1.25 * s.throttle_area), Feed::Given(1), each);
                    to_box.push(b(t));
                    Some(a(t))
                };
                net.gates.push(plate(up, b(*r), p as u64));
            }
        } else {
            let neck = net.line(&cold(0.07, s.throttle_area), Feed::Given(0), s.rated);
            let mut ends: Vec<usize> = runners.iter().map(|r| b(*r)).collect();
            ends.push(b(neck));
            plenum = Some(net.junction(ends, s.plenum, neck));
            let up = if fed {
                None
            } else {
                let duct = net.line(&cold(if s.pod { 0.10 } else { 0.35 }, 1.1 * s.throttle_area), Feed::Given(1), s.rated);
                to_box.push(a(duct));
                Some(b(duct))
            };
            net.gates.push(plate(up, a(neck), 0));
        }
        // clean side of the box, and the way out
        let snorkel = net.line(&cold(s.snorkel, s.snorkel_area), Feed::Given(1), s.rated);
        let mut ends = to_box;
        ends.push(b(snorkel));
        let volume = if s.pod { 0.6e-3 } else { s.airbox };
        let airbox = net.junction(ends, volume, snorkel);
        let mut m = Mouth::new(a(snorkel), (s.snorkel_area / PI).sqrt(), sr);
        // filter element at rated flow: ~1 kPa in a road box, a third of it
        // for a race foam or an open cone
        m.r1 = if s.ram || s.pod { 350.0 } else { 1000.0 } / s.rated;
        net.mouth(m);
        Intake {
            net,
            port_end,
            plenum,
            airbox,
            snorkel,
            fed,
            diesel: rig.diesel,
            asked: f64::NAN,
            plate_to: 0.0,
            plate: 0.0,
            plate_a: 1.0 - (-1.0 / (0.004 * sr)).exp(),
            bore: s.throttle_area,
            port2: c.intake_port2_rpm,
            draw: 0.0,
            draw_a: 1.0 - (-1.0 / (0.05 * sr)).exp(),
            air: 0.0,
            hp: 0.0,
            hp_a: 1.0 - (-2.0 * PI * 2.0 / sr).exp(),
            dt: 1.0 / sr,
            intercooler: c.intercooler_eff.clamp(0.0, 0.95),
            ratio: 1.0,
        }
    }

    pub fn control(&mut self, boost: &BoostOut, rpm: f64, n: f64) {
        let t = (boost.t_charge as f64).clamp(230.0, 600.0);
        // blower heating at 65 % efficiency, less what its cooler takes out
        let rise = t * ((boost.blower_pr as f64).clamp(1.0, 4.0).powf(0.286 / 0.65) - 1.0) * (1.0 - self.intercooler);
        // and the warm walls of manifold and port
        self.net.given[0] = t + rise + 12.0;
        self.net.given[1] = T_AMB;
        if self.port2 > 0.0 {
            // second inlet port of a two-stage mouth
            let x = ((rpm - self.port2) / 300.0 + 0.5).clamp(0.0, 1.0);
            let k = 1.0 - (-n * self.dt / 0.1).exp();
            let o = &mut self.net.lines[self.snorkel].open;
            *o += k * (0.5 + 0.5 * x - *o);
        }
        self.net.control(n);
        for g in &mut self.net.gates {
            if g.a.is_none() {
                g.t[0] = t;
            }
        }
    }

    pub fn temperature(&self, port: usize) -> f64 {
        self.net.lines[self.port_end[port] / 2].t
    }

    /// `m`: flow INTO the engine at each port (kg/s).
    #[inline(always)]
    pub fn step(&mut self, m: &[f64], throttle: f64, boost: &BoostOut) {
        let w = &mut self.net.waves;
        for (p, e) in self.port_end.iter().enumerate() {
            w.out[*e] = w.inc[*e] - m[p] * w.z[*e];
        }
        // a diesel has no throttle worth the name
        if throttle != self.asked {
            self.asked = throttle;
            self.plate_to = if self.diesel { 1.0 } else { plate_area(throttle) };
        }
        self.plate += self.plate_a * (self.plate_to - self.plate);
        self.ratio += self.plate_a * ((boost.blower_pr as f64).clamp(1.0, 4.0) - self.ratio);
        let mut total = 0.0;
        let gates = self.net.gates.len() as f64;
        for g in &mut self.net.gates {
            // Cd rises from 0.7 (a slit) to 0.9 (wide open, shaft in the way)
            g.area = self.bore * self.plate * (0.7 + 0.2 * self.plate);
            // `z_res` stands for the waves in the charge pipe, not for a loss:
            // what the mean draw drops across it is given back
            g.reservoir = (boost.p_charge as f64).clamp(0.3 * P_ATM, 6.0 * P_ATM) + g.z_res * self.draw / gates;
            g.ratio = self.ratio;
        }
        if self.fed {
            for g in &self.net.gates {
                total += g.m;
            }
            self.draw += self.draw_a * (total - self.draw);
            if self.draw.abs() < 1e-12 {
                self.draw = 0.0;
            }
            // A compressor passes the mean flow; the engine's own pulsation
            // comes out of its inlet some 20 dB down (10-30 measured).
            self.net.junctions[self.airbox].source = -(self.draw + 0.1 * (total - self.draw));
        }
        self.net.scatter();
    }

    #[inline(always)]
    pub fn write(&mut self, out: &mut GasOut, cycle_s: f64) {
        out.intake = (self.net.mouth_out[0] / (4.0 * PI)) as f32;
        let p = match self.plenum {
            Some(j) => self.net.junctions[j].p,
            None => {
                let g = &self.net.gates;
                g.iter().map(|g| self.net.p(g.b)).sum::<f64>() / g.len() as f64
            }
        };
        out.p_plenum = (P_ATM + p) as f32;
        out.t_plenum = self.net.given[0] as f32;
        self.hp += self.hp_a * (p - self.hp);
        if self.hp.abs() < 1e-9 {
            self.hp = 0.0;
        }
        out.ac_plenum = (p - self.hp) as f32;
        self.air += (self.dt / cycle_s).min(1.0) * (-self.net.mouths[0].m - self.air);
        if self.air.abs() < 1e-12 {
            self.air = 0.0;
        }
        out.air = self.air as f32;
    }
}
