//! The driver's seat of a closed car.
//!
//! Two separate ways in:
//!   * through solid metal: `Shell` (mount, strut and hanger forces);
//!   * through the air: each source to the partition nearest to it, through
//!     that partition (mass law, a second leaf of trim, holes), to each ear.
//! Plus the intake sound channel of a car that has one.
//!
//! How tight a cabin is, is the one free number.  `cabin_nr_db` gives it as
//! the whole body's A-weighted isolation; where the cfg says 0 it comes from
//! what kind of car it is.  Measured full-throttle levels at the ear set the
//! scale: 91 dB(A) in an Aventador (Car and Driver, 2012), mid 70s in a
//! family hatchback.

use crate::bay::{Bay, Space};
use crate::scene::{dist, one_pole, sources, Ears, Feed, C_AIR, INTAKE, LAYERS, METAL};
use crate::shape::{Shape, Tap};
use crate::shell::Shell;
use v2_base::dsp::Biquad;
use v2_base::rig::P3;
use v2_base::{Body, Bus, Cfg, Rig};

struct Way {
    feed: Feed,
    layer: usize,
    shape: Shape,
    ring: Vec<[f32; 1]>,
    tap: [Tap; 2],
}

/// A pipe from the intake manifold through a membrane into the cabin.
struct Channel {
    band: [Biquad; 2],
    /// the same filters at rest, to go back to
    rest: [Biquad; 2],
    gain: f32,
}

/// What stands in front of the bulkhead, and its way from there to each ear.
struct Wall {
    bay: Bay,
    ring: Vec<[f32; 2 * LAYERS]>,
    tap: [[Tap; 2]; 2],
}

pub struct Cabin {
    ways: Vec<Way>,
    wall: Option<Wall>,
    pub shell: Shell,
    channel: Option<Channel>,
    /// glass and dash send the sound back once more, a few ms later
    echo: Vec<[f32; LAYERS]>,
    echo_lp: [f32; LAYERS],
    echo_a: f32,
    echo_tap: [[Tap; 2]; 2],
    /// the place outside, through glass and roof
    place: [[Shape; 2]; LAYERS],
    at: usize,
}

/// Windows and roof that the sound of a place falls on from all round (m^2; some
/// 2.5 of glass and 1.5 of roof, half of it in the way of any one direction).
const GLASS: f64 = 2.0;

/// A-weighted isolation of the body, outside the partition to the ear, dB.
pub fn isolation(cfg: &Cfg, rig: &Rig) -> f64 {
    if cfg.cabin_nr_db > 0.0 {
        return cfg.cabin_nr_db;
    }
    match rig.body {
        Body::Truck => 34.0,
        Body::Aircraft => 16.0,
        // no carpet, no seals worth the name
        _ if cfg.straight_cut && !cfg.has_cat => 18.0,
        _ => {
            // 31 for an ordinary 1.5 t car (bay ~106 dB(A) at full load, ear
            // ~75; range 28-35).  A luxury car's mass is largely glass and
            // damping; an engine behind the seats has one thin bulkhead and a
            // window in the way instead of a dash.
            let trim = ((cfg.vehicle_mass - 1500.0) / 120.0).clamp(-3.0, 7.0);
            let near = if cfg.engine_layout != "front" { -4.0 } else { 0.0 };
            31.0 + trim + near
        }
    }
}

