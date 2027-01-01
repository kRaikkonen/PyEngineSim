//! Sound through open air: every source of the car at its own place, its
//! direct path and its reflection in the road, to two ears.
//!
//! Used behind the car, at the open engine bay, and on a single-seater's roll
//! hoop.  What a path does to a sound:
//!   * 1/r and the time of flight, to each ear;
//!   * the road: an image source under it.  Asphalt reflects ~95 % of the
//!     pressure at low frequency (which is why everything near the road is
//!     5-6 dB louder below 300 Hz).  Higher up the reflection is still there
//!     but no longer in step: the way passes through the car's wake, the
//!     mouth and the bumper have a size, the texture scatters.  The part that
//!     still interferes is taken to fall from 0.9 kHz (estimate, 0.8-5 kHz);
//!   * the mouth's directivity: a pipe beams once its circumference exceeds a
//!     wavelength (piston in a pipe, -3 dB where k a sin(theta) = 1.62);
//!   * the body in the way: diffraction over its edge (Maekawa / Kurze-
//!     Anderson, IL = 10 lg(3 + 20 N)) plus what comes out underneath;
//!   * the engine bay's lid and lining;
//!   * air absorption (ISO 9613-1, 20 C, 50 %);
//!   * behind a car on a road, what stands along it: see `Along`.

use crate::bay::{Bay, Hears, Space};
use crate::shape::{Shape, Tap};
use crate::tail::Tail;
use crate::View;
use v2_base::rig::P3;
use v2_base::{Body, Bus, Cfg, Rig};

pub const C_AIR: f64 = 343.0;

/// The four parts a listener can hear alone.
pub const LAYERS: usize = 4;
pub const EXHAUST: usize = 0;
pub const INTAKE: usize = 1;
pub const METAL: usize = 2;
pub const BOOST: usize = 3;
pub type Ears = [[f32; 2]; LAYERS];

/// What a path listens to on the bus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feed {
    Tip(usize),
    Screamer,
    Intake,
    AtIntake,
    /// the whole engine as one point
    Block,
    /// ... or by side, and what shakes as a whole: see faces.rs
    Face(usize),
    Shake,
    HeaderShell,
    IntakeShell,
    PipeShell,
    Gearbox,
    Casing,
    Bov,
}

impl Feed {
    pub fn layer(self) -> usize {
        match self {
            Feed::Tip(_) | Feed::Screamer => EXHAUST,
            Feed::Intake => INTAKE,
            Feed::AtIntake | Feed::Casing | Feed::Bov => BOOST,
            _ => METAL,
        }
    }
    #[inline]
    pub fn read(self, b: &Bus) -> f32 {
        match self {
            Feed::Tip(k) => b.gas.tip[k],
            Feed::Screamer => b.gas.screamer,
            Feed::Intake => b.gas.intake,
            Feed::AtIntake => b.boost.at_intake,
            Feed::Block => b.metal.block,
            Feed::Face(k) => b.metal.face[k],
            Feed::Shake => b.metal.block - b.metal.face.iter().sum::<f32>(),
            Feed::HeaderShell => b.metal.header_shell,
            Feed::IntakeShell => b.metal.intake_shell,
            Feed::PipeShell => b.metal.pipe_shell,
            Feed::Gearbox => b.metal.gearbox,
            Feed::Casing => b.boost.casing + b.boost.electric,
            Feed::Bov => b.boost.bov,
        }
    }
}

/// Every source this car has, and where it sits.
pub fn sources(cfg: &Cfg, rig: &Rig) -> Vec<(Feed, P3)> {
    let e = rig.engine_pos;
    // around the engine: the headers hang low beside it, the manifold sits on
    // top (the other way round in a hot V)
    let (dh, di) = if cfg.hot_v { (0.18, 0.05) } else { (-0.15, 0.20) };
    let mut v = vec![
        (Feed::Intake, rig.intake_mouth),
        (Feed::Block, e),
        (Feed::HeaderShell, [e[0] + 0.2, e[1], e[2] + dh]),
        (Feed::IntakeShell, [e[0] - 0.1, e[1] + 0.05, e[2] + di]),
        (Feed::PipeShell, shell_middle(cfg, rig)),
        (Feed::Gearbox, rig.gearbox_pos),
    ];
    for (k, t) in rig.tips.iter().enumerate() {
        v.push((Feed::Tip(k), t.pos));
    }
    if cfg.is_turbo() || cfg.is_supercharged() || cfg.hybrid_kw > 0.0 || cfg.boost_bar > 0.0 {
        v.push((Feed::AtIntake, rig.intake_mouth));
        v.push((Feed::Casing, [e[0] + 0.25, e[1] + 0.1, e[2]]));
        v.push((Feed::Bov, rig.vent_pos));
        v.push((Feed::Screamer, rig.vent_pos));
    }
    v
}

/// Where the exhaust's walls radiate from, as one point.  Of a road car's
/// exhaust the silencer shell (two flat sheets of ~0.15 m^2 and a wrap) and the
/// last metre of pipe are as large a radiator as all the pipe in front of them
/// together, and they hang in the open right under the rear bumper.  The bus
/// has one signal for both, so it sits half way between the middle of the run
/// and a silencer 0.4 m ahead of the mouth.
fn shell_middle(cfg: &Cfg, rig: &Rig) -> P3 {
    let m = rig.exhaust_mid;
    if rig.body != Body::Car || cfg.exhaust_design.is_some() {
        return m;
    }
    let rear = rig.tips[0].pos[1] + 0.4;
    [m[0], 0.5 * (m[1] + rear), 0.27]
}

pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn dist(a: P3, b: P3) -> f64 {
    let d = sub(a, b);
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// dB per metre in air (fits ISO 9613-1 at 20 C, 50 % within 30 %, 1-16 kHz).
pub fn air_db(f: f64) -> f64 {
    0.0035 + 1.5e-9 * f * f
}

/// Amplitude a mouth of radius `a` keeps at the angle `cos` off its axis,
/// re on axis.
pub fn mouth(f: f64, a: f64, cos: f64) -> f64 {
    let sin = (1.0 - cos * cos).max(0.0).sqrt();
    // past 90 degrees the sound has to bend round the lip as well
    let bend = if cos >= 0.0 { sin } else { 1.0 + 0.8 * -cos };
    let x = 2.0 * std::f64::consts::PI * f / C_AIR * a * bend / 1.62;
    1.0 / (1.0 + x * x).sqrt()
}

/// Amplitude a tail pipe keeps after its sound has crossed its own jet.  The gas
/// there is hot (and moving), sound runs faster in it, and what set out along the
/// axis is bent away from it: the quiet cone behind every jet.  Fitted to a
/// numerical solution of the wave equation in a spreading jet, tools/v2_jet.py:
/// at 22 degrees and k a = 1 / 1.5 / 2 / 3 it is 1.7 / 2.5 / 4.7 / 7.8 dB behind a
/// jet of 950 K and 130 m/s, 1.5 / 2.0 / 4.1 / 7.4 at 830 K and 45 m/s and still
/// 0.9 / 2.0 / 3.6 / 7.0 at 550 K and 6 m/s -- so one curve does for every load.  To the
/// side of it, past 60 degrees, nothing is taken away (what the jet adds there,
/// some dB above k a = 2, is left out: nobody listens there).
pub fn jet_shade(f: f64, a: f64, cos: f64) -> f64 {
    let deg = cos.clamp(-1.0, 1.0).acos().to_degrees();
    let ka = 2.0 * std::f64::consts::PI * f / C_AIR * a;
    let db = (39.0 / deg.max(10.0) - 0.63).max(0.0) * ka.powf(1.75);
    // the jet's turbulence scatters some back into the cone, which the
    // solution leaves out: 0.5-1 of its decibels, and an end to it
    10f64.powf(-(0.8 * db).min(12.0) / 20.0)
}

/// Amplitude past an edge that makes the way longer by `detour` metres.
pub fn screen(f: f64, detour: f64) -> f64 {
    let n = 2.0 * detour * f / C_AIR;
    // the formula says 5 dB for grazing sight; far below any body size the
    // screen does not exist, hence the 1 at N -> 0
    let il = 3.0 + 20.0 * n;
    let known = n / (n + 0.05);
    1.0 / (1.0 + (il - 1.0) * known).sqrt()
}

/// How much longer the way from a mouth to an ear behind a road car is than the
/// straight one, if the body stands in that (m).
fn behind_body(rig: &Rig, s: P3, ear: P3) -> Option<f64> {
    let (rear, half, top) = (-2.2, 0.90, 1.0);
    if rig.body != Body::Car || s[1] < rear + 0.25 || s[2] > top {
        return None;
    }
    let u = (rear - s[1]) / (ear[1] - s[1]);
    let at: P3 = std::array::from_fn(|i| s[i] + u * (ear[i] - s[i]));
    let way = |c: P3| dist(s, c) + dist(c, ear) - dist(s, ear);
    (at[0].abs() < half && at[2] < top).then(|| {
        let side = if s[0] < 0.0 { -half } else { half };
        // round the nearer corner, over the deck, under the bumper
        way([side, rear, at[2]]).min(way([at[0], rear, top])).min(way([at[0], rear, 0.2]))
    })
}

struct Path {
    feed: Feed,
    layer: usize,
    shape: Shape,
    /// the road's reflection loses its top
    dull: f32,
    dull_a: f32,
    /// as it leaves, dulled, into the car's tail, to the sides
    ring: Vec<[f32; 4]>,
    direct: [Tap; 2],
    road: [Tap; 2],
    /// a tail pipe's sound off bumper, floor, axle and edges
    tail: Option<Tail>,
    /// the same source as the street to the left and right hears it: past the
    /// car's flanks, not over its tail
    aside: Shape,
    /// how much later than the rightmost source it reaches the right side
    /// (samples): two mouths half a metre apart do not work in step sideways.
    /// For the houses on the left the order is the other way round, which
    /// changes the comb's place and not its size
    across: usize,
}

pub struct Scene {
    paths: Vec<Path>,
    at: usize,
    /// the engine bay, for what sits in it
    bay: Option<Bay>,
    /// what stands along the road (behind the car only)
    street: Option<Street>,
    /// how much of it is heard: another place may stand round the car
    road: f32,
}

/// What lines the road.  Outdoors nothing comes back from above and most
/// things are far away, so there is no reverberation in the sense of a room;
/// what there is are the few surfaces one drives past, each once, and between
/// two rows of houses a little to and fro.  All of it is estimate: the road
/// chosen is an ordinary one with houses, not a gorge and not a field.  The
/// levels follow from the distances, nothing sets them.
///
/// For the size of it: the British road noise rules (CRTN, cl. 26.2) add
/// 1.5 dB for a closed row of houses opposite, that is reflected energy 4 dB
/// under the direct, at a listener some 10 m from the traffic.  At the 3 m of
/// this one the direct sound is some 10 dB stronger, the reflected about the
/// same.  What comes out here: hedges 20 and houses 17 dB under the direct
/// click, over within 0.25 s.  Line by line it can be more, because the direct
/// sound has holes (the road's image, two banks that cancel in the middle
/// behind the car) and the street, which hears the car from the side, has not.
pub struct Along {
    /// a hedge, fence or low wall right and left of the car's middle (m), and
    /// the part of the pressure it returns (range 0 .. 0.8 for a wall)
    pub verge: [f64; 2],
    pub verge_back: f64,
    /// the house fronts (range 6-20 m: front gardens and pavement)
    pub front: [f64; 2],
    /// two floors (range 4-10 m)
    pub height: f64,
    /// the part of the row that is house and not gap (0 for a field, 1 a terrace)
    pub built: f64,
}

/// A car keeping right on a two-lane street with houses: some 21 m from front
/// to front (estimate, 15-30).  Detached houses with gaps between them, 0.4
/// built (range 0-1).  Held against the one real pull that could be measured,
/// a 2JZ in some hall-like place (-13 dB in 50-200 ms, all bands): 0.65 gave 1-3
/// dB more than that, which a street should not; 0.4 is within 1 dB of it, but
/// earlier (50-100 ms still 4 dB over, 100-200 ms at least 3 under).
const STREET: Along = Along { verge: [4.0, 7.0], verge_back: 0.3, front: [9.0, 12.5], height: 6.0, built: 0.4 };
/// A circuit: barrier at the same place, stands and pit buildings behind run-off.
const TRACK: Along = Along { verge: [4.0, 7.0], verge_back: 0.3, front: [20.0, 30.0], height: 10.0, built: 0.5 };
/// An airfield: nothing but what is right beside the aircraft.
const FIELD: Along = Along { verge: [4.0, 7.0], verge_back: 0.3, front: [20.0, 30.0], height: 0.0, built: 0.0 };

/// Brick, render and glass keep this share of the energy (absorption 0.05-0.1
/// at mid frequencies)
const FRONT_KEEPS: f64 = 0.92;
/// of which windows, sills, doors and porches throw this much every way
/// instead of mirroring it (published street models use 0.1-0.5)
const FRONT_SCATTERS: f64 = 0.4;
/// Source and listener are both over the road: each surface sees the source
/// and its image, and the ear hears both.  Energy 1 + 0.95^2; the direct
/// sound has the same.
pub const OVER_ROAD: f64 = 1.38;

/// One return: samples ago, and at the two ears.
#[derive(Clone, Copy, Debug)]
struct Echo {
    ago: usize,
    g: [f32; 2],
}

struct Street {
    /// what the sides of the car give off, per layer: dulled by the hedge,
    /// and by the air on the way to the houses and back
    ring: Vec<[[f32; LAYERS]; 2]>,
    lp: [[f32; LAYERS]; 2],
    a: [f32; 2],
    near: Vec<Echo>,
    far: Vec<Echo>,
}

impl Along {
    /// Every return as (way in m, how far to the right it comes from -1..1,
    /// amplitude re the source's pressure at 1 m): hedge, then houses.
    /// `back`: how far the ear is behind the source.
    pub fn returns(&self, back: f64) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        let far = |across: f64| (across * across + back * back).sqrt();
        let hedge = [1.0, -1.0].iter().zip(self.verge).map(|(s, d)| {
            let r = far(2.0 * d);
            [r, s * 2.0 * d / r, self.verge_back / r]
        });
        let mut house = Vec::new();
        if self.built > 0.0 {
            // mirrored: once in each front, and to and fro between the two.
            // The mirror point falls on house or gap; on the average of the way
            let once = (FRONT_KEEPS * (1.0 - FRONT_SCATTERS) * self.built).sqrt();
            let width = self.front[0] + self.front[1];
            for (i, s) in [(0, 1.0), (1, -1.0)] {
                for (n, across) in [(1, 2.0 * self.front[i]), (2, 2.0 * width), (3, 2.0 * (width + self.front[i])), (4, 4.0 * width)] {
                    let r = far(across);
                    house.push([r, s * across / r, once.powi(n) / r]);
                }
                // thrown back: the front in pieces, each a matt (Lambert) face
                // that takes in p^2 cos and gives it out over a half space:
                // p^2 = scattered share x area x cos cos / (pi r1^2 r2^2)
                let (d, dy, dz) = (self.front[i], 2.4, self.height / 2.0);
                for k in 0..2 * PIECES {
                    // not in step: windows and doors are not (golden ratio)
                    let off = (k as f64 * 0.618_034).fract() - 0.5;
                    let y = ((k / 2) as f64 - 0.5 * PIECES as f64 + 0.5 + 0.8 * off) * dy;
                    let z = ((k % 2) as f64 + 0.5) * dz;
                    let r1 = (d * d + (y - 0.5 * back).powi(2) + z * z).sqrt();
                    let r2 = (d * d + (y + 0.5 * back).powi(2) + z * z).sqrt();
                    let e = FRONT_KEEPS * FRONT_SCATTERS * self.built * dy * dz * d * d
                        / (std::f64::consts::PI * (r1 * r2).powi(3));
                    house.push([r1 + r2, s * d / r2, e.sqrt()]);
                }
            }
        }
        (hedge.collect(), house)
    }
}
/// pieces a front is cut into along the road (2.4 m each: 53 m of road)
const PIECES: usize = 22;

