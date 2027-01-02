//! The intake: runners, plenum and plate or a plate per runner, airbox or
//! pod, mouth.  Line direction: end a towards the engine side it was named
//! for in the builder below; mass flow into the engine is negative at a
//! valve end.

use crate::line::LineSpec;
use crate::net::{a, b, c2, Feed, Net};
use crate::nodes::{Branch, Gate, Mouth};
use crate::sizes::Sizes;
use crate::thermo::{COLD, R_GAS};
use v2_base::{BoostOut, Cfg, GasOut, Rig, P_ATM, T_AMB};

use std::f64::consts::PI;

pub struct Intake {
    pub net: Net,
    /// line end each PORT's valves see
    pub port_end: Vec<usize>,
    /// the plenum's stations from the plate to its far end, where there is one
    plenum: Vec<usize>,
    /// the box in front of the plate, or of the trumpets
    airbox: Vec<usize>,
    /// the station a sound duct is led from
    tap: Option<usize>,
    /// the pieces of the way from the mouth to the box
    snorkel: Vec<usize>,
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

/// Loss of an entry out of a box into a duct with a rounded edge: radius a tenth
/// of the bore, 0.12 (Idelchik, diagram 3-3; a sharp edge 0.5, a trumpet 0.03).
const ENTRY: f64 = 0.12;
const TRUMPET: f64 = 0.03;

/// Friction and bends of a duct re its own area: 0.025 per bore of length, and a
/// right-angle bend every 60 cm (estimate, 40-100); as in the exhaust.
fn duct_k(length: f64, area: f64) -> f64 {
    0.025 * length / (2.0 * (area / PI).sqrt()) + 0.4 * length
}

/// What the ends of lines lose at a box: a jet that leaves a duct for a box of
/// `volume` keeps nothing of its speed but what Borda gives back, (1 - a / A)^2;
/// one that enters a duct pays for its edge.  Without this nothing but the wall
/// and the plate would damp the ducts' half waves.  `ducts`: the ends that are some;
/// the rest is the box itself, going on.
fn rims(net: &mut Net, j: usize, volume: f64, entry: f64, skip: Option<usize>, ducts: &[usize]) {
    let wall = volume.powf(2.0 / 3.0);
    let lines = &net.lines;
    for x in &mut net.junctions[j].ends {
        if !ducts.contains(&x.end) {
            continue;
        }
        // (the neck behind the plate: the plate's own law, a jet at 0.86 of the
        // bore that is not recovered, is already the loss of that way out)
        if skip == Some(x.end) {
            continue;
        }
        let l = &lines[x.end / 2];
        x.k = [(1.0 - l.area / wall).clamp(0.0, 1.0).powi(2), entry];
        x.ks = duct_k(l.length, l.area);
    }
}

/// Who draws where along the engine: the ends of `ports` that sit side by side, from
/// the front to the back, and how far it is from one to the next.
fn rows(rig: &Rig, ends: &[usize], bore: f64) -> (Vec<Vec<usize>>, f64) {
    let at = |p: usize| rig.axial[crate::sizes::port_cyl(rig, p)];
    let mut by: Vec<usize> = (0..ends.len()).collect();
    by.sort_by(|p, q| at(*q).total_cmp(&at(*p)));
    let mut rows: Vec<(f64, Vec<usize>)> = Vec::new();
    for p in by {
        match rows.last_mut() {
            Some((x, r)) if *x - at(p) < 0.5 * bore => r.push(ends[p]),
            _ => rows.push((at(p), vec![ends[p]])),
        }
    }
    let n = rows.len();
    let pitch = if n > 1 { (rows[0].0 - rows[n - 1].0) / (n - 1) as f64 } else { bore };
    (rows.into_iter().map(|r| r.1).collect(), pitch)
}

/// The box the runners (or the trumpets) draw from: as long as the engine, and the
/// sound of each pair of cylinders starts at its own place in it.  From the last
/// cylinder to the plate at the front it is half a metre, two radians of a 250 Hz
/// wave, and the box rings along its length at some 350 Hz: nobody's pulses reach
/// the mouth like his neighbour's.  As ONE volume, which is what stood here, twelve
/// equal pulses add up to order 6 and nothing else, a flute; recorded in an LFA
/// and an FXX K every half order from 1 up stands 10-20 dB under the note
/// (v2/REFERENCE.md, 4d).
/// `way`: what comes in at the front end.  Returns the stations, front to back.
fn gallery(net: &mut Net, rows: Vec<Vec<usize>>, pitch: f64, volume: f64, way: Vec<usize>, entry: f64, skip: Option<usize>, cold: impl Fn(f64, f64) -> LineSpec, given: usize, rated: f64) -> Vec<usize> {
    let n = rows.len();
    let length = n as f64 * pitch;
    // no narrower than what goes through it
    let through = rows.iter().flatten().chain(&way).map(|e| net.lines[e / 2].area).fold(0.0, f64::max);
    let area = (volume / length).max(1.2 * through);
    let mut stations = Vec::new();
    let mut before: Option<usize> = None;
    for (i, mut ends) in rows.into_iter().enumerate() {
        if i == 0 {
            ends.extend(&way);
        }
        // (half a pitch of box beyond the first and the last of them)
        let mut room = if i == 0 || i + 1 == n { 0.5 / n as f64 * volume } else { 0.0 };
        if n == 1 {
            room = volume;
        }
        let first = ends[0] / 2;
        let ducts = ends.clone();
        ends.extend(before.take());
        if i + 1 < n {
            let next = net.line(&cold(pitch, area), Feed::Given(given), rated);
            ends.push(a(next));
            before = Some(b(next));
        }
        let j = net.junction(ends, room, first);
        rims(net, j, volume, entry, skip, &ducts);
        stations.push(j);
    }
    stations
}

/// Room of a side-branch resonator re its duct's.  The one published size found:
/// 0.09 l beside a 76 mm main duct, against 490 Hz (Wu et al., SpringerPlus 5:1366,
/// 2016), so 0.05 of some 40 cm of it.  Estimate, 0.03-0.3: a bigger one takes
/// more off the resonance and leaves two higher peaks beside it.
const RESONATOR: f64 = 0.05;

/// The resonance of a hard duct open at both ends is what the makers of intakes
/// fight: "air column resonance" (US 9737840), with one resonator per frequency
/// that asks for it (SAE 2016-01-1320).  This is a duct with a Helmholtz
/// resonator on its side against the half wave of a way of `whole` metres, of
/// which the duct is the first `length` counted from the box.  It sits in the
/// middle of that way, where the wave's pressure is highest.  `inwards`: the
/// duct's end b is at the box, not its end a.  Returns the piece at the box and
/// the piece at the far end.
fn tuned(net: &mut Net, spec: impl Fn(f64) -> LineSpec, length: f64, whole: f64, inwards: bool, rated: f64, sr: f64) -> [usize; 2] {
    let near = (0.5 * whole).clamp(0.2 * length, 0.8 * length);
    let [l1, l2] = [near, length - near].map(|l| net.line(&spec(l), Feed::Given(1), rated));
    let (e1, e2) = if inwards { (a(l1), b(l2)) } else { (b(l1), a(l2)) };
    let area = net.lines[l1].area;
    let c = c2(T_AMB).sqrt();
    let volume = RESONATOR * area * length;
    // neck: 25 mm deep (estimate, 10-50), as wide as the tuning asks for
    let need = volume * (PI / whole).powi(2);
    let mut neck = need * 0.025;
    for _ in 0..30 {
        neck = need * (0.025 + 1.5 * (neck / PI).sqrt());
    }
    let long = (0.025 + 1.5 * (neck / PI).sqrt()) / neck;
    // Gas passing over the hole makes its resistance: 0.3 rho c M (Guess 1975)
    // to 0.5 (Heidelberg, Rice and Homyak 1980), at the flow of full load.
    let mach = rated * R_GAS * T_AMB / (P_ATM * area * c);
    let br = Branch::new(long, 0.4 * mach * c / neck, volume / c2(T_AMB), sr);
    let j = net.junction(vec![e1, e2], 0.0, l1);
    net.branch(j, br, volume, l1);
    [l1, l2]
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
        let mut plenum = Vec::new();
        let bore = if rig.kind == v2_base::Kind::Rotary { 0.13 } else { c.cylinders[0].bore };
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
            let ends: Vec<usize> = runners.iter().map(|r| b(*r)).collect();
            let (rows, pitch) = rows(rig, &ends, bore);
            plenum = gallery(&mut net, rows, pitch, s.plenum, vec![b(neck)], ENTRY, Some(b(neck)), cold, 0, s.rated);
            let up = if fed {
                None
            } else {
                let long = if s.pod { 0.10 } else { 0.35 };
                let spec = |l: f64| cold(l, 1.1 * s.throttle_area);
                let [first, last] = if s.resonators {
                    // hose and throttle body ring as one
                    tuned(&mut net, spec, long, long + 0.07, false, s.rated, sr)
                } else {
                    [net.line(&spec(long), Feed::Given(1), s.rated); 2]
                };
                to_box.push(a(first));
                Some(b(last))
            };
            net.gates.push(plate(up, a(neck), 0));
        }
        // clean side of the box, and the way out
        let spec = |l: f64| cold(l, s.snorkel_area);
        let r = (s.snorkel_area / PI).sqrt();
        let [near, far] = if s.resonators {
            tuned(&mut net, spec, s.snorkel, s.snorkel + 0.61 * r, true, s.rated, sr)
        } else {
            [net.line(&spec(s.snorkel), Feed::Given(1), s.rated); 2]
        };
        let volume = if s.pod { 0.6e-3 } else { s.airbox };
        let airbox = if s.itb && !fed && rig.body != v2_base::Body::Formula {
            // Trumpets in a box: that is the one along the engine.  (Not an F1 car's: its
            // duct opens into the box above the trumpets, not at one end of it, and crank
            // speed, which at 18 000 rpm is the note of such a length, would be as loud as
            // the engine's own; recorded on board it is 20 dB under it in an F2004 and 33 in
            // an F2007, v2/REFERENCE.md, 2.)
            let (rows, pitch) = rows(rig, &to_box, bore);
            gallery(&mut net, rows, pitch, volume, vec![b(near)], TRUMPET, None, cold, 1, s.rated)
        } else {
            let mut ends = to_box;
            ends.push(b(near));
            let all = ends.clone();
            let j = net.junction(ends, volume, near);
            rims(&mut net, j, volume, if s.itb { TRUMPET } else { ENTRY }, None, &all);
            vec![j]
        };
        let mut snorkel = vec![near, far];
        snorkel.dedup();
        // Where on the box that duct sits: not found for any car.  Two thirds of the
        // way back [D]; at the very end the box's own note, its half wave, is loudest.
        let along = if plenum.is_empty() { &airbox } else { &plenum };
        let tap = along.get((0.7 * (along.len() - 1) as f64).round() as usize).copied();
        let mut m = Mouth::new(a(far), r, sr);
        // filter element at rated flow: ~1 kPa in a road box, a third of it
        // for a race foam or an open cone
        m.r1 = if s.ram || s.pod { 350.0 } else { 1000.0 } / s.rated;
        net.mouth(m);
        Intake {
            net,
            port_end,
            plenum,
            airbox,
            tap,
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
            for l in &self.snorkel {
                let o = &mut self.net.lines[*l].open;
                *o += k * (0.5 + 0.5 * x - *o);
            }
        }
        self.net.control(n);
        for g in &mut self.net.gates {
            if g.a.is_none() {
                g.t[0] = t;
            }
        }
    }

    /// pressure in the airbox, behind the filter, re ambient (Pa)
    pub fn upstream(&self) -> f64 {
        self.net.junctions[self.airbox[0]].p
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
            self.net.junctions[self.airbox[0]].source = -(self.draw + 0.1 * (total - self.draw));
        }
        self.net.scatter();
    }

    #[inline(always)]
    pub fn write(&mut self, out: &mut GasOut, cycle_s: f64) {
        out.intake = (self.net.mouth_out[0] / (4.0 * PI)) as f32;
        let at = |j: &usize| self.net.junctions[*j].p;
        let p = if self.plenum.is_empty() {
            let g = &self.net.gates;
            g.iter().map(|g| self.net.p(g.b)).sum::<f64>() / g.len() as f64
        } else {
            self.plenum.iter().map(at).sum::<f64>() / self.plenum.len() as f64
        };
        out.p_plenum = (P_ATM + p) as f32;
        out.t_plenum = self.net.given[0] as f32;
        // what shakes the box's walls, and what a sound duct takes from it
        let p = self.tap.as_ref().map_or(p, at);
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
