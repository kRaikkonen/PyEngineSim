//! The place the car stands in.
//!
//! What comes back from walls, as one thing for every listener: behind the car
//! and at the open bay it is heard as it is, in a closed car through its body
//! (see cabin.rs).  Place 0, the open road, is not here: it is the row of
//! hedges and houses in scene.rs.
//!
//! Nothing but the geometry and the absorption of the walls sets a level.  A
//! hard boundary is a mirror, and the energy that comes back is the count of
//! the mirror images a distance r away, each 1/r^2:
//!   * a street, mirrored in two fronts: one image per width W each way,
//!     2 / (W r^2) per metre of way (the sky keeps the rest);
//!   * a tube, mirrored in its section S: 2 pi / (S r);
//!   * a room of volume V: 4 pi / V;
//! times what the walls leave, exp(-a r).  (Summed up over r the last is the
//! text books' 16 pi / A.)  The images of the first 30 m are played one by one,
//! on their side and in their time; what comes later is dense enough to be a
//! feedback delay network (Jot and Chaigne 1991: 16 lines, a lossless mix, the
//! decay as a filter in each line) whose level and decay follow from the same
//! three laws.

use crate::scene::{air_db, aside_of, dist, one_pole, sources, Along, Ears, Feed, C_AIR, LAYERS};
use crate::shape::Shape;
use crate::View;
use v2_base::rig::P3;
use v2_base::{Body, Bus, Cfg, Rig};

pub const PLACES: usize = 4;
/// What a new voice starts in, and why: Leo's recorded pulls of a 2JZ have 15 dB
/// under the direct sound in 100-200 ms and 17 in 300-450; the open road has
/// nothing at all there, and that is what "dry" is.  A street of closed fronts
/// has it to 0.2 s, and one meets streets more often than tunnels.
pub const DEFAULT: usize = 1;

/// Images nearer than this are played one by one (m of way).
const SINGLE: f64 = 30.0;
/// Where the network's straight (exponential) decay touches the laws above, and
/// where it has their slope: 0.17 and 0.3 s.
const TOUCH: f64 = 60.0;
const SLOPE: f64 = 100.0;
/// the two pitches the decay is worked out at
const LOW: f64 = 250.0;
const HIGH: f64 = 4000.0;

enum Hull {
    /// fronts right and left of the car's middle (m), height
    Street { front: [f64; 2], height: f64 },
    /// walls right and left, ceiling
    Tube { wall: [f64; 2], ceiling: f64 },
    /// ... and the walls ahead and behind
    Room { wall: [f64; 2], ceiling: f64, end: [f64; 2] },
}

struct Walls {
    hull: Hull,
    /// share of the energy a bounce takes, at `LOW` and `HIGH`
    takes: [f64; 2],
}

/// 1. Between closed rows of houses, five floors, 12 m apart (range 9-18): a two
/// lane street in an old town.  Render, brick, glass: 0.06-0.1, and what goes
/// out between the roofs, which the images leave out.  Comes out at T60 1.4 s;
/// measured in such streets at 1 kHz: 1.2-1.5 s (Lee and Kang, 2015).
/// 2. A road tunnel for two lanes, 10 x 6 m, concrete and panels, 0.03-0.06; the
/// road's own 0.05-0.1.  Measured tunnels: 2.5-8.7 s, the longer the emptier
/// (Clem7, Brisbane); here the car carries the listener with it and the first
/// second counts: 2 s.
/// 3. An underground car park, 60 x 40 m and 2.8 m high, a third full: 2.5 s
/// (range 1.5-5 s).
fn walls(place: usize) -> Walls {
    match place {
        1 => Walls { hull: Hull::Street { front: [5.0, 7.0], height: 15.0 }, takes: [0.08, 0.10] },
        2 => Walls { hull: Hull::Tube { wall: [3.5, 6.5], ceiling: 6.0 }, takes: [0.045, 0.07] },
        _ => Walls { hull: Hull::Room { wall: [14.0, 26.0], ceiling: 2.8, end: [24.0, 36.0] }, takes: [0.08, 0.11] },
    }
}

