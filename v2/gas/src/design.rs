//! The player's own exhaust (v2_base::design) behind the car's headers, out of
//! the same parts as the car's: see exhaust.rs.

use super::*;
use v2_base::design::{BoxType, Design, DesignBox};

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
    /// Plain pipe with the bends that were drawn.
    fn drawn(&mut self, mut prev: usize, length: f64, area: f64, k: f64, bends: f64, rated: f64) -> usize {
        let n = (length / PIECE).ceil().max(1.0) as usize;
        for i in 0..n {
            let l = length / n as f64;
            prev = self.pipe(prev, l, area, if i == 0 { k } else { 0.02 }, rated);
            let rub = 0.025 * l / (2.0 * (area / PI).sqrt());
            if let Some(s) = self.net.losses.last_mut() {
                s.ks = rub + bends / n as f64;
                s.rough = 0.2 * rub + bends / n as f64;
            }
        }
        prev
    }

    /// A perforated tube in a shell, with wool round it or nothing.
    fn perforated(&mut self, prev: usize, k: &DesignBox, length: f64, area: f64, rated: f64) -> usize {
        let r = (area / PI).sqrt();
        let gap = (0.5 * k.diameter - r - SHEET).max(4e-3);
        let volume = PI * ((r + SHEET + gap).powi(2) - (r + SHEET).powi(2)) * length;
        let wool = k.kind == BoxType::Perforated;
        let n = ((length / PATCH).round() as usize).clamp(2, 4);
        let part = |i: usize| 1.0 + PATCHY * (1.0 - i as f64 / (n as f64 + 1.0)) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let seg = length / (0..=n).map(part).sum::<f64>();
        let wall = 2.0 * PI * r * length / n as f64;
        // the wool is stood for by its whole depth: PACKING is for 42 mm
        let behind = if wool { PACKING * (gap / PACK_THICKNESS).clamp(0.15, 3.0) } else { 0.0 };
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
pub(super) fn build(x: &mut Exhaust, bld: &mut Builder, c: &Cfg, rig: &Rig, s: &Sizes, d: &Design, ends: Vec<usize>, sr: f64) {
    let n_col = ends.len();
    let area = PI * d.radius * d.radius;
    let rated_c = s.rated / n_col as f64;
    bld.crest = 1.5e4;
    bld.rough = DRAWN;
    // --- up to where the drawn pipes are one or two -------------------------
    let merged = n_col > d.paths.len();
    let leg = if merged { 0.25 } else { 0.10 };
    let can = if d.cat { 0.15 + 0.13 + if c.has_gpf { 0.23 } else { 0.0 } } else { 0.0 };
    let mut from = Vec::new();
    for (ci, e) in ends.iter().enumerate() {
        let wide = s.branch_area.min(area.max(s.primary_area));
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
    let flow = s.rated / d.paths.len() as f64;
    let mut heads = Vec::new();
    for (k, p) in d.paths.iter().enumerate() {
        // what the gas of this pipe comes from
        let own: Vec<usize> = if n_col == d.paths.len() { rig.tips[k].collectors.iter().map(|c| from[*c]).collect() } else { from.clone() };
        let whole = p.length();
        let start = (leg + can).min(0.5 * whole);
        let tip_len = d.tip.length.clamp(0.03, 0.4 * (whole - start)).max(0.03);
        let stop = (whole - tip_len).max(start + 0.06);
        let mut l = if own.len() == 1 && n_col == d.paths.len() {
            own[0]
        } else {
            let l = bld.line(0.05, area, Feed::Lines(own), flow);
            heads.push(a(l));
            l
        };
        let mut at = start;
        for (q, (s0, s1)) in d.boxes.iter().zip(d.places(k, start, stop)) {
            let edge = if bld.open.is_some() { FLARED } else { 0.1 };
            l = bld.drawn(l, s0 - at, area, edge, p.bend(at, s0), flow);
            bld.way_out(l, shell::OUTLET);
            let (end, tap) = if q.kind == BoxType::Chambered {
                let section = (PI / 4.0 * q.diameter * q.diameter).max(3.0 * area);
                let (e, t) = bld.chambers(l, section, s1 - s0, 0.8 * area, None, flow);
                (e, t)
            } else {
                let e = bld.perforated(l, q, s1 - s0, area, flow);
                (e, e)
            };
            if x.box_tap.is_none() {
                x.box_tap = Some(a(tap));
            }
            l = end;
            at = s1;
        }
        let edge = if bld.open.is_some() { FLARED } else { 0.1 };
        l = bld.drawn(l, (stop - at).max(0.04), area, edge, p.bend(at, stop), flow);
        bld.way_out(l, shell::OUTLET);
        if !d.cat {
            // where unburnt fuel can gather
            let v = 0.5 * whole * area + d.boxes.iter().filter(|q| q.kind == BoxType::Chambered).map(|q| PI / 4.0 * q.diameter.powi(2) * q.length).sum::<f64>();
            let next = bld.line(0.05, area, Feed::Lines(vec![l]), flow);
            let j = bld.net.junction(vec![b(l), a(next)], 0.0, next);
            l = next;
            let seed = bld.seed();
            x.zones.push(Zone::new(j, v, seed));
            x.far_line.push(next);
            for c in &rig.tips[k].collectors {
                x.far[*c].get_or_insert(x.zones.len() - 1);
            }
        }
        // --- the tip -----------------------------------------------------
        let t = &d.tip;
        let rt = t.radius;
        let wide = PI * rt * rt;
        let rows = if t.perforated { (tip_len / 0.04).floor().clamp(1.0, 3.0) as usize } else { 0 };
        let seg = tip_len / (rows + 1) as f64;
        let next = bld.line(seg, wide, Feed::Lines(vec![l]), flow);
        // a step of area: the jet's mixing, or a contraction's edge
        let (big, small) = (area.max(wide), area.min(wide));
        let (out, back) = ((1.0 - small / big).powi(2), 0.4 * (1.0 - small / big));
        let (fwd, rev) = if wide > area { (out, back) } else { (back, out) };
        bld.net.losses.push(Loss::new(b(l), a(next), 0.0, 0.03 + fwd, 0.03 + rev, small));
        l = next;
        let mut leaks = Leaks { a: 1.0 - (-2.0 * 343.0 / (rt + 0.5 * tip_len) / sr).exp(), ..Leaks::default() };
        let wall = 2.0 * PI * rt * tip_len / rows.max(1) as f64;
        for _ in 0..rows {
            let next = bld.line(seg, wide, Feed::Lines(vec![l]), flow);
            let (mass, res) = holes(t.hole, t.porosity, wall, BLOWN, 0.0);
            // the open air: room without end
            bld.net.junctions.push(Junction::new(vec![b(l), a(next)], 0.0, sr).with_branch(Branch::new(mass, res, 1e3, sr)));
            leaks.joints.push(bld.net.junctions.len() - 1);
            l = next;
        }
        let seed = bld.seed();
        // cut at 30-45 degrees the opening is an oval, a sixth larger
        let mut m = Mouth::new(b(l), rt * if t.slash { 1.08 } else { 1.0 }, sr).noisy(seed);
        if rows > 0 {
            // Some of the gas leaves through the holes, in jets of a few mm: the
            // one that is left is slower, sound pressure of a jet ~ U^4.  The
            // share: holes against mouth, a tenth as willing, for inside the lip
            // the gas is at hardly more than the pressure outside (estimate,
            // 0.05-0.3); what they hiss themselves lies above 10 kHz and is left
            // out.
            let open = 0.10 * t.porosity * 2.0 * PI * rt * tip_len / wide;
            m.hush = (1.0 / (1.0 + open)).powi(4).max(0.2);
        }
        let m = bld.net.mouth(m);
        x.tips.push(m);
        x.leaks.push(leaks);
    }
    if !heads.is_empty() {
        let mut e: Vec<usize> = from.iter().map(|l| b(*l)).collect();
        e.extend(&heads);
        bld.net.junction(e, 0.02 * area, heads[0] / 2);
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
