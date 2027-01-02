//! The exhaust, built from `Sizes`: runners, collectors, turbine, catalyst,
//! joints, silencers, tail pipes.

use crate::afterfire::Zone;
use crate::line::LineSpec;
use crate::net::{a, b, Feed, Net};
use crate::nodes::{Branch, Gate, Junction, Loss, Mouth, WHEEL_LONG};
use crate::shell::{self, Hole, Shape};
use crate::sizes::{port_cyl, BoxKind, Header, Silencer, Sizes};
use crate::thermo::{gamma, LHV, R_GAS};
use crate::warmth::{c2_ref, T_REF};
use v2_base::{BoostOut, Cfg, GasOut, Rig, P_ATM, T_AMB};

use std::f64::consts::PI;

#[path = "design.rs"]
mod design;

/// Exhaust gas at the port when nothing is known yet.
const T_START: f64 = 400.0;

/// Flow resistance of the packing between perforated tube and shell, radial
/// (Pa s/m, hot).  Glass or basalt wool of 100-150 kg/m^3 has 15-30 kPa s/m^2
/// cold; 40 mm of it, at 700 K (viscosity x 1.8, see net::T_WOOL): 1100-2200.  Low
/// end, and a little under it for wool that has seen some service.
/// OPEN: on a test bench a fresh box stops 27-43 dB at 1-2 kHz (I. Lee, thesis, Ohio
/// State 2005, fig. 7.18), this one 11-16; 400-500 here would match it.  But then
/// ek9 and gdb keep under 0.05 % of their sound above 2 kHz, and recorded cars have
/// 0.05-3 %: some way round the wool is missing, and until it is found the recordings
/// decide.
const PACKING: f64 = 1000.0;
/// Pieces the tube is cut into, one patch of wool between two of them (m).  Alike,
/// they would all lie in the nodes of one and the same standing wave and let it
/// pass (a whistle at 4.8 kHz on ek9): they alternate by `PATCHY`.  At most four,
/// for the computer's sake.
const PATCH: f64 = 0.12;
const PATCHY: f64 = 0.3;
/// The same for a box an open flap leads past.  Half of the sound that never met the
/// wool is only 6 dB down, however good the wool is: few patches of a wall this
/// tight stop at 6-10 dB, from 500 Hz up.  Estimate, 700-1500.
const PACKING_PAST: f64 = 1000.0;
const PATCH_PAST: f64 = 0.12;
const PACK_THICKNESS: f64 = 0.042;
/// Friction factor of a perforated tube over that of a smooth one: 0.0304 + 0.15 x the
/// open share of its wall (measured, COMSOL Conference 2015), 0.3 of it open, less
/// 0.02.  And what costs pressure there makes noise like any other edge: with it a
/// packed silencer of 28 mm blown with cold air is within 2 dB(A) of the measured
/// 52, 63 and 71 (Obata and Hirata 1978; `exhaust_stand.rs`), without it 8-10 under.
const PERFORATED: f64 = 0.055;

/// Wall loss re Kirchhoff's for a smooth pipe.  Measured on steel tubes it is
/// 1.00-1.10 (Peters et al. 1993, Allam and Abom 2006): the sound's own wall
/// layer, 0.1-0.3 mm in hot gas, is thicker than the roughness of a drawn or
/// even a cast wall.  Welds and joints add a little: estimate, 1.0-1.2.  What
/// the turbulent flow adds at low frequency is the nodes' friction.
const DRAWN: f64 = 1.1;
/// The one piece with the corrugated decoupler in it, 0.1-0.2 m of bellows in
/// the front pipe: estimate, 1.4-2.5.
const FLEX: f64 = 1.8;

/// Entry loss of a tail pipe that starts inside a chamber.  The end is flared to
/// save back pressure (e.g. patent EP 0168365): 0.12-0.25 for edges rounded at
/// 0.1-0.05 of the bore, 0.5 for a sharp one.  Estimate, 0.12-0.5.
const FLARED: f64 = 0.25;

pub struct Exhaust {
    pub net: Net,
    /// line end each PORT's valves see
    pub port_end: Vec<usize>,
    /// per collector: the line that leads away from the merge, and its ports
    pub lead: Vec<usize>,
    pub ports: Vec<Vec<usize>>,
    /// turbine gate of each collector
    turbine: Vec<Option<usize>>,
    down: Vec<usize>,
    /// screamer mouth
    screamer: Option<usize>,
    /// tap ends
    pipe_tap: Vec<usize>,
    box_tap: Option<usize>,
    /// mouths of each tip
    pub tips: Vec<usize>,
    /// holes of a perforated tip, per tip; empty = the car's own exhaust
    leaks: Vec<design::Leaks>,
    /// gas in each manifold before its turbine: temperature now, and its
    /// flow-weighted mean
    slug: Vec<[f64; 2]>,
    slug_v: f64,
    tails: Vec<usize>,
    flap: Vec<(usize, f64)>,
    flap_open: f64,
    zones: Vec<Zone>,
    /// fuel zone behind the headers, per collector, when nothing burns it off
    far: Vec<Option<usize>>,
    far_line: Vec<usize>,
    /// collector each port belongs to
    pub collector: Vec<usize>,
    hp: Vec<f64>,
    hp_a: f64,
    turb_area: [f64; 4],
    gate_area: [f64; 4],
    follow: f64,
    dt: f64,
    screamer_on: bool,
}

