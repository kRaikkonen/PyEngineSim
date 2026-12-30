//! What sits between lines.  Every node takes the waves that arrive at the
//! ends it owns and returns the waves that leave, from p_end = in + out and
//! m_end = Y (in - out) (mass flow INTO the node).
//!
//! All of them conserve mass exactly and none can give out more acoustic
//! energy than it received (see tests/passive.rs), except where a source is
//! written in explicitly: turbulence and combustion.

use crate::noise::Turbulence;
use crate::thermo::{orifice, Glide, Nozzle, R_GAS};
use v2_base::P_ATM;

/// Wave variables at every line end: end = 2 * line + (0 at a, 1 at b).
pub struct Waves {
    /// arriving at the node
    pub inc: Vec<f64>,
    /// leaving the node
    pub out: Vec<f64>,
    /// admittance of the line behind the end, and its inverse
    pub y: Vec<f64>,
    pub z: Vec<f64>,
}

/// A resistance, mass and spring in series, hanging on a junction: a
/// Helmholtz resonator (neck + chamber) or the packing behind a perforated
/// wall (resistance + the air in it).
pub struct Branch {
    /// neck mass l/A (1/m), resistance (Pa s/kg), compliance V/(c^2) (kg/Pa)
    pub l: f64,
    pub r: f64,
    pub c: Glide,
    i: f64,
    v_l: f64,
    v_c: f64,
    half_t: f64,
}

impl Branch {
    pub fn new(l: f64, r: f64, c: f64, sr: f64) -> Branch {
        Branch { l, r, c: Glide::new(c), i: 0.0, v_l: 0.0, v_c: 0.0, half_t: 0.5 / sr }
    }
    /// Trapezoidal companion: flow into the branch = g (p + h).
    #[inline(always)]
    fn companion(&mut self) -> (f64, f64) {
        let xl = self.l / self.half_t;
        let xc = self.half_t / self.c.step();
        (1.0 / (xl + self.r + xc), xl * self.i + self.v_l - self.v_c - xc * self.i)
    }
    #[inline(always)]
    fn update(&mut self, p: f64, i: f64) {
        self.v_c += self.half_t / self.c.v * (i + self.i);
        self.i = i;
        self.v_l = p - self.r * i - self.v_c;
    }
    /// mass stored above ambient (kg)
    pub fn stored(&self) -> f64 {
        self.v_c * self.c.v + self.half_t * self.i
    }
}

/// A line's end at a junction, with what it loses getting there: wall
/// friction of the line, its bends, the mixing of its jet.
#[derive(Clone, Copy, Debug)]
pub struct Arm {
    pub end: usize,
    /// loss coefficients re the line's own area, of edges (a jet, a
    /// separation): into the junction, out of it
    pub k: [f64; 2],
    /// ... of friction and bends
    pub ks: f64,
    /// has any of them (an end the gas leaves by has not)
    lossy: bool,
    /// 1 / (2 rho A^2)
    q: Glide,
    /// flow into the junction last sample (kg/s)
    pub m: f64,
    /// pressure that drives it this sample
    e: f64,
    lag: Lag,
}

/// The turbulence behind a friction loss does not follow at once: a pipe's wall
/// layer and a bend's secondary flow need a few diameters to adjust, so sound
/// far above U / D passes them without paying the K rho U that slow changes
/// pay.  The part of the flow that sways about the adjusted value pays its own
/// quadratic loss instead: that is what damps a pipe with no mean flow in it.
/// Edges, where a jet leaves the wall, stay quasi-steady.
#[derive(Clone, Copy, Debug)]
pub struct Lag {
    /// flow the losses have adjusted to (kg/s)
    s: f64,
    /// running mean of |flow|: the speed at which they adjust
    mean: f64,
    /// share of it that stays from one sample to the next, 1 / (1 + rate dt)
    stay: Glide,
}

/// Rate (rad/s) at which friction and bends adjust, x U / D.  Turbulent pipe
/// flow relaxes over 3-10 diameters by the centre line and well under one near
/// the wall, where most of the drag is made: 0.5-3.
const LAG_RATE: f64 = 1.5;

