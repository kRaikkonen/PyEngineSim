//! An exhaust drawn by the player: cfg field `exhaust_design`.  Absent = the
//! car's own.  It starts where the headers (or a turbo's down pipe) end; what
//! is before that stays the car's.  Everything is checked here, so that nothing
//! behind has to doubt it.

use crate::json::Json;
use crate::rig::P3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxType {
    /// a perforated tube through packing
    Perforated,
    /// two chambers with connecting tubes
    Chambered,
    /// a perforated tube through an empty shell
    Resonator,
}

#[derive(Clone, Copy, Debug)]
pub struct DesignBox {
    /// place of its middle, as a share of the way along each path
    pub at: f64,
    pub kind: BoxType,
    pub length: f64,
    pub diameter: f64,
    /// holes of the perforated tube: diameter (m), share of the wall open
    pub hole: f64,
    pub porosity: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct DesignTip {
    pub radius: f64,
    pub length: f64,
    pub perforated: bool,
    pub hole: f64,
    pub porosity: f64,
    pub slash: bool,
    /// a closed sleeve goes round the holes: they lead into the gap, not out
    pub sleeve: bool,
}

/// One pipe, measured along its curve.
#[derive(Clone, Debug)]
pub struct Route {
    /// control points as given, and the curve through them
    pub curve: Vec<P3>,
    /// way from the start to each point of `curve` (m)
    pub way: Vec<f64>,
    /// loss coefficient of the bends up to each point of `curve`
    pub bends: Vec<f64>,
    /// unit vector the mouth points along
    pub dir: P3,
}

#[derive(Clone, Debug)]
pub struct Design {
    pub paths: Vec<Route>,
    pub radius: f64,
    pub wall: f64,
    pub material: String,
    /// in the order the gas passes them, none reaching into the next
    pub boxes: Vec<DesignBox>,
    pub tip: DesignTip,
    pub cat: bool,
    /// a flap opens a way past the last silencer
    pub valve: bool,
    /// two pipes are joined crosswise here, as a share of the way
    pub x: Option<f64>,
    /// two pipes end in one and the same last silencer, and in one mouth behind it
    pub one: bool,
}

pub const MAX_BOXES: usize = 4;

impl Route {
    pub fn length(&self) -> f64 {
        *self.way.last().unwrap_or(&0.0)
    }
    /// Loss coefficient of the bends between two places on the way.
    pub fn bend(&self, from: f64, to: f64) -> f64 {
        (self.at(&self.bends, to) - self.at(&self.bends, from)).max(0.0)
    }
    fn at(&self, of: &[f64], s: f64) -> f64 {
        let i = self.way.partition_point(|w| *w < s).clamp(1, self.way.len() - 1);
        let u = ((s - self.way[i - 1]) / (self.way[i] - self.way[i - 1]).max(1e-9)).clamp(0.0, 1.0);
        of[i - 1] + u * (of[i] - of[i - 1])
    }
    pub fn point(&self, s: f64) -> P3 {
        std::array::from_fn(|k| self.at(&self.curve.iter().map(|p| p[k]).collect::<Vec<_>>(), s))
    }

