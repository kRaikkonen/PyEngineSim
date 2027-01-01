//! What sits between lines.  Every node takes the waves that arrive at the
//! ends it owns and returns the waves that leave, from p_end = in + out and
//! m_end = Y (in - out) (mass flow INTO the node).
//!
//! All of them conserve mass exactly and none can give out more acoustic
//! energy than it received (see tests/passive.rs), except where a source is
//! written in explicitly: turbulence and combustion.

use crate::noise::{FlowNoise, Turbulence};
use crate::thermo::{orifice, pow_fast, Glide, Nozzle, R_GAS};
use std::f64::consts::PI;
use v2_base::{P_ATM, T_AMB};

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
    /// mass per unit of flow (see warmth.rs)
    pub heavy: Glide,
    /// viscosity re what `r` was given for
    pub thick: Glide,
    i: f64,
    v_l: f64,
    v_c: f64,
    half_t: f64,
}

impl Branch {
    pub fn new(l: f64, r: f64, c: f64, sr: f64) -> Branch {
        Branch { l, r, c: Glide::new(c), heavy: Glide::new(1.0), thick: Glide::new(1.0), i: 0.0, v_l: 0.0, v_c: 0.0, half_t: 0.5 / sr }
    }
    /// Trapezoidal companion: flow into the branch = g (p + h).
    #[inline(always)]
    fn companion(&mut self) -> (f64, f64) {
        let xl = self.l * self.heavy.step() / self.half_t;
        let xc = self.half_t / self.c.step();
        (1.0 / (xl + self.r * self.thick.step() + xc), xl * self.i + self.v_l - self.v_c - xc * self.i)
    }
    #[inline(always)]
    fn update(&mut self, p: f64, i: f64) {
        self.v_c += self.half_t / self.c.v * (i + self.i);
        self.i = i;
        self.v_l = p - self.r * self.thick.v * i - self.v_c;
    }
    /// flow into it
    pub fn flow(&self) -> f64 {
        self.i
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
    /// mass per unit of flow
    pub heavy: f64,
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
///
/// The jet behind an edge is not quasi-steady either.  Munt's exact solution
/// for the mouth of a pipe (1977, 1990; measured by Peters et al. 1993, solved
/// again in tools/v2_munt.py) has the whole dynamic pressure lost only below
/// w a / U = 0.4; a first-order lag of part of the loss, with `JET_LEFT` left at
/// once and a corner at `JET_CORNER` U / a, fits its resistance to 0.03 rho c M
/// at equal densities AND gives the shorter end correction a mouth has at low
/// speed (0.26 a for 0.61 a).
#[derive(Clone, Copy, Debug)]
pub struct Lag {
    /// flow the friction, and the jet, have adjusted to (kg/s)
    s: f64,
    jet: f64,
    /// running mean of |flow|: the speed at which they adjust
    mean: f64,
    /// share of it that stays from one sample to the next, 1 / (1 + rate dt)
    stay: Glide,
    jet_stay: Glide,
    /// K / (2 rho A^2) of the jet's lagging share, for the way the gas goes
    /// on the whole
    jet_q: Glide,
    lean: f64,
    /// share of the edge's loss that follows at once
    left: Glide,
}

/// Rate (rad/s) at which friction and bends adjust, x U / D.  Turbulent pipe
/// flow relaxes over 3-10 diameters by the centre line and well under one near
/// the wall, where most of the drag is made: 0.5-3.
const LAG_RATE: f64 = 1.5;

/// Fits to Munt's solution for a jet as dense as what it blows into; a mouth's
/// hot jet has less grip on the heavy air around it (see `Mouth::control`).
/// The same numbers serve the edges inside the pipes (measured area expansions
/// change over from quasi-steady at the same w a / U of about 1: Boij and
/// Nilsson 2003; how much is left behind an edge in a duct is an estimate,
/// 0.3-0.7).
const JET_LEFT: f64 = 0.48;
const JET_CORNER: f64 = 1.33;

impl Lag {
    fn new() -> Lag {
        let z = Glide::new(0.0);
        Lag { s: 0.0, jet: 0.0, mean: 0.0, stay: z, jet_stay: z, jet_q: z, lean: 0.0, left: Glide::new(1.0) }
    }
    /// `q`: 1 / (2 rho area^2); `k`: the edge's loss coefficients;
    /// `thin`: density of what the jet blows into over its own.
    #[allow(clippy::too_many_arguments)]
    fn aim(&mut self, rho: f64, area: f64, k: [f64; 2], q: f64, thin: f64, sr: f64, n: f64) {
        for s in [&mut self.s, &mut self.jet] {
            if s.abs() < 1e-12 {
                *s = 0.0;
            }
        }
        let u = (self.mean / (rho * area)).max(2.0);
        let d = 1.13 * area.sqrt();
        self.stay.aim(1.0 / (1.0 + LAG_RATE * u / d / sr), n);
        let left = JET_LEFT * pow_fast(thin, -0.85);
        let corner = 2.0 * JET_CORNER * pow_fast(thin, -0.55);
        self.jet_stay.aim(1.0 / (1.0 + corner * u / d / sr), n);
        self.lean += 0.1 * ((self.jet / (self.mean + 1e-9)).clamp(-1.0, 1.0) - self.lean);
        let k = 0.5 * (k[0] + k[1]) + 0.5 * self.lean * (k[0] - k[1]);
        self.jet_q.aim((1.0 - left) * k * q, n);
        self.left.aim(left, n);
    }
    /// What lags, as `slope` m + `back`: an adjusted flow s1 = stay s +
    /// (1 - stay) m pays q |s| s1, the sway about it q |m - s| (m - s).  The two
    /// together never drive.  `q` = ks / (2 rho A^2).
    #[inline(always)]
    fn drag(&mut self, q: f64, m: f64) -> (f64, f64) {
        let part = |q: f64, stay: f64, s: f64| {
            let (slow, sway) = (q * s.abs(), q * stay * (m - s).abs());
            ((1.0 - stay) * slow + sway, (stay * slow - sway) * s)
        };
        let f = part(q, self.stay.step(), self.s);
        let j = part(self.jet_q.step(), self.jet_stay.step(), self.jet);
        (f.0 + j.0, f.1 + j.1)
    }
    #[inline(always)]
    fn follow(&mut self, m: f64) {
        self.s = m + self.stay.v * (self.s - m);
        self.jet = m + self.jet_stay.v * (self.jet - m);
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
        let ends = ends.into_iter().map(|end| Arm { end, k: [0.0; 2], ks: 0.0, lossy: false, q: Glide::new(0.0), heavy: 1.0, m: 0.0, e: 0.0, lag: Lag::new() }).collect();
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
                let q = a.q.step();
                let (slope, back) = a.lag.drag(q * a.ks, a.m);
                let re = q * a.lag.left.step() * a.k[(a.m < 0.0) as usize] * a.m.abs() + slope;
                y /= 1.0 + re * y;
                a.e -= back;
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
                let q = a.heavy / (2.0 * rho * area * area);
                a.q.aim(q, n);
                a.lag.aim(rho, area, a.k, q, 1.0, 0.5 * self.two_fs, n);
            }
        }
    }
    /// mass held above ambient (kg)
    pub fn stored(&self) -> f64 {
        2.0 * self.cap.v * self.s + self.branch.as_ref().map_or(0.0, |b| b.stored())
    }
}