impl Walls {
    /// What the walls take on a metre of way (1/m), index as `takes`.
    fn loss(&self, k: usize) -> f64 {
        let a = -(1.0 - self.takes[k]).ln();
        match &self.hull {
            Hull::Street { front, .. } => a / (front[0] + front[1]),
            // mean free path of rays in a section: pi S / U
            Hull::Tube { wall, ceiling } => {
                let w = wall[0] + wall[1];
                a * 2.0 * (w + ceiling) / (std::f64::consts::PI * w * ceiling)
            }
            // ... and in a room: 4 V / S
            Hull::Room { wall, ceiling, end } => {
                let (w, l, h) = (wall[0] + wall[1], end[0] + end[1], *ceiling);
                a * 2.0 * (w * l + w * h + l * h) / (4.0 * w * l * h)
            }
        }
    }
    /// Energy that returns per metre of way at r, re the source's at 1 m.
    fn density(&self, r: f64) -> f64 {
        let pi = std::f64::consts::PI;
        (-self.loss(0) * r).exp()
            * match &self.hull {
                // the road mirrors the whole row once more: see OVER_ROAD
                Hull::Street { front, .. } => crate::scene::OVER_ROAD.powi(2) * 2.0 / ((front[0] + front[1]) * r * r),
                Hull::Tube { wall, ceiling } => 2.0 * pi / ((wall[0] + wall[1]) * ceiling * r),
                Hull::Room { wall, ceiling, end } => 4.0 * pi / ((wall[0] + wall[1]) * (end[0] + end[1]) * ceiling),
            }
    }
    /// Decay of the energy on a metre of way at `SLOPE`, at a pitch.
    fn decay(&self, k: usize) -> f64 {
        let f = [LOW, HIGH][k];
        let thins = match self.hull {
            Hull::Street { .. } => 2.0,
            Hull::Tube { .. } => 1.0,
            Hull::Room { .. } => 0.0,
        };
        self.loss(k) + thins / SLOPE + air_db(f) * std::f64::consts::LN_10 / 10.0
    }
    fn t60(&self, k: usize) -> f64 {
        6.0 * std::f64::consts::LN_10 / (C_AIR * self.decay(k))
    }

    /// The single images: (way in m, how far to the right it comes from -1..1,
    /// amplitude re 1 m).
    fn images(&self, from: P3, ear: P3) -> Vec<[f64; 3]> {
        let (wall, ceiling, end) = match &self.hull {
            Hull::Street { front, height } => {
                let w = Along { verge: [4.0, 7.0], verge_back: 0.0, front: *front, height: *height, built: 1.0 };
                let v = w.returns((from[1] - ear[1]).abs(), ear[0] - from[0]).1;
                return v.into_iter().map(|[r, s, g]| [r, s, g * crate::scene::OVER_ROAD]).collect();
            }
            Hull::Tube { wall, ceiling } => (wall, *ceiling, None),
            Hull::Room { wall, ceiling, end } => (wall, *ceiling, Some(end)),
        };
        // beams, lamps, pipes and parked cars throw a fifth elsewhere
        let keep = ((1.0 - self.takes[0]) * 0.8).sqrt();
        // mirrored in two parallel walls at lo and hi: (place, bounces)
        let row = |x: f64, lo: f64, hi: f64| -> Vec<(f64, i32)> {
            let w = hi - lo;
            (-12i32..=12)
                .flat_map(|n| [(x + 2.0 * n as f64 * w, 2 * n.abs()), (2.0 * lo - x + 2.0 * n as f64 * w, (2 * n - 1).abs())])
                .collect()
        };
        let xs = row(from[0], -wall[1], wall[0]);
        let zs = row(from[2], 0.0, ceiling);
        let ys = end.map_or(vec![(from[1], 0)], |e| row(from[1], -e[1], e[0]));
        let mut out = Vec::new();
        for (x, i) in &xs {
            for (y, j) in &ys {
                for (z, k) in &zs {
                    // the source itself and its image in the road are the
                    // direct sound's business
                    let own = *i == 0 && *j == 0 && (*z - from[2]).abs().min((*z + from[2]).abs()) < 1e-9;
                    let r = dist([*x, *y, *z], ear);
                    if !own && r < SINGLE {
                        out.push([r, (x - ear[0]) / r, keep.powi(i + j + k) / r.max(1.0)]);
                    }
                }
            }
        }
        out
    }
}

