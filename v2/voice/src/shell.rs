//! The car's body as an instrument: force at a mount in, pressure at the
//! driver's ear out.
//!
//! ```text
//! force on the mount / strut / hanger bracket
//!   -> bending modes of the body's panels (dash, floors, roof, glass ...)
//!   -> the air they push
//!   -> the cabin's own modes (first one at 60-100 Hz) -> two ears
//! ```
//!
//! Panel and cabin modes are computed (plate and box formulas on an ordinary
//! car's dimensions, picked by layout and mass).  What cannot be computed from
//! a cfg is the overall sensitivity; it is anchored to what the industry
//! measures as the body's noise transfer function, P/F.  The usual target is a
//! CEILING: no peak of a good trimmed body over ~55-60 dB re 20 uPa per newton
//! at its mounts.  Between the peaks it is some 10 dB lower, so the average
//! over 30-300 Hz is ~49 (range 45-52).  A stiffly mounted sports car runs
//! several dB above, a stripped racer more.  Below ~500 Hz
//! this path carries most of an engine's cabin noise (Honda R&D Technical
//! Review 18-1, 2006), above it the airborne path does.

use crate::scene::{dist, C_AIR};
use crate::shape::{Cx, Mode};
use v2_base::rig::P3;
use v2_base::{Body, Bus, Cfg, Rig};
use v2_metal::size::Size;

/// Forces: mount left, mount right, strut, hanger.
pub const PATHS: usize = 4;
const PANELS: usize = 7;
const PER_PANEL: usize = 4;
const N: usize = PANELS * PER_PANEL;
/// cabin modes, the uniform one included
const AIR: usize = 11;
const RHO: f64 = 1.2;
/// above this the panels' own mass thins out what they radiate directly
const NEAR_HZ: f64 = 900.0;

struct Panel {
    at: P3,
    /// sides and thickness (m); density and stiffness: steel or glass
    size: (f64, f64, f64),
    glass: bool,
    /// beads, curvature and frames raise a flat plate's pitch
    stiff: f64,
}

/// The interior as a box: x across, y along, z up; `ear` inside it.
struct Cabin {
    l: [f64; 3],
    ear: P3,
    /// where the box begins (its corner in car axes)
    origin: P3,
}

fn cabin_of(cfg: &Cfg, rig: &Rig) -> Cabin {
    // length: a two-seater ends behind the seats, a saloon at the boot
    let len = match rig.body {
        Body::Truck => 1.9,
        Body::Aircraft => 1.6,
        _ if cfg.engine_layout != "front" => 1.75,
        // 2.2 m for a small coupe .. 2.9 for a big saloon, by mass
        _ => (1.0 + cfg.vehicle_mass / 1100.0).clamp(2.1, 2.9),
    };
    let l = [1.42, len, if rig.body == Body::Truck { 1.5 } else { 1.12 }];
    // the firewall stands 1.15 m ahead of the driver's ear
    let front = rig.driver_ear[1] + if cfg.engine_layout == "front" { 1.15 } else { 1.05 };
    Cabin { l, ear: rig.driver_ear, origin: [-0.71, front - len, rig.driver_ear[2] + 0.17 - l[2]] }
}

impl Cabin {
    fn shape(&self, m: [usize; 3], p: P3) -> f64 {
        (0..3)
            .map(|i| {
                let u = ((p[i] - self.origin[i]) / self.l[i]).clamp(0.0, 1.0);
                (std::f64::consts::PI * m[i] as f64 * u).cos()
            })
            .product()
    }
}

pub struct Shell {
    panel: [Mode; N],
    /// how hard each force drives each panel mode
    push: [[f64; PATHS]; N],
    air: Vec<Mode>,
    /// how each panel mode's volume velocity drives each cabin mode
    into: Vec<[f64; N]>,
    ears: Vec<[f64; 2]>,
    /// Panels radiating at the head directly: what is left above the cabin's
    /// separate modes.  A small source's pressure follows the RATE of its
    /// volume flow, so this stays level above the panels' pitches where the
    /// flow itself falls; from NEAR_HZ on 12 dB per octave down.
    near: [f64; 2],
    near_slow: f64,
    near_lp: f64,
    near_a: f64,
    /// Pa per N, overall
    scale: f64,
    /// share of outside sound that also rings the cabin's modes
    leak: Vec<f64>,
    pub layers_air: Vec<[Mode; crate::scene::LAYERS]>,
}

