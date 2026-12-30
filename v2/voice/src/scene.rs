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
//!   * air absorption (ISO 9613-1, 20 C, 50 %).

use crate::shape::{Shape, Tap};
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
    Block,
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
        (Feed::PipeShell, shell_middle(rig)),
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
fn shell_middle(rig: &Rig) -> P3 {
    let m = rig.exhaust_mid;
    if rig.body != Body::Car {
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

/// Amplitude past an edge that makes the way longer by `detour` metres.
pub fn screen(f: f64, detour: f64) -> f64 {
    let n = 2.0 * detour * f / C_AIR;
    // the formula says 5 dB for grazing sight; far below any body size the
    // screen does not exist, hence the 1 at N -> 0
    let il = 3.0 + 20.0 * n;
    let known = n / (n + 0.05);
    1.0 / (1.0 + (il - 1.0) * known).sqrt()
}

struct Path {
    feed: Feed,
    layer: usize,
    shape: Shape,
    /// the road's reflection loses its top
    dull: f32,
    dull_a: f32,
    /// as it leaves, dulled, dulled and without its bottom, -
    ring: Vec<[f32; 4]>,
    direct: [Tap; 2],
    road: [Tap; 2],
    /// a tail pipe's sound that goes up to the bumper's underside first
    under: Option<[Tap; 2]>,
    /// ... which a sheet of half a metre does only to waves shorter than it
    floor: f32,
    floor_a: f32,
}

pub struct Scene {
    paths: Vec<Path>,
    at: usize,
    /// the far verge of the road (behind the car only): see `verge`
    side: Option<Side>,
}

/// Verges, kerbs, a hedge or a barrier some 4 and 7 m to the sides: a weak,
/// dull return 20-25 dB under the direct sound.  Enough that the car stands
/// on a road and not in an anechoic room; no more is claimed, because a road
/// has no reverberation.  (Estimate; reflection 0.3 of the pressure, range
/// 0 for a field .. 0.8 for a wall.)
struct Side {
    ring: Vec<[f32; LAYERS]>,
    lp: [f32; LAYERS],
    a: f32,
    tap: [Tap; 2],
}

struct Place {
    ear: P3,
    look: P3,
    /// how much an ear favours its own side
    width: f64,
    /// nearest a source is taken (m)
    near: f64,
    verge: bool,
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

fn place(view: View, rig: &Rig) -> Place {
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
            Place { ear: [x, tail - 3.0, 1.5], look: [0.0, 1.0, 0.0], width: 0.45, near: 0.3, verge: true }
        }
        // the camera pod on top of the roll hoop, just behind the airbox's lip
        (View::Cabin, _) => Place { ear: [0.0, -0.12, 1.28], look: [0.0, 1.0, 0.0], width: 0.30, near: 0.3, verge: false },
        // leaning over the open bay from outside the car, a metre from the engine
        (View::Bay, _) => {
            let out = if e[1] > 0.0 { 1.0 } else { -1.0 };
            let d: P3 = [0.35, 0.60 * out, 0.72];
            Place {
                ear: [e[0] + d[0], e[1] + d[1], e[2] + d[2]],
                look: [0.0, -out, 0.0],
                width: 0.30,
                near: 0.3,
                verge: false,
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
        let src = sources(cfg, rig);
        // the nearest arrival defines time zero: the flight everything shares
        // would only be heard as a lazy throttle
        let first = src
            .iter()
            .flat_map(|(_, s)| ears.iter().map(|e| dist(*s, *e)))
            .fold(f64::INFINITY, f64::min);

        let paths = src
            .into_iter()
            .map(|(feed, s)| {
                let r = dist(s, p.ear);
                let to: P3 = std::array::from_fn(|i| (p.ear[i] - s[i]) / r);
                let bay = matches!(feed, Feed::Block | Feed::HeaderShell | Feed::IntakeShell | Feed::Casing);
                let mouth_of = match feed {
                    Feed::Tip(k) => Some((rig.tips[k].radius, rig.tips[k].dir)),
                    Feed::Intake | Feed::AtIntake => Some((intake_radius(cfg, rig), intake_dir(rig, cfg))),
                    _ => None,
                };
                let around = |edge: P3| (dist(s, edge) + dist(edge, p.ear) - r).max(0.0);
                let mag = |f: f64| {
                    let mut g = 10f64.powf(-air_db(f) * r / 20.0);
                    if let Some((a, dir)) = mouth_of {
                        g *= mouth(f, a, to[0] * dir[0] + to[1] * dir[1] + to[2] * dir[2]);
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
                            Feed::Tip(_) => {}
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
                // The mouth sits under the bumper, some 14 cm below a hard
                // underside 30-60 cm deep: part of the sound goes up to it,
                // down to the road and up again (an image of the image; 0.45
                // of the pressure, range 0.3-0.7).  It is what keeps a real
                // tail pipe from being a point over a mirror, with one deep
                // hole near 600 Hz and a nasal hump between that and the next.
                let under = (view == View::Chase && rig.body == Body::Car && matches!(feed, Feed::Tip(_))).then(|| {
                    let deep = [s[0], s[1], -(s[2] + 2.0 * 0.14)];
                    [tap(deep, 0, 0.45), tap(deep, 1, 0.45)]
                });
                let n = road.iter().chain(under.iter().flatten()).chain(&direct).map(|t| t.reach()).max().unwrap_or(8) + 1;
                Path {
                    feed,
                    layer: feed.layer(),
                    shape,
                    dull: 0.0,
                    dull_a: one_pole(900.0, sr),
                    ring: vec![[0.0; 4]; n.next_power_of_two()],
                    direct,
                    road,
                    under,
                    floor: 0.0,
                    floor_a: one_pole(340.0, sr),
                }
            })
            .collect();
        let side = p.verge.then(|| {
            let far = |d: f64| 2.0 * (d * d + 2.6f64.powi(2)).sqrt();
            let direct = 3.3;
            let tap = [4.0, 7.0].map(|d| {
                let r = far(d);
                Tap::new((r - direct) / C_AIR * sr, 0.3 * direct / r)
            });
            Side {
                ring: vec![[0.0; LAYERS]; (tap[1].reach() + 1).next_power_of_two()],
                lp: [0.0; LAYERS],
                a: one_pole(2500.0, sr),
                tap,
            }
        });
        Scene { paths, at: 0, side }
    }

    #[inline]
    pub fn step(&mut self, bus: &Bus) -> Ears {
        let mut out = [[0.0f32; 2]; LAYERS];
        self.at = self.at.wrapping_add(1);
        let at = self.at;
        for p in &mut self.paths {
            let x = p.shape.run(p.feed.read(bus));
            p.dull += p.dull_a * (x - p.dull);
            let mask = p.ring.len() - 1;
            p.floor += p.floor_a * (p.dull - p.floor);
            p.ring[at & mask] = [x, p.dull, p.dull - p.floor, 0.0];
            for e in 0..2 {
                out[p.layer][e] += p.direct[e].read(&p.ring, at, 0) + p.road[e].read(&p.ring, at, 1);
            }
            if let Some(u) = &p.under {
                for e in 0..2 {
                    out[p.layer][e] += u[e].read(&p.ring, at, 2);
                }
            }
        }
        if let Some(s) = &mut self.side {
            let mask = s.ring.len() - 1;
            for l in 0..LAYERS {
                s.lp[l] += s.a * (0.5 * (out[l][0] + out[l][1]) - s.lp[l]);
            }
            s.ring[at & mask] = s.lp;
            for (l, o) in out.iter_mut().enumerate() {
                let (a, b) = (s.tap[0].read(&s.ring, at, l), s.tap[1].read(&s.ring, at, l));
                o[0] += a + 0.4 * b;
                o[1] += 0.4 * a + b;
            }
        }
        out
    }

    pub fn clear(&mut self) {
        for p in &mut self.paths {
            p.shape.clear();
            p.dull = 0.0;
            p.floor = 0.0;
            p.ring.fill([0.0; 4]);
        }
        if let Some(s) = &mut self.side {
            s.lp = [0.0; LAYERS];
            s.ring.fill([0.0; LAYERS]);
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
        s.side = None;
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
