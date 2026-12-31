//! The engine bay as a space: a box, for a good part filled by the engine,
//! with walls that soak up sound and a handful of holes it leaves by.
//!
//!   source -> field in the bay -> each hole -> round the car -> ear
//!
//! Above ~260 Hz the field is a diffuse one: eight lossy delay lines as long as
//! the ways across the bay, coupled without loss, so that what goes in is what
//! the walls take plus what the holes let out, W_hole = W S_hole / A (Sabine).
//! Below that the lowest modes of the box one by one, the first of them the air
//! in the bay on the air in the holes.  What a source sends straight at a hole
//! gets there first and by the geometry alone.  Outside nothing is scaled to fit
//! (in the cabin the level is the one `isolation` was set with): the
//! insertion loss comes from areas, and lands where it is published (2-5 dB(A)
//! for a bare bay, 8-12 dB above 1 kHz lined).  That a shut bay is heard only
//! through its openings: D'Amico et al., "Engine encapsulation", ISMA 2016.
//!
//! The bay is linear, so each layer that has a source in it runs by itself.

use crate::scene::{air_db, dist, one_pole, screen, Ears, Feed, C_AIR, LAYERS};
use crate::shape::{Cx, Shape};
use crate::View;
use std::f64::consts::PI;
use v2_base::dsp::Biquad;
use v2_base::rig::P3;
use v2_base::{Body, Bus, Cfg, Rig};

const LINES: usize = 8;

/// How a hole's sound gets to somebody behind the car.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// out in front or at the side and round the flank
    Flank,
    /// out on top and over the roof or the tail
    Over,
    /// between floor and road
    Under,
    /// facing the rear, in sight
    Sight,
}

#[derive(Clone, Copy, Debug)]
struct Hole {
    at: P3,
    out: P3,
    /// free area, m^2
    area: f64,
    way: Way,
    /// pressure that gets through at high frequency (a radiator, a felt liner)
    top: f64,
    /// sheet metal beside it that lets sound through by the mass law, m^2
    sheet: f64,
}

/// The bay of one car.
#[derive(Clone, Debug)]
pub struct Space {
    /// low corner and size, m
    low: P3,
    size: P3,
    /// air in it, m^3
    air: f64,
    /// absorbing area without the holes, m^2, below ~300 Hz and above ~2 kHz
    soak: [f64; 2],
    holes: Vec<Hole>,
}

/// kg per m^3 of an engine's outline with its belts and manifolds (a 150 kg
/// four stands in 0.5 x 0.6 x 0.65 m; range 600-1000)
const ENGINE_BULK: f64 = 750.0;

impl Space {
    /// None where there is no bay (an aero engine's cowling is taken care of in
    /// `scene`; a single-seater's cover sits on the engine like a skin, with no
    /// room between them worth the name).
    pub fn new(cfg: &Cfg, rig: &Rig) -> Option<Space> {
        if rig.body != Body::Car {
            return None;
        }
        let e = rig.engine_pos;
        let ends = rig.axial.iter().fold((0.0f64, 0.0f64), |a, x| (a.0.min(*x), a.1.max(*x)));
        // crank ends, pulleys, bell housing: +0.2 m.  Past 0.62 m it does not
        // go in across the car
        let long = ends.1 - ends.0 + cfg.cylinders[0].bore + 0.2;
        let hole = |at: P3, out: P3, area: f64, way: Way, top: f64, sheet: f64| Hole { at, out, area, way, top, sheet };
        let (down, up): (P3, P3) = ([0.0, 0.0, -1.0], [0.0, 0.0, 1.0]);
        // areas: estimates from the sizes of the parts, range half to twice
        let (size, mid_y, holes): (P3, f64, Vec<Hole>) = match cfg.engine_layout.as_str() {
            "mid" => {
                let s = [1.30, long.max(0.60) + 0.40, 0.68];
                let y = e[1];
                let tail = y - s[1] / 2.0;
                (s, y, vec![
                    // slats or mesh in the cover, 0.8 x 0.7 m, a fifth open
                    hole([0.0, y - 0.25, 0.98], up, 0.11, Way::Over, 0.6, 0.8),
                    // the mesh between the lamps, half hidden by the gearbox
                    hole([0.0, -2.12, 0.62], [0.0, -1.0, 0.0], 0.10, Way::Sight, 0.25, 0.0),
                    // side scoops through their coolers, and the arches
                    hole([-0.88, y - 0.1, 0.60], [-1.0, 0.0, 0.0], 0.06, Way::Flank, 0.6, 0.0),
                    hole([0.88, y - 0.1, 0.60], [1.0, 0.0, 0.0], 0.06, Way::Flank, 0.6, 0.0),
                    hole([0.1, y + 0.1, 0.18], down, 0.05, Way::Under, 0.85, 0.0),
                    hole([-0.1, tail - 0.2, 0.22], down, 0.14, Way::Under, 0.85, 0.0),
                ])
            }
            "rear" => {
                let s = [1.35, 0.95, 0.62];
                (s, e[1], vec![
                    // the grille in the lid
                    hole([0.0, -1.90, 0.92], up, 0.14, Way::Over, 0.6, 0.5),
                    hole([0.0, -2.20, 0.32], [0.0, -1.0, 0.0], 0.08, Way::Sight, 0.25, 0.0),
                    hole([-0.80, -1.30, 0.40], [-1.0, 0.0, 0.0], 0.06, Way::Flank, 0.6, 0.0),
                    hole([0.80, -1.30, 0.40], [1.0, 0.0, 0.0], 0.06, Way::Flank, 0.6, 0.0),
                    hole([0.1, -1.45, 0.20], down, 0.16, Way::Under, 0.7, 0.0),
                    hole([-0.1, -1.90, 0.20], down, 0.16, Way::Under, 0.7, 0.0),
                ])
            }
            _ => {
                let s = [1.45, if long > 0.62 { long + 0.40 } else { 0.95 }, 0.66];
                // the firewall stands where it stands
                let wall = 0.90;
                let y = wall + s[1] / 2.0;
                (s, y, vec![
                    // the grille, through radiator and fan
                    hole([0.0, (wall + s[1] + 0.15).max(2.15), 0.50], [0.0, 1.0, 0.0], 0.14, Way::Flank, 0.6, 0.0),
                    // round the drive shafts and past the arch liners
                    hole([-0.80, 1.35, 0.40], [-1.0, 0.0, 0.0], 0.07, Way::Flank, 0.6, 0.0),
                    hole([0.80, 1.35, 0.40], [1.0, 0.0, 0.0], 0.07, Way::Flank, 0.6, 0.0),
                    // what the undertray leaves open (the longer the bay, the
                    // more), and the tunnel
                    hole([0.1, y + 0.1, 0.18], down, 0.25 * s[1], Way::Under, 0.85, 0.0),
                    hole([-0.1, wall - 0.1, 0.20], [0.0, -0.7, -0.7], 0.18, Way::Under, 0.85, 0.0),
                    // 4.2 m of 7 mm gaps round the bonnet, mostly at the cowl
                    hole([0.0, wall + 0.1, 0.93], up, 0.03, Way::Over, 0.8, 1.4),
                ])
            }
        };
        let full = size[0] * size[1] * size[2];
        // gearbox end, battery, coolers, airbox, manifolds, hoses: 0.18 m^3
        // (estimate, 0.1-0.25)
        let engine = rig.engine_mass / ENGINE_BULK;
        let air = (full - engine - 0.18).max(0.4 * full);
        let open: f64 = holes.iter().map(|h| h.area).sum();
        let walls = 2.0 * (size[0] * size[1] + size[1] * size[2] + size[0] * size[2]) - open;
        let skin = walls + 5.0 * engine.powf(2.0 / 3.0);
        // bare steel, plastic boxes, hoses: 0.15 low; 0.3 up there.  A lined
        // bonnet and firewall pad (0.8 above 1 kHz on a third of the walls)
        // lift that to ~0.55 (estimate, 0.35-0.6)
        let race = cfg.straight_cut && !cfg.has_cat;
        let soak = [0.15 * skin, if race { 0.3 } else { 0.55 } * skin];
        Some(Space { low: [-size[0] / 2.0, mid_y - size[1] / 2.0, 0.20], size, air, soak, holes })
    }