/// Isolation (dB) of a partition of surface mass `m` with a trim leaf, and a
/// share `holes` of its area open.  `deaf`: pitch from which the cabin's lining
/// soaks up what comes in by them (Hz).
fn partition(f: f64, m: f64, trim: bool, holes: f64, deaf: f64) -> f64 {
    // below ~90 Hz a car's panels are held by their stiffness
    let g = f.max(90.0);
    let mut tl = 20.0 * (g * m).log10() - 47.0;
    if trim && f > 250.0 {
        // decoupled second leaf: 12 dB/oct on top, until the absorber and
        // flanking stop it
        tl += (12.0 * (f / 250.0).log2()).min(16.0);
    }
    // a hole opens behind carpet and foam, and seats and lining soak up more
    // of what comes in as pitch rises: 6 dB/oct above ~700 Hz.  That is why
    // measured bay-to-ear isolation climbs all the way up instead of levelling
    // out at the leaks
    let holes = holes / (1.0 + (f / deaf).powi(2));
    // S/A: about a square metre of partition into 4 m^2 of absorption
    let through = (10f64.powf(-tl.max(0.0) / 10.0) + holes).min(1.0);
    -10.0 * (through / 4.0).log10()
}

/// The holes that bring a partition's A-weighted isolation to `want`, for the
/// spectrum an engine has (falling 4 dB per octave above 250 Hz).
fn holes_for(want: f64, m: f64, deaf: f64) -> f64 {
    let nr = |holes: f64| {
        let (mut out, mut inside) = (0.0, 0.0);
        let mut f: f64 = 63.0;
        while f < 9000.0 {
            let f2 = f * f;
            let a = 20.0
                * (12194f64.powi(2) * f2 * f2
                    / ((f2 + 424.36) * ((f2 + 11599.3) * (f2 + 544496.4)).sqrt() * (f2 + 12194f64.powi(2))))
                .log10()
                + 2.0;
            let p = 10f64.powf((a - 4.0 * (f / 250.0).log2().max(0.0)) / 10.0);
            out += p;
            inside += p * 10f64.powf(-partition(f, m, true, holes, deaf) / 10.0);
            f *= 1.26;
        }
        10.0 * (out / inside).log10()
    };
    let (mut lo, mut hi) = (-7.0f64, 0.0f64); // log10
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if nr(10f64.powf(mid)) > want {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    10f64.powf(0.5 * (lo + hi))
}

impl Cabin {
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Cabin {
        let ear = rig.driver_ear;
        let ears: [P3; 2] = [-0.0875, 0.0875].map(|h| [ear[0] + h, ear[1], ear[2]]);
        let front = cfg.engine_layout == "front";
        let beside = cfg.gearbox_place == "ahead";
        // where each source's sound comes through, and what it meets there:
        // (point, kg/m^2, trimmed)
        let firewall = if front { [0.0, ear[1] + 1.05, ear[2] - 0.45] } else { [0.0, ear[1] - 0.45, ear[2] - 0.2] };
        // 700 Hz with a dash and its carpets in between.  With the engine behind the
        // seats it is a bare panel and a pane of glass at the back of one's
        // head, two seats and little else to drink the top (recorded from inside a
        // Murcielago, 4 kHz is 5 dB under 1 kHz and not 13)
        let deaf = if front { 700.0 } else { 1600.0 };
        let holes = holes_for(isolation(cfg, rig), 11.0, deaf);
        let door = |feed: Feed, s: P3| -> (P3, f64, bool) {
            match feed {
                // a mouth that was led to the side: the window above it
                Feed::Tip(_) if cfg.exhaust_design.is_some() && rig.body == Body::Car && s[1] > ear[1] - 1.5 => {
                    ([0.72 * if s[0] < 0.0 { -1.0 } else { 1.0 }, s[1].clamp(ear[1] - 0.6, ear[1] + 0.6), ear[2]], 10.0, false)
                }
                Feed::Tip(_) => {
                    // the rear window: right behind the seats, or a boot away
                    let y = if front { ear[1] - 1.5 } else { ear[1] - 0.5 };
                    ([0.4 * s[0], y, ear[2]], 10.0, false)
                }
                Feed::Intake | Feed::AtIntake if front => ([0.4 * s[0], ear[1] + 0.95, ear[2] - 0.1], 12.0, false),
                Feed::Intake | Feed::AtIntake if cfg.engine_layout == "mid" => ([0.68, ear[1] - 0.1, ear[2]], 10.0, false),
                // in the tunnel at the driver's hip: a thin lid over it, a shift gate
                // in that
                Feed::Gearbox if beside => ([ear[0] + 0.24, ear[1], s[2] + 0.2], 5.0, false),
                Feed::PipeShell | Feed::Gearbox => ([0.0, (s[1]).clamp(ear[1] - 0.8, ear[1] + 0.8), ear[2] - 0.85], 11.0, true),
                _ => (firewall, 11.0, true),
            }
        };
        let list = sources(cfg, rig);
        let len = |s: P3, d: P3, e: P3| dist(s, d) + dist(d, e);
        let first = list
            .iter()
            .flat_map(|(f, s)| ears.iter().map(move |e| (*f, *s, *e)))
            .map(|(f, s, e)| len(s, door(f, s).0, e))
            .fold(f64::INFINITY, f64::min);
        // the bay is a box: its walls send the sound round again.  At the
        // bulkhead that comes to +4 dB (range 2-8) over a bare engine, which is
        // what `isolation` was set with, so it stays the level; when it
        // arrives, at which pitch and on which side is the bay's own
        let wall = Space::new(cfg, rig).map(|s| {
            let held: Vec<f64> = list.iter().filter(|(f, _)| s.holds(*f)).map(|(_, p)| dist(*p, firewall).max(0.5)).collect();
            let level = 1.58 * (held.iter().map(|r| r.powi(-2)).sum::<f64>() / held.len() as f64).sqrt();
            let through = Shape::fit(|f| 10f64.powf(-partition(f, 11.0, true, holes, deaf) / 20.0), sr);
            let tap = [0, 1].map(|i: usize| {
                [-0.35, 0.35].map(|x| {
                    let d = [firewall[0] + x, firewall[1], firewall[2]];
                    let side = (d[0] - ear[0]) / dist(d, ear);
                    let own = if i == 0 { -side } else { side };
                    // half the pressure squared through each half
                    Tap::new((dist(d, ears[i]) + 0.5 - first) .max(0.0) / C_AIR * sr + 2.0, (1.0 + 0.2 * own) * 0.5f64.sqrt())
                })
            });
            let n = tap.iter().flatten().map(|t| t.reach()).max().unwrap_or(8) + 1;
            (Wall { bay: Bay::bulkhead(&s, &list, firewall, level, through, sr), ring: vec![[0.0; 2 * LAYERS]; n.next_power_of_two()], tap }, s)
        });
        let ways = list
            .into_iter()
            .filter(|(f, _)| !wall.as_ref().is_some_and(|(_, s)| s.holds(*f)))
            .map(|(feed, s)| {
                let (d, m, trim) = door(feed, s);
                let hip = feed == Feed::Gearbox && beside;
                let r = dist(s, d).max(if hip { 0.3 } else { 0.5 });
                // the bay is a box: its walls send the sound round once more
                // (+4 dB, range 2-8)
                let bay = matches!(feed, Feed::Block | Feed::HeaderShell | Feed::IntakeShell | Feed::Casing);
                let build = if hip || bay && rig.body != Body::Aircraft { 1.58 } else { 1.0 };
                let mag = |f: f64| {
                    let mut g = build / r * 10f64.powf(-partition(f, m, trim, holes, deaf) / 20.0);
                    if matches!(feed, Feed::Intake | Feed::AtIntake) {
                        g *= crate::scene::nose(f, cfg, rig);
                    }
                    if let Feed::Tip(k) = feed {
                        // the mouths point away from the car
                        let t = &rig.tips[k];
                        let to: P3 = std::array::from_fn(|i| (d[i] - s[i]) / dist(s, d).max(0.01));
                        g *= crate::scene::tail_pipe(f, t.radius, to[0] * t.dir[0] + to[1] * t.dir[1] + to[2] * t.dir[2]);
                    }
                    g
                };
                let tap = [0, 1].map(|i: usize| {
                    let side = (d[0] - ear[0]) / dist(d, ear);
                    let own = if i == 0 { -side } else { side };
                    Tap::new((len(s, d, ears[i]) - first) / C_AIR * sr + 2.0, 1.0 + 0.2 * own)
                });
                let n = tap[0].reach().max(tap[1].reach()) + 1;
                Way { feed, layer: feed.layer(), shape: Shape::fit(mag, sr), ring: vec![[0.0]; n.next_power_of_two()], tap }
            })
            .collect();

        let channel = (cfg.sound_channel_lo_hz > 0.0).then(|| {
            let (lo, hi) = (cfg.sound_channel_lo_hz, cfg.sound_channel_hi_hz.max(cfg.sound_channel_lo_hz * 1.4));
            // a membrane (or a soundboard) between the plenum and the pipe
            // lets a part of the pressure by in its band (-25 dB, range -12
            // to -30: not published; the lower half on Leo's word); the pipe then is a piston of its own
            // bore, p = rho w S u / (2 pi r) with u = p / (rho c)
            let mid = (lo * hi).sqrt();
            let bore = std::f64::consts::FRAC_PI_4 * (cfg.sound_channel_d_mm * 1e-3).powi(2) * cfg.sound_channel_ducts;
            let g = 0.056 * 2.0 * std::f64::consts::PI * mid / C_AIR * bore
                / (2.0 * std::f64::consts::PI * cfg.sound_channel_ear_m.max(0.2));
            let band = [Biquad::highpass(lo, 0.7, sr), Biquad::lowpass(hi, 0.7, sr)];
            Channel { band, rest: band, gain: g as f32 }
        });
        // side window 0.3 m from the driver's outer ear, windscreen 0.75 m
        // ahead: the only two reflections strong enough to name (0.35 and
        // 0.3 of the pressure; trim and seats drink the rest)
        let back = |m: f64, g: f64| Tap::new(m / C_AIR * sr + 1.0, g);
        Cabin {
            ways,
            wall: wall.map(|w| w.0),
            shell: Shell::new(cfg, rig, sr),
            channel,
            echo: vec![[0.0; LAYERS]; ((2.2 / C_AIR * sr) as usize + 8).next_power_of_two()],
            echo_lp: [0.0; LAYERS],
            echo_a: one_pole(3500.0, sr),
            echo_tap: [[back(0.45, 0.35), back(1.55, 0.27)], [back(0.80, 0.25), back(1.70, 0.27)]],
            place: [[Shape::fit(|f| 10f64.powf(-partition(f, 10.0, false, holes, deaf) / 20.0) * GLASS.sqrt(), sr); 2]; LAYERS],
            at: 0,
        }
    }

    pub fn step(&mut self, bus: &Bus) -> Ears {
        self.step_in(bus, None)
    }

    /// `outside`: what the walls of the place send back onto the car's body.
    #[inline]
    pub fn step_in(&mut self, bus: &Bus, outside: Option<Ears>) -> Ears {
        self.at = self.at.wrapping_add(1);
        let at = self.at;
        let mut out = [[0.0f32; 2]; LAYERS];
        for w in &mut self.ways {
            let x = w.shape.run(w.feed.read(bus));
            let mask = w.ring.len() - 1;
            w.ring[at & mask] = [x];
            out[w.layer][0] += w.tap[0].read(&w.ring, at, 0);
            out[w.layer][1] += w.tap[1].read(&w.ring, at, 0);
        }
        if let Some(w) = &mut self.wall {
            let p = w.bay.at_wall(bus);
            let mask = w.ring.len() - 1;
            w.ring[at & mask] = std::array::from_fn(|k| p[k / LAYERS][k % LAYERS]);
            for (l, o) in out.iter_mut().enumerate() {
                for e in 0..2 {
                    o[e] += w.tap[e][0].read(&w.ring, at, l) + w.tap[e][1].read(&w.ring, at, LAYERS + l);
                }
            }
        }
        if let Some(c) = &mut self.channel {
            let x = c.band[0].run(bus.gas.ac_plenum);
            let x = c.band[1].run(x) * c.gain;
            out[INTAKE][0] += x;
            out[INTAKE][1] += x;
        }
        if let Some(x) = outside {
            // both sides of the body drive the small room together
            for l in 0..LAYERS {
                for e in 0..2 {
                    out[l][e] += self.place[l][e].run(0.8 * x[l][e] + 0.6 * x[l][1 - e]);
                }
            }
        }
        let mask = self.echo.len() - 1;
        for (l, o) in out.iter_mut().enumerate() {
            let m = 0.5 * (o[0] + o[1]);
            self.echo_lp[l] += self.echo_a * (m - self.echo_lp[l]);
            self.echo[at & mask][l] = self.echo_lp[l];
            let r = self.shell.ring(l, m);
            for e in 0..2 {
                o[e] += r[e] + self.echo_tap[e][0].read(&self.echo, at, l) + self.echo_tap[e][1].read(&self.echo, at, l);
            }
        }
        let s = self.shell.struck(bus);
        out[METAL][0] += s[0];
        out[METAL][1] += s[1];
        out
    }

    pub fn clear(&mut self) {
        for w in &mut self.ways {
            w.shape.clear();
            w.ring.fill([0.0]);
        }
        if let Some(w) = &mut self.wall {
            w.bay.clear();
            w.ring.fill([0.0; 2 * LAYERS]);
        }
        if let Some(c) = &mut self.channel {
            c.band = c.rest;
        }
        self.place.iter_mut().flatten().for_each(|s| s.clear());
        self.echo.fill([0.0; LAYERS]);
        self.echo_lp = [0.0; LAYERS];
        self.shell.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;

    #[test]
    fn a_partition_is_the_mass_law_and_its_holes() {
        // one leaf, no holes: 6 dB per octave, 20 lg(f m) - 47 + 6 (S/A)
        let nr = partition(1000.0, 10.0, false, 0.0, 700.0);
        assert!((nr - (80.0 - 47.0 + 6.02)).abs() < 0.1, "{nr}");
        assert!((partition(2000.0, 10.0, false, 0.0, 700.0) - nr - 6.02).abs() < 0.05);
        // 1 % open: 20 + 6 dB below the lining's reach
        assert!((partition(400.0, 40.0, true, 0.01, 700.0) - 26.0).abs() < 1.5);
        assert!(partition(4000.0, 10.0, true, 0.01, 700.0) > 34.0);
    }

    #[test]
    fn isolation_comes_out_as_asked() {
        for want in [16.0, 24.0, 31.0] {
            let h = holes_for(want, 11.0, 700.0);
            assert!(h > 1e-7 && h < 1.0, "{want}: {h}");
        }
        assert!(holes_for(18.0, 11.0, 700.0) > holes_for(28.0, 11.0, 700.0));
    }

    #[test]
    fn metal_reaches_the_ear_by_two_ways() {
        let c = Cfg::from_fleet(&testkit::fleet(), "aven").unwrap();
        let r = Rig::new(&c);
        let mut cab = Cabin::new(&c, &r, 48_000.0);
        let mut power = |force: bool, f: f64| {
            cab.clear();
            let mut b = Bus::default();
            let mut e = 0.0;
            for n in 0..24_000 {
                let x = (2.0 * std::f64::consts::PI * f * n as f64 / 48_000.0).sin() as f32;
                if force {
                    b.metal.mount = [x; 2];
                } else {
                    b.metal.block = x;
                }
                let y = cab.step(&b)[METAL][0];
                if n > 12_000 {
                    e += y * y;
                }
            }
            10.0 * (e / 12_000.0).log10()
        };
        // both alive, and the split moves to the air as pitch rises
        let low = power(true, 80.0) - power(false, 80.0);
        let high = power(true, 2000.0) - power(false, 2000.0);
        assert!(low > high + 6.0, "{low:.1} low, {high:.1} high");
    }
}