    /// The smooth curve three.js draws (CatmullRomCurve3, centripetal).
    fn new(p: &[P3], radius: f64) -> Route {
        let sub = |a: P3, b: P3| -> P3 { std::array::from_fn(|i| a[i] - b[i]) };
        let len = |a: P3| a.iter().map(|x| x * x).sum::<f64>().sqrt();
        const STEPS: usize = 12;
        let n = p.len();
        let end = |a: P3, b: P3| -> P3 { std::array::from_fn(|i| 2.0 * a[i] - b[i]) };
        let mut curve = vec![p[0]];
        for i in 0..n - 1 {
            let (b, c) = (p[i], p[i + 1]);
            let a = if i > 0 { p[i - 1] } else { end(b, c) };
            let d = if i + 2 < n { p[i + 2] } else { end(c, b) };
            let dt = |u: P3, v: P3| len(sub(u, v)).sqrt().max(1e-4);
            let (t0, t1, t2) = (dt(a, b), dt(b, c), dt(c, d));
            // tangents of the non-uniform spline, over the middle span
            let m = |u: f64, v: f64, w: f64, t0: f64, t1: f64| ((v - u) / t0 - (w - u) / (t0 + t1) + (w - v) / t1) * t1;
            let m2 = |v: f64, w: f64, x: f64, t2: f64| ((w - v) / t1 - (x - v) / (t1 + t2) + (x - w) / t2) * t1;
            for k in 1..=STEPS {
                let s = k as f64 / STEPS as f64;
                curve.push(std::array::from_fn(|j| {
                    let (x0, x1) = (b[j], c[j]);
                    let (g0, g1) = (m(a[j], x0, x1, t0, t1), m2(x0, x1, d[j], t2));
                    let (c2, c3) = (-3.0 * x0 + 3.0 * x1 - 2.0 * g0 - g1, 2.0 * x0 - 2.0 * x1 + g0 + g1);
                    x0 + s * (g0 + s * (c2 + s * c3))
                }));
            }
        }
        let mut way = vec![0.0];
        let mut bends = vec![0.0];
        let mut before: Option<P3> = None;
        let mut dir = [0.0, -1.0, 0.0];
        for w in curve.windows(2) {
            let d = sub(w[1], w[0]);
            let l = len(d);
            let mut k = 0.0;
            if l > 1e-6 {
                let u = d.map(|x| x / l);
                if let Some(v) = before {
                    let turn = (0..3).map(|i| u[i] * v[i]).sum::<f64>().clamp(-1.0, 1.0).acos();
                    // A mandrel bend of 1.5 diameters or more costs 0.2-0.3 a
                    // right angle, a tighter one up to a mitre's 1.1.
                    let bow = l / turn.max(1e-9) / (2.0 * radius);
                    k = turn / std::f64::consts::FRAC_PI_2 * (0.25 * (1.5 / bow).max(1.0).powf(1.2)).min(1.1);
                }
                before = Some(u);
                dir = u;
            }
            way.push(way[way.len() - 1] + l);
            bends.push(bends[bends.len() - 1] + k);
        }
        Route { curve, way, bends, dir }
    }
}

impl Design {
    /// `cat`: what the car has, if the design does not say.
    pub fn from_json(j: &Json, cat: bool) -> Result<Design, String> {
        if !matches!(j, Json::Obj(_)) {
            return Err("an object wanted".into());
        }
        for k in j.keys() {
            if !["paths", "radius_m", "wall_mm", "material", "boxes", "tip", "cat", "valve", "x", "one"].contains(&k) {
                return Err(format!("unknown field '{k}'"));
            }
        }
        // a number in its range; missing = `or`
        let num = |j: &Json, k: &str, or: f64, lo: f64, hi: f64| -> Result<f64, String> {
            let v = match j.get(k) {
                None | Some(Json::Null) => return Ok(or),
                Some(Json::Num(v)) => *v,
                Some(_) => return Err(format!("{k}: a number wanted")),
            };
            if (lo..=hi).contains(&v) { Ok(v) } else { Err(format!("{k} = {v}: {lo} to {hi} wanted")) }
        };
        let flag = |j: &Json, k: &str, or: bool| -> Result<bool, String> {
            match j.get(k) {
                None | Some(Json::Null) => Ok(or),
                Some(Json::Bool(b)) => Ok(*b),
                Some(_) => Err(format!("{k}: true or false wanted")),
            }
        };
        let list = |k: &str| match j.get(k) {
            None | Some(Json::Null) => Ok(&[][..]),
            Some(Json::Arr(a)) => Ok(&a[..]),
            Some(_) => Err(format!("{k}: a list wanted")),
        };
        let radius = num(j, "radius_m", 0.032, 0.010, 0.080)?;
        let wall = 1e-3 * num(j, "wall_mm", 1.2, 0.3, 6.0)?;
        let material = match j.get("material") {
            None | Some(Json::Null) => "steel",
            Some(Json::Str(s)) if ["steel", "stainless", "titanium", "inconel"].contains(&s.as_str()) => s,
            _ => return Err("material: steel, stainless, titanium or inconel wanted".into()),
        }
        .to_string();

        let mut paths = Vec::new();
        for (i, p) in list("paths")?.iter().enumerate() {
            let pts = p.arr().ok_or(format!("paths[{i}]: a list of points wanted"))?;
            let mut q: Vec<P3> = Vec::new();
            for (k, x) in pts.iter().enumerate() {
                let bad = || format!("paths[{i}][{k}]: [x, y, z] in metres within 8 m of the car's middle wanted");
                let a = x.arr().filter(|a| a.len() == 3).ok_or_else(bad)?;
                let mut v = [0.0; 3];
                for (v, a) in v.iter_mut().zip(a) {
                    *v = a.num().filter(|a| a.abs() <= 8.0).ok_or_else(bad)?;
                }
                // a point put twice is one point
                if q.last().is_none_or(|l| (0..3).map(|i| (l[i] - v[i]).powi(2)).sum::<f64>() > 1e-6) {
                    q.push(v);
                }
            }
            if q.len() < 2 || q.len() > 64 {
                return Err(format!("paths[{i}]: 2 to 64 different points wanted, {} found", q.len()));
            }
            let r = Route::new(&q, radius);
            if !(0.3..=9.0).contains(&r.length()) {
                return Err(format!("paths[{i}] is {:.2} m long: 0.3 to 9 wanted", r.length()));
            }
            paths.push(r);
        }
        if paths.is_empty() || paths.len() > 2 {
            return Err(format!("paths: 1 or 2 wanted, {} found", paths.len()));
        }

        let mut boxes = Vec::new();
        for (i, b) in list("boxes")?.iter().enumerate() {
            let of = |e: String| format!("boxes[{i}].{e}");
            let kind = match b.get("kind").and_then(|k| k.str()) {
                Some("perforated") => BoxType::Perforated,
                Some("chambered") => BoxType::Chambered,
                Some("resonator") => BoxType::Resonator,
                _ => return Err(of("kind: perforated, chambered or resonator wanted".into())),
            };
            let at = num(b, "at", -1.0, 0.0, 1.0).map_err(of)?;
            if at < 0.0 {
                return Err(of("at: where along the path, 0 to 1, wanted".into()));
            }
            boxes.push(DesignBox {
                at,
                kind,
                length: num(b, "length_m", 0.40, 0.05, 1.5).map_err(of)?,
                // a shell has to go round its tube
                diameter: num(b, "diameter_m", 0.15, 0.03, 0.50).map_err(of)?.max(2.0 * radius + 0.02),
                hole: 1e-3 * num(b, "hole_mm", 3.5, 0.5, 30.0).map_err(of)?,
                porosity: num(b, "porosity", 0.30, 0.01, 0.80).map_err(of)?,
            });
        }
        if boxes.len() > MAX_BOXES {
            return Err(format!("boxes: at most {MAX_BOXES}, {} found", boxes.len()));
        }
        boxes.sort_by(|a, b| a.at.total_cmp(&b.at));

        let none = Json::Null;
        let t = j.get("tip").unwrap_or(&none);
        if !matches!(t, Json::Null | Json::Obj(_)) {
            return Err("tip: an object wanted".into());
        }
        let of = |e: String| format!("tip.{e}");
        let tip = DesignTip {
            radius: num(t, "radius_m", radius, 0.010, 0.110).map_err(of)?,
            length: num(t, "length_m", 0.12, 0.0, 0.6).map_err(of)?,
            perforated: flag(t, "perforated", false).map_err(of)?,
            hole: 1e-3 * num(t, "hole_mm", 8.0, 0.5, 30.0).map_err(of)?,
            porosity: num(t, "porosity", 0.25, 0.01, 0.80).map_err(of)?,
            slash: flag(t, "slash", false).map_err(of)?,
            sleeve: flag(t, "sleeve", false).map_err(of)?,
        };
        // what takes two pipes means nothing to one
        let two = paths.len() == 2;
        let x = num(j, "x", -1.0, 0.0, 1.0)?;
        Ok(Design { radius, wall, material, tip, cat: flag(j, "cat", cat)?, valve: flag(j, "valve", false)? && !boxes.is_empty(), x: (two && x >= 0.0).then_some(x), one: flag(j, "one", false)? && two, paths, boxes })
    }

