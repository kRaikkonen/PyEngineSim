//! The player's own exhaust (v2_base::design) behind the car's headers, out of
//! the same parts as the car's: see exhaust.rs.

use super::*;
use crate::sizes::Stock;
use v2_base::design::{BoxType, Design, DesignBox, Route};

/// Longest piece of pipe that has one temperature (m).
const PIECE: f64 = 2.2;
/// Sheet of a perforated tube (m).
const SHEET: f64 = 1.2e-3;
/// Resistance of holes the exhaust sweeps past, re rho c of the gas: 0.3 M at
/// M = 0.1-0.3 (Bauer 1977; Rao and Munjal 1986), over the open share.
const GRAZED: f64 = 0.06;
/// ... and of a tip's holes, which the pulses themselves blow through at some 30
/// m/s both ways: 1.2 rho |u| (Cummings 1984) is as much as the sweep.
const BLOWN: f64 = 0.15;
/// Gap between a tip's perforated tube and the sleeve round it (m), as drawn on
/// the web page; 6-12 on real ones.
const SLEEVE: f64 = 9e-3;
/// rho c of exhaust gas at 750 K (Pa s/m)
const RHO_C: f64 = 255.0;

/// A wall with holes, `wall` m^2 of it, as mass and resistance of a branch.
fn holes(hole: f64, porosity: f64, wall: f64, swept: f64, behind: f64) -> (f64, f64) {
    // a hole swings a slug of its own length and 0.85 d more, less where its
    // neighbours are near (Fok; Ingard 1953)
    let end = 0.85 * hole * (1.0 - 1.13 * porosity.sqrt() * 0.7).max(0.2);
    let rho = P_ATM / (R_GAS * T_REF);
    ((SHEET + end) / (porosity * wall), (behind + swept * RHO_C / porosity) / (rho * wall))
}

impl Builder<'_> {
    /// Plain pipe with the bends that were drawn: its first line and its last.
    fn drawn(&mut self, mut prev: usize, length: f64, area: f64, bends: f64, rated: f64) -> (usize, usize) {
        let n = (length / PIECE).ceil().max(1.0) as usize;
        let l = length / n as f64;
        let mut first = 0;
        for i in 0..n {
            let edge = match (i, self.open.is_some()) {
                (0, true) => FLARED,
                (0, false) => 0.1,
                _ => 0.02,
            };
            prev = self.pipe(prev, l, area, edge, rated);
            let rub = 0.025 * l / (2.0 * (area / PI).sqrt());
            if let Some(s) = self.net.losses.last_mut() {
                s.ks = rub + bends / n as f64;
                s.rough = 0.2 * rub + bends / n as f64;
            }
            self.way_out(prev, shell::OUTLET);
            if i == 0 {
                first = prev;
            }
        }
        (first, prev)
    }

    /// A perforated tube in a shell, with wool round it or nothing.  `past`: the
    /// share of it that works when a flap leads gas round it.
    fn perforated(&mut self, prev: usize, k: &DesignBox, length: f64, area: f64, past: f64, rated: f64) -> usize {
        let r = (area / PI).sqrt();
        let gap = (0.5 * k.diameter - r - SHEET).max(4e-3);
        let volume = past * PI * ((r + SHEET + gap).powi(2) - (r + SHEET).powi(2)) * length;
        let wool = k.kind == BoxType::Perforated;
        // what works of a box with an open way past it is a smaller one, as in `packed`
        let ring = PI * ((r + gap.min(PACK_THICKNESS)).powi(2) - r * r);
        let length = if past < 1.0 { (volume / ring).clamp(0.10, length.max(0.10)) } else { length };
        let (patchy, least) = if past < 1.0 { (0.0, 1) } else { (PATCHY, 2) };
        let n = ((length / PATCH).round() as usize).clamp(least, 6);
        let part = |i: usize| 1.0 + patchy * (1.0 - i as f64 / (n as f64 + 1.0)) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let seg = length / (0..=n).map(part).sum::<f64>();
        let wall = 2.0 * PI * r * length / n as f64;
        // PACKING is for 42 mm of wool; of a deeper bed the sound feels no more (what
        // it meets tends to the wool's own wave resistance, some 2 rho c)
        let behind = if wool { PACKING * (gap / PACK_THICKNESS).clamp(0.15, 1.0) } else { 0.0 };
        let (mass, res) = holes(k.hole, k.porosity, wall, GRAZED, behind);
        let mut l = self.pipe(prev, seg * part(0), area, 0.05, rated);
        for i in 1..=n {
            let next = self.line(seg * part(i), area, Feed::Lines(vec![l]), rated);
            let j = self.net.junction(vec![b(l), a(next)], 0.0, l);
            let v = volume / n as f64 * if wool { 0.95 * 1.33 } else { 1.0 };
            let br = Branch::new(mass, res, v / c2_ref(self.net.lines[l].t), self.sr);
            self.net.branch(j, br, v, l);
            l = next;
        }
        l
    }

    /// Two pipes' ends into one pipe of `area`, or into two that lead on.
    fn meet(&mut self, ends: &[usize], on: usize, area: f64, rated: f64) -> Vec<usize> {
        let next: Vec<usize> = (0..on).map(|_| self.line(0.05, area, Feed::Lines(ends.to_vec()), rated)).collect();
        let e = ends.iter().map(|l| b(*l)).chain(next.iter().map(|l| a(*l))).collect();
        self.net.junction(e, 0.02 * area, next[0]);
        next
    }
}