#[derive(Clone, Copy, Debug)]
struct Echo {
    ago: usize,
    g: [f32; 2],
}

const LINES: usize = 16;
/// Lengths (ms): no two share a period; together 0.77 s, which is as many
/// resonances a hertz, more than an ear tells apart while the speed moves.
const MS: [f64; LINES] = [
    27.13, 29.87, 32.41, 35.03, 37.67, 40.19, 42.73, 45.37, 48.11, 50.89, 53.41, 56.27, 59.03, 61.87, 64.79, 67.91,
];
type Quad = [f32; LAYERS];

struct Line {
    buf: Vec<Quad>,
    at: usize,
    /// y += a (x - y), times g
    a: f32,
    g: f32,
    lp: Quad,
    /// how long ago the sound was that enters now, and its sign
    ago: usize,
    sign: f32,
}

struct Room {
    ring: Vec<Quad>,
    at: usize,
    lp: [Quad; 2],
    a: f32,
    near: [Vec<Echo>; 3],
    lines: Vec<Line>,
    enter: f32,
    /// low part of the middle: two ears a head apart hear long waves alike
    low: Quad,
    side: Quad,
    la: f32,
    late: Ears,
}

impl Room {
    fn new(w: &Walls, rig: &Rig, ears: [(P3, f64, f64); 3], sr: f64) -> Room {
        let tail = rig.tips[0].pos;
        let near = [0, 1, 2].map(|v: usize| {
            let (ear, right, width) = ears[v];
            let from = if v == View::Bay as usize { rig.engine_pos } else { tail };
            let first = dist(from, ear).min(3.0);
            let all = w.images(from, ear);
            let whole: f64 = all.iter().map(|e| e[2] * e[2]).sum();
            let mut o: Vec<Echo> = all
                .into_iter()
                .filter(|e| e[0] < SINGLE && e[2] * e[2] > 1e-3 * whole)
                .map(|[r, side, g]| Echo {
                    ago: ((r - first) / C_AIR * sr).round().max(1.0) as usize,
                    g: [-side, side].map(|own| (g * (1.0 + width * right * own)) as f32),
                })
                .collect();
            o.sort_by_key(|e| e.ago);
            o
        });
        let mut rng = v2_base::dsp::Rng::new(0x9_1ACE);
        let (t, t_hi) = (w.t60(0), w.t60(1));
        let start = SINGLE / C_AIR;
        let mut entry = 0.0;
        let mut lines: Vec<Line> = MS
            .iter()
            .enumerate()
            .map(|(i, ms)| {
                let n = (ms * 1e-3 * sr).round() as usize;
                let m = n as f64 / sr;
                // the line's loss at the two pitches, met by gain and one pole
                let want = |t: f64| 10f64.powf(-3.0 * m / t);
                let pole = |fc: f64, f: f64| {
                    let a = one_pole(fc, sr) as f64;
                    let c = (2.0 * std::f64::consts::PI * f / sr).cos();
                    a / (1.0 + (1.0 - a).powi(2) - 2.0 * (1.0 - a) * c).sqrt()
                };
                let (mut lo, mut hi) = (300.0f64, 0.44 * sr);
                for _ in 0..40 {
                    let mid = (lo * hi).sqrt();
                    if pole(mid, HIGH) / pole(mid, LOW) < want(t_hi) / want(t) { lo = mid } else { hi = mid }
                }
                // each line's first answer comes at its own moment of the 40 ms
                // after the last single image
                let out = start + 0.040 * ((i * 7 % LINES) as f64 + rng.uniform()) / LINES as f64;
                entry += (out - m) / LINES as f64;
                Line {
                    buf: vec![[0.0; LAYERS]; n],
                    at: 0,
                    a: one_pole(lo, sr),
                    g: (want(t) / pole(lo, LOW)) as f32,
                    lp: [0.0; LAYERS],
                    ago: ((out - m) * sr).round().max(0.0) as usize,
                    sign: if rng.uniform() < 0.5 { -1.0 } else { 1.0 },
                }
            })
            .collect();
        // Mixed without loss, the energy that went in is spread evenly over all
        // the lines' length, and each of the 16 gives out one sample of it at a
        // time.  That has to be `density` at TOUCH.
        let all: usize = lines.iter().map(|l| l.buf.len()).sum();
        let d = w.density(TOUCH) * (w.decay(0) * (TOUCH - C_AIR * entry)).exp() * C_AIR / sr;
        let enter = ((d * all as f64).sqrt() / LINES as f64) as f32;
        for l in &mut lines {
            l.g *= 0.25; // of the mix (Hadamard, 16)
        }
        let n = near.iter().flatten().map(|e| e.ago).chain(lines.iter().map(|l| l.ago)).max().unwrap_or(1) + 1;
        Room {
            ring: vec![[0.0; LAYERS]; n.next_power_of_two()],
            at: 0,
            lp: [[0.0; LAYERS]; 2],
            // rough walls and 20 m of air: a soft top on the single images
            a: one_pole(7000.0, sr),
            near,
            lines,
            enter,
            low: [0.0; LAYERS],
            side: [0.0; LAYERS],
            la: one_pole(350.0, sr),
            late: [[0.0; 2]; LAYERS],
        }
    }