    /// Is this source inside?  The intake mouth and the blow-off valve are not:
    /// a mouth behind the grille would gain the bay's modes round 300-400 Hz,
    /// just where an intake howls (measured: +10 dB on one car at one speed).
    /// Nor is a turbo's or blower's casing: a single clean tone gliding through
    /// the field's dips and humps goes up and down by 15 dB with the speed,
    /// which is true of a real bay and still sounds like a fault.
    pub fn holds(&self, f: Feed) -> bool {
        matches!(f, Feed::Block | Feed::Face(_) | Feed::Shake | Feed::HeaderShell | Feed::IntakeShell)
    }
    fn open(&self) -> f64 {
        self.holes.iter().map(|h| h.area).sum()
    }
    /// Sabine area at f, holes included (they swallow all that hits them).
    fn sabine(&self, f: f64) -> f64 {
        let x = (f / 900.0).powi(2);
        self.open() + (self.soak[0] + self.soak[1] * x) / (1.0 + x)
    }
    /// Seconds for 60 dB.
    pub fn t60(&self, f: f64) -> f64 {
        0.161 * self.air / self.sabine(f)
    }
    /// 0..1 along each edge.
    fn inside(&self, p: P3) -> P3 {
        std::array::from_fn(|i| ((p[i] - self.low[i]) / self.size[i]).clamp(0.0, 1.0))
    }
    /// The ways across, m: edges, face diagonals, the long diagonal, and once
    /// round between engine and wall.
    fn ways(&self) -> [f64; LINES] {
        let [w, l, h] = self.size;
        [w, l, h, w.hypot(l), w.hypot(h), l.hypot(h), (w * w + l * l + h * h).sqrt(), 0.5 * (w + l)]
            // the engine stands in the way: a path ends on it as often as on
            // the far wall
            .map(|x| 0.72 * x)
    }
}

/// One mode of the box: a low-pass of second order.
struct Mode {
    a: [f32; 3],
    /// half waves along each edge, and the pressure it is worth
    n: P3,
    gain: f64,
    from: Vec<f32>,
    to: Vec<f32>,
    /// rad/s, and its loss of energy per second
    w: f64,
    lost: f64,
}

/// Where the field is heard from.
struct Mouth {
    /// what each line, each mode adds
    line: [f32; LINES],
    /// straight from each source: samples ago, amplitude
    straight: Vec<(usize, f32)>,
    /// what the way out does to the colour
    tone: Shape,
    /// straight and off the road: samples ago, at each ear.  Whole samples:
    /// nothing here moves, and a hole is wider than the 7 mm of one
    ear: [[(usize, f32); 2]; 2],
    /// to the houses at the sides
    aside: f32,
}

/// What the bay is made of, before it is laid out for speed.
struct Plan {
    feeds: Vec<(Feed, usize)>,
    /// each source into the lines
    inject: Vec<[f32; LINES]>,
    len: [usize; LINES],
    /// pressure kept per pass, low and high
    keep: [[f32; 2]; LINES],
    modes: Vec<Mode>,
    mouths: Vec<Mouth>,
    /// reflected by the raised bonnet: per source and ear
    lid: Vec<[(usize, f32); 2]>,
    /// samples the sources are remembered
    past: usize,
}