/// What stands along a pipe, in the order the gas passes it (ways in m).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Pipe(f64, f64),
    Box(usize, f64, f64),
    /// the two pipes are open to each other here
    Cross,
    /// ... and here they end in one
    Join,
}

fn steps(d: &Design, path: usize, start: f64, stop: f64) -> Vec<Step> {
    let mut v = Vec::new();
    let mut at = start;
    for (i, (s0, s1)) in d.places(path, start, stop).into_iter().enumerate() {
        v.push(Step::Pipe(at, s0));
        if d.one && i + 1 == d.boxes.len() {
            v.push(Step::Join);
        }
        v.push(Step::Box(i, s0, s1));
        at = s1;
    }
    v.push(Step::Pipe(at, stop.max(at + 0.04)));
    if d.one && d.boxes.is_empty() {
        v.push(Step::Join);
    }
    if let Some(x) = d.x {
        // in the piece of pipe that is nearest, where there still are two
        let x = x * d.paths[path].length();
        let two = v.iter().position(|s| *s == Step::Join).unwrap_or(v.len());
        let near = |s: &Step| if let Step::Pipe(a, b) = s { (a - x).max(x - b).max(0.0) } else { f64::MAX };
        if let Some(i) = (0..two).min_by(|i, k| near(&v[*i]).total_cmp(&near(&v[*k]))) {
            if let Step::Pipe(a, b) = v[i] {
                let room = 0.04f64.min(0.4 * (b - a));
                let x = x.clamp(a + room, b - room);
                v.splice(i..=i, [Step::Pipe(a, x), Step::Cross, Step::Pipe(x, b)]);
            }
        }
    }
    v
}

/// A perforated tip's holes, as leaks into the open along it.
#[derive(Default)]
pub struct Leaks {
    joints: Vec<usize>,
    last: f64,
    /// averaged over all directions, as the mouth's: the holes lie along a tip
    a: f64,
    out: f64,
}

impl Leaks {
    pub fn flow(&self, net: &Net) -> f64 {
        self.joints.iter().filter_map(|j| net.junctions[*j].branch.as_ref()).map(|b| b.flow()).sum()
    }
    /// d(flow out of the holes)/dt
    #[inline(always)]
    pub fn sound(&mut self, net: &Net, sr: f64) -> f64 {
        let f = self.flow(net);
        let d = (f - self.last) * sr;
        self.last = f;
        self.out += self.a * (d - self.out);
        if self.out.abs() < 1e-12 {
            self.out = 0.0;
        }
        self.out
    }
}