impl Street {
    /// `first`: the way (m) whose arrival is time zero.
    fn new(w: &Along, back: f64, first: f64, width: f64, sr: f64) -> Street {
        let (hedge, house) = w.returns(back);
        let all: f64 = hedge.iter().chain(&house).map(|v| v[2] * v[2]).sum();
        let echoes = |v: Vec<[f64; 3]>| -> Vec<Echo> {
            let mut o: Vec<Echo> = v
                .into_iter()
                // all that is left out together is under 0.1 dB
                .filter(|v| v[2] * v[2] > 4e-4 * all)
                .map(|[r, side, g]| Echo {
                    ago: ((r - first) / C_AIR * sr).round().max(1.0) as usize,
                    g: [-side, side].map(|own| (OVER_ROAD * g * (1.0 + width * own)) as f32),
                })
                .collect();
            o.sort_by_key(|e| e.ago);
            o
        };
        let (near, far) = (echoes(hedge), echoes(house));
        let n = near.iter().chain(&far).map(|e| e.ago).max().unwrap_or(1) + 1;
        // air over the usual 25 m to the houses and back: 2.5 dB at 8 kHz
        let r = 2.0 * w.front[0] + 7.0;
        let fc = 8000.0 / (10f64.powf(air_db(8000.0) * r / 10.0) - 1.0).sqrt();
        Street {
            ring: vec![[[0.0; LAYERS]; 2]; n.next_power_of_two()],
            lp: [[0.0; LAYERS]; 2],
            a: [one_pole(2500.0, sr), one_pole(fc, sr)],
            near,
            far,
        }
    }