type Eight = [f32; 8];
/// most ways out, modes and sources one bay has
const MOUTHS: usize = 8;
const MODES: usize = 16;
/// (what shakes as a whole, five sides, headers, manifold)
const HELD: usize = 8;

#[inline(always)]
fn put<const N: usize>(to: &mut [f32; N], g: f32, x: &[f32; N]) {
    for i in 0..N {
        to[i] += g * x[i];
    }
}

/// What one layer has going on in the bay.
struct Lane {
    layer: usize,
    /// sources of this layer: what to read, its number, its highs, its past
    from: Vec<(Feed, usize, Biquad, Vec<f32>)>,
    mode: [[f32; MODES]; 2],
    line: Vec<Eight>,
    lp: Eight,
    z: [Eight; 4],
    dull: Eight,
    /// what leaves each mouth, and what the road will send back of it
    out: Vec<[Eight; 2]>,
}

/// Coefficients side by side (lines, modes, mouths), one `Lane` per layer that
/// has a source in the bay.
pub struct Bay {
    lanes: Vec<Lane>,
    /// modes: state variable form, good in single precision at 30 Hz and 96 kHz
    a: [[f32; MODES]; 3],
    n_modes: usize,
    into_mode: [[f32; MODES]; HELD],
    mode_to: [Eight; MODES],
    inject: [Eight; HELD],
    len: [usize; LINES],
    high: Eight,
    more_low: Eight,
    lp_a: f32,
    line_to: [Eight; LINES],
    n_mouths: usize,
    straight: [[(usize, f32); MOUTHS]; HELD],
    has_straight: bool,
    /// four shelves
    b0: [Eight; 4],
    b1: [Eight; 4],
    a1: [Eight; 4],
    /// straight and off the road, each ear, each mouth
    ear: [[[(usize, f32); MOUTHS]; 2]; 2],
    aside: Eight,
    dull_a: f32,
    lid: Vec<[(usize, f32); 2]>,
    at: usize,
}

/// Signs of a Hadamard matrix of order eight.
fn sign(i: usize, k: usize) -> f64 {
    if (i & k).count_ones() % 2 == 0 {
        1.0
    } else {
        -1.0
    }
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}
/// Samples a way of d metres takes, with the two every path of `scene` has.
fn whole(d: f64, sr: f64) -> usize {
    ((d / C_AIR * sr).max(0.0) + 2.0).round() as usize
}
/// A hole's plug of air: its depth and both its end corrections, m.
fn plug(area: f64) -> f64 {
    0.05 + 1.7 * (area / PI).sqrt()
}
/// Pressure of the mode with n half waves along each edge.
fn shape(n: P3, at: P3) -> f64 {
    (0..3).map(|i| (PI * n[i] * at[i]).cos()).product()
}
/// Sources and holes are as large as the way between them: not nearer than this.
fn reach(a: P3, b: P3) -> f64 {
    dist(a, b).max(0.25)
}
/// How squarely a source looks at a hole.
fn facing(from: P3, h: &Hole) -> f64 {
    let d = dist(from, h.at).max(0.05);
    ((0..3).map(|i| (h.at[i] - from[i]) / d * h.out[i]).sum::<f64>()).max(0.25)
}

/// The ear of a place, as `scene` and `cabin` define theirs.
pub struct Hears<'a> {
    pub ears: [P3; 2],
    pub mid: P3,
    pub right: P3,
    pub width: f64,
    pub near: f64,
    /// the way (m) whose arrival is time zero
    pub first: f64,
    /// round the body's upper edge
    pub edge: P3,
    pub sources: &'a [(Feed, P3)],
}

/// Below this the modes speak, above it the diffuse field.  Some ten modes lie
/// under it; a box of 0.5 m^3 with 45 ms of ring turns diffuse at
/// 2000 sqrt(T/V) = 600 Hz, the holes blur it earlier.
const SPLIT: f64 = 260.0;
/// What is left of a sound that goes under the car to its tail: all of it while
/// the wave is long against the slit's 0.2 m, then less and less, for the slit is
/// rough, partly lined and open at the sides (estimates, 0.5-1 and 800-2000 Hz).
const UNDER: f64 = 1.0;
const UNDER_HZ: f64 = 1700.0;
/// How much of a source's low sound is air pushed out and not only pushed to
/// and fro: at 100 Hz an engine shakes more than it breathes, and shaking does
/// not fill a box (estimate, 0.3-1).
const BREATH: f64 = 0.6;
/// Pressure left of a straight way through hoses and brackets (estimate, 0.5-0.9).
const THROUGH: f64 = 0.7;