/// Mean P/F over 30-300 Hz, dB re 20 uPa/N, at the mounts.
pub fn sensitivity(cfg: &Cfg, rig: &Rig) -> f64 {
    let stripped = cfg.straight_cut && !cfg.has_cat;
    match rig.body {
        // carbon tub, engine bolted to it as a stressed member, microphone in
        // a housing on the hoop (estimate, 50-62)
        Body::Formula => 56.0,
        Body::Truck => 50.0,
        Body::Aircraft => 60.0,
        Body::Car => {
            let base = 49.0;
            let trim = if stripped { 6.0 } else { -((cfg.vehicle_mass - 1500.0) / 250.0).clamp(-1.0, 3.0) };
            // an engine right behind the seats, on a subframe: short, stiff
            // load paths and harder mounting points (estimate, 3-7; recorded from
            // inside a Murcielago, orders 1 to 2 are where 3 puts them)
            let near = if cfg.engine_layout != "front" { 3.0 } else { 0.0 };
            base + trim + near
        }
    }
}

/// The torque rod of a transverse engine pulls the subframe fore and aft, the
/// direction in which a body answers least: 6.7 dB below up and down over
/// 30-300 Hz, 10 over 30-170 (source: Honda R&D Technical Review 17-2, 2005,
/// p. 92, fig. 9, a front-drive four, read off the plot +-1 dB).  Any other
/// layout holds roll with up-and-down mounts.
pub fn fore_and_aft(cfg: &Cfg, rig: &Rig) -> f64 {
    if Size::new(cfg, rig).transverse { 10f64.powf(-6.7 / 20.0) } else { 1.0 }
}