    #[inline]
    fn step(&mut self, x: [f32; LAYERS], at: usize, out: &mut Ears) {
        let mask = self.ring.len() - 1;
        for w in 0..2 {
            for l in 0..LAYERS {
                self.lp[w][l] += self.a[w] * (x[l] - self.lp[w][l]);
            }
        }
        self.ring[at & mask] = self.lp;
        let mut sum = [[0.0f32; LAYERS]; 2];
        for (w, list) in [&self.near, &self.far].into_iter().enumerate() {
            for e in list {
                let v = &self.ring[at.wrapping_sub(e.ago) & mask][w];
                for l in 0..LAYERS {
                    sum[0][l] += e.g[0] * v[l];
                    sum[1][l] += e.g[1] * v[l];
                }
            }
        }
        for l in 0..LAYERS {
            out[l][0] += sum[0][l];
            out[l][1] += sum[1][l];
        }
    }

    fn clear(&mut self) {
        self.lp = [[0.0; LAYERS]; 2];
        self.ring.fill([[0.0; LAYERS]; 2]);
    }
}

/// Amplitude a source keeps to the sides of the car; `open`: the engine bay is.
pub fn aside_of<'a>(feed: Feed, cfg: &'a Cfg, rig: &'a Rig, open: bool) -> impl Fn(f64) -> f64 + 'a {
    let bay = matches!(feed, Feed::Block | Feed::Face(_) | Feed::Shake | Feed::HeaderShell | Feed::IntakeShell | Feed::Casing);
    let mouth_of = match feed {
        Feed::Tip(k) => Some((rig.tips[k].radius, rig.tips[k].dir)),
        Feed::Intake | Feed::AtIntake => Some((intake_radius(cfg, rig), intake_dir(rig, cfg))),
        _ => None,
    };
    move |f: f64| {
        if let Some((a, dir)) = mouth_of {
            let n = if matches!(feed, Feed::Tip(_)) { 1.0 } else { nose(f, cfg, rig) };
            return n * mouth(f, a, dir[0].abs());
        }
        match feed {
            // out under the sill
            Feed::PipeShell | Feed::Gearbox | Feed::Screamer | Feed::Bov => screen(f, 0.05),
            _ if bay && !open => lid(f, rig.body),
            _ => 1.0,
        }
    }
}

pub struct Place {
    pub ear: P3,
    pub look: P3,
    /// how much an ear favours its own side
    pub width: f64,
    /// nearest a source is taken (m)
    near: f64,
    /// is the car on a road, with what stands beside it
    street: bool,
}

/// Rear end of the body along y, and the edge the engine-bay sound has to pass
/// on its way back.
fn body_edge(rig: &Rig, cfg: &Cfg) -> P3 {
    match rig.body {
        Body::Formula => [0.0, -1.0, 0.95],
        Body::Truck => [0.0, 0.3, 2.9],
        Body::Aircraft => [0.0, -1.0, 2.6],
        // a roof with the engine in front, a rear deck with it behind
        Body::Car if cfg.engine_layout == "front" => [0.0, -0.2, 1.32],
        Body::Car => [0.0, -1.95, 1.0],
    }
}

pub fn place(view: View, rig: &Rig) -> Place {
    let e = rig.engine_pos;
    match (view, rig.body) {
        (View::Chase, b) => {
            // 3 m behind the tail
            let tail = match b {
                Body::Car => -2.25,
                Body::Formula => -2.4,
                Body::Truck => -2.6,
                Body::Aircraft => -3.0,
            };
            let x = if b == Body::Aircraft { 1.6 } else { 0.4 };
            Place { ear: [x, tail - 3.0, 1.5], look: [0.0, 1.0, 0.0], width: 0.45, near: 0.3, street: true }
        }
        // the camera pod on top of the roll hoop, just behind the airbox's lip
        (View::Cabin, _) => Place { ear: [0.0, -0.12, 1.28], look: [0.0, 1.0, 0.0], width: 0.30, near: 0.3, street: false },
        // leaning over the open bay from outside the car, a metre from the engine
        (View::Bay, _) => {
            let out = if e[1] > 0.0 { 1.0 } else { -1.0 };
            let d: P3 = [0.35, 0.60 * out, 0.72];
            Place {
                ear: [e[0] + d[0], e[1] + d[1], e[2] + d[2]],
                look: [0.0, -out, 0.0],
                width: 0.30,
                near: 0.3,
                street: false,
            }
        }
    }
}