impl Bay {
    /// Behind the car (`View::Chase`) or over the open bay (`View::Bay`).
    pub fn outside(s: &Space, view: View, h: &Hears, sr: f64) -> Bay {
        let mut s = s.clone();
        let open = view == View::Bay;
        if open {
            // the bonnet is up: its opening joins the holes, and is the only
            // one near the ear.  In three parts, because it is as wide as the
            // way to the ear is long
            let top = s.low[2] + s.size[2];
            let y = s.low[1] + s.size[1] / 2.0;
            let (w, a) = (s.size[0], 0.85 * s.size[0] * s.size[1] / 3.0);
            for k in [-1.0, 0.0, 1.0] {
                s.holes.push(Hole { at: [k * w / 3.0, y, top], out: [0.0, 0.0, 1.0], area: a, way: Way::Sight, top: 1.0, sheet: 0.0 });
            }
        }
        let heard: Vec<Hole> = if open { s.holes[s.holes.len() - 3..].to_vec() } else { s.holes.clone() };
        let mut b = Plan::of(&s, h.sources, sr);
        for (k, o) in heard.iter().enumerate() {
            let r = dist(o.at, h.mid);
            let around = |edge: P3| (dist(o.at, edge) + dist(edge, h.mid) - r).max(0.0);
            let mag = |f: f64| {
                let x = (f / 900.0).powi(2);
                let mut g = 10f64.powf(-air_db(f) * r / 20.0) * ((1.0 + o.top * o.top * x) / (1.0 + x)).sqrt();
                // the sheet beside the gap: a mass of 5.5 kg/m^2 (0.7 mm steel,
                // inner frame), stiffness-held below 90 Hz.  Its own modes lie
                // some 1.5 Hz apart (n = sqrt(12) S / 2 c h) and overlap
                // several times, so there is no single one to name
                let tau = 10f64.powf(-(20.0 * (f.max(90.0) * 5.5).log10() - 47.0) / 10.0);
                g *= ((o.area + o.sheet * tau) / o.area).sqrt();
                if open {
                    return g;
                }
                // a diffuse field leaves a wide hole by the cosine law; a small
                // one sends it everywhere
                let cos = (0..3).map(|i| (h.mid[i] - o.at[i]) / r * o.out[i]).sum::<f64>().max(0.1);
                let ka2 = (2.0 * PI * f / C_AIR).powi(2) * o.area / PI;
                let lambert = ((1.0 + 2.0 * cos * ka2) / (1.0 + ka2)).sqrt();
                g * match o.way {
                    Way::Sight => lambert,
                    Way::Over => lambert * screen(f, around(h.edge)),
                    // to the rear corner of its side, then in behind the car
                    Way::Flank => {
                        let corner = |x: f64| -> P3 { [x * 0.92, -2.2, 0.6] };
                        let own = if o.at[0] < 0.0 { -1.0 } else { 1.0 };
                        let front = o.out[1] > 0.5;
                        let nose: P3 = [0.92 * own, o.at[1], o.at[2]];
                        let way = if front {
                            dist(o.at, nose) + dist(nose, corner(own)) + dist(corner(own), h.mid) - r
                        } else {
                            around(corner(own))
                        };
                        screen(f, way)
                    }
                    // a hole that faces the road gives all it has to the slit
                    // under the car
                    Way::Under => UNDER / (1.0 + (f / UNDER_HZ).powi(2)).sqrt(),
                }
            };
            let tap = |q: P3, i: usize, g: f64| {
                let d = dist(q, h.ears[i]);
                let side = ((q[0] - h.mid[0]) * h.right[0] + (q[1] - h.mid[1]) * h.right[1]) / dist(q, h.mid);
                let own = if i == 0 { -side } else { side };
                (whole(d - h.first, sr), (g * (1.0 + h.width * own) / d.max(h.near)) as f32)
            };
            let image = [o.at[0], o.at[1], -o.at[2]];
            // over the open bay the road is behind the engine: no image
            let road = if open { 0.0 } else { 0.95 };
            let ear = [[0, 1].map(|i| tap(o.at, i, 1.0)), [0, 1].map(|i| tap(image, i, road))];
            // baffled by the body: half space
            let g_line = (s.sabine(1500.0) * 2.0 * PI).recip();
            let mut m = b.mouth(&s, h.sources, k, o, g_line * o.area * 4.0 * PI, o.area / (2.0 * PI), sr);
            m.tone = Shape::fit(mag, sr);
            m.ear = ear;
            m.aside = match o.way {
                Way::Flank if o.out[0] != 0.0 => 0.75,
                _ => 0.6,
            };
            // each mode pushes the plug of air in the hole
            for q in &mut b.modes {
                q.to.push((q.gain * shape(q.n, s.inside(o.at)) * o.area / plug(o.area)) as f32);
            }
            b.mouths.push(m);
        }
        if open {
            // the straight way is the scene's own, and the lowest modes are
            // gone with the lid (a trough as wide as it is deep does not hold them)
            b.mouths.iter_mut().for_each(|m| m.straight.iter_mut().for_each(|w| w.1 = 0.0));
            b.modes.clear();
            // the raised bonnet: hinged at the cowl, some 60 degrees up, felt on
            // its inside (0.4 of the pressure, range 0.3-0.8); a mirror
            let hinge = [0.0, if s.low[1] > 0.0 { s.low[1] } else { s.low[1] + s.size[1] }, s.low[2] + s.size[2]];
            let away = if s.low[1] > 0.0 { 1.0 } else { -1.0 };
            let (c, d) = (60f64.to_radians().cos(), 60f64.to_radians().sin());
            // its normal, towards the engine
            let n: P3 = [0.0, away * d, -c];
            for (_, p) in h.sources.iter().filter(|(f, _)| s.holds(*f)) {
                let t = 2.0 * ((p[1] - hinge[1]) * n[1] + (p[2] - hinge[2]) * n[2]);
                let q = [p[0], p[1] - t * n[1], p[2] - t * n[2]];
                b.lid.push([0, 1].map(|i| {
                    let d = dist(q, h.ears[i]);
                    (whole(d - h.first, sr), (0.4 / d.max(h.near)) as f32)
                }));
            }
        }
        Bay::pack(b, sr)
    }