impl Lag {
    fn new() -> Lag {
        Lag { s: 0.0, mean: 0.0, stay: Glide::new(0.0) }
    }
    fn aim(&mut self, rho: f64, area: f64, sr: f64, n: f64) {
        if self.s.abs() < 1e-12 {
            self.s = 0.0;
        }
        let u = self.mean / (rho * area);
        self.stay.aim(1.0 / (1.0 + LAG_RATE * u.max(2.0) / (1.13 * area.sqrt()) / sr), n);
    }
    /// Friction and bends, coefficient `q` = ks / (2 rho A^2), as `slope` m +
    /// `back` s: the adjusted flow s1 = stay s + (1 - stay) m pays q |s| s1,
    /// the sway about it q |m - s| (m - s).  The two together never drive.
    #[inline(always)]
    fn drag(&mut self, q: f64, m: f64) -> (f64, f64) {
        let stay = self.stay.step();
        let (slow, sway) = (q * self.s.abs(), q * stay * (m - self.s).abs());
        ((1.0 - stay) * slow + sway, stay * slow - sway)
    }
    #[inline(always)]
    fn follow(&mut self, m: f64) {
        let s = m + self.stay.v * (self.s - m);
        self.s = s;
        self.mean += 2e-4 * (m.abs() - self.mean);
    }
}

/// Any number of lines meeting at one pressure, with a volume and optionally
/// a branch.  With one end and no volume: a closed end.
pub struct Junction {
    pub ends: Vec<Arm>,
    /// compliance V/c^2 (kg/Pa), 0 = none
    pub cap: Glide,
    /// wave stored in the compliance (trapezoidal rule as a wave port)
    s: f64,
    pub branch: Option<Branch>,
    /// mass flow injected this sample (kg/s); cleared after use
    pub source: f64,
    pub p: f64,
    two_fs: f64,
}

impl Junction {
    pub fn new(ends: Vec<usize>, cap: f64, sr: f64) -> Junction {
        let ends = ends.into_iter().map(|end| Arm { end, k: [0.0; 2], ks: 0.0, lossy: false, q: Glide::new(0.0), m: 0.0, e: 0.0, lag: Lag::new() }).collect();
        Junction { ends, cap: Glide::new(cap), s: 0.0, branch: None, source: 0.0, p: 0.0, two_fs: 2.0 * sr }
    }
    pub fn with_branch(mut self, b: Branch) -> Junction {
        self.branch = Some(b);
        self
    }
    #[inline(always)]
    pub fn scatter(&mut self, w: &mut Waves) {
        let yc = self.cap.step() * self.two_fs;
        let mut num = 2.0 * yc * self.s + self.source;
        let mut den = yc;
        self.source = 0.0;
        for a in &mut self.ends {
            // The quadratic loss as a resistance set by the flow of the last
            // sample: never negative, so passive whatever the flow does.
            let mut y = w.y[a.end];
            a.e = 2.0 * w.inc[a.end];
            if a.lossy {
                let s = a.lag.s;
                let q = a.q.step();
                let (slope, back) = a.lag.drag(q * a.ks, a.m);
                let re = q * a.k[(a.m < 0.0) as usize] * a.m.abs() + slope;
                y /= 1.0 + re * y;
                a.e -= back * s;
            }
            a.m = y;
            num += y * a.e;
            den += y;
        }
        let mut gh = (0.0, 0.0);
        if let Some(b) = &mut self.branch {
            gh = b.companion();
            num -= gh.0 * gh.1;
            den += gh.0;
        }
        let p = num / den;
        for a in &mut self.ends {
            // a.m held the admittance seen through the loss
            a.m *= a.e - p;
            if a.lossy {
                a.lag.follow(a.m);
            }
            w.out[a.end] = w.inc[a.end] - a.m * w.z[a.end];
        }
        self.s = p - self.s;
        if let Some(b) = &mut self.branch {
            b.update(p, gh.0 * (p + gh.1));
        }
        self.p = p;
    }
    /// `line(end)`: density and area of the line behind an end.
    pub fn control(&mut self, line: impl Fn(usize) -> (f64, f64), n: f64) {
        for a in &mut self.ends {
            a.lossy = a.k[0] + a.k[1] + a.ks > 0.0;
            if a.lossy {
                let (rho, area) = line(a.end);
                a.q.aim(1.0 / (2.0 * rho * area * area), n);
                a.lag.aim(rho, area, 0.5 * self.two_fs, n);
            }
        }
    }
    /// mass held above ambient (kg)
    pub fn stored(&self) -> f64 {
        2.0 * self.cap.v * self.s + self.branch.as_ref().map_or(0.0, |b| b.stored())
    }
}