    /// Where the gas comes out, which way, and how wide the mouth is.  Two pipes in
    /// one silencer come out side by side in the middle of its back: one mouth to
    /// a listener, as large as both.
    pub fn mouths(&self) -> Vec<(P3, P3, f64)> {
        let each = || self.paths.iter().map(|p| (p.point(p.length()), p.dir));
        if !self.one {
            return each().map(|(at, dir)| (at, dir, self.tip.radius)).collect();
        }
        let (mut at, mut dir) = ([0.0; 3], [0.0; 3]);
        for (a, d) in each() {
            for i in 0..3 {
                at[i] += 0.5 * a[i];
                dir[i] += d[i];
            }
        }
        let len = dir.iter().map(|x| x * x).sum::<f64>().sqrt();
        // (pipes that point at each other come out at the back)
        let dir = if len > 0.2 { dir.map(|x| x / len) } else { [0.0, -1.0, 0.0] };
        vec![(at, dir, self.tip.radius * 2f64.sqrt())]
    }

    /// Bank (0 left, 1 right) whose gas each of two pipes takes: the one that starts
    /// further left the left one's.
    pub fn banks(&self) -> [usize; 2] {
        let right_first = self.paths.len() == 2 && self.paths[0].curve[0][0] > self.paths[1].curve[0][0];
        [right_first as usize, !right_first as usize]
    }