    /// Inside, at the bulkhead between bay and cabin: pressure left and right of
    /// its middle.  `level`: pressure there per pressure at 1 m, all told.
    pub fn bulkhead(s: &Space, sources: &[(Feed, P3)], wall: P3, level: f64, through: Shape, sr: f64) -> Bay {
        let mut b = Plan::of(s, sources, sr);
        // diffuse pressure 16 pi / A, and the straight way
        let far = 16.0 * PI / s.sabine(700.0);
        let near = (THROUGH / dist(sources.iter().find(|(f, _)| s.holds(*f)).map_or(wall, |q| q.1), wall).max(0.5)).powi(2);
        let fit = level / (far + near).sqrt();
        for (k, x) in [-0.35, 0.35].into_iter().enumerate() {
            let at = [wall[0] + x, wall[1], wall[2]];
            let o = Hole { at, out: [0.0; 3], area: 0.0, way: Way::Sight, top: 1.0, sheet: 0.0 };
            let mut m = b.mouth(s, sources, k, &o, far * fit * fit, fit * fit, sr);
            m.tone = through;
            for q in &mut b.modes {
                q.to.push((4.0 * PI * q.gain * shape(q.n, s.inside(at))) as f32);
            }
            b.mouths.push(m);
        }
        // `level` holds for the low end as well: the mean over the sources and
        // over 50-250 Hz, both halves in step
        let (mut sum, mut n) = (0.0, 0.0);
        for i in 0..24 {
            let w = 2.0 * PI * 50.0 * 5f64.powf(i as f64 / 23.0);
            for j in 0..b.feeds.len() {
                let p = b.modes.iter().fold(Cx(0.0, 0.0), |p, q| {
                    let h = Cx(q.w * q.w, 0.0).div(Cx(q.w * q.w - w * w, q.lost * w));
                    p.add(h.scale(q.from[j] as f64 * (q.to[0] + q.to[1]) as f64))
                });
                sum += 0.5 * p.abs().powi(2);
                n += 1.0;
            }
        }
        let g = (level / (sum / n).sqrt()) as f32;
        b.modes.iter_mut().flat_map(|q| &mut q.to).for_each(|x| *x *= g);
        Bay::pack(b, sr)
    }
}

impl Plan {
    /// The lines and modes, not yet heard from anywhere.
    fn of(s: &Space, sources: &[(Feed, P3)], sr: f64) -> Plan {
        let held: Vec<(Feed, P3)> = sources.iter().copied().filter(|(f, _)| s.holds(*f)).collect();
        let mut taken: Vec<usize> = Vec::new();
        let len = s.ways().map(|w| {
            let mut n = (w / C_AIR * sr).round().max(8.0) as usize;
            // no two lines with a common step
            while taken.iter().any(|t| gcd(*t, n) > 1) {
                n += 1;
            }
            taken.push(n);
            n
        });
        // energy lost in one pass: exp(-c A t / 4 V)
        let keep = len.map(|n| {
            let g = |f: f64| (-C_AIR * s.sabine(f) * n as f64 / sr / (8.0 * s.air)).exp();
            [g(20.0) as f32, g(20_000.0) as f32]
        });
        let inject = held
            .iter()
            .enumerate()
            .map(|(j, (_, p))| {
                let gone: f64 = s.holes.iter().map(|h| h.area * facing(*p, h) * THROUGH.powi(2) / (4.0 * PI * reach(*p, h.at).powi(2))).sum();
                let g = ((1.0 - gone).max(0.2) / LINES as f64).sqrt();
                std::array::from_fn(|i| (g * sign(i, [1, 3, 5, 7, 2, 4, 6, 0][j % 8])) as f32)
            })
            .collect();
        // modes of the empty box; the engine makes every way longer
        // (1 / sqrt(1 + share it fills))
        let fill = 1.0 - s.air / s.size.iter().product::<f64>();
        let slow = 1.0 / (1.0 + fill).sqrt();
        let mut modes = Vec::new();
        for a in 0..4usize {
            for b in 0..3usize {
                for c in 0..3usize {
                    let n = [a as f64, b as f64, c as f64];
                    let k2: f64 = (0..3).map(|i| (PI * n[i] / s.size[i]).powi(2)).sum();
                    let norm: f64 = n.iter().map(|x| if *x > 0.0 { 0.5 } else { 1.0 }).product();
                    let m = C_AIR * C_AIR / (s.air * norm);
                    // the plugs of air in the holes: a spring back, and what
                    // they send away together (over a road: half space)
                    let (mut stiff, mut push) = (0.0, 0.0);
                    for h in &s.holes {
                        let p = shape(n, s.inside(h.at)) * h.area / plug(h.area);
                        stiff += m * p * shape(n, s.inside(h.at));
                        push += p;
                    }
                    let w = (k2 * (C_AIR * slow).powi(2) + stiff).sqrt();
                    if w > 2.0 * PI * 1.25 * SPLIT {
                        continue;
                    }
                    // long waves leave through all holes in step; shorter ones
                    // through each as if it were an open window
                    let ka2 = (w / C_AIR).powi(2) * s.open() / s.holes.len() as f64 / PI;
                    let window = C_AIR * s.open() * ka2 / (1.0 + ka2) / (4.0 * s.air);
                    let lost = C_AIR * s.soak[0] / (4.0 * s.air) + (m / C_AIR * push * push / (2.0 * PI)).max(window);
                    let (g, q) = ((w / (2.0 * sr)).tan(), lost / w);
                    let a1 = 1.0 / (1.0 + g * (g + q));
                    modes.push(Mode {
                        a: [a1 as f32, (g * a1) as f32, (g * g * a1) as f32],
                        from: held.iter().map(|(_, p)| shape(n, s.inside(*p)) as f32).collect(),
                        n,
                        gain: m / (w * w) * if a + b + c == 0 { BREATH } else { 1.0 },
                        to: Vec::new(),
                        w,
                        lost,
                    });
                }
            }
        }
        // a very long bay has more than are kept: the highest go, where the
        // diffuse field has already taken over
        modes.sort_by(|a, b| a.w.total_cmp(&b.w));
        modes.truncate(MODES);
        let far = held.iter().flat_map(|(_, p)| s.holes.iter().map(|h| reach(*p, h.at))).fold(3.0, f64::max) + 8.0;
        let ring = ((far / C_AIR * sr) as usize + 8).next_power_of_two();
        Plan { feeds: held.iter().map(|(f, _)| (*f, f.layer())).collect(), inject, len, keep, modes, mouths: Vec::new(), lid: Vec::new(), past: ring }
    }