struct Builder<'x> {
    net: Net,
    sr: f64,
    seed: u64,
    rough: f64,
    /// crest height to expect in the part being built (Pa)
    crest: f64,
    s: &'x Sizes,
    /// a chamber whose way out has not been built yet: shape, way in (hole,
    /// loss, narrow end), its first line
    open: Option<(Shape, Hole, (usize, usize), usize)>,
    /// loss coefficient of a perforated tube that has just ended: its noise joins
    /// that of the next joint
    grit: f64,
}

impl Builder<'_> {
    fn seed(&mut self) -> u64 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.seed
    }
    fn line(&mut self, length: f64, area: f64, from: Feed, rated: f64) -> usize {
        self.net.line(
            &LineSpec { length: length.max(0.03), area, wall_radius: (area / PI).sqrt(), roughness: self.rough, t0: T_START, crest: self.crest },
            from,
            rated,
        )
    }
    /// Loss coefficient of plain pipe: friction factor 0.025 and a gentle
    /// bend (K = 0.2) every half metre.
    fn pipe_k(length: f64, area: f64) -> f64 {
        0.025 * length / (2.0 * (area / PI).sqrt()) + 0.4 * length
    }
    /// What of it makes noise: the bends; the friction of a straight pipe a fifth
    /// as much per loss (VDI 2081's 7 + 50 lg v + 10 lg S - 2 - 26 lg(1.14 +
    /// 0.02 f / v) dB in an octave, against `noise::SHED` for ten diameters of it).
    fn shedding(length: f64, area: f64) -> f64 {
        0.2 * 0.025 * length / (2.0 * (area / PI).sqrt()) + 0.4 * length
    }
    /// Losses of the lines that END at a merge: their friction and bends,
    /// the turn out of the head (K = 0.3), and the jet mixing into a pipe
    /// about twice its size (Borda: (1 - 1/2)^2 and what the angle costs).
    fn arms(&mut self, j: usize) {
        for k in 0..self.net.junctions[j].ends.len() {
            let e = self.net.junctions[j].ends[k].end;
            if e % 2 == 1 {
                let l = &self.net.lines[e / 2];
                let own = Builder::pipe_k(l.length, l.area) + 0.3;
                self.net.junctions[j].ends[k].k = [0.4, 0.5];
                self.net.junctions[j].ends[k].ks = own;
            }
        }
    }
    /// A pipe behind the end of line `prev`, with an entry loss.
    fn pipe(&mut self, prev: usize, length: f64, area: f64, k: f64, rated: f64) -> usize {
        let l = self.line(length, area, Feed::Lines(vec![prev]), rated);
        let small = area.min(self.net.lines[prev].area);
        let seed = self.seed();
        let ks = Builder::pipe_k(length, small);
        // The viscous part of the wall's loss below the reach of the lines' own
        // filters (15 Hz, 700 K): it is what lets a long pipe stop breathing
        // once the flow has stopped.
        let alpha = (PI * 15.0 * 6e-5f64).sqrt() / ((area / PI).sqrt() * 530.0);
        let mut n = Loss::new(b(prev), a(l), 2.0 * alpha * length * 530.0 / area * T_REF / 700.0, k, k, small).noisy(seed, Builder::shedding(length, small) + std::mem::take(&mut self.grit), self.sr);
        n.ks = ks;
        if area > small {
            n.meets = 0.5 * (small + area) / area;
        }
        self.net.losses.push(n);
        l
    }
    /// The last pipe opens into chamber `line` of this shape: `end` is the narrow
    /// side.
    fn way_in(&mut self, shape: Shape, end: usize, place: [f64; 2], line: usize) {
        let hole = shape.hole(self.net.lines[end / 2].area, place);
        self.open = Some((shape, hole, (self.net.losses.len() - 1, end), line));
    }
    /// The last pipe, `next`, leads out of the open chamber, if there is one.
    fn way_out(&mut self, next: usize, place: [f64; 2]) {
        if let Some((shape, hole, first, line)) = self.open.take() {
            let out = shape.hole(self.net.lines[next].area, place);
            self.net.chamber(shape, [hole, out], shell::REACH, [first, (self.net.losses.len() - 1, a(next))], line);
        }
    }
    /// A catalyst or filter can and the pipe behind it: a brick of fine
    /// channels, half of its laminar resistance `r1` at each face.
    #[allow(clippy::too_many_arguments)]
    fn brick(&mut self, prev: usize, volume: f64, length: f64, channel: f64, r1: f64, behind: f64, area: f64, rated: f64) -> usize {
        let open = 0.72 * volume / length;
        let l = self.net.line(
            &LineSpec { length, area: open, wall_radius: channel, roughness: 1.0, t0: T_START, crest: 0.0 },
            Feed::Lines(vec![prev]),
            rated,
        );
        // Cordierite with 0.1-0.17 mm walls weighs 0.35-0.6 kg per litre of
        // brick, 1.0 kJ/kg/K hot.  Channels of 2 x `channel`: Nu = 3.6, so
        // h = 1.8 k / channel over 2 / channel of wall per volume of gas,
        // k = 0.06 W/m/K at 900 K.
        let flow = 1150.0 * rated;
        self.net.brick(l, 450.0 * volume * 1000.0 / flow, 3.6 * 0.06 * open * length / (channel * channel * flow));
        // the inlet cone's jet spreads over the face: most of its head is lost
        self.net.losses.push(Loss::new(b(prev), a(l), 0.5 * r1, 0.8, 0.5, area));
        let next = self.pipe(l, behind, area, 0.3, rated);
        if let Some(n) = self.net.losses.last_mut() {
            n.r1 += 0.5 * r1;
        }
        next
    }
    /// Straight-through perforated tube with packing around it: the packing
    /// is a resistance into a volume, repeated along the tube.
    fn packed(&mut self, prev: usize, k: &Silencer, area: f64, rated: f64) -> usize {
        let volume = k.volume;
        let (patch, patchy, least, most, packing) = if k.past { (PATCH_PAST, 0.0, 1, 4, PACKING_PAST) } else { (PATCH, PATCHY, 1, 4, PACKING) };
        let r = (area / PI).sqrt();
        let ring = PI * ((r + PACK_THICKNESS).powi(2) - r * r);
        let length = (volume / ring).clamp(0.12, 0.65);
        let n = ((length / patch).round() as usize).clamp(least, most);
        // the unevenness dies out along the box; what it adds goes round
        let part = |i: usize| 1.0 + patchy * (1.0 - i as f64 / (n as f64 + 1.0)) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let seg = length / (0..=n).map(part).sum::<f64>();
        let mut l = self.pipe(prev, seg * part(0), area, 0.05, rated);
        for i in 1..=n {
            let next = self.line(seg * part(i), area, Feed::Lines(vec![l]), rated);
            let j = self.net.junction(vec![b(l), a(next)], 0.0, l);
            self.net.junctions[j].ends[0].ks = PERFORATED * length / (2.0 * r * n as f64);
            let wall = 2.0 * PI * r * length / n as f64;
            // isothermal inside the wool: gamma times the compliance
            let v = volume / n as f64 * 0.95 * 1.33;
            let t = self.net.lines[l].t;
            let rho = P_ATM / (R_GAS * T_REF);
            let br = Branch::new(0.0, packing / (rho * wall), v / c2_ref(t), self.sr);
            self.net.branch(j, br, v, l);
            l = next;
        }
        self.grit = PERFORATED * length / (2.0 * r);
        l
    }
    /// Two chambers with a connecting tube, and the cfg's Helmholtz chamber
    /// on the second one.  Returns the last line and the first chamber.
    fn chambered(&mut self, prev: usize, volume: f64, area: f64, c: &Cfg, rated: f64) -> (usize, usize) {
        // shell proportions of an oval rear silencer: length ~ 1.6 x the
        // side of the square of the same section
        let shell = (volume / 1.6).powf(2.0 / 3.0).max(3.0 * area);
        let length = volume / shell;
        let tube = area * self.s.tube_ratio;
        self.chambers(prev, shell, length, tube, Some(c), rated)
    }
    /// `side`: the cfg's Helmholtz chamber on the second one.
    fn chambers(&mut self, prev: usize, shell: f64, length: f64, tube: f64, side: Option<&Cfg>, rated: f64) -> (usize, usize) {
        let c1 = self.pipe(prev, 0.42 * length, shell, 1.0, rated);
        self.way_in(Shape::oval(shell, 0.42 * length), b(prev), shell::INLET, c1);
        let t = self.pipe(c1, 0.55 * length, tube, 0.5, rated);
        self.way_out(t, shell::TRANSFER);
        let c2a = self.pipe(t, 0.29 * length, shell, 1.0, rated);
        self.way_in(Shape::oval(shell, 0.58 * length), b(t), shell::TRANSFER, c2a);
        let c2b = self.line(0.29 * length, shell, Feed::Lines(vec![c2a]), rated);
        let j = self.net.junction(vec![b(c2a), a(c2b)], 0.0, c2a);
        let Some(c) = side else { return (c2b, c1) };
        let v = c.muffler_volume_m3.max(3e-4);
        let neck = c.muffler_neck_area_m2.max(1e-4);
        let le = c.muffler_neck_len_m + 1.5 * (neck / PI).sqrt();
        let comp = v / c2_ref(T_REF);
        let l = le / neck;
        // Q of a necked chamber with some gas moving past its mouth: 3-8
        let br = Branch::new(l, (l / comp).sqrt() / 4.0, comp, self.sr);
        self.net.branch(j, br, v, c2a);
        (c2b, c1)
    }
    fn silencer(&mut self, prev: usize, k: &Silencer, area: f64, c: &Cfg, rated: f64) -> (usize, usize) {
        match k.kind {
            BoxKind::Packed => {
                let l = self.packed(prev, k, area, rated);
                (l, l)
            }
            BoxKind::Chambered => self.chambered(prev, k.volume, area, c, rated),
        }
    }
}