/// A series pressure loss between two lines: r1 m + K m|m| / (2 rho A^2).
/// Bends, sudden expansions and contractions, wall friction, a catalyst face,
/// a perforated plate, a flap.  Part of a separated flow's loss is unsteady:
/// that is the exhaust system's own flow noise.
pub struct Loss {
    pub a: usize,
    pub b: usize,
    /// laminar part (Pa s/kg)
    pub r1: f64,
    /// loss coefficients re `area` of edges, flow a -> b and b -> a
    pub k: [f64; 2],
    /// ... of friction and bends
    pub ks: f64,
    pub area: f64,
    /// 1 / (2 rho area^2), gliding
    pub q: Glide,
    pub turb: Option<Turbulence>,
    /// rms unsteady part of the pressure loss, re its mean
    pub unsteady: f64,
    pub m: f64,
    lag: Lag,
}

/// Fluctuating over mean drag of a bluff obstruction in a duct, all
/// frequencies: Nelson & Morfey (1981) and Oldham & Ukpoho (1990) collapse
/// orifices and flow spoilers on 0.01-0.04 at Strouhal 0.1-2.  Silencer
/// tubes with flared ends and bends without sharp edges sit at the range's low
/// end (their loss is mostly friction and slow diffusion).
pub const UNSTEADY: f64 = 0.012;

impl Loss {
    pub fn new(a: usize, b: usize, r1: f64, k_fwd: f64, k_rev: f64, area: f64) -> Loss {
        Loss { a, b, r1, k: [k_fwd, k_rev], ks: 0.0, area, q: Glide::new(1.0 / (2.0 * 0.5 * area * area)), turb: None, unsteady: 0.0, m: 0.0, lag: Lag::new() }
    }
    pub fn noisy(mut self, seed: u64, unsteady: f64, sr: f64) -> Loss {
        self.turb = Some(Turbulence::new(seed, sr));
        self.unsteady = unsteady;
        self
    }
    pub fn control(&mut self, rho: f64, sr: f64, n: f64) {
        self.q.aim(1.0 / (2.0 * rho * self.area * self.area), n);
        self.lag.aim(rho, self.area, sr, n);
        if let Some(t) = &mut self.turb {
            let u = self.m.abs() / (rho * self.area);
            // Strouhal 0.2 on the passage diameter
            t.control(0.2 * u.max(5.0) / (1.13 * self.area.sqrt()), n);
        }
    }
    #[inline(always)]
    pub fn scatter(&mut self, w: &mut Waves) {
        let (a, b) = (self.a, self.b);
        let (za, zb) = (w.z[a], w.z[b]);
        let mut x = 2.0 * (w.inc[a] - w.inc[b]);
        let q = self.q.step();
        if let Some(t) = &mut self.turb {
            let k = self.k[(self.m < 0.0) as usize] + self.ks;
            x -= t.step() * self.unsteady * k * q * self.m * self.m.abs();
        }
        let z = za + zb + self.r1;
        let (slope, back) = self.lag.drag(q * self.ks, self.m);
        let x = x - back * self.lag.s;
        let z = z + slope;
        let r2 = q * self.k[(x < 0.0) as usize];
        let m = 2.0 * x / (z + (z * z + 4.0 * r2 * x.abs()).sqrt());
        self.lag.follow(m);
        w.out[a] = w.inc[a] - m * za;
        w.out[b] = w.inc[b] + m * zb;
        self.m = m;
    }
}

/// Share of a turbine's passage a short wave runs straight through.  Behind the
/// nozzle stands a wheel whose blades turn the flow by a right angle: there is
/// no line of sight, most of the wave goes back.  Measured turbines take
/// 10-25 dB out of sound around 1-2 kHz; estimate, 0.15-0.5.
const WHEEL_OPEN: f64 = 0.3;

/// An opening with compressible, possibly choked flow between two lines (or
/// between a reservoir and a line): turbine nozzle, throttle plate.
pub struct Gate {
    pub a: Option<usize>,
    pub b: usize,
    /// a second way out for the upstream gas: the external wastegate's pipe
    pub vent: Option<usize>,
    pub nozzle: Nozzle,
    pub area: f64,
    pub vent_area: f64,
    /// upstream temperature, downstream temperature
    pub t: [f64; 2],
    /// used when there is no line upstream: absolute pressure, and the
    /// impedance of the pipe that feeds it
    pub reservoir: f64,
    pub z_res: f64,
    /// a displacement blower right behind the opening: what the opening sees
    /// downstream is the line's pressure divided by this ratio
    pub ratio: f64,
    /// inertance of the passage x sample rate, times the root of its area:
    /// 0 = a thin plate
    pub mass: f64,
    /// flow through that mass; 1 / speed of sound in the passage
    lump: f64,
    pub slow: f64,
    /// room the gas takes re its mean, square root
    pub swell: f64,
    pub m: f64,
    pub m_vent: f64,
    /// absolute pressure upstream
    pub p_up: f64,
    turb: Turbulence,
    unsteady: f64,
}