impl Shell {
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Shell {
        let open = rig.body == Body::Formula;
        let cab = cabin_of(cfg, rig);
        let (o, l) = (cab.origin, cab.l);
        let at = |x: f64, y: f64, z: f64| -> P3 { [o[0] + x * l[0], o[1] + y * l[1], o[2] + z * l[2]] };
        // (0..1 across, 0 = rear .. 1 = firewall, floor .. roof)
        let steel = |at: P3, a: f64, b: f64, h: f64, stiff: f64| Panel { at, size: (a, b, h), glass: false, stiff };
        let glass = |at: P3, a: f64, b: f64, h: f64, stiff: f64| Panel { at, size: (a, b, h), glass: true, stiff };
        // stiffening: measured first modes of car panels sit at 45-120 Hz,
        // 4-9 times a flat plate's (estimate per panel inside that)
        let panels: [Panel; PANELS] = [
            steel(at(0.5, 1.0, 0.35), 0.45, 0.70, 0.0010, 4.5),
            steel(at(0.2, 0.7, 0.0), 0.50, 0.60, 0.0008, 6.5),
            steel(at(0.8, 0.7, 0.0), 0.50, 0.52, 0.0008, 6.5),
            steel(at(0.5, 0.5, 1.0), 0.42, 1.10, 0.0008, 4.2),
            steel(at(0.5, 0.0, 0.4), 0.40, 0.62, 0.0008, 5.0),
            steel(at(0.5, 0.25, 0.0), 0.46, 0.48, 0.0008, 5.5),
            glass(at(0.5, 0.95, 0.85), 0.65, 1.25, 0.0050, 1.7),
        ];
        let e = rig.engine_pos;
        let from: [P3; PATHS] = [
            [e[0] - 0.40, e[1], 0.45],
            [e[0] + 0.40, e[1], 0.45],
            rig.gearbox_pos,
            [rig.exhaust_mid[0], rig.exhaust_mid[1] - 0.3, 0.3],
        ];
        const MN: [(f64, f64); PER_PANEL] = [(1.0, 1.0), (1.0, 2.0), (2.0, 1.0), (1.0, 3.0)];
        let mut panel = [Mode::default(); N];
        let mut push = [[0.0; PATHS]; N];
        let mut area = [0.0; N];
        for (i, p) in panels.iter().enumerate() {
            let (a, b, h) = p.size;
            let (young, rho, nu) = if p.glass { (7.0e10, 2500.0, 0.23) } else { (2.1e11, 7800.0, 0.3) };
            let d = young * h.powi(3) / (12.0 * (1.0 - nu * nu));
            // bitumen pads and carpet weigh about as much as half the steel
            let surf = rho * h + if p.glass { 0.0 } else { 3.5 };
            for (j, (m, n)) in MN.iter().enumerate() {
                let k = i * PER_PANEL + j;
                let flat = std::f64::consts::FRAC_PI_2 * (d / surf).sqrt() * ((m / a).powi(2) + (n / b).powi(2));
                // the higher modes gain less from the beads
                let f = flat * if j == 0 { p.stiff } else { 0.75 * p.stiff };
                let zeta = if open { 0.03 } else { 0.06 };
                panel[k] = Mode::new(f, zeta, sr);
                // a (1,1) mode moves air, a (1,2) mostly shuffles it about; a
                // real edge is neither simply supported nor even
                area[k] = a * b * [0.40, 0.13, 0.13, 0.14][j];
                let mass = surf * a * b / 4.0;
                for (q, s) in from.iter().enumerate() {
                    // bending waves spread through the frame: nearer bracket,
                    // stronger drive; which way round is the mode shape's
                    // business, fixed here by a phase that differs from
                    // bracket to bracket
                    let r = dist(*s, p.at);
                    let turn = (1.9 * q as f64 + 2.3 * j as f64 + 1.1 * i as f64).cos();
                    push[k][q] = turn.signum() * (0.35 + 0.65 * turn.abs()) / (0.6 + r) / mass;
                }
            }
        }
        // cabin modes: the uniform one (air spring, leaking through vents and
        // soft walls below ~25 Hz), then the box's in order of pitch
        let mut list: Vec<([usize; 3], f64)> = Vec::new();
        for x in 0..2 {
            for y in 0..4 {
                for z in 0..2 {
                    if x + y + z > 0 {
                        // seats and the boot behind them lower the box's
                        // figures by a tenth
                        let f = 0.9 * C_AIR / 2.0
                            * ((x as f64 / l[0]).powi(2) + (y as f64 / l[1]).powi(2) + (z as f64 / l[2]).powi(2)).sqrt();
                        list.push(([x, y, z], f));
                    }
                }
            }
        }
        list.sort_by(|a, b| a.1.total_cmp(&b.1));
        list.truncate(AIR - 1);
        list.insert(0, ([0, 0, 0], 25.0));
        let volume = l[0] * l[1] * l[2];
        let head = [-0.0875, 0.0875].map(|h| [cab.ear[0] + h, cab.ear[1], cab.ear[2]]);
        let mut air = Vec::new();
        let mut into = Vec::new();
        let mut ears = Vec::new();
        let mut leak = Vec::new();
        // the engine's partition is where outside sound enters
        let door = at(0.5, if cfg.engine_layout == "front" { 1.0 } else { 0.0 }, 0.5);
        for (m, f) in &list {
            let uniform = m.iter().all(|i| *i == 0);
            // trimmed cabins: 5-15 % of critical
            let zeta = if uniform { 0.7 } else { 0.10 };
            let mode = Mode::new(*f, zeta, sr);
            let norm = m.iter().map(|i| if *i == 0 { 1.0 } else { 2.0 }).product::<f64>();
            let k = RHO * C_AIR * C_AIR / volume * norm;
            let phi = head.map(|h| cab.shape(*m, h));
            into.push(std::array::from_fn(|k| cab.shape(*m, panels[k / PER_PANEL].at) * area[k]));
            ears.push(phi.map(|p| p * k));
            // outside sound: at resonance as strong again as what came straight in
            leak.push(if uniform { 0.0 } else { cab.shape(*m, door) * 2.0 * mode.zeta * mode.w });
            air.push(mode);
        }
        let layers_air = air.iter().map(|m| [*m; crate::scene::LAYERS]).collect();
        let mut s = Shell {
            panel, push, air, into, ears, near: [0.0; 2], near_slow: 0.0, near_lp: 0.0,
            // the backward step: exact slope for the rate taken below NEAR_HZ
            near_a: 1.0 / (1.0 + sr / (2.0 * std::f64::consts::PI * NEAR_HZ)),
            scale: 1.0, leak, layers_air,
        };
        if open {
            // no cabin: only the panels themselves
            s.ears.iter_mut().for_each(|e| *e = [0.0; 2]);
        }
        // Two anchors.  The overall sensitivity over 30-300 Hz ...
        let mean = |s: &Shell, a: f64, b: f64| {
            let (mut sum, mut count) = (0.0, 0.0);
            for q in 0..PATHS {
                let mut f = a;
                while f <= b {
                    sum += 20.0 * (s.at(q, f).max(1e-12) / 20e-6).log10();
                    count += 1.0;
                    f *= 1.03;
                }
            }
            sum / count
        };
        // ... and the crowd of panel and cabin modes that a list of a few
        // dozen leaves out: measured P/F stays within some 8 dB of its low
        // values up to 800 Hz (estimate, 5-15), then falls 12 dB per octave.
        // It radiates at the head from the panels nearby.
        let want = sensitivity(cfg, rig);
        let share = |s: &mut Shell, k: f64| s.near = [0.9 * k, k];
        share(&mut s, 1.0);
        if !open {
            let (mut lo, mut hi) = (-4.0f64, 4.0f64); // log10
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                share(&mut s, 10f64.powf(mid));
                if mean(&s, 400.0, 800.0) - mean(&s, 30.0, 300.0) < -8.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
        }
        s.scale = 10f64.powf((want - mean(&s, 30.0, 300.0)) / 20.0);
        // after the anchor, which is for the up-and-down points
        let rod = fore_and_aft(cfg, rig);
        s.push.iter_mut().for_each(|p| p[2] *= rod);
        s
    }