/// Pa at 1 m per kg/s^2 of flow at T_REF
const MONOPOLE: f64 = T_REF / (T_AMB * 4.0 * PI);

/// Catalyst (and filter) of one collector behind line `l`, and `behind` metres of
/// pipe of `area` after it.
#[allow(clippy::too_many_arguments)]
fn catalyst(bld: &mut Builder, mut l: usize, c: &Cfg, rig: &Rig, s: &Sizes, area: f64, behind: f64, rated_c: f64, n_col: usize) -> usize {
    let vd = rig.swept_total() / n_col as f64 * if rig.kind == v2_base::Kind::Rotary { 0.75 } else { 1.0 };
    let r = s.cat_channel_radius;
    // cans hold 0.6-1.2 x the displacement they serve; the small
    // end, for a small quiet engine goes through two of them
    let volume = 0.7 * vd;
    // laminar flow in square channels: dp = 28.4 mu u L / d^2
    let mu = 3.9e-5;
    let rho = P_ATM / (R_GAS * T_REF);
    let open = 0.72 * volume / 0.13;
    let r1 = 28.4 * mu * 0.13 / (4.0 * r * r * rho * open);
    l = bld.brick(l, volume, 0.13, r, r1, if c.has_gpf { 0.08 } else { behind }, area, rated_c);
    if c.has_gpf {
        // wall-flow filter: ~4 kPa at rated flow when clean
        l = bld.brick(l, volume, 0.15, r, 4000.0 / rated_c, behind, area, rated_c);
    }
    l
}