impl Scene {
    pub fn new(cfg: &Cfg, rig: &Rig, view: View, sr: f64) -> Scene {
        let p = place(view, rig);
        let right: P3 = [p.look[1], -p.look[0], 0.0];
        let ears: [P3; 2] = [-0.0875, 0.0875].map(|h| [p.ear[0] + right[0] * h, p.ear[1] + right[1] * h, p.ear[2]]);
        let edge = body_edge(rig, cfg);
        let whole = sources(cfg, rig);
        let src = crate::faces::spread(whole.clone(), cfg, rig);
        // the nearest arrival defines time zero: the flight everything shares
        // would only be heard as a lazy throttle
        let first = src
            .iter()
            .flat_map(|(_, s)| ears.iter().map(|e| dist(*s, *e)))
            .fold(f64::INFINITY, f64::min);

        // The bay mixes what the engine's sides give off before it lets it out, so
        // into it goes the engine as one; the sides are heard where one looks at them
        let space = if view == View::Cabin { None } else { Space::new(cfg, rig) };
        let bay = space.as_ref().map(|s| {
            Bay::outside(s, view, &Hears { ears, mid: p.ear, right, width: p.width, near: p.near, first, edge, sources: &whole }, sr)
        });
        // over the open bay the straight way is as it was; the field comes on top
        let shut = |f: Feed| view == View::Chase && space.as_ref().is_some_and(|s| s.holds(f));

        let rightmost = src.iter().map(|(_, s)| s[0]).fold(f64::NEG_INFINITY, f64::max);
        let paths = src
            .into_iter()
            .filter(|(f, _)| !shut(*f))
            .map(|(feed, s)| {
                let r = dist(s, p.ear);
                let to: P3 = std::array::from_fn(|i| (p.ear[i] - s[i]) / r);
                let bay = matches!(feed, Feed::Block | Feed::Face(_) | Feed::Shake | Feed::HeaderShell | Feed::IntakeShell | Feed::Casing);
                let mouth_of = match feed {
                    Feed::Tip(k) => Some((rig.tips[k].radius, rig.tips[k].dir)),
                    Feed::Intake | Feed::AtIntake => Some((intake_radius(cfg, rig), intake_dir(rig, cfg))),
                    _ => None,
                };
                let around = |edge: P3| (dist(s, edge) + dist(edge, p.ear) - r).max(0.0);
                let mag = |f: f64| {
                    let mut g = 10f64.powf(-air_db(f) * r / 20.0);
                    if matches!(feed, Feed::Intake | Feed::AtIntake) {
                        g *= nose(f, cfg, rig);
                    }
                    if let Some((a, dir)) = mouth_of {
                        let cos = to[0] * dir[0] + to[1] * dir[1] + to[2] * dir[2];
                        g *= mouth(f, a, cos);
                        if matches!(feed, Feed::Tip(_)) {
                            g *= jet_shade(f, a, cos);
                        }
                    }
                    match (view, rig.body) {
                        // exposed: nothing between a stack and the ear
                        // -- but the far bank's stand behind the cowling
                        (_, Body::Aircraft) => {
                            if bay {
                                g *= 0.6;
                            }
                            if matches!(feed, Feed::Tip(_)) && s[0] * p.ear[0] < 0.0 {
                                g *= screen(f, around([0.0, s[1], 2.55]));
                            }
                        }
                        (View::Chase, body) => match feed {
                            Feed::Tip(_) => {
                                // a mouth under or beside the car, seen from
                                // behind past its rear corner or from below
                                if let Some(way) = behind_body(rig, s, p.ear).filter(|_| cfg.exhaust_design.is_some()) {
                                    let (over, under) = (screen(f, way), 0.35 / (1.0 + (f / 1500.0).powi(2)).sqrt());
                                    g *= (over * over + under * under).sqrt().min(1.0);
                                }
                            }
                            Feed::PipeShell | Feed::Gearbox => {
                                // out under the rear bumper
                                g *= screen(f, around([s[0], -2.2, 0.25]));
                            }
                            _ => {
                                let over = screen(f, around(edge)) * if bay { lid(f, body) } else { 1.0 };
                                // under the car: half the pressure, and the
                                // underside soaks up the top
                                let under = 0.4 / (1.0 + (f / 1500.0).powi(2)).sqrt();
                                g *= (over * over + under * under).sqrt().min(1.0);
                            }
                        },
                        (View::Cabin, _) => {
                            if bay || feed == Feed::Gearbox || feed == Feed::Bov {
                                // under the engine cover: 1.5-2 mm of carbon, vented
                                g *= lid(f, Body::Formula) * 0.8;
                            }
                        }
                        (View::Bay, _) => {
                            if matches!(feed, Feed::Tip(_)) {
                                g *= screen(f, around(edge));
                            } else if feed == Feed::PipeShell {
                                g *= screen(f, 0.15);
                            }
                        }
                    }
                    g
                };
                let shape = Shape::fit(mag, sr);
                // to the sides there is no body in the way, only what the
                // source itself is shut in by; a mouth points past the houses
                let aside = Shape::fit(aside_of(feed, cfg, rig, false), sr);
                let gain = |q: P3, ear: P3| {
                    let d = dist(q, ear);
                    let side = ((q[0] - p.ear[0]) * right[0] + (q[1] - p.ear[1]) * right[1]) / dist(q, p.ear);
                    (d, side)
                };
                let tap = |q: P3, i: usize, k: f64| {
                    let (d, side) = gain(q, ears[i]);
                    let own = if i == 0 { -side } else { side };
                    let g = k * (1.0 + p.width * own) / d.max(p.near);
                    Tap::new((d - first) / C_AIR * sr + 2.0, g)
                };
                let image = [s[0], s[1], -s[2]];
                let direct = [tap(s, 0, 1.0), tap(s, 1, 1.0)];
                let road = [tap(image, 0, 0.95), tap(image, 1, 0.95)];
                // the car's own tail round the mouth
                let tail = match feed {
                    Feed::Tip(k) if view == View::Chase => {
                        let straight = [0, 1].map(|e: usize| {
                            let (d, side) = gain(s, ears[e]);
                            let own = if e == 0 { -side } else { side };
                            ((d - first) / C_AIR * sr + 2.0, (1.0 + p.width * own) / d.max(p.near))
                        });
                        Tail::new(rig, s, rig.tips[k].radius, straight, sr)
                    }
                    _ => None,
                };
                let across = ((rightmost - s[0]) / C_AIR * sr).round() as usize;
                let n = road.iter().chain(&direct).map(|t| t.reach()).max().unwrap_or(8).max(across).max(tail.as_ref().map_or(0, |t| t.reach())) + 1;
                Path {
                    feed,
                    layer: feed.layer(),
                    shape,
                    dull: 0.0,
                    dull_a: one_pole(900.0, sr),
                    ring: vec![[0.0; 4]; n.next_power_of_two()],
                    direct,
                    road,
                    tail,
                    aside,
                    across,
                }
            })
            .collect();
        let street = p.street.then(|| {
            let w = match rig.body {
                Body::Formula => &TRACK,
                Body::Aircraft => &FIELD,
                _ => &STREET,
            };
            // everything is taken to leave from the tail: the engine's own
            // sound is up to 4 m further on, a few ms in returns of 40 and more
            Street::new(w, 3.0, first, p.width, sr)
        });
        Scene { paths, at: 0, bay, street, road: 1.0 }
    }