    /// |P/F| at the left ear for one path, Pa/N.
    pub fn at(&self, path: usize, f: f64) -> f64 {
        let w = 2.0 * std::f64::consts::PI * f;
        let v: [Cx; N] = std::array::from_fn(|k| self.panel[k].at(w).scale(self.push[k][path]));
        let mut p = Cx::default();
        for (n, m) in self.air.iter().enumerate() {
            let mut q = Cx::default();
            for k in 0..N {
                q = q.add(v[k].scale(self.into[n][k]));
            }
            p = p.add(m.at(w).mul(q).scale(self.ears[n][0]));
        }
        let mut d = Cx::default();
        for (k, x) in v.iter().enumerate() {
            d = d.add(x.scale(if k % 2 == 0 { 1.0 } else { -1.0 }));
        }
        let fall = w / (2.0 * std::f64::consts::PI * NEAR_HZ);
        // rate of flow, twice rounded off
        let lp = Cx(0.0, fall).div(Cx(1.0, fall).mul(Cx(1.0, fall)));
        p.add(d.mul(lp).scale(self.near[0])).abs() * self.scale
    }

    /// Forces on the bus -> pressure at the two ears.
    #[inline]
    pub fn struck(&mut self, bus: &Bus) -> [f32; 2] {
        let m = &bus.metal;
        let f = [m.mount[0] as f64, m.mount[1] as f64, m.strut as f64, m.hanger as f64];
        let mut v = [0.0f64; N];
        let mut d = 0.0;
        for k in 0..N {
            let p = &self.push[k];
            v[k] = self.panel[k].run(p[0] * f[0] + p[1] * f[1] + p[2] * f[2] + p[3] * f[3]);
            d += if k % 2 == 0 { v[k] } else { -v[k] };
        }
        let mut out = [0.0f64; 2];
        for ((air, into), e) in self.air.iter_mut().zip(&self.into).zip(&self.ears) {
            let q: f64 = v.iter().zip(into).map(|(a, b)| a * b).sum();
            let p = air.run(q);
            out[0] += p * e[0];
            out[1] += p * e[1];
        }
        self.near_slow += self.near_a * (d - self.near_slow);
        self.near_lp += self.near_a * (d - self.near_slow - self.near_lp);
        for e in 0..2 {
            out[e] = (out[e] + self.near_lp * self.near[e]) * self.scale;
        }
        [out[0] as f32, out[1] as f32]
    }