/// Throat of the turbine and the opening of an internal wastegate beside it.
fn set_gate(g: &mut Gate, turbine: f64, gate: f64) {
    g.area = turbine + gate;
    g.hole = gate / (g.area + 1e-9);
}

#[cfg(test)]
#[path = "exhaust_stand.rs"]
mod stand;

/// Length a box takes out of the pipe run (m).
fn box_length(k: &Silencer, area: f64) -> f64 {
    match k.kind {
        BoxKind::Packed => {
            let r = (area / PI).sqrt();
            (k.volume / (PI * ((r + PACK_THICKNESS).powi(2) - r * r))).clamp(0.12, 0.65)
        }
        BoxKind::Chambered => k.volume / (k.volume / 1.6).powf(2.0 / 3.0).max(3.0 * area),
    }
}

impl Exhaust {
    pub fn new(c: &Cfg, rig: &Rig, s: &Sizes, seed: u64, sr: f64) -> Exhaust {
        let n_col = s.collectors.len();
        let mut bld = Builder {
            net: Net::new(rig.ports, T_START, 6.0, sr).by_volume(),
            sr,
            seed,
            rough: DRAWN,
            crest: 5e4,
            s,
            open: None,
            grit: 0.0,
        };
        let per_port = s.rated / rig.ports as f64;
        let rated_c = s.rated / n_col as f64;

        // runners, first line of the network each
        let mut runner = Vec::new();
        for p in 0..rig.ports {
            let l = bld.line(s.primary[p], s.primary_area, Feed::Given(p), per_port);
            runner.push(l);
        }
        let port_end = runner.iter().map(|l| a(*l)).collect();

        let mut x = Exhaust {
            net: Net::new(0, T_START, 1.0, sr),
            port_end,
            lead: Vec::new(),
            ports: s.collectors.clone(),
            turbine: vec![None; n_col],
            down: Vec::new(),
            screamer: None,
            pipe_tap: Vec::new(),
            box_tap: None,
            tips: Vec::new(),
            leaks: Vec::new(),
            slug: vec![[0.0; 2]; n_col],
            slug_v: 1.0,
            tails: Vec::new(),
            flap: Vec::new(),
            flap_open: 1.0,
            zones: Vec::new(),
            far: vec![None; n_col],
            far_line: Vec::new(),
            collector: (0..rig.ports).map(|p| s.collectors.iter().position(|k| k.contains(&p)).unwrap_or(0)).collect(),
            hp: vec![0.0; 2 * n_col + 1],
            hp_a: 1.0 - (-2.0 * PI * 2.0 / sr).exp(),
            turb_area: [0.0; 4],
            gate_area: [0.0; 4],
            follow: 1.0 - (-1.0 / (0.004 * sr)).exp(),
            dt: 1.0 / sr,
            screamer_on: false,
        };

        if rig.stubs {
            for p in 0..rig.ports {
                let l = runner[p];
                let r = s.primary_radius;
                let m = bld.net.mouth(Mouth::new(b(l), r, sr));
                x.tips.push(m);
                x.lead.push(l);
                if x.pipe_tap.len() < 4 {
                    x.pipe_tap.push(a(l));
                }
                x.down.push(l);
            }
            x.net = bld.net;
            return x;
        }

        // --- headers --------------------------------------------------------
        let mut ends = Vec::new();
        for (ci, col) in s.collectors.iter().enumerate() {
            let collector_area = if s.turbo { s.branch_area.min(1.6 * s.primary_area) } else { s.branch_area };
            let mut joined: Vec<usize> = Vec::new();
            match s.header {
                Header::Stepped if s.groups[ci].len() > 1 => {
                    for (g, group) in s.groups[ci].iter().enumerate() {
                        let part: Vec<usize> = group.iter().map(|p| runner[*p]).collect();
                        let area = s.primary_area * if part.len() > 2 { 1.7 } else { 1.35 };
                        let f = part.len() as f64 * per_port;
                        let l = bld.line(s.secondary[ci][g], area, Feed::Lines(part.clone()), f);
                        let mut e: Vec<usize> = part.iter().map(|p| b(*p)).collect();
                        e.push(a(l));
                        let j = bld.net.junction(e, 0.03 * area, l);
                        bld.arms(j);
                        joined.push(l);
                    }
                }
                Header::Log if col.len() > 1 => {
                    // along the engine, one runner after another
                    let mut by_x = col.clone();
                    by_x.sort_by(|p, q| rig.axial[port_cyl(rig, *q)].total_cmp(&rig.axial[port_cyl(rig, *p)]));
                    let mut log = runner[by_x[0]];
                    let mut flow = per_port;
                    for w in by_x.windows(2) {
                        let step = (rig.axial[port_cyl(rig, w[0])] - rig.axial[port_cyl(rig, w[1])]).abs().max(0.05);
                        let l = bld.line(step, 1.3 * s.primary_area, Feed::Lines(vec![log]), flow);
                        let j = bld.net.junction(vec![b(log), a(l)], 0.0, l);
                        bld.arms(j);
                        flow += per_port;
                        // the next runner enters at the far end of this piece
                        let l2 = bld.line(0.03, 1.3 * s.primary_area, Feed::Lines(vec![l, runner[w[1]]]), flow);
                        let j = bld.net.junction(vec![b(l), b(runner[w[1]]), a(l2)], 0.0, l2);
                        bld.arms(j);
                        log = l2;
                    }
                    joined.push(log);
                }
                _ => joined = col.iter().map(|p| runner[*p]).collect(),
            }
            let lead_len = if s.turbo { 0.06 } else { 0.16 };
            let lead = bld.line(lead_len, collector_area, Feed::Lines(joined.clone()), rated_c);
            let mut e: Vec<usize> = joined.iter().map(|l| b(*l)).collect();
            e.push(a(lead));
            // merge cone, or what the manifold adds behind the runners and the
            // volute up to its throat (0.08-0.3 l on road-car turbines)
            let vol = if s.turbo { 0.02 * rig.swept_total() / n_col as f64 + 0.8e-4 } else { 0.05 * collector_area * joined.len() as f64 };
            // A merge cone is a piece of pipe some 10 cm long, not a chamber: its
            // gas counts in the pipe that leads away.  Lumped at the merge,
            // the volume of six runners' cone is a low-pass at 1.3 kHz that
            // no real header has.
            let j = bld.net.junction(e, if s.turbo { vol } else { 0.005 * collector_area }, lead);
            bld.arms(j);
            x.lead.push(lead);
            x.slug_v = vol;
            // all there is between the valves and the merge
            let second: f64 = match s.header {
                Header::Stepped if s.groups[ci].len() > 1 => joined.iter().map(|l| bld.net.lines[*l].length * bld.net.lines[*l].area).sum(),
                _ => 0.0,
            };
            let runners = col.iter().map(|p| s.primary[*p] * s.primary_area).sum::<f64>() + second;
            let zone_seed = bld.seed();
            x.zones.push(Zone::new(j, runners + vol, zone_seed));

            let after = if s.turbo {
                let d = bld.line(0.15, s.branch_area, Feed::Lines(vec![lead]), rated_c);
                // guide vanes run full and smooth: a steadier flow than a valve's
                let mut g = Gate::new(Some(b(lead)), a(d), crate::thermo::HOT, 0.005, zone_seed ^ 77, sr);
                g.mass = WHEEL_LONG * sr;
                if s.screamer && x.screamer.is_none() {
                    // 38-45 mm gate, half a metre of open pipe
                    let r = 0.020;
                    let sc = bld.line(0.5, PI * r * r, Feed::Lines(vec![lead]), 0.3 * rated_c);
                    g.vent = Some(a(sc));
                    let seed = bld.seed();
                    let m = bld.net.mouth(Mouth::new(b(sc), r, sr).noisy(seed));
                    x.screamer = Some(m);
                }
                bld.net.gates.push(g);
                x.turbine[ci] = Some(bld.net.gates.len() - 1);
                d
            } else {
                lead
            };
            x.down.push(after);
            ends.push(after);
        }

        if let Some(d) = &c.exhaust_design {
            design::build(&mut x, &mut bld, c, rig, s, d, ends, sr);
            x.net = bld.net;
            return x;
        }

        // --- behind the headers -----------------------------------------------
        bld.crest = 1.5e4;
        // devices take their length out of the run, pipes share the rest
        let cans = if s.cat { 0.23 + if s.gpf { 0.25 } else { 0.0 } } else { 0.0 };
        let boxed: f64 = s.boxes.iter().map(|k| box_length(k, s.main_area)).sum();
        let pipe = (s.run - cans - boxed).max(0.35 * s.run);
        // where the pipe's length goes: front pipe, middle, before the last
        // box, tail.  A short open system is one pipe with a joint in it.
        let share: [f64; 4] = match s.boxes.len() {
            0 => [0.40, 0.0, 0.0, 0.60],
            1 => [0.35, 0.35, 0.0, 0.30],
            _ => [0.30, 0.25, 0.27, 0.18],
        };
        for (ci, e) in ends.iter_mut().enumerate() {
            let extra = if ci == s.longer { s.unequal_run } else { 0.0 };
            let branch = s.branch_area * if ci == s.longer { 1.0 - s.uneven } else { 1.0 + s.uneven };
            // left and right never have quite the same way to the joint
            let front = share[0] * pipe * (1.0 + 0.04 * ci as f64) + extra;
            let mut l = *e;
            if c.flex_pipe {
                bld.rough = FLEX;
            }
            l = bld.pipe(l, if s.cat { 0.35 * front } else { front }, branch, 0.1, rated_c);
            bld.rough = DRAWN;
            if s.cat {
                l = catalyst(&mut bld, l, c, rig, s, branch, 0.65 * front, rated_c, n_col);
            }
            if x.pipe_tap.len() < 4 {
                x.pipe_tap.push(b(l));
            }
            *e = l;
        }
        if s.joined {
            let l = bld.line(0.10, s.main_area, Feed::Lines(ends.clone()), s.rated);
            let mut e: Vec<usize> = ends.iter().map(|l| b(*l)).collect();
            e.push(a(l));
            bld.net.junction(e, 0.03 * s.main_area, l);
            ends = vec![l];
        }
        bld.crest = if s.boxes.is_empty() { 1.5e4 } else { 7e3 };
        let systems = ends.len();
        let flow = s.rated / systems as f64;
        for (si, end) in ends.iter().enumerate() {
            // tips this system feeds
            let tips: Vec<usize> = (0..rig.tips.len()).filter(|t| s.joined || rig.tips.len() == 1 || rig.tips[*t].collectors.contains(&si)).collect();
            let mut l = *end;
            let uneven = 1.0 + 0.03 * si as f64;
            if share[1] > 0.0 {
                l = bld.pipe(l, share[1] * pipe * uneven, s.main_area, 0.1, flow);
            }
            for (i, k) in s.boxes.iter().enumerate() {
                let (e, tap) = bld.silencer(l, k, s.main_area, c, flow);
                l = e;
                if i + 1 < s.boxes.len() {
                    let k = if bld.open.is_some() { 0.5 } else { 0.1 };
                    l = bld.pipe(l, share[2] * pipe * uneven, s.main_area, k, flow);
                    bld.way_out(l, shell::OUTLET);
                } else if x.box_tap.is_none() {
                    x.box_tap = Some(a(tap));
                }
            }
            // where unburnt fuel can gather with no catalyst to eat it
            if !s.cat {
                let v = 0.5 * s.run * s.main_area + s.boxes.iter().map(|k| match k.kind { BoxKind::Chambered => k.volume, _ => 0.0 }).sum::<f64>();
                if bld.open.is_some() {
                    // out of the last chamber first
                    let out = bld.line(0.05, s.main_area, Feed::Lines(vec![l]), flow);
                    bld.net.losses.push(Loss::new(b(l), a(out), 0.0, 0.1, 0.1, s.main_area));
                    bld.way_out(out, shell::OUTLET);
                    l = out;
                }
                let next = bld.line(0.05, s.main_area, Feed::Lines(vec![l]), flow);
                let j = bld.net.junction(vec![b(l), a(next)], 0.0, next);
                l = next;
                let seed = bld.seed();
                x.zones.push(Zone::new(j, v, seed));
                x.far_line.push(next);
                let zi = x.zones.len() - 1;
                for ci in 0..n_col {
                    if s.joined || ci == si || systems == 1 {
                        x.far[ci] = Some(zi);
                    }
                }
            }
            let n_tips = tips.len().max(1);
            let tail_area = s.main_area / n_tips as f64;
            let tail_len = (share[3] * pipe * uneven).max(0.10);
            let split = if n_tips > 1 {
                let l2 = bld.line(0.05, s.main_area, Feed::Lines(vec![l]), flow);
                let (seed, grit) = (bld.seed(), std::mem::take(&mut bld.grit));
                bld.net.losses.push(Loss::new(b(l), a(l2), 0.0, 0.1, 0.1, s.main_area).noisy(seed, grit, sr));
                bld.way_out(l2, shell::OUTLET);
                // one flap shuts one of the tails behind this fork; for both of
                // them together that is what it is for a single pipe below
                if !s.boxes.is_empty() {
                    x.flap.push((bld.net.losses.len() - 1, s.main_area));
                }
                Some(l2)
            } else {
                None
            };
            let mut heads = Vec::new();
            for ti in 0..n_tips {
                let len = tail_len * (1.0 + 0.05 * ti as f64);
                let mut t = if split.is_some() {
                    let t = bld.line(len, tail_area, Feed::Lines(vec![l]), flow / n_tips as f64);
                    heads.push(a(t));
                    if !s.boxes.is_empty() {
                        x.tails.push(t);
                    }
                    t
                } else {
                    // the tube of a packed box runs on, with the same joint as at
                    // its front; out of a chamber the gas has to turn round an edge
                    let edge = match s.boxes.last().map(|k| k.kind) {
                        Some(BoxKind::Chambered) => FLARED,
                        Some(BoxKind::Packed) => 0.05,
                        None => 0.1,
                    };
                    let t = bld.pipe(l, len, tail_area, edge, flow);
                    bld.way_out(t, shell::OUTLET);
                    if !s.boxes.is_empty() {
                        x.flap.push((bld.net.losses.len() - 1, bld.net.losses.last().map_or(tail_area, |n| n.area)));
                        x.tails.push(t);
                    }
                    t
                };
                let mut r = (tail_area / PI).sqrt() * c.tip_scale;
                if c.megaphone > 0.0 {
                    // a diverging cone as five steps of 45 mm; full megaphone
                    // = 1.8 x the pipe's radius at the lip
                    let grow = 0.8 * c.megaphone;
                    for i in 1..=5 {
                        let ri = r * (1.0 + grow * (i as f64 - 0.5) / 5.0);
                        let next = bld.line(0.045, PI * ri * ri, Feed::Lines(vec![t]), flow / n_tips as f64);
                        // attached flow in a gentle cone: a tenth of a step's loss
                        let small = bld.net.lines[t].area;
                        bld.net.losses.push(Loss::new(b(t), a(next), 0.0, 0.03, 0.05, small));
                        t = next;
                    }
                    r *= 1.0 + 0.9 * grow;
                }
                let seed = bld.seed();
                let m = bld.net.mouth(Mouth::new(b(t), r, sr).noisy(seed));
                x.tips.push(m);
            }
            if let Some(l2) = split {
                let mut e = vec![b(l2)];
                e.extend(heads);
                bld.net.junctions.push(Junction::new(e, 0.0, sr));
            }
        }
        x.net = bld.net;
        x
    }