/// The gas that has to swing round the rim where a tube opens into a box: a
/// mass, as at a mouth, with a resistance across it for the sound that leaves
/// the rim as from a loudspeaker in a wall.  Waves in one dimension know
/// nothing of it, and pass a silencer above 2 kHz far too easily.
#[derive(Clone, Copy, Debug)]
pub struct Rim {
    /// the line end of the narrower side
    end: usize,
    /// half a sample over the mass l/A
    gl: Glide,
    g0: f64,
    i_l: f64,
    p_l: f64,
}

/// Resistance across a rim's mass re the tube's own impedance: with l = 0.85 r
/// it gives (kr)^2 / 2, a piston in a wide wall.
const RIM_R: f64 = 1.44;

impl Rim {
    /// Tube of area `small` opening into the wall of a box of section `wide`.
    /// Karal (1953): l = 8 r / (3 pi) (1 - 1.25 r1 / r2), for a tube in the
    /// middle of a round box; off centre it is up to half as long again.
    pub fn new(end: usize, small: f64, wide: f64, sr: f64) -> Rim {
        Rim::of(end, small, 8.0 / (3.0 * PI) * (small / PI).sqrt() * (1.0 - 1.25 * (small / wide).sqrt()).max(0.0), sr)
    }
    /// End correction `l` given: what the cross modes that are run leave over
    /// (see shell.rs).
    pub fn of(end: usize, small: f64, l: f64, sr: f64) -> Rim {
        Rim { end, gl: Glide::new(0.5 / sr * small / l.max(1e-4)), g0: 0.5 / sr * small / l.max(1e-4), i_l: 0.0, p_l: 0.0 }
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
    pub turb: Option<FlowNoise>,
    /// loss coefficient, beside the edges' `k`, of what sheds eddies: bends, and
    /// little of the friction
    pub rough: f64,
    /// share of the edges' `k` that makes noise, flow a -> b.  Where a pipe opens
    /// into a chamber, nothing stands in the way before the jet meets the chamber's
    /// far end: the eddies' force F = K rho U^2 / 2 x a acts on the wide section A,
    /// where it is a jump of only F / A.  Half of that runs on; a jump F / a at the
    /// mouth, where this loss sits, would send a / (a + A) of itself into the
    /// chamber.  So: (a + A) / 2 A of it (`Builder::pipe`), and 1 in a pipe.
    pub meets: f64,
    /// area of the pipe whose U and D make that noise.  `area` may be smaller, to
    /// stand for a way round a shut pipe; where nothing flows, nothing sheds.
    pub bore: f64,
    pub rim: Option<Rim>,
    /// worked out by the chamber it belongs to (shell.rs), not on its own
    pub shared: bool,
    /// mass per unit of flow
    pub heavy: f64,
    pub m: f64,
    lag: Lag,
}

impl Loss {
    pub fn new(a: usize, b: usize, r1: f64, k_fwd: f64, k_rev: f64, area: f64) -> Loss {
        Loss { a, b, r1, k: [k_fwd, k_rev], ks: 0.0, area, q: Glide::new(1.0 / (2.0 * 0.5 * area * area)), turb: None, rough: 0.0, meets: 1.0, bore: area, rim: None, shared: false, heavy: 1.0, m: 0.0, lag: Lag::new() }
    }
    pub fn noisy(mut self, seed: u64, rough: f64, sr: f64) -> Loss {
        self.turb = Some(FlowNoise::new(seed, sr));
        self.rough = rough;
        self
    }
    pub fn control(&mut self, rho: f64, sr: f64, n: f64) {
        let q = self.heavy / (2.0 * rho * self.area * self.area);
        self.q.aim(q, n);
        self.lag.aim(rho, self.area, self.k, q, 1.0, sr, n);
        if let Some(k) = &mut self.rim {
            k.gl.aim(k.g0 / self.heavy, n);
            for v in [&mut k.i_l, &mut k.p_l] {
                if v.abs() < 1e-15 {
                    *v = 0.0;
                }
            }
        }
        if let Some(t) = &mut self.turb {
            let u = self.lag.mean / (rho * self.bore);
            let own = self.area / self.bore;
            t.shed(u.max(5.0), 1.13 * self.bore.sqrt(), own * own, n);
        }
    }
    #[inline(always)]
    pub fn scatter(&mut self, w: &mut Waves) {
        let k = self.ask(w);
        self.give(w, &k, k.flow(k.x, k.z));
    }
    /// What drives a flow through it this sample, and what resists.
    #[inline(always)]
    pub fn ask(&mut self, w: &Waves) -> Ask {
        let (a, b) = (self.a, self.b);
        let (za, zb) = (w.z[a], w.z[b]);
        let mut x = 2.0 * (w.inc[a] - w.inc[b]);
        let q = self.q.step();
        if let Some(t) = &mut self.turb {
            // Eddies take a few diameters of way to form, like the friction: gas
            // that only sways by less than a bore sheds next to none.
            let s = self.lag.s;
            let k = if s < 0.0 { self.k[1] } else { self.k[0] * self.meets } + self.rough;
            x -= t.step() * k * q * s * s.abs();
        }
        let z = za + zb + self.r1;
        let (slope, back) = self.lag.drag(q * self.ks, self.m);
        let (mut x, mut z) = (x - back, z + slope);
        let mut rim = (0.0, 0.0);
        if let Some(k) = &mut self.rim {
            let ig = 1.0 / (w.y[k.end] * (1.0 / RIM_R) + k.gl.step());
            rim = (k.i_l + k.gl.v * k.p_l, ig);
            x += rim.0 * ig;
            z += ig;
        }
        Ask { x, z, edge: q * self.lag.left.step(), k: self.k, rim }
    }
    /// The flow it is.
    #[inline(always)]
    pub fn give(&mut self, w: &mut Waves, ask: &Ask, m: f64) {
        if let Some(k) = &mut self.rim {
            let p = (m - ask.rim.0) * ask.rim.1;
            k.i_l += k.gl.v * (p + k.p_l);
            k.p_l = p;
        }
        self.lag.follow(m);
        let (a, b) = (self.a, self.b);
        w.out[a] = w.inc[a] - m * w.z[a];
        w.out[b] = w.inc[b] + m * w.z[b];
        self.m = m;
    }
}

/// A loss before its flow is known: z m + q m|m| = x.
pub struct Ask {
    pub x: f64,
    pub z: f64,
    edge: f64,
    k: [f64; 2],
    rim: (f64, f64),
}

impl Ask {
    #[inline(always)]
    pub fn q(&self, x: f64) -> f64 {
        self.edge * self.k[(x < 0.0) as usize]
    }
    #[inline(always)]
    pub fn flow(&self, x: f64, z: f64) -> f64 {
        2.0 * x / (z + (z * z + 4.0 * self.q(x) * x.abs()).sqrt())
    }
}

/// Length over root of area of the way through a turbine, and through the port of
/// its wastegate: some 10 mm of bore and an end correction on both sides, 1.5-3.
///
/// The first: volute tongue to wheel exit is 0.09-0.15 m of narrowing scroll and
/// blades for a throat of 1.9e-4 m^2 (a 1.5 l engine's), and housings scale.
/// 6.5-11.  The gas in it cannot jump back and forth with every wave; the
/// hard-driven flow at full load, whose resistance is ten times higher, hardly
/// notices.
pub const WHEEL_LONG: f64 = 8.0;
const HOLE_LONG: f64 = 2.0;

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
    /// share of the area that is a plain hole beside the wheel: the open port of
    /// an internal wastegate
    pub hole: f64,
    /// 1 / length over root of area, both ways side by side
    short: Glide,
    /// flow through that mass; 1 / speed of sound in the passage
    lump: f64,
    pub slow: f64,
    /// mass per unit of flow upstream; share of its heat the gas keeps on the way
    /// (a turbine's work)
    pub heavy: f64,
    pub work: Glide,
    /// room the gas takes re its mean, square root
    pub swell: f64,
    pub m: f64,
    pub m_vent: f64,
    /// absolute pressure upstream
    pub p_up: f64,
    turb: Turbulence,
    pub unsteady: f64,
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
            hole: 0.0,
            short: Glide::new(1.0),
            lump: 0.0,
            slow: 1.0 / 340.0,
            heavy: 1.0,
            work: Glide::new(1.0),
            swell: 1.0,
            m: 0.0,
            m_vent: 0.0,
            p_up: P_ATM,
            turb: Turbulence::new(seed, sr),
            unsteady,
        }
    }
    /// Control rate, for a turbine: `m` (kg/s) of gas at `t` (K) goes through it
    /// into the mean pressure `p` (absolute).
    pub fn control(&mut self, m: f64, t: f64, p: f64, n: f64) {
        // Two passages side by side: the wheel's, and a port some 10 mm deep with
        // an end correction on both sides.
        let h = self.hole;
        self.short.aim((1.0 - h).sqrt() + h.sqrt() * WHEEL_LONG / HOLE_LONG, n);
        // The noise of a throttling is highest at 0.2 U / D of its jet (control
        // valves, IEC 60534-8-3), not at a fixed place.
        let u = (m.abs() * R_GAS * t / (p * (self.area + 1e-6))).clamp(20.0, (1.3 * R_GAS * t).sqrt());
        self.turb.control(0.2 * u / (1.13 * (self.area + 1e-6).sqrt()), n);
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
        let gl = (area + 1e-6).sqrt() * self.short.step() / (self.mass * self.heavy);
        let g = gl + WHEEL_OPEN * (1.0 - self.hole) * area * self.slow;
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
        // what comes out behind a turbine is colder by its work, and smaller
        let work = self.work.step();
        let zk = if pu >= (P_ATM + 2.0 * w.inc[b]) / self.ratio { zb * work } else { zb };
        let m = self.flow(area, pu, zu / share, (P_ATM + 2.0 * w.inc[b]) / self.ratio, zk / self.ratio);
        let m = self.drag(m, pu - P_ATM - 2.0 * w.inc[b], zu + zk, area);
        w.out[b] = w.inc[b] + m * if m >= 0.0 { zb * work } else { zb };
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
/// which is also exactly the measured loss of reflection at a mouth with slow
/// outflow, |R| = (1-M)/(1+M); at higher frequencies less is lost, see `Lag`) and
/// the radiation impedance of an unflanged pipe, 0.25 (ka)^2 + j 0.61 ka, as a
/// mass with a resistance across it.  Behind the lip it is the cold, heavy
/// air outside that is moved: hot exhaust gas radiates (T / T0)^1.5 times
/// better than (ka)^2 / 4 of its own wave number says.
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
    /// half a sample over the mass l/A in front of the mouth; the resistance
    /// across it, re the pipe's own impedance, inverted
    gl: Glide,
    gr: Glide,
    lag: Lag,
    /// mass per unit of flow
    pub heavy: f64,
    /// flow out (kg/s) and its previous value
    pub m: f64,
    m1: f64,
    /// pressure just inside
    pub p: f64,
    sr: f64,
    dir_a: f64,
    dir: f64,
    turb: Option<FlowNoise>,
    /// pressure its jet keeps, where some of the gas left before the mouth
    pub hush: f64,
    /// U^4 rho sqrt(A) / c0^2 x sqrt(K / 4 pi) as a factor on m^4, gliding
    jet_k: Glide,
    /// flow at the speed of sound: no pipe blows faster than that
    most: f64,
    /// the jet's own sound at 1 m this sample (Pa)
    pub jet: f64,
}