    /// Way box `i` takes up along its pipe (m).  One that two pipes share lies
    /// across the car.
    pub fn along(&self, i: usize) -> f64 {
        let b = &self.boxes[i];
        if self.one && i + 1 == self.boxes.len() { b.length.min(b.diameter) } else { b.length }
    }

    /// Where the boxes sit on a free way from `from` to `to` (m): (start, end)
    /// of each.  Boxes that do not fit are pushed along, and shortened together
    /// if there is not room for all; 4 cm of pipe stay before, between, behind.
    pub fn places(&self, path: usize, from: f64, to: f64) -> Vec<(f64, f64)> {
        const GAP: f64 = 0.04;
        let n = self.boxes.len() as f64;
        let room = (to - from - GAP * (n + 1.0)).max(0.0);
        let all: f64 = (0..self.boxes.len()).map(|i| self.along(i)).sum();
        let k = (room / all.max(1e-9)).min(1.0);
        let len: Vec<f64> = (0..self.boxes.len()).map(|i| self.along(i) * k).collect();
        let whole = self.paths[path].length();
        let mut out: Vec<(f64, f64)> = Vec::new();
        let mut free = from + GAP;
        for (i, b) in self.boxes.iter().enumerate() {
            // what has to follow still has to fit
            let rest: f64 = len[i..].iter().sum::<f64>() + GAP * (len.len() - i) as f64;
            let s = (b.at * whole - 0.5 * len[i]).min(to - rest).max(free);
            out.push((s, s + len[i]));
            free = s + len[i] + GAP;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(s: &str) -> Result<Design, String> {
        Design::from_json(&Json::parse(s).unwrap(), true)
    }

    #[test]
    fn a_curve_is_as_long_as_it_looks() {
        let d = read(r#"{"paths":[[[0,0,0.2],[0,-1,0.2],[0,-3,0.2]]]}"#).unwrap();
        assert!((d.paths[0].length() - 3.0).abs() < 1e-6 && d.paths[0].bend(0.0, 3.0) < 1e-6);
        assert_eq!(d.paths[0].dir, [0.0, -1.0, 0.0]);
        // a quarter circle of 0.5 m: 0.785 m, one easy right angle
        let p: Vec<String> = (0..=6).map(|i| { let a = i as f64 * 15f64.to_radians(); format!("[{},{},0.3]", 0.5 * a.cos(), 0.5 * a.sin()) }).collect();
        let d = read(&format!(r#"{{"paths":[[{}]]}}"#, p.join(","))).unwrap();
        assert!((d.paths[0].length() - 0.785).abs() < 0.01, "{}", d.paths[0].length());
        let k = d.paths[0].bend(0.0, 0.785);
        assert!((0.18..0.35).contains(&k), "{k}");
        // folded back on itself: dear, but a number
        let d = read(r#"{"paths":[[[0,0,0],[0,1,0],[0,0,0.01]]]}"#).unwrap();
        assert!((0.8..3.0).contains(&d.paths[0].bend(0.0, 9.0)), "{}", d.paths[0].bend(0.0, 9.0));
    }

    #[test]
    fn nonsense_is_named() {
        let p = r#""paths":[[[0,0,0.2],[0,-3,0.2]]]"#;
        for (bad, word) in [
            ("[]".to_string(), "object"),
            ("{}".into(), "paths"),
            (r#"{"paths":[]}"#.into(), "paths"),
            (r#"{"paths":[[[0,0,0]]]}"#.into(), "points"),
            (r#"{"paths":[[[0,0,0],[0,0,0]]]}"#.into(), "points"),
            (r#"{"paths":[[[0,0,0],[0,0]]]}"#.into(), "paths[0][1]"),
            (r#"{"paths":[[[0,0,0],[0,1e99,0]]]}"#.into(), "paths[0][1]"),
            (r#"{"paths":[[[0,0,0],[0,0.1,0]]]}"#.into(), "long"),
            (format!(r#"{{{p},"radius_m":0.5}}"#), "radius_m"),
            (format!(r#"{{{p},"radius_m":"x"}}"#), "radius_m"),
            (format!(r#"{{{p},"material":"wood"}}"#), "material"),
            (format!(r#"{{{p},"boxes":[{{"at":0.5}}]}}"#), "kind"),
            (format!(r#"{{{p},"boxes":[{{"kind":"chambered"}}]}}"#), "at"),
            (format!(r#"{{{p},"boxes":[{{"kind":"chambered","at":0.5,"length_m":-1}}]}}"#), "length_m"),
            (format!(r#"{{{p},"tip":{{"porosity":7}}}}"#), "porosity"),
            (format!(r#"{{{p},"colour":1}}"#), "colour"),
            (format!(r#"{{{p},"valve":1}}"#), "valve"),
            (format!(r#"{{{p},"x":2}}"#), "x = 2"),
            (format!(r#"{{{p},"one":"yes"}}"#), "one"),
        ] {
            let e = read(&bad).err().unwrap_or_else(|| panic!("accepted {bad}"));
            assert!(e.contains(word), "{bad}: {e}");
        }
    }

    #[test]
    fn what_takes_two_pipes() {
        let (l, r) = ("[[-0.3,0,0.2],[-0.3,-2,0.2],[-0.1,-2.2,0.4]]", "[[0.3,0,0.2],[0.3,-2,0.2],[0.1,-2.2,0.4]]");
        let one = read(&format!(r#"{{"paths":[{l}],"x":0.4,"one":true,"valve":true}}"#)).unwrap();
        // ... nor does a valve without a box to lead past
        assert!(one.x.is_none() && !one.one && !one.valve && one.mouths().len() == 1);
        let two = read(&format!(r#"{{"paths":[{l},{r}],"x":0.4}}"#)).unwrap();
        assert!(two.x == Some(0.4) && two.mouths().len() == 2);
        let both = read(&format!(r#"{{"paths":[{l},{r}],"one":true,"tip":{{"radius_m":0.04}}}}"#)).unwrap().mouths();
        let (at, dir, wide) = both[0];
        assert!(both.len() == 1 && at[0].abs() < 1e-9 && (at[1] + 2.2).abs() < 1e-9 && dir[0].abs() < 1e-9 && dir[1] < 0.0, "{both:?}");
        assert!((wide / 0.04).powi(2) - 2.0 < 1e-9);
    }

    #[test]
    fn boxes_find_room() {
        let b = r#"{"at":0.99,"kind":"resonator","length_m":1.5}"#;
        for len in [0.4, 1.0, 5.0] {
            let d = read(&format!(r#"{{"paths":[[[0,0,0],[0,-{len},0]]],"boxes":[{b},{b},{b}]}}"#)).unwrap();
            let p = d.places(0, 0.0, len);
            assert!(p[0].0 > 0.03 && p[2].1 < len - 0.03, "{p:?}");
            assert!(p.windows(2).all(|w| w[1].0 > w[0].1 + 0.03) && p.iter().all(|p| p.1 > p.0), "{p:?}");
        }
    }
}