    /// Control rate.
    pub fn control(&mut self, port_t: &[f64], boost: &BoostOut, exhaust_valve: f64, n: f64) {
        self.net.given.copy_from_slice(port_t);
        for c in 0..self.turbine.len() {
            if self.turbine[c].is_some() {
                self.net.turbine_drop(self.down[c], (boost.turbine_t_ratio as f64).clamp(0.5, 1.0));
            }
        }
        // the flap shuts one of the two tail pipes
        let k = 1.0 - (-n * self.dt / 0.04).exp();
        self.flap_open += k * (exhaust_valve.clamp(0.0, 1.0) - self.flap_open);
        let open = 0.42 + 0.58 * self.flap_open;
        for t in &self.tails {
            self.net.lines[*t].open = open;
        }
        for (l, area) in &self.flap {
            // written as a smaller passage, because that is what glides
            let n = &mut self.net.losses[*l];
            n.bore = area * open;
            n.area = area * open / (1.0 + 0.6 / (n.k[0] + n.ks) * (1.0 / open - 1.0)).sqrt();
        }
        self.net.control(n);
        for c in 0..self.turbine.len() {
            if let Some(g) = self.turbine[c] {
                let (up, down) = (&self.net.lines[self.lead[c]], &self.net.lines[self.down[c]]);
                // (what stands in the throat is near the pressure behind it, or at
                // half of the pressure before it once that is more)
                let p = (P_ATM + down.mean_p()).max(0.53 * (P_ATM + up.mean_p()));
                self.net.gates[g].control(down.mean_flow(), up.t, p, n);
            }
        }
        for c in 0..self.ports.len() {
            let (mut s, mut f) = (0.0, 0.0);
            for p in &self.ports[c] {
                let m = self.net.lines[self.port_end[*p] / 2].mean_flow().max(0.0) + 1e-6;
                s += m * port_t[*p];
                f += m;
            }
            if let Some(z) = self.zones.get_mut(c) {
                z.control(s / f, n * self.dt);
            }
        }
        // the far zones live on what the pipe in front of them brings
        for i in self.ports.len()..self.zones.len() {
            let t = self.net.outlet_t(self.far_line[i - self.ports.len()]);
            self.zones[i].control(t, n * self.dt);
        }
    }