impl Gate {
    pub fn new(a: Option<usize>, b: usize, nozzle: Nozzle, unsteady: f64, seed: u64, sr: f64) -> Gate {
        Gate {
            a,
            b,
            vent: None,
            nozzle,
            area: 0.0,
            vent_area: 0.0,
            t: [300.0; 2],
            reservoir: P_ATM,
            z_res: 0.0,
            ratio: 1.0,
            mass: 0.0,
            lump: 0.0,
            slow: 1.0 / 340.0,
            swell: 1.0,
            m: 0.0,
            m_vent: 0.0,
            p_up: P_ATM,
            turb: Turbulence::new(seed, sr),
            unsteady,
        }
    }
    #[inline(always)]
    fn flow(&self, area: f64, pu: f64, zu: f64, pd: f64, zd: f64) -> f64 {
        // rarefaction can reach a fifth of an atmosphere, not a vacuum
        let (pu, pd) = (pu.max(5e3), pd.max(5e3));
        if pu >= pd {
            orifice(self.nozzle, area, R_GAS * self.t[0], pu, zu, pd, zd)
        } else {
            -orifice(self.nozzle, area, R_GAS * self.t[1], pd, zd, pu, zu)
        }
    }
    /// The gas inside the passage has to be moved too: the flow heads for its
    /// quasi-steady value with the time constant (l/A) / (resistance around).
    /// A wave shorter than the passage no longer moves it as a lump but runs
    /// through it: the mass has the duct's own c/A beside it.
    #[inline(always)]
    fn drag(&mut self, m: f64, drive: f64, z: f64, area: f64) -> f64 {
        if self.mass == 0.0 {
            return m;
        }
        // slope of a square law, and the pipes on both sides
        let r = 2.0 * (drive - z * m).abs() / (m.abs() + 1e-6) + z;
        let gl = (area + 1e-6).sqrt() / self.mass;
        let g = gl + WHEEL_OPEN * area * self.slow;
        let x = 1.0 / (g * r);
        let m = self.lump + (m - self.lump) / (1.0 + x);
        self.lump += gl / g * (m - self.lump);
        m
    }
    #[inline(always)]
    pub fn scatter(&mut self, w: &mut Waves) {
        let (pu, zu) = match self.a {
            Some(a) => (P_ATM + 2.0 * w.inc[a], w.z[a]),
            None => (self.reservoir, self.z_res),
        };
        let b = self.b;
        let zb = w.z[b];
        let area = self.area * (1.0 + self.unsteady * self.turb.step()) * self.swell;
        // With a vent, each opening gets its share of the pipe behind: two
        // pipes side by side that mix again on the way out, which can lose
        // energy but not make any.
        let share = if self.vent.is_some() { ((area + 1e-9) / (area + self.vent_area + 2e-9)).max(0.05) } else { 1.0 };
        let m = self.flow(area, pu, zu / share, (P_ATM + 2.0 * w.inc[b]) / self.ratio, zb / self.ratio);
        let m = self.drag(m, pu - P_ATM - 2.0 * w.inc[b], zu + zb, area);
        w.out[b] = w.inc[b] + m * zb;
        let mut mv = 0.0;
        if let Some(v) = self.vent {
            let zv = w.z[v];
            if self.vent_area > 0.0 {
                mv = self.flow(self.vent_area, pu, zu / (1.0 - share).max(1e-6), P_ATM + 2.0 * w.inc[v], zv);
            }
            w.out[v] = w.inc[v] + mv * zv;
        }
        if let Some(a) = self.a {
            w.out[a] = w.inc[a] - (m + mv) * zu;
        }
        self.p_up = pu - (m + mv) * zu;
        self.m = m;
        self.m_vent = mv;
    }
}