    /// How much is heard of what stands along the open road, 0..1.
    #[inline]
    pub fn set_road(&mut self, g: f32) {
        if g > 0.0 && self.road <= 0.0 {
            self.paths.iter_mut().for_each(|p| p.aside.clear());
            self.street.iter_mut().for_each(|s| s.clear());
        }
        self.road = g;
    }

    #[inline]
    pub fn step(&mut self, bus: &Bus) -> Ears {
        let mut out = [[0.0f32; 2]; LAYERS];
        self.at = self.at.wrapping_add(1);
        let at = self.at;
        let mut aside = [0.0f32; LAYERS];
        for p in &mut self.paths {
            let raw = p.feed.read(bus);
            let x = p.shape.run(raw);
            p.dull += p.dull_a * (x - p.dull);
            let mask = p.ring.len() - 1;
            let out_to = if self.street.is_some() && self.road > 0.0 { p.aside.run(raw) } else { 0.0 };
            p.ring[at & mask] = [x, p.dull, p.tail.as_mut().map_or(0.0, |t| t.feed(raw)), out_to];
            aside[p.layer] += p.ring[at.wrapping_sub(p.across) & mask][3];
            for e in 0..2 {
                out[p.layer][e] += p.direct[e].read(&p.ring, at, 0) + p.road[e].read(&p.ring, at, 1);
            }
            if let Some(t) = &p.tail {
                for e in 0..2 {
                    out[p.layer][e] += t.read(&p.ring, at, 2, e);
                }
            }
        }
        if let Some(b) = &mut self.bay {
            b.step(bus, &mut out, &mut aside);
        }
        if let Some(s) = &mut self.street {
            if self.road >= 1.0 {
                s.step(aside, at, &mut out);
            } else if self.road > 0.0 {
                let mut o = [[0.0f32; 2]; LAYERS];
                s.step(aside, at, &mut o);
                for (a, b) in out.iter_mut().flatten().zip(o.iter().flatten()) {
                    *a += self.road * b;
                }
            }
        }
        out
    }

    #[cfg(test)]
    pub fn tails(&mut self) -> impl Iterator<Item = &mut Tail> {
        self.paths.iter_mut().filter_map(|p| p.tail.as_mut())
    }

    pub fn clear(&mut self) {
        for p in &mut self.paths {
            p.shape.clear();
            p.aside.clear();
            p.dull = 0.0;
            if let Some(t) = &mut p.tail {
                t.clear();
            }
            p.ring.fill([0.0; 4]);
        }
        if let Some(b) = &mut self.bay {
            b.clear();
        }
        if let Some(s) = &mut self.street {
            s.clear();
        }
    }
}

pub fn one_pole(f: f64, sr: f64) -> f32 {
    (1.0 - (-2.0 * std::f64::consts::PI * f.min(0.45 * sr) / sr).exp()) as f32
}

/// A closed bonnet and undertray: 3 dB at low frequency (it is mostly holes),
/// growing to 10 with the lining (published bay encapsulations: 2-5 dB(A)
/// for a bare bay, 8-12 above 1 kHz lined).
fn lid(f: f64, body: Body) -> f64 {
    let (lo, hi) = match body {
        Body::Formula => (0.8, 0.5),
        Body::Truck => (0.8, 0.4),
        _ => (0.7, 0.3),
    };
    let x = (f / 800.0).powi(2);
    ((lo * lo + hi * hi * x) / (1.0 + x)).sqrt()
}