    /// Temperature, air fraction of the gas a port would push back in.
    pub fn back(&self, port: usize) -> (f64, f64) {
        let l = &self.net.lines[self.port_end[port] / 2];
        let air = self.zones.get(self.collector[port]).map_or(0.0, |z| z.air_share(l.t));
        (l.t, air)
    }

    /// `m`: flow into each port (kg/s); `fuel`, `air`: what of it is unburnt
    /// fuel and fresh air, per collector.
    #[inline(always)]
    pub fn step(&mut self, m: &[f64], fuel: &[f64], air: &[f64], hot: &[[f64; 2]], boost: &BoostOut) {
        let w = &mut self.net.waves;
        for (p, e) in self.port_end.iter().enumerate() {
            w.out[*e] = w.inc[*e] + m[p] * w.z[*e];
        }
        // turbine and gate settings follow within 4 ms
        for c in 0..self.turbine.len().min(4) {
            let Some(g) = self.turbine[c] else { continue };
            let pipe = self.net.lines[self.down[c]].area;
            let a = (boost.turbine_area[c] as f64).clamp(0.0, pipe);
            let a = if a.is_nan() { pipe } else { a };
            let wg = (boost.wastegate_area[c] as f64).clamp(0.0, pipe);
            self.turb_area[c] += self.follow * (a - self.turb_area[c]);
            self.gate_area[c] += self.follow * (wg - self.gate_area[c]);
            self.screamer_on = boost.wastegate_external && self.screamer.is_some();
            let gate = &mut self.net.gates[g];
            // blow-down gas is hotter than what the piston pushes after it, and
            // the volume behind a throat goes with the root of T
            let s = &mut self.slug[c];
            let part = R_GAS * s[0].max(200.0) * self.dt / (gate.p_up * self.slug_v);
            s[0] += ((hot[c][0] - hot[c][1] * s[0]) * part).clamp(-50.0, 50.0);
            let a = (hot[c][1] * part * 0.025).min(0.01);
            s[1] += a * (s[0] - s[1]);
            gate.swell = if s[1] > 200.0 { (s[0] / s[1]).clamp(0.5, 3.0).sqrt() } else { 1.0 };
            if self.screamer_on && gate.vent.is_some() {
                gate.area = self.turb_area[c];
                gate.vent_area = self.gate_area[c];
            } else {
                set_gate(gate, self.turb_area[c], self.gate_area[c]);
                gate.vent_area = 0.0;
            }
        }
        // fuel and air pass through the zones; heat becomes volume
        for c in 0..self.ports.len() {
            if self.zones.len() <= c {
                break;
            }
            let l = &self.net.lines[self.lead[c]];
            let (through, t) = (l.heavy() * l.y.v * (self.net.waves.inc[b(self.lead[c])] - self.net.waves.inc[a(self.lead[c])]), l.t);
            let (f, o) = self.zones[c].mix(fuel[c], air[c], through, t, self.dt);
            if let Some(i) = self.far[c] {
                let t = 0.85 * t;
                self.zones[i].mix(f, o, through, t, self.dt);
            }
        }
        for (c, z) in self.zones.iter_mut().enumerate() {
            let q = z.burn(self.dt);
            if q > 0.0 {
                if let Some(s) = self.slug.get_mut(c) {
                    // ... and what then goes through the turbine is hot
                    s[0] = (s[0] * (1.0 + q * self.dt * z.per_kg_k / 1150.0)).min(2200.0);
                }
                // dV = (g-1)/(g p) dQ, as flow at T_REF
                let g = gamma(z.wall.max(600.0));
                self.net.junctions[z.junction].source += (g - 1.0) * q / (g * R_GAS * T_REF);
            }
        }
        self.net.scatter();
    }