/// `ends`: the last line of each bank's headers (or down pipe).
#[allow(clippy::too_many_arguments)]
pub(super) fn build(x: &mut Exhaust, bld: &mut Builder, c: &Cfg, rig: &Rig, s: &Sizes, d: &Design, ends: Vec<usize>, sr: f64) {
    let n_col = ends.len();
    let bore = PI * d.radius * d.radius;
    let rated_c = s.rated / n_col as f64;
    bld.crest = 1.5e4;
    bld.rough = DRAWN;
    // --- up to where the drawn pipes are one or two -------------------------
    let two = d.paths.len() == 2;
    let own = two && n_col == 2;
    let leg = if n_col > d.paths.len() { 0.25 } else { 0.10 };
    let can = if d.cat { 0.15 + 0.13 + if c.has_gpf { 0.23 } else { 0.0 } } else { 0.0 };
    let mut from = Vec::new();
    for (ci, e) in ends.iter().enumerate() {
        let wide = s.branch_area.min(bore.max(s.primary_area));
        let mut l = bld.pipe(*e, leg * (1.0 + 0.08 * ci as f64), wide, 0.1, rated_c);
        if d.cat {
            l = catalyst(bld, l, c, rig, s, wide, 0.15, rated_c, n_col);
        }
        if x.pipe_tap.len() < 4 {
            x.pipe_tap.push(b(l));
        }
        from.push(l);
    }
    // --- the pipes ---------------------------------------------------------
    bld.crest = if d.boxes.is_empty() { 1.5e4 } else { 7e3 };
    let tip = |p: &Route, start: f64| d.tip.length.clamp(0.03, 0.4 * (p.length() - start)).max(0.03);
    let plans: Vec<Vec<Step>> = d
        .paths
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let start = (leg + can).min(0.5 * p.length());
            steps(d, k, start, (p.length() - tip(p, start)).max(start + 0.06))
        })
        .collect();
    let past = Stock::new(c).past;
    // the box whose way out the flap sits in, and how far the gas has come
    let mut behind = false;
    let mut follow = |bld: &mut Builder, x: &mut Exhaust, k: usize, steps: &[Step], mut l: usize, area: f64, flow: f64| {
        // no two pipes are as long as each other to the centimetre
        let uneven = 1.0 + 0.02 * k as f64;
        for s in steps {
            match *s {
                Step::Pipe(from, to) => {
                    let at = bld.net.losses.len();
                    let (first, last) = bld.drawn(l, (to - from).max(0.03) * uneven, area, d.paths[k].bend(from, to), flow);
                    if std::mem::take(&mut behind) {
                        // the flap's other place is its own passage: shut, half of
                        // the way out is left
                        x.flap.push((at, area));
                        x.tails.push(first);
                    }
                    l = last;
                }
                Step::Box(i, from, to) => {
                    let q = &d.boxes[i];
                    let last = i + 1 == d.boxes.len();
                    let past = if last && d.valve { past } else { 1.0 };
                    let length = q.length * (to - from) / d.along(i);
                    let (end, tap) = if q.kind == BoxType::Chambered {
                        // the same shell, smaller, for what the flap leaves of it
                        let shell = (PI / 4.0 * q.diameter * q.diameter * past.powf(2.0 / 3.0)).max(3.0 * area);
                        let full = PI / 4.0 * q.diameter * q.diameter * length * past;
                        bld.chambers(l, shell, (full / shell).max(0.10), area * bld.s.tube_ratio, last.then_some(c), flow)
                    } else {
                        let e = bld.perforated(l, q, length, area, past, flow);
                        (e, e)
                    };
                    if last && x.box_tap.is_none() {
                        x.box_tap = Some(a(tap));
                    }
                    behind = last && d.valve;
                    l = end;
                }
                Step::Cross | Step::Join => {}
            }
        }
        l
    };
    let flow = s.rated / d.paths.len() as f64;
    let mut heads = Vec::new();
    let mut now: Vec<usize> = (0..d.paths.len())
        .map(|k| {
            if own {
                from[d.banks()[k]]
            } else if !two && n_col == 1 {
                from[0]
            } else {
                // all banks' gas into each pipe
                let l = bld.line(0.05, bore, Feed::Lines(from.clone()), flow);
                heads.push(a(l));
                l
            }
        })
        .collect();
    let cut = |k: usize, s: Step| plans[k].iter().position(|q| *q == s);
    let join = |k: usize| cut(k, Step::Join).unwrap_or(plans[k].len());
    let cross = |k: usize| cut(k, Step::Cross).unwrap_or(0);
    for k in 0..now.len() {
        now[k] = follow(bld, x, k, &plans[k][..cross(k)], now[k], bore, flow);
    }
    if cross(0) > 0 {
        now = bld.meet(&now, 2, bore, flow);
    }
    for k in 0..now.len() {
        now[k] = follow(bld, x, k, &plans[k][cross(k)..join(k)], now[k], bore, flow);
    }
    let (wide, flow) = if d.one { (2.0 * bore, 2.0 * flow) } else { (bore, flow) };
    if d.one {
        now = bld.meet(&now, 1, wide, flow);
        now[0] = follow(bld, x, 0, &plans[0][join(0)..], now[0], wide, flow);
    }
    // --- the tips ------------------------------------------------------------
    for (k, mut l) in now.into_iter().enumerate() {
        let p = &d.paths[k];
        let tip_len = tip(p, (leg + can).min(0.5 * p.length()));
        if !d.cat {
            // where unburnt fuel can gather
            let v = 0.5 * p.length() * wide + d.boxes.iter().filter(|q| q.kind == BoxType::Chambered).map(|q| PI / 4.0 * q.diameter.powi(2) * q.length).sum::<f64>();
            let next = bld.line(0.05, wide, Feed::Lines(vec![l]), flow);
            let j = bld.net.junction(vec![b(l), a(next)], 0.0, next);
            l = next;
            let seed = bld.seed();
            x.zones.push(Zone::new(j, v, seed));
            x.far_line.push(next);
            for c in &rig.tips[k].collectors {
                x.far[*c].get_or_insert(x.zones.len() - 1);
            }
        }
        let t = &d.tip;
        let rt = rig.tips[k].radius;
        let lip = PI * rt * rt;
        let rows = if t.perforated { (tip_len / 0.04).floor().clamp(1.0, 3.0) as usize } else { 0 };
        let seg = tip_len / (rows + 1) as f64;
        let next = bld.line(seg, lip, Feed::Lines(vec![l]), flow);
        // a step of area: the jet's mixing, or a contraction's edge
        let (big, small) = (wide.max(lip), wide.min(lip));
        let (out, back) = ((1.0 - small / big).powi(2), 0.4 * (1.0 - small / big));
        let (fwd, rev) = if lip > wide { (out, back) } else { (back, out) };
        bld.net.losses.push(Loss::new(b(l), a(next), 0.0, 0.03 + fwd, 0.03 + rev, small));
        l = next;
        let mut leaks = Leaks { a: 1.0 - (-2.0 * 343.0 / (rt + 0.5 * tip_len) / sr).exp(), ..Leaks::default() };
        let wall = 2.0 * PI * rt * tip_len / rows.max(1) as f64;
        for _ in 0..rows {
            let next = bld.line(seg, lip, Feed::Lines(vec![l]), flow);
            let (mass, res) = holes(t.hole, t.porosity, wall, BLOWN, 0.0);
            if t.sleeve {
                // into the gap under the sleeve, shut at both ends
                let v = PI * ((rt + SLEEVE).powi(2) - rt * rt) * tip_len / rows as f64;
                let j = bld.net.junction(vec![b(l), a(next)], 0.0, l);
                let br = Branch::new(mass, res, v / c2_ref(bld.net.lines[l].t), sr);
                bld.net.branch(j, br, v, l);
            } else {
                // the open air: room without end
                bld.net.junctions.push(Junction::new(vec![b(l), a(next)], 0.0, sr).with_branch(Branch::new(mass, res, 1e3, sr)));
                leaks.joints.push(bld.net.junctions.len() - 1);
            }
            l = next;
        }
        let seed = bld.seed();
        // cut at 30-45 degrees the opening is an oval, a sixth larger
        let mut m = Mouth::new(b(l), rt * if t.slash { 1.08 } else { 1.0 }, sr).noisy(seed);
        if rows > 0 && !t.sleeve {
            // Some of the gas leaves through the holes, in jets of a few mm: the
            // one that is left is slower, sound pressure of a jet ~ U^4.  The
            // share: holes against mouth, a tenth as willing, for inside the lip
            // the gas is at hardly more than the pressure outside (estimate,
            // 0.05-0.3); what they hiss themselves lies above 10 kHz and is left
            // out.
            let open = 0.10 * t.porosity * 2.0 * PI * rt * tip_len / lip;
            m.hush = (1.0 / (1.0 + open)).powi(4).max(0.2);
        }
        let m = bld.net.mouth(m);
        x.tips.push(m);
        x.leaks.push(leaks);
    }
    if !heads.is_empty() {
        let mut e: Vec<usize> = from.iter().map(|l| b(*l)).collect();
        e.extend(&heads);
        bld.net.junction(e, 0.02 * bore, heads[0] / 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::Json;

    /// Sound at the mouth after one puff into port 0 of a standing, warm system.
    fn puff(design: &str) -> Vec<f64> {
        let sr = 48_000.0;
        let Some(Json::Obj(mut m)) = v2_base::testkit::fleet().get("ek9").cloned() else { panic!() };
        m.insert("exhaust_design".into(), Json::parse(design).unwrap());
        let c = Cfg::from_json(&Json::Obj(m)).unwrap();
        let rig = Rig::new(&c);
        let s = Sizes::new(&c, &rig);
        let mut x = Exhaust::new(&c, &rig, &s, 1, sr);
        let n = rig.ports;
        let (zero, t) = (vec![0.0; n], vec![T_START; n]);
        let mut out = GasOut::default();
        (0..48_000)
            .map(|i| {
                if i % 64 == 0 {
                    x.control(&t, &BoostOut::default(), 1.0, 64.0);
                }
                let mut m = zero.clone();
                m[0] = if i < 48 { 1e-3 } else { 0.0 };
                x.net.arrive();
                x.step(&m, &zero, &zero, &vec![[0.0; 2]; n], &BoostOut::default());
                x.write(&mut out);
                x.net.depart();
                out.tip[0] as f64
            })
            .collect()
    }
    fn spectrum(x: &[f64], f: f64) -> f64 {
        let w = 2.0 * PI * f / 48_000.0;
        let (c, s) = x.iter().enumerate().fold((0.0, 0.0), |a, (i, v)| (a.0 + v * (w * i as f64).cos(), a.1 + v * (w * i as f64).sin()));
        c.hypot(s)
    }
    fn straight(len: f64, more: &str) -> String {
        format!(r#"{{"paths":[[[0,0,0.2],[0,-{len},0.2]]],"radius_m":0.03,"cat":false{more}}}"#)
    }

    #[test]
    fn a_longer_pipe_rings_lower() {
        // shut at the ports, open at the mouth: the lowest note is that of a
        // quarter wave over the header's metre and the pipe
        let lowest = |len: f64| {
            let x = puff(&straight(len, ""));
            let y: Vec<(f64, f64)> = (20..400).map(|k| (0.5 * k as f64, spectrum(&x, 0.5 * k as f64) / (0.5 * k as f64))).collect();
            let top = y.iter().map(|v| v.1).fold(0.0, f64::max);
            (1..y.len() - 1).find(|i| y[*i].1 > y[i - 1].1 && y[*i].1 >= y[i + 1].1 && y[*i].1 > 0.1 * top).map(|i| y[i].0).unwrap()
        };
        let f = [1.0, 2.0, 4.0, 7.0].map(lowest);
        println!("1, 2, 4, 7 m: {f:?} Hz");
        for (len, f) in [1.0, 2.0, 4.0, 7.0].into_iter().zip(f) {
            // sound in gas that cools from 400 to 300 K: 360 m/s
            let metres = 360.0 / (4.0 * f);
            assert!((len + 0.3..len + 3.0).contains(&metres), "{len} m sounds like {metres:.2}");
        }
        assert!(f.windows(2).all(|f| f[0] > f[1]));
    }

    #[test]
    fn a_perforated_tip_sends_less_back() {
        // the wave that stands in the pipe dies sooner when the end is soft
        let ring = |tip: &str| {
            let x = puff(&straight(3.0, tip));
            let e = |a: usize, b: usize| x[a..b].iter().map(|v| v * v).sum::<f64>();
            10.0 * (e(4800, 9600) / e(0, 4800)).log10()
        };
        let shut = ring(r#","tip":{"radius_m":0.03,"length_m":0.15}"#);
        let open = ring(r#","tip":{"radius_m":0.03,"length_m":0.15,"perforated":true,"hole_mm":8,"porosity":0.25}"#);
        println!("second tenth of a second re the first: {shut:.1} dB, with holes {open:.1}");
        assert!(open < shut - 0.3);
    }
}