    /// What outside sound, once inside, adds by ringing the cabin's modes.
    #[inline]
    pub fn ring(&mut self, layer: usize, x: f32) -> [f32; 2] {
        let mut out = [0.0f64; 2];
        for (n, m) in self.layers_air.iter_mut().enumerate().skip(1) {
            let y = m[layer].run(x as f64) * self.leak[n];
            // ears[] carries the modal shape times a constant
            let k = self.ears[n];
            let c = 1.0 / self.ears[0][0];
            out[0] += y * k[0] * c;
            out[1] += y * k[1] * c;
        }
        [out[0] as f32, out[1] as f32]
    }

    pub fn clear(&mut self) {
        self.panel.iter_mut().for_each(|m| m.clear());
        self.air.iter_mut().for_each(|m| m.clear());
        self.layers_air.iter_mut().flatten().for_each(|m| m.clear());
        self.near_slow = 0.0;
        self.near_lp = 0.0;
    }
    /// Pitches of the cabin's modes, Hz.
    pub fn air_modes(&self) -> Vec<f64> {
        self.air.iter().map(|m| m.w / (2.0 * std::f64::consts::PI)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;

    #[test]
    fn transfer_functions_are_a_car_s() {
        let fleet = testkit::fleet();
        for key in testkit::CHECK {
            let c = Cfg::from_fleet(&fleet, key).unwrap();
            let r = Rig::new(&c);
            let s = Shell::new(&c, &r, 48_000.0);
            for q in 0..PATHS {
                let db = |f: f64| 20.0 * (s.at(q, f) / 20e-6).log10();
                let band = |a: f64, b: f64| {
                    let v: Vec<f64> = (0..200).map(|i| db(a * (b / a).powf(i as f64 / 199.0))).collect();
                    (v.iter().sum::<f64>() / 200.0, v.iter().cloned().fold(f64::MIN, f64::max))
                };
                let (low, top) = band(30.0, 300.0);
                assert!((34.0..72.0).contains(&low), "{key} path {q}: mean {low:.1}");
                assert!(top < low + 28.0, "{key} path {q}: peak {top:.1} over {low:.1}");
                let (high, _) = band(2000.0, 4000.0);
                assert!(high < low - 8.0, "{key} path {q}: {high:.1} at 2-4k, {low:.1} low");
            }
            // the paths together land on the anchor
            let all: f64 = (0..PATHS)
                .flat_map(|q| (0..100).map(move |i| (q, 30.0 * 10f64.powf(i as f64 / 99.0))))
                .map(|(q, f)| 20.0 * (s.at(q, f) / if q == 2 { fore_and_aft(&c, &r) } else { 1.0 } / 20e-6).log10())
                .sum::<f64>()
                / (100.0 * PATHS as f64);
            assert!((all - sensitivity(&c, &r)).abs() < 1.0, "{key}: {all:.1} on average");
            if r.body == Body::Car {
                let f1 = s.air_modes()[1];
                assert!((45.0..110.0).contains(&f1), "{key}: first cabin mode {f1:.0} Hz");
            }
        }
    }

    #[test]
    fn the_filter_does_what_the_formula_says() {
        let sr = 48_000.0;
        let c = Cfg::from_fleet(&testkit::fleet(), "aven").unwrap();
        let r = Rig::new(&c);
        let mut s = Shell::new(&c, &r, sr);
        for f in [45.0, 90.0, 210.0, 700.0] {
            s.clear();
            let w = 2.0 * std::f64::consts::PI * f / sr;
            let mut b = Bus::default();
            let (mut a, mut q) = (0.0, 0.0);
            for n in 0..48_000 {
                b.metal.mount[0] = (w * n as f64).sin() as f32;
                let y = s.struck(&b)[0] as f64;
                if n >= 24_000 {
                    a += y * (w * n as f64).sin();
                    q += y * (w * n as f64).cos();
                }
            }
            let got = a.hypot(q) / 12_000.0;
            let want = s.at(0, f);
            assert!((20.0 * (got / want).log10()).abs() < 0.5, "{f} Hz: {got} vs {want}");
        }
    }
}