    /// Sources and taps.  `rho_air` radiates: volume velocity out of the
    /// mouth, whatever the gas's own temperature.
    #[inline(always)]
    pub fn write(&mut self, out: &mut GasOut) {
        for i in 0..self.tips.len().min(out.tip.len()) {
            out.tip[i] = self.sound(self.tips[i]) as f32;
        }
        for (i, l) in self.leaks.iter_mut().enumerate() {
            out.tip[i] += (l.sound(&self.net, 1.0 / self.dt) * MONOPOLE) as f32;
        }
        out.screamer = self.screamer.map_or(0.0, |m| self.sound(m)) as f32;
        let mut hp = |i: usize, x: f64| {
            let s = &mut self.hp[i];
            *s += self.hp_a * (x - *s);
            if s.abs() < 1e-9 {
                *s = 0.0;
            }
            (x - *s) as f32
        };
        let n = self.ports.len().min(4);
        for c in 0..n {
            // What shakes the collector: the pressure where the runners have
            // merged, at the start of the pipe that leads away (before the
            // turbine, if there is one).  Nothing of the single ports is mixed
            // in: their pressures are out.cyl[].p_port_ex.  A stub has no
            // merge; its own pipe's pressure at the port stands in.
            let lead = a(self.lead[c]);
            let at = self.net.p(lead);
            out.ac_header[c] = hp(2 * c, at);
            out.ac_pipe[c] = hp(2 * c + 1, self.net.p(self.pipe_tap[c]));
            out.t_coll[c] = self.net.lines[self.lead[c]].t as f32;
            match self.turbine[c] {
                Some(g) => {
                    let g = &self.net.gates[g];
                    out.p_coll[c] = g.p_up as f32;
                    out.mdot_coll[c] = ((g.m + g.m_vent) * self.net.lines[self.lead[c]].heavy()) as f32;
                    out.p_down[c] = (P_ATM + self.net.p(g.b)) as f32;
                }
                None => {
                    out.p_coll[c] = (P_ATM + at) as f32;
                    let w = &self.net.waves;
                    out.mdot_coll[c] = (self.net.lines[self.lead[c]].heavy() * w.y[lead] * (w.out[lead] - w.inc[lead])) as f32;
                    out.p_down[c] = (P_ATM + self.net.p(self.pipe_tap[c])) as f32;
                }
            }
        }
        let last = self.hp.len() - 1;
        let p = self.box_tap.map_or(0.0, |e| self.net.p(e));
        let s = &mut self.hp[last];
        *s += self.hp_a * (p - *s);
        if s.abs() < 1e-9 {
            *s = 0.0;
        }
        out.ac_silencer = (p - *s) as f32;
    }

    /// Radius of each tail pipe's mouth (m).
    pub fn mouths(&self) -> Vec<f64> {
        self.tips.iter().map(|t| self.net.mouths[*t].radius).collect()
    }

    /// Gas leaving all tail pipes now (kg/s).
    pub fn blown(&self) -> f64 {
        let real = |f: f64, line: usize| f * T_REF / self.net.lines[line].t.max(250.0);
        let holes = |i: usize| self.leaks.get(i).map_or(0.0, |l| l.flow(&self.net));
        self.tips.iter().enumerate().map(|(i, t)| {
            let m = &self.net.mouths[*t];
            real(m.m + holes(i), m.end / 2)
        }).sum()
    }

    /// Pressure at 1 m of a mouth (Pa): monopole of the volume it pushes out
    /// (flow at T_REF, in air of T_AMB), plus the jet it blows.
    #[inline(always)]
    fn sound(&self, m: usize) -> f64 {
        self.net.mouth_out[m] * MONOPOLE + self.net.mouths[m].jet
    }

    /// Chemical energy waiting in the pipes (J), for the tests.
    pub fn unburnt(&self) -> f64 {
        self.zones.iter().map(|z| z.waiting()).sum::<f64>() * LHV
    }
}