/// Lighthill's acoustic efficiency factor: W = K rho_0 U^8 A / c^5 x (rho_j /
/// rho_0)^w.  K = 3-10e-5 measured on clean cold jets; 5e-5 is the handbooks'
/// (Bies and Hansen).
const JET_K: f64 = 5e-5;

/// Air outside (kg/m^3).
const RHO_AIR: f64 = P_ATM / (R_GAS * T_AMB);

impl Mouth {
    pub fn new(end: usize, radius: f64, sr: f64) -> Mouth {
        let area = PI * radius * radius;
        Mouth {
            end,
            radius,
            r1: 0.0,
            q: Glide::new(1.0 / (2.0 * 0.5 * area * area)),
            k: [1.0, 0.5],
            i_l: 0.0,
            p_l: 0.0,
            half_t: 0.5 / sr,
            gl: Glide::new(0.5 / sr * PI * radius / 0.6133),
            gr: Glide::new(1.0 / 1.5045),
            lag: Lag::new(),
            heavy: 1.0,
            m: 0.0,
            m1: 0.0,
            p: 0.0,
            sr,
            // Averaged over all directions the pressure of a mouth stops
            // rising above ka = 2 (its radiation resistance is saturated).
            dir_a: 1.0 - (-2.0 * 343.0 / radius / sr).exp(),
            dir: 0.0,
            turb: None,
            hush: 1.0,
            jet_k: Glide::new(0.0),
            most: 0.0,
            jet: 0.0,
        }
    }
    pub fn noisy(mut self, seed: u64) -> Mouth {
        self.turb = Some(FlowNoise::new(seed, self.sr));
        self
    }
    pub fn control(&mut self, rho: f64, n: f64) {
        // a stopped engine's last breath must not end in denormals
        for v in [&mut self.i_l, &mut self.p_l, &mut self.dir, &mut self.m, &mut self.m1] {
            if v.abs() < 1e-15 {
                *v = 0.0;
            }
        }
        let area = PI * self.radius * self.radius;
        let q = self.heavy / (2.0 * rho * area * area);
        self.q.aim(q, n);
        // density outside over inside.  Mass and resistance fit Munt's solution
        // without flow (l = 0.613, 0.765, 0.906, 1.164 a at 1, 1.5, 2, 3; the
        // resistance is exact at low frequency) within 3 %.
        let thin = (RHO_AIR / (rho * self.heavy)).clamp(1.0, 4.0);
        let l = 0.337 + 0.276 * thin;
        self.gl.aim(self.half_t * PI * self.radius / (l * self.heavy), n);
        self.gr.aim(0.25 * thin * thin.sqrt() / (l * l), n);
        self.lag.aim(rho, area, self.k, q, thin, self.sr, n);
        if let Some(t) = &mut self.turb {
            let u = (self.lag.mean / (rho * area)).max(5.0);
            t.jet(u, 2.0 * self.radius, n);
            // At one and the same speed a hot jet is louder than a cold one while
            // it is slow and quieter when it is fast (Lush, Fisher and Ahuja
            // 1973; Tanna 1977): w goes from -1 to 2 (the form of SAE ARP 876).
            let v = pow_fast((u / 343.0).min(1.5), 3.5);
            let w = 3.0 * v / (0.6 + v) - 1.0;
            // p(1 m) = sqrt(W rho0 c0 / 4 pi)
            let k = self.hush * (JET_K / (4.0 * PI)).sqrt() * RHO_AIR * pow_fast(thin, (-0.5 * w) as f32) * area.sqrt() / (343.0f64.powi(2) * (rho * area).powi(4));
            self.jet_k.aim(k, n);
            self.most = rho * area * (1.33 * P_ATM / (rho * self.heavy)).sqrt();
        }
    }
    /// Returns d(m_out)/dt (kg/s^2), direction-averaged.
    #[inline(always)]
    pub fn scatter(&mut self, w: &mut Waves) -> f64 {
        let (y, zl) = (w.y[self.end], w.z[self.end]);
        let a = w.inc[self.end];
        let gl = self.gl.step();
        let g = y * self.gr.step() + gl;
        let ig = 1.0 / g;
        let h = self.i_l + gl * self.p_l;
        let (slope, back) = self.lag.drag(0.0, self.m);
        let x = 2.0 * a + h * ig - back;
        let z = zl + ig + self.r1 + slope;
        let r2 = self.q.step() * self.lag.left.step() * self.k[(x < 0.0) as usize];
        let m = 2.0 * x / (z + (z * z + 4.0 * r2 * x.abs()).sqrt());
        let p_rad = (m - h) * ig;
        self.lag.follow(m);
        self.i_l += gl * (p_rad + self.p_l);
        self.p_l = p_rad;
        w.out[self.end] = a - m * zl;
        self.p = 2.0 * a - m * zl;
        self.m1 = self.m;
        self.m = m;
        if let Some(t) = &mut self.turb {
            let k = self.jet_k.step();
            let out = m.max(0.0).min(self.most);
            self.jet = k * (out * out) * (out * out) * t.step();
        }
        let d = (m - self.m1) * self.sr;
        self.dir += self.dir_a * (d - self.dir);
        self.dir
    }
}