    /// `far`: energy per unit of what the lines hold; `near`: the same of a
    /// straight way at 1 m.
    fn mouth(&self, s: &Space, sources: &[(Feed, P3)], k: usize, o: &Hole, far: f64, near: f64, sr: f64) -> Mouth {
        // of a line's output y, y^2 (1 - g^2) is lost on its next pass; the
        // holes take their share of that
        let rows = [3usize, 5, 6, 1, 7, 2, 4, 0];
        let line = std::array::from_fn(|i| {
            let g = (-C_AIR * s.sabine(1500.0) * self.len[i] as f64 / sr / (8.0 * s.air)).exp();
            let g0 = (1.0 - g * g) * far;
            (g0.sqrt() * sign(i, rows[k % 8])) as f32
        });
        let straight = sources
            .iter()
            .filter(|(f, _)| s.holds(*f))
            .map(|(_, p)| {
                let d = reach(*p, o.at);
                let face = if o.out == [0.0; 3] { 1.0 } else { facing(*p, o) };
                ((d / C_AIR * sr).round() as usize, (THROUGH * (near * face).sqrt() / d) as f32)
            })
            .collect();
        let zero = [[(0, 0.0); 2]; 2];
        Mouth { line, straight, tone: Shape::fit(|_| 1.0, sr), ear: zero, aside: 0.0 }
    }
}