/// An open mouth: exit loss (the jet's dynamic pressure is not recovered --
/// which is also exactly the measured loss of reflection at a mouth with
/// outflow, |R| = (1-M)/(1+M)) and the radiation impedance of an unflanged
/// pipe, 0.25 (ka)^2 + j 0.61 ka, as a mass with a resistance across it.
pub struct Mouth {
    pub end: usize,
    pub radius: f64,
    /// linear series resistance (a filter element)
    pub r1: f64,
    pub q: Glide,
    /// loss coefficients, outflow and inflow
    pub k: [f64; 2],
    i_l: f64,
    p_l: f64,
    half_t: f64,
    /// mass flow out (kg/s) and its previous value
    pub m: f64,
    m1: f64,
    /// pressure just inside
    pub p: f64,
    sr: f64,
    dir_a: f64,
    dir: f64,
    turb: Option<Turbulence>,
    /// U^4 rho sqrt(A) / c0^2 x sqrt(K)/pi as a factor on m^4, gliding
    jet_k: Glide,
    /// the jet's own sound at 1 m this sample (Pa)
    pub jet: f64,
}

/// Lighthill's acoustic efficiency factor: W = K rho_j^2/rho_0 U^8 A' / c^5
/// with K = 3-10e-5 measured on clean cold jets; the low end, since an
/// exhaust's core is hot (hot low-speed jets are quieter per thrust).
const JET_K: f64 = 3e-5;

impl Mouth {
    pub fn new(end: usize, radius: f64, sr: f64) -> Mouth {
        let area = std::f64::consts::PI * radius * radius;
        Mouth {
            end,
            radius,
            r1: 0.0,
            q: Glide::new(1.0 / (2.0 * 0.5 * area * area)),
            k: [1.0, 0.5],
            i_l: 0.0,
            p_l: 0.0,
            half_t: 0.5 / sr,
            m: 0.0,
            m1: 0.0,
            p: 0.0,
            sr,
            // Averaged over all directions the pressure of a mouth stops
            // rising above ka = 2 (its radiation resistance is saturated).
            dir_a: 1.0 - (-2.0 * 343.0 / radius / sr).exp(),
            dir: 0.0,
            turb: None,
            jet_k: Glide::new(0.0),
            jet: 0.0,
        }
    }
    pub fn noisy(mut self, seed: u64) -> Mouth {
        self.turb = Some(Turbulence::new(seed, self.sr));
        self
    }
    pub fn control(&mut self, rho: f64, n: f64) {
        // a stopped engine's last breath must not end in denormals
        for v in [&mut self.i_l, &mut self.p_l, &mut self.dir, &mut self.m, &mut self.m1] {
            if v.abs() < 1e-15 {
                *v = 0.0;
            }
        }
        let area = std::f64::consts::PI * self.radius * self.radius;
        self.q.aim(1.0 / (2.0 * rho * area * area), n);
        if let Some(t) = &mut self.turb {
            let u = (self.m.abs() / (rho * area)).max(5.0);
            t.control(0.2 * u / (2.0 * self.radius), n);
            // p(1 m) = sqrt(W rho0 c0 / 4 pi); no more than sonic
            let k = (JET_K.sqrt() / std::f64::consts::PI) * area.sqrt() / (343.0f64.powi(2) * rho.powi(3) * area.powi(4));
            self.jet_k.aim(k, n);
        }
    }
    /// Returns d(m_out)/dt (kg/s^2), direction-averaged.
    #[inline(always)]
    pub fn scatter(&mut self, w: &mut Waves) -> f64 {
        let (y, zl) = (w.y[self.end], w.z[self.end]);
        let a = w.inc[self.end];
        // l/A with l = 0.6133 r; the parallel resistance that gives (ka)^2/4
        let l = 0.6133 / (std::f64::consts::PI * self.radius);
        let gl = self.half_t / l;
        let g = y * (1.0 / 1.5045) + gl;
        let ig = 1.0 / g;
        let h = self.i_l + gl * self.p_l;
        let x = 2.0 * a + h * ig;
        let z = zl + ig + self.r1;
        let r2 = self.q.step() * self.k[(x < 0.0) as usize];
        let m = 2.0 * x / (z + (z * z + 4.0 * r2 * x.abs()).sqrt());
        let p_rad = (m - h) * ig;
        self.i_l += gl * (p_rad + self.p_l);
        self.p_l = p_rad;
        w.out[self.end] = a - m * zl;
        self.p = 2.0 * a - m * zl;
        self.m1 = self.m;
        self.m = m;
        if let Some(t) = &mut self.turb {
            let k = self.jet_k.step();
            let out = m.max(0.0);
            self.jet = k * (out * out) * (out * out) * t.step();
        }
        let d = (m - self.m1) * self.sr;
        self.dir += self.dir_a * (d - self.dir);
        self.dir
    }
}