    /// `x`: what the car gives off to its sides, Pa at 1 m.
    #[inline]
    fn step(&mut self, x: Quad) {
        self.at = self.at.wrapping_add(1);
        let mask = self.ring.len() - 1;
        for l in 0..LAYERS {
            self.lp[0][l] += self.a * (x[l] - self.lp[0][l]);
        }
        self.ring[self.at & mask] = self.lp[0];
        let mut v = [[0.0f32; LAYERS]; LINES];
        let (mut mid, mut side) = ([0.0f32; LAYERS], [0.0f32; LAYERS]);
        for (i, n) in self.lines.iter_mut().enumerate() {
            let y = n.buf[n.at];
            for l in 0..LAYERS {
                n.lp[l] += n.a * (y[l] - n.lp[l]);
                v[i][l] = n.g * n.lp[l];
            }
            let to = if i % 2 == 0 { &mut mid } else { &mut side };
            let s = 4.0 * n.sign;
            for l in 0..LAYERS {
                to[l] += s * v[i][l];
            }
        }
        // Hadamard, in place
        let mut h = LINES / 2;
        while h > 0 {
            for i in (0..LINES).filter(|i| i & h == 0) {
                for l in 0..LAYERS {
                    let (a, b) = (v[i][l], v[i + h][l]);
                    v[i][l] = a + b;
                    v[i + h][l] = a - b;
                }
            }
            h /= 2;
        }
        for (i, n) in self.lines.iter_mut().enumerate() {
            let x = &self.ring[self.at.wrapping_sub(n.ago) & mask];
            let g = self.enter * n.sign;
            for l in 0..LAYERS {
                n.buf[n.at][l] = v[i][l] + g * x[l];
            }
            n.at += 1;
            if n.at == n.buf.len() {
                n.at = 0;
            }
        }
        for l in 0..LAYERS {
            self.low[l] += self.la * (mid[l] - self.low[l]);
            self.side[l] += self.la * (side[l] - self.side[l]);
            let m = mid[l] + 0.414 * self.low[l];
            let s = side[l] - self.side[l];
            self.late[l] = [m + s, m - s];
        }
    }

    #[inline]
    fn hear(&self, v: View) -> Ears {
        let mask = self.ring.len() - 1;
        let mut sum = [[0.0f32; LAYERS]; 2];
        for e in &self.near[v as usize] {
            let x = &self.ring[self.at.wrapping_sub(e.ago) & mask];
            for l in 0..LAYERS {
                sum[0][l] += e.g[0] * x[l];
                sum[1][l] += e.g[1] * x[l];
            }
        }
        std::array::from_fn(|l| [self.late[l][0] + sum[0][l], self.late[l][1] + sum[1][l]])
    }