/// The intake mouth's radius: the duct takes the air of full load at some
/// 50 m/s (a common snorkel sizing, 40-70).
fn intake_radius(cfg: &Cfg, rig: &Rig) -> f64 {
    let flow = rig.swept_total() * cfg.redline_rpm / 120.0 * (1.0 + cfg.boost_bar);
    (flow / 50.0 / std::f64::consts::PI).sqrt().clamp(0.02, 0.15)
}

/// Amplitude that is left of a snorkel's sound once it is out of the car's nose.
/// On a road car the snorkel does not end in the open: it draws from behind the
/// grille or out of a wing, past the lock carrier, a liner and foam.  Estimate,
/// 2-6 dB low down and 5-12 dB above 1 kHz; taken 4 and 9, because Leo heard the
/// intakes as too loud.  An open cone, a race box or a trumpet has none of it.
pub fn nose(f: f64, cfg: &Cfg, rig: &Rig) -> f64 {
    if rig.body != Body::Car || cfg.intake_filter == "pod" || !cfg.has_cat {
        return 1.0;
    }
    let x = (f / 500.0).powi(2);
    0.35 + (0.63 - 0.35) / (1.0 + x)
}

fn intake_dir(rig: &Rig, cfg: &Cfg) -> P3 {
    match (rig.body, cfg.engine_layout.as_str()) {
        (Body::Car, "mid") => [1.0, 0.0, 0.0],
        (Body::Car, "rear") => [0.0, 0.0, 1.0],
        (Body::Truck, _) => [0.0, 0.0, 1.0],
        _ => [0.0, 1.0, 0.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;

    fn car(k: &str) -> (Cfg, Rig) {
        let c = Cfg::from_fleet(&testkit::fleet(), k).unwrap();
        let r = Rig::new(&c);
        (c, r)
    }

    /// Steady amplitude at one ear for a unit sine on one source.
    fn gain(s: &mut Scene, f: f64, sr: f64, put: impl Fn(&mut Bus, f32)) -> [f64; 2] {
        s.clear();
        let mut b = Bus::default();
        let w = 2.0 * std::f64::consts::PI * f / sr;
        let n = (0.25 * sr) as usize;
        let mut acc = [[0.0f64; 2]; 2];
        for i in 0..2 * n {
            put(&mut b, (w * i as f64).sin() as f32);
            let o = s.step(&b);
            if i >= n {
                for e in 0..2 {
                    let y: f64 = o.iter().map(|l| l[e] as f64).sum();
                    acc[e][0] += y * (w * i as f64).sin();
                    acc[e][1] += y * (w * i as f64).cos();
                }
            }
        }
        acc.map(|a| 2.0 * a[0].hypot(a[1]) / n as f64)
    }

    #[test]
    fn a_tail_pipe_arrives_as_geometry_says() {
        let sr = 48_000.0;
        let (c, r) = car("a3");
        let mut s = Scene::new(&c, &r, View::Chase, sr);
        s.street = None;
        // the straight way and the mirror; the rest is tested in tail.rs
        s.paths.iter_mut().for_each(|p| p.tail = None);
        let p = place(View::Chase, &r);
        let t = r.tips[0].pos;
        let (d, g) = (dist(t, p.ear), dist([t[0], t[1], -t[2]], p.ear));
        // low: both paths in phase; at the first notch they fight
        let got = gain(&mut s, 60.0, sr, |b, x| b.gas.tip[0] = x);
        let k = 2.0 * std::f64::consts::PI * 60.0 / C_AIR;
        let want = ((1.0 / d).powi(2) + (0.95 / g).powi(2) + 2.0 * 0.95 / (d * g) * (k * (g - d)).cos()).sqrt();
        let mean = 0.5 * (got[0] + got[1]);
        assert!((20.0 * (mean / want).log10()).abs() < 0.7, "{mean} vs {want}");
        let notch = C_AIR / (2.0 * (g - d));
        let dip = gain(&mut s, notch, sr, |b, x| b.gas.tip[0] = x);
        assert!(dip[0] < 0.5 * mean, "no road reflection at {notch:.0} Hz: {dip:?}");
        // the pipe is on the right, and the image is restrained
        let tilt = 20.0 * (got[1] / got[0]).log10();
        assert!((0.0..3.0).contains(&tilt), "{tilt} dB");
    }

    #[test]
    fn a_hot_jet_bends_the_sound_away() {
        // tools/v2_jet.py, 830 K, 45 m/s, 40 mm; dB at 14, 22, 30, 38, 58 degrees
        let table = [
            (707.0, [-1.2, -0.3, -0.2, -0.4, 0.0]),
            (1414.0, [-3.9, -1.5, -0.8, -0.5, -0.1]),
            (2828.0, [-7.8, -4.1, -2.8, -2.0, 0.8]),
            (4000.0, [-12.5, -7.4, -5.4, -4.1, 2.7]),
        ];
        for (f, row) in table {
            for (deg, want) in [14.0f64, 22.0, 30.0, 38.0, 58.0].into_iter().zip(row) {
                let got = 20.0 * jet_shade(f, 0.04, deg.to_radians().cos()).log10();
                assert!((got - 0.8 * f64::min(want, 0.0)).abs() < 1.7, "{f} Hz, {deg}: {got} for {want}");
            }
        }
        for k in v2_base::testkit::CHECK {
            let (_, r) = car(k);
            let p = place(View::Chase, &r);
            let t = &r.tips[0];
            let d = dist(t.pos, p.ear);
            let cos: f64 = (0..3).map(|i| (p.ear[i] - t.pos[i]) / d * t.dir[i]).sum();
            let g = [1000.0, 2000.0, 4000.0].map(|f| 20.0 * jet_shade(f, t.radius, cos).log10());
            println!("{k:7} {:3.0} deg off the axis, radius {:2.0} mm: {:+.1} {:+.1} {:+.1} dB at 1, 2, 4 kHz", cos.acos().to_degrees(), 1e3 * t.radius, g[0], g[1], g[2]);
            assert!(g[0] <= 0.0 && g[2] >= -12.1);
        }
    }

    #[test]
    fn the_body_shades_the_engine_from_behind() {
        let sr = 48_000.0;
        for k in ["a3", "aven", "8"] {
            let (c, r) = car(k);
            let mut s = Scene::new(&c, &r, View::Chase, sr);
            let p = place(View::Chase, &r);
            let at = |s: &mut Scene, f: f64| gain(s, f, sr, |b, x| b.metal.block = x)[0] * dist(r.engine_pos, p.ear);
            // averaged over the road's comb
            let avg = |s: &mut Scene, fs: [f64; 5]| fs.map(|f| at(s, f).powi(2)).iter().sum::<f64>().sqrt() / 5f64.sqrt();
            let low = avg(&mut s, [50.0, 60.0, 70.0, 80.0, 90.0]);
            let high = avg(&mut s, [2600.0, 3100.0, 3700.0, 4400.0, 5300.0]);
            let il = 20.0 * (low / high).log10();
            assert!((8.0..34.0).contains(&il), "{k}: {il:.1} dB");
        }
    }

    /// The answer of the street alone to one click of the exhaust, both ears'
    /// energy re the direct click with its road image, in a range of ms.
    fn street_db(k: &str, from: f64, to: f64) -> f64 {
        let sr = 48_000.0;
        let (c, r) = car(k);
        let click = |street: bool| {
            let mut s = Scene::new(&c, &r, View::Chase, sr);
            if !street {
                s.street = None;
            }
            let mut b = Bus::default();
            (0..(0.4 * sr) as usize)
                .map(|i| {
                    b.gas.tip[0] = if i == 0 { 1.0 } else { 0.0 };
                    s.step(&b)[EXHAUST]
                })
                .collect::<Vec<_>>()
        };
        let (with, without) = (click(true), click(false));
        let e = |v: &[f32; 2]| (v[0] * v[0] + v[1] * v[1]) as f64;
        let direct: f64 = without.iter().map(e).sum();
        let late: f64 = with
            .iter()
            .zip(&without)
            .enumerate()
            .filter(|(i, _)| (from..to).contains(&(*i as f64 / sr * 1000.0)))
            .map(|(_, (a, b))| e(&[a[0] - b[0], a[1] - b[1]]))
            .sum();
        10.0 * (late / direct).max(1e-12).log10()
    }

    #[test]
    fn a_street_answers_from_where_the_houses_are() {
        // houses 9 and 12.5 m off: nothing of theirs before 2 x 9 m of way ...
        let quiet = street_db("aven", 38.0, 43.0);
        assert!(quiet < -60.0, "{quiet:.1} dB before the first front");
        // ... the hedges alone as before, the houses some 17 dB under
        let (hedge, house) = (street_db("aven", 10.0, 36.0), street_db("aven", 42.0, 250.0));
        println!("hedge {hedge:.1}, houses {house:.1}, 50-100 ms {:.1}, 100-200 ms {:.1}", street_db("aven", 50.0, 100.0), street_db("aven", 100.0, 200.0));
        assert!((-24.0..-15.0).contains(&hedge), "{hedge:.1}");
        assert!((-20.0..-12.0).contains(&house), "{house:.1}");
        // and over in a quarter of a second: a street is not a hall
        assert!(street_db("aven", 250.0, 400.0) < -60.0);
    }

    #[test]
    fn matt_house_fronts_give_back_what_they_were_given() {
        // the pieces add up to the integral over an endless strip: for source
        // and ear in the same place at distance d, 3 h / (8 d^3) while h << d
        let w = Along { height: 1.0, built: 1.0, front: [9.0, 12.5], ..STREET };
        let (_, house) = w.returns(0.0);
        let got: f64 = house[4..4 + 2 * PIECES].iter().map(|v| v[2] * v[2]).sum();
        let want = FRONT_KEEPS * FRONT_SCATTERS * 3.0 / (8.0 * 9f64.powi(3));
        assert!((got / want - 1.0).abs() < 0.06, "{got:e} vs {want:e}");
    }

    #[test]
    fn only_the_place_behind_a_car_has_a_street() {
        for k in ["aven", "7"] {
            let (c, r) = car(k);
            assert!(Scene::new(&c, &r, View::Bay, 48_000.0).street.is_none());
            assert!(Scene::new(&c, &r, View::Cabin, 48_000.0).street.is_none());
        }
    }

    #[test]
    fn a_screen_is_maekawa() {
        // N = 1: 10 lg 23 = 13.6 dB
        let f = 1000.0;
        let d = C_AIR / (2.0 * f);
        let il = -20.0 * screen(f, d).log10();
        assert!((il - 13.6).abs() < 0.4, "{il}");
        assert!(screen(5.0, 0.05) > 0.95);
    }

    #[test]
    fn a_mouth_beams_like_a_piston() {
        // half power where k a sin(theta) = 1.62; on axis untouched
        let a = 0.05;
        let f = 1.62 * C_AIR / (2.0 * std::f64::consts::PI * a);
        assert!((20.0 * mouth(f, a, 0.0).log10() + 3.0).abs() < 0.1);
        assert!((mouth(12_000.0, a, 1.0) - 1.0).abs() < 1e-9);
        assert!(mouth(f, a, -1.0) < mouth(f, a, 0.0));
    }
}