impl Bay {
    fn pack(p: Plan, sr: f64) -> Bay {
        assert!(p.modes.len() <= MODES && p.mouths.len() <= MOUTHS && p.feeds.len() <= HELD);
        let mut layers: Vec<usize> = p.feeds.iter().map(|f| f.1).collect();
        layers.sort();
        layers.dedup();
        let line = p.len.iter().max().unwrap().next_power_of_two();
        let ear = p.mouths.iter().flat_map(|m| m.ear.iter().flatten()).map(|t| t.0).max().unwrap_or(0) + 1;
        let lanes = layers
            .into_iter()
            .map(|layer| Lane {
                layer,
                from: p
                    .feeds
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.1 == layer)
                    .map(|(j, f)| (f.0, j, Biquad::highpass(SPLIT, 0.707, sr), vec![0.0; p.past]))
                    .collect(),
                mode: [[0.0; MODES]; 2],
                line: vec![[0.0; 8]; line],
                lp: [0.0; 8],
                z: [[0.0; 8]; 4],
                dull: [0.0; 8],
                out: vec![[[0.0; 8]; 2]; ear.next_power_of_two()],
            })
            .collect();
        let mode = |i: usize| p.modes.get(i);
        let mouth = |k: usize| p.mouths.get(k);
        Bay {
            lanes,
            a: std::array::from_fn(|c| std::array::from_fn(|i| mode(i).map_or(0.0, |m| m.a[c]))),
            n_modes: p.modes.len(),
            into_mode: std::array::from_fn(|j| std::array::from_fn(|i| mode(i).and_then(|m| m.from.get(j)).copied().unwrap_or(0.0))),
            mode_to: std::array::from_fn(|i| std::array::from_fn(|k| mode(i).and_then(|m| m.to.get(k)).copied().unwrap_or(0.0))),
            inject: std::array::from_fn(|j| p.inject.get(j).copied().unwrap_or([0.0; 8])),
            len: p.len,
            high: p.keep.map(|k| k[1]),
            more_low: p.keep.map(|k| k[0] - k[1]),
            lp_a: one_pole(900.0, sr),
            line_to: std::array::from_fn(|i| std::array::from_fn(|k| mouth(k).map_or(0.0, |m| m.line[i]))),
            n_mouths: p.mouths.len(),
            straight: std::array::from_fn(|j| std::array::from_fn(|k| mouth(k).and_then(|m| m.straight.get(j)).copied().unwrap_or((0, 0.0)))),
            has_straight: p.mouths.iter().any(|m| m.straight.iter().any(|w| w.1 != 0.0)),
            b0: std::array::from_fn(|s| std::array::from_fn(|k| mouth(k).map_or(0.0, |m| m.tone.b0[s]))),
            b1: std::array::from_fn(|s| std::array::from_fn(|k| mouth(k).map_or(0.0, |m| m.tone.b1[s]))),
            a1: std::array::from_fn(|s| std::array::from_fn(|k| mouth(k).map_or(0.0, |m| m.tone.a1[s]))),
            ear: std::array::from_fn(|w| std::array::from_fn(|e| std::array::from_fn(|k| mouth(k).map_or((0, 0.0), |m| m.ear[w][e])))),
            aside: std::array::from_fn(|k| mouth(k).map_or(0.0, |m| m.aside)),
            dull_a: one_pole(900.0, sr),
            lid: p.lid,
            at: 0,
        }
    }

    /// The field, one sample on; every mouth's signal per layer (Pa at 1 m from
    /// a hole; at a bulkhead, Pa there).
    #[inline]
    fn turn(&mut self, bus: &Bus, mut each: impl FnMut(&Bay, &mut Lane, Eight)) {
        self.at = self.at.wrapping_add(1);
        let at = self.at;
        let mut lanes = std::mem::take(&mut self.lanes);
        for n in &mut lanes {
            let mut o = [0.0f32; 8];
            let mut u = [0.0f32; 8];
            let mut x = [0.0f32; MODES];
            for (f, j, hp, past) in &mut n.from {
                let v = f.read(bus);
                put(&mut x, v, &self.into_mode[*j]);
                let v = hp.run(v);
                let mask = past.len() - 1;
                past[at & mask] = v;
                put(&mut u, v, &self.inject[*j]);
                if self.has_straight {
                    for k in 0..self.n_mouths {
                        let (ago, g) = self.straight[*j][k];
                        o[k] += g * past[at.wrapping_sub(ago) & mask];
                    }
                }
            }
            if self.n_modes > 0 {
                let [s, t] = &mut n.mode;
                for i in 0..MODES {
                    let e = x[i] - t[i];
                    let v1 = self.a[0][i] * s[i] + self.a[1][i] * e;
                    let v2 = t[i] + self.a[1][i] * s[i] + self.a[2][i] * e;
                    s[i] = 2.0 * v1 - s[i];
                    t[i] = 2.0 * v2 - t[i];
                    x[i] = v2;
                }
                for i in 0..self.n_modes {
                    put(&mut o, x[i], &self.mode_to[i]);
                }
            }
            let mask = n.line.len() - 1;
            let mut b = [0.0f32; 8];
            for i in 0..LINES {
                b[i] = n.line[at.wrapping_sub(self.len[i]) & mask][i];
            }
            for i in 0..LINES {
                put(&mut o, b[i], &self.line_to[i]);
            }
            for i in 0..LINES {
                n.lp[i] += self.lp_a * (b[i] - n.lp[i]);
                b[i] = self.high[i] * b[i] + self.more_low[i] * n.lp[i];
            }
            // the walls hand on what is left, without loss of their own
            // (Hadamard)
            let c: Eight = std::array::from_fn(|i| if i < 4 { b[i] + b[i + 4] } else { b[i - 4] - b[i] });
            let d: Eight = std::array::from_fn(|i| if i & 2 == 0 { c[i] + c[i + 2] } else { c[i - 2] - c[i] });
            for i in 0..LINES {
                let v = if i & 1 == 0 { d[i] + d[i + 1] } else { d[i - 1] - d[i] };
                u[i] += EVEN * v;
            }
            n.line[at & mask] = u;
            for s in 0..4 {
                for k in 0..MOUTHS {
                    let v = self.b0[s][k] * o[k] + n.z[s][k];
                    n.z[s][k] = self.b1[s][k] * o[k] - self.a1[s][k] * v;
                    o[k] = v;
                }
            }
            each(self, n, o);
        }
        self.lanes = lanes;
    }

    /// Adds what comes out of the bay to the ears, and to the street.
    #[inline]
    pub fn step(&mut self, bus: &Bus, out: &mut Ears, aside: &mut [f32; LAYERS]) {
        self.turn(bus, |b, n, o| {
            for k in 0..MOUTHS {
                n.dull[k] += b.dull_a * (o[k] - n.dull[k]);
                aside[n.layer] += b.aside[k] * o[k];
            }
            let (at, mask) = (b.at, n.out.len() - 1);
            n.out[at & mask] = [o, n.dull];
            for w in 0..2 {
                for e in 0..2 {
                    for k in 0..b.n_mouths {
                        let (ago, g) = b.ear[w][e][k];
                        out[n.layer][e] += g * n.out[at.wrapping_sub(ago) & mask][w][k];
                    }
                }
            }
            if !b.lid.is_empty() {
                for (_, j, _, past) in &n.from {
                    for e in 0..2 {
                        let (ago, g) = b.lid[*j][e];
                        out[n.layer][e] += g * past[at.wrapping_sub(ago) & (past.len() - 1)];
                    }
                }
            }
        });
    }

    /// Pressure left and right in front of the bulkhead, already through it.
    #[inline]
    pub fn at_wall(&mut self, bus: &Bus) -> [[f32; LAYERS]; 2] {
        let mut p = [[0.0; LAYERS]; 2];
        self.turn(bus, |_, n, o| {
            p[0][n.layer] = o[0];
            p[1][n.layer] = o[1];
        });
        p
    }

    pub fn clear(&mut self) {
        for n in &mut self.lanes {
            for (_, _, hp, past) in &mut n.from {
                let (b, a) = (hp.b, hp.a);
                *hp = Biquad::default();
                (hp.b, hp.a) = (b, a);
                past.fill(0.0);
            }
            n.mode = [[0.0; MODES]; 2];
            n.line.fill([0.0; 8]);
            n.lp = [0.0; 8];
            n.z = [[0.0; 8]; 4];
            n.dull = [0.0; 8];
            n.out.fill([[0.0; 8]; 2]);
        }
    }
}
/// 1 / sqrt(8)
const EVEN: f32 = 0.353_553_4;

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;

    const SR: f64 = 48_000.0;

    fn rooms() -> Vec<(&'static str, Cfg, Rig, Space)> {
        ["a3", "ek9", "r34", "lfax", "8", "aven", "gt3"]
            .into_iter()
            .map(|k| {
                let c = Cfg::from_fleet(&testkit::fleet(), k).unwrap();
                let r = Rig::new(&c);
                let s = Space::new(&c, &r).unwrap();
                (k, c, r, s)
            })
            .collect()
    }

    /// What every hole gives off after one click of a source, colourless.
    fn click(c: &Cfg, r: &Rig, s: &Space, put: fn(&mut Bus)) -> Vec<Eight> {
        let src = crate::scene::sources(c, r);
        let h = Hears { ears: [[0.0, -5.0, 1.5]; 2], mid: [0.0, -5.0, 1.5], right: [1.0, 0.0, 0.0], width: 0.4, near: 0.3, first: 0.0, edge: [0.0, -1.0, 1.0], sources: &src };
        let mut b = Bay::outside(s, View::Chase, &h, SR);
        (b.b0, b.b1, b.a1) = ([[1.0; 8]; 4], [[0.0; 8]; 4], [[0.0; 8]; 4]);
        (0..12_000)
            .map(|i| {
                let mut bus = Bus::default();
                if i == 0 {
                    put(&mut bus);
                }
                let mut o = [0.0; 8];
                b.turn(&bus, |_, _, v| o = v);
                o
            })
            .collect()
    }

    /// Mean square of a hole's response in a band.
    fn band(x: &[Eight], k: usize, lo: f64, hi: f64) -> f64 {
        let n = 60;
        (0..n)
            .map(|i| {
                let w = 2.0 * PI * lo * (hi / lo).powf((i as f64 + 0.5) / n as f64) / SR;
                let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |a, (t, v)| {
                    let (s, c) = (w * t as f64).sin_cos();
                    (a.0 + v[k] as f64 * c, a.1 + v[k] as f64 * s)
                });
                re * re + im * im
            })
            .sum::<f64>()
            / n as f64
    }

    #[test]
    fn a_shut_bay_takes_what_is_published() {
        // power out of all holes (half spheres) against the bare engine's (a
        // whole one), with what radiator and liners in the holes keep back.
        // Published: 2-5 dB(A) bare, 8-12 above 1 kHz lined all round; these are
        // lined on two walls of six and let some out straight
        for (k, c, r, s) in rooms() {
            for put in [(|b| b.metal.block = 1.0) as fn(&mut Bus), |b| b.metal.header_shell = 1.0] {
                let x = click(&c, &r, &s, put);
                let il = [(350.0, 700.0, 0.3), (1500.0, 6000.0, 1.0)].map(|(lo, hi, w): (f64, f64, f64)| {
                    let kept = |h: &Hole| 1.0 - w + w * h.top * h.top;
                    -10.0 * (0.5 * s.holes.iter().enumerate().map(|(i, h)| kept(h) * band(&x, i, lo, hi)).sum::<f64>()).log10()
                });
                println!("{k}: {:.1} dB at 350-700 Hz, {:.1} at 1.5-6 kHz; {:.2} m^3 of air, {:.2} m^2 of holes", il[0], il[1], s.air, s.open());
                assert!((2.0..9.0).contains(&il[0]), "{k}: {il:?}");
                assert!((5.0..12.0).contains(&il[1]), "{k}: {il:?}");
            }
        }
    }

    #[test]
    fn it_dies_away_as_sabine_has_it() {
        for (k, c, r, s) in rooms() {
            let x = click(&c, &r, &s, |b| b.metal.block = 1.0);
            // Schroeder's integral of all holes above 2 kHz (first difference
            // twice), -5 to -25 dB
            let y: Vec<f64> = x.windows(3).map(|w| (0..8).map(|i| (w[2][i] - 2.0 * w[1][i] + w[0][i]) as f64).map(|v| v * v).sum()).collect();
            let all: f64 = y.iter().sum();
            let mut left = all;
            let mut at = [0usize; 2];
            for (i, v) in y.iter().enumerate() {
                left -= v;
                let db = 10.0 * (left / all).max(1e-12).log10();
                if db > -5.0 {
                    at[0] = i;
                }
                if db > -25.0 {
                    at[1] = i;
                }
            }
            let got = 3.0 * (at[1] - at[0]) as f64 / SR;
            println!("{k}: 60 dB in {:.1} ms above 2 kHz, Sabine {:.1}, below 300 Hz {:.1}", 1e3 * got, 1e3 * s.t60(6000.0), 1e3 * s.t60(200.0));
            assert!((0.6..1.6).contains(&(got / s.t60(6000.0))), "{k}: {got}");
            // published bays: 20-60 ms low, 5-20 (a hollow one 30) high
            assert!((0.005..0.030).contains(&got) && (0.02..0.07).contains(&s.t60(200.0)), "{k}");
        }
    }

    #[test]
    fn its_lowest_modes_are_those_of_a_box_with_holes() {
        for (k, _, r, s) in rooms() {
            let p = Plan::of(&s, &[(Feed::Block, r.engine_pos)], SR);
            // air spring on the plugs in the holes, by hand
            let mass: f64 = s.holes.iter().map(|h| h.area / (0.05 + 1.7 * (h.area / PI).sqrt())).sum();
            let f0 = 343.0 / (2.0 * PI) * (mass / s.air).sqrt();
            let first = p.modes.iter().find(|m| m.n == [0.0; 3]).unwrap();
            assert!((first.w / (2.0 * PI) / f0 - 1.0).abs() < 1e-6, "{k}");
            assert!((50.0..180.0).contains(&f0), "{k}: {f0:.0} Hz");
            // none of them booms
            let q = p.modes.iter().map(|m| m.w / m.lost).fold(0.0, f64::max);
            println!("{k}: first {f0:.0} Hz, {} modes, sharpest Q {q:.1}", p.modes.len());
            assert!(q < 14.0 && first.w / first.lost < 4.0, "{k}: Q {q:.1}");
        }
    }
}