    fn clear(&mut self) {
        self.ring.fill([0.0; LAYERS]);
        self.lp = [[0.0; LAYERS]; 2];
        for n in &mut self.lines {
            n.buf.fill([0.0; LAYERS]);
            n.lp = [0.0; LAYERS];
        }
        self.low = [0.0; LAYERS];
        self.side = [0.0; LAYERS];
        self.late = [[0.0; 2]; LAYERS];
    }
}

/// What the car gives to its surroundings, with the bonnet shut and open.
struct Sides {
    feed: Vec<(Feed, usize, [Shape; 2], bool)>,
}

impl Sides {
    fn step(&mut self, bus: &Bus, open: f32) -> Quad {
        let mut out = [0.0f32; LAYERS];
        for (f, l, s, lid) in &mut self.feed {
            let x = f.read(bus);
            // both run: a lid that opens does not click
            let y = s[0].run(x);
            out[*l] += if *lid { y + open * (s[1].run(x) - y) } else { y };
        }
        out
    }
    fn clear(&mut self) {
        self.feed.iter_mut().for_each(|f| f.2.iter_mut().for_each(|s| s.clear()));
    }
}

/// The places 1 .. 3, and how much of each (and of the open road) is heard.
pub struct Around {
    sides: Sides,
    rooms: Vec<Room>,
    now: usize,
    /// 0..1 each, on its way to 1 for `now` and 0 for the others
    there: [f32; PLACES],
    step: f32,
}

impl Around {
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Around {
        let feed = sources(cfg, rig)
            .into_iter()
            .map(|(f, _)| {
                let lid = matches!(f, Feed::Block | Feed::HeaderShell | Feed::IntakeShell | Feed::Casing) && rig.body != Body::Aircraft;
                let shape = |open: bool| Shape::fit(aside_of(f, cfg, rig, open), sr);
                (f, f.layer(), [shape(false), shape(true)], lid)
            })
            .collect();
        let ears = crate::VIEWS.map(|v| {
            let p = crate::scene::place(v, rig);
            // in a closed car: what stands at its rear window
            let ear = if v == View::Cabin { rig.driver_ear } else { p.ear };
            (ear, p.look[1].signum(), if v == View::Cabin { 0.25 } else { p.width })
        });
        Around {
            sides: Sides { feed },
            rooms: (1..PLACES).map(|k| Room::new(&walls(k), rig, ears, sr)).collect(),
            now: 0,
            there: [1.0, 0.0, 0.0, 0.0],
            step: (1.0 / (0.15 * sr)) as f32,
        }
    }

    /// To another place within 0.15 s; any number of changes on the way.
    pub fn go(&mut self, place: usize) {
        let place = place.min(PLACES - 1);
        if place == self.now {
            return;
        }
        if self.there[1..].iter().all(|t| *t <= 0.0) {
            self.sides.clear();
        }
        if place > 0 && self.there[place] <= 0.0 {
            self.rooms[place - 1].clear();
        }
        self.now = place;
    }
    /// Start there at once (before anything has sounded).
    pub fn start(&mut self, place: usize) {
        self.go(place);
        self.there = std::array::from_fn(|k| (k == self.now) as u8 as f32);
    }
    pub fn place(&self) -> usize {
        self.now
    }
    /// How much of the open road is heard, 0..1.
    pub fn road(&self) -> f32 {
        ease(self.there[0])
    }
    /// Nothing but the open road.
    #[inline]
    pub fn idle(&self) -> bool {
        self.now == 0 && self.there[0] >= 1.0
    }

    #[inline]
    pub fn step(&mut self, bus: &Bus, open: f32) {
        if self.there[self.now] < 1.0 {
            for (k, t) in self.there.iter_mut().enumerate() {
                let to = if k == self.now { self.step } else { -self.step };
                *t = (*t + to).clamp(0.0, 1.0);
            }
        }
        let x = self.sides.step(bus, open);
        for (r, t) in self.rooms.iter_mut().zip(&self.there[1..]) {
            if *t > 0.0 {
                r.step(x);
            }
        }
    }
    #[inline]
    pub fn hear(&self, v: View) -> Ears {
        let mut out = [[0.0f32; 2]; LAYERS];
        for (r, t) in self.rooms.iter().zip(&self.there[1..]) {
            if *t > 0.0 {
                let g = ease(*t);
                let y = r.hear(v);
                for l in 0..LAYERS {
                    out[l][0] += g * y[l][0];
                    out[l][1] += g * y[l][1];
                }
            }
        }
        out
    }
    pub fn clear(&mut self) {
        self.sides.clear();
        self.rooms.iter_mut().for_each(|r| r.clear());
        self.there = std::array::from_fn(|k| (k == self.now) as u8 as f32);
    }
}

/// Equal power for two places that do not know of each other.
#[inline]
fn ease(t: f32) -> f32 {
    if t >= 1.0 { 1.0 } else { (t * std::f32::consts::FRAC_PI_2).sin() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listener::Listener;
    use crate::scene::{EXHAUST, METAL};
    use v2_base::testkit;

    const SR: f64 = 48_000.0;

    /// A puff of 0.5 ms (to ~2 kHz, as an engine has it) of unit energy.
    fn puff(i: usize) -> f32 {
        if i < 24 { (1.0f32 / 12.0).sqrt() * (std::f32::consts::PI * (i as f32 + 0.5) / 24.0).sin() } else { 0.0 }
    }

    /// Both ears after one click of the exhaust.
    fn click(k: &str, v: View, place: usize, secs: f64) -> Vec<[f32; 2]> {
        let c = Cfg::from_fleet(&testkit::fleet(), k).unwrap();
        let r = Rig::new(&c);
        let mut l = Listener::new(&c, &r, SR);
        l.start_in(place);
        l.set_view(v);
        let mut b = Bus::default();
        for _ in 0..4800 {
            l.step_layers(&b);
        }
        (0..(secs * SR) as usize)
            .map(|i| {
                // at the open bay it is the engine one listens to
                if v == View::Bay {
                    b.metal.block = puff(i);
                    l.step_layers(&b)[METAL]
                } else {
                    b.gas.tip[0] = puff(i);
                    l.step_layers(&b)[EXHAUST]
                }
            })
            .collect()
    }
    fn db(x: &[[f32; 2]], from: f64, to: f64) -> f64 {
        let at = |ms: f64| ((ms * 1e-3 * SR) as usize).min(x.len());
        10.0 * x[at(from)..at(to)].iter().flatten().map(|v| (v * v) as f64).sum::<f64>().max(1e-30).log10()
    }

    #[test]
    fn every_place_answers_in_its_own_time() {
        for v in crate::VIEWS {
            let dry = click("2jzst", v, 0, 0.5);
            let d = db(&dry, 0.0, 20.0);
            println!("{v:?}: ms after the click, dB re its first 20 ms on the open road");
            for p in 0..PLACES {
                let x = click("2jzst", v, p, 2.0);
                let w = [(0.0, 20.0), (20.0, 50.0), (50.0, 100.0), (100.0, 200.0), (200.0, 300.0), (300.0, 450.0), (450.0, 1000.0), (20.0, 2000.0)];
                println!("  {p}: {}", w.map(|(a, b)| format!("{a:.0}-{b:.0} {:5.1}", db(&x, a, b) - d)).join("  "));
                // the direct sound is the same to the sample
                let n = (4e-3 * SR) as usize;
                if p < 3 && v != View::Cabin {
                    assert!(x[..n].iter().zip(&dry[..n]).all(|(a, b)| (a[0] - b[0]).abs() <= 1e-3 * dry[..n].iter().fold(0.0f32, |m, y| m.max(y[0].abs()))), "{v:?} {p}");
                }
                if p > 0 {
                    let late = db(&x, 100.0, 200.0) - d;
                    assert!((-30.0..-3.0).contains(&late), "{v:?} {p}: {late:.1}");
                    // no two ears alike, no side forgotten
                    let (l, r): (f64, f64) = x[2400..].iter().fold((0.0, 0.0), |s, e| (s.0 + (e[0] * e[0]) as f64, s.1 + (e[1] * e[1]) as f64));
                    assert!((10.0 * (l / r).log10()).abs() < 2.5, "{v:?} {p}: {:.1}", 10.0 * (l / r).log10());
                }
            }
        }
    }

    #[test]
    fn the_tail_is_what_the_walls_say() {
        let c = Cfg::from_fleet(&testkit::fleet(), "a3").unwrap();
        let rig = Rig::new(&c);
        for (p, t60) in [(1, 1.2..1.6), (2, 1.5..2.6), (3, 2.0..3.2)] {
            let w = walls(p);
            println!("place {p}: T60 {:.2} s, {:.2} s at 4 kHz", w.t60(0), w.t60(1));
            assert!(t60.contains(&w.t60(0)), "{p}: {}", w.t60(0));
            let ears = crate::VIEWS.map(|_| (rig.driver_ear, 1.0, 0.0));
            let mut r = Room::new(&w, &rig, ears, SR);
            r.near.iter_mut().for_each(|n| n.clear());
            let x: Vec<[f32; 2]> = (0..96_000)
                .map(|i| {
                    r.step([puff(i), 0.0, 0.0, 0.0]);
                    r.hear(View::Chase)[0]
                })
                .collect();
            // level and decay of a click, all pitches: between the two T60s, and
            // the level of the law less the soft top of the walls
            let fall = db(&x, 150.0, 350.0) - db(&x, 550.0, 750.0);
            let t = 60.0 * 0.4 / fall;
            assert!((0.9 * w.t60(1)..1.05 * w.t60(0)).contains(&t), "{p}: {t:.2}");
            let want = 10.0 * (2.0 * w.density(C_AIR * 0.175) * C_AIR * 0.05).log10();
            let got = db(&x, 150.0, 200.0);
            println!("   energy 150-200 ms {got:.1} dB, by the law {want:.1}; falls at T60 {t:.2} s");
            assert!((-2.5..1.5).contains(&(got - want)), "{p}: {got:.1} for {want:.1}");
        }
    }

    #[test]
    fn going_to_and_fro_does_not_click() {
        // two pipes at the corners of the tail, and one in the middle of it
        for car in ["audiv8", "aven"] {
            let c = Cfg::from_fleet(&testkit::fleet(), car).unwrap();
            let r = Rig::new(&c);
            for v in crate::VIEWS {
                let steepest = |place: usize, go: bool| {
                    let mut l = Listener::new(&c, &r, SR);
                    l.set_view(v);
                    l.set_place(place);
                    let mut b = Bus::default();
                    let (mut last, mut calm, mut worst) = ([0.0f32; 2], 0.0f32, 0.0f32);
                    for i in 0..if go { 96_000 } else { 48_000 } {
                        b.gas.tip[0] = (i as f32 * 0.02).sin();
                        if i >= 48_000 && i % 1700 == 0 {
                            l.set_place((i / 1700 * 7) % 4);
                        }
                        let y = l.step(&b);
                        let d = (y[0] - last[0]).abs().max((y[1] - last[1]).abs());
                        if (24_000..48_000).contains(&i) { calm = calm.max(d) } else if i >= 48_000 { worst = worst.max(d) }
                        last = y;
                    }
                    (calm, worst)
                };
                let (calm, worst) = steepest(0, true);
                let loudest = (0..4).map(|p| steepest(p, false).0).fold(0.0, f32::max);
                println!("{car} {v:?}: {worst} for {calm}, in the loudest place {loudest}");
                assert!(worst < 2.5 * loudest, "{car} {v:?}: {worst} for {loudest}");
                // (the one in the middle is far louder in a bay that stands indoors)
                assert!(car == "aven" || worst < 3.0 * calm, "{car} {v:?}: {worst} for {calm}");
            }
        }
        let c = Cfg::from_fleet(&testkit::fleet(), "aven").unwrap();
        let r = Rig::new(&c);
        // and the road is the road again
        let mut a = Listener::new(&c, &r, SR);
        let mut l = Listener::new(&c, &r, SR);
        let mut b = Bus::default();
        for i in 0..120_000 {
            b.gas.tip[0] = (i as f32 * 0.02).sin();
            match i {
                10_000 => l.set_place(2),
                30_000 => l.set_place(0),
                _ => {}
            }
            let (x, y) = (a.step(&b), l.step(&b));
            assert!(i < 60_000 || (x[0] - y[0]).abs() < 1e-5, "{i}: {} {}", x[0], y[0]);
        }
    }
}
