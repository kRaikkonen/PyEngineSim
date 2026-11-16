//! The pipes: a network of one-dimensional waveguides, compiled from a
//! topology.  Stage S2 of docs/REDESIGN_V2.md.
//!
//! A pipe carries two travelling pressure waves (Pa, about the pressure at
//! the open ends).  With `z = c / A` (Pa s/kg) the pressure and the mass flow
//! at any section are `p = down + up` and `q = (down - up) / z`.
//!
//! Pipes meet at nodes, and every node is one of four things:
//!
//! - Junction: any number of pipe ends at one pressure; one end alone is a
//!   closed end.
//! - Valve: a junction a cylinder discharges into -- to the valve it is the
//!   port `p = p_in + z q` the cylinder solves against.
//! - Orifice: two ends joined through a flow resistance
//!   `dp = r q + k q |q|` (a turbine, a brick, a flap).
//! - Open: one end radiating into the air (an unflanged pipe).
//!
//! Every node conserves mass exactly and the pipe losses leave steady flow
//! alone (their gain at 0 Hz is 1), so what the valves push in is what the
//! open ends let out.  Mufflers, resonators and cans are not elements of
//! their own: a chamber is a fat pipe, a side branch a pipe with one end
//! closed.
//!
//! Large waves steepen.  A wave of pressure p' moves its gas at
//! u = p' / (rho c) and travels at c + (gamma + 1)/2 u: the crests of an
//! exhaust pulse catch up with its troughs, the pulse leans forward into a
//! shock, and harmonics appear that the valve never made -- the hardness of
//! a loaded exhaust.  In a delay line this is exact for a wave travelling
//! one way (Earnshaw): what arrives now left earlier or later by
//! `delay x (gamma + 1)/(2 gamma) x p' / p`.
//!
//! Where a later part of the wave would arrive before an earlier one, the
//! two have met in a shock.  Every sample sent in is a characteristic with
//! its own arrival time; where they would cross they merge, keeping their
//! sum (pool-adjacent-violators: the sticky-particle form of Burgers'
//! equation, Brenier and Grenier 1998, whose clusters sit exactly where
//! Whitham's equal-area rule puts the shock and move at the mean of the
//! two sides' speeds).  So a front steepens into a one-sample jump at the
//! distance theory says, and from there on the shock eats the wave: a
//! sawtooth that decays as 1 / (1 + x / x_shock), its harmonics falling as
//! 1 / n (Blackstock 1966).  Mass is kept over every cycle.
//!
//! An open end is heard by the volume it puts out: the air outside is
//! pushed aside by Q = q / rho_gas, and the far field of that monopole is
//! rho_air dQ/dt / 4 pi r (Munjal, Acoustics of Ducts and Mufflers, the
//! radiated field of a tailpipe: the ambient density times the volume
//! velocity at the end).  A hot tailpipe putting out the same kg/s as a cold
//! one moves T_gas / t_ambient times the volume -- full load's hot exhaust
//! against the overrun's cool one.
//!
//! Flow noise (s.6.4) is not a layer added afterwards.  Wherever the flow
//! loses pressure -- through the valve seat, through an orifice, out of the
//! tail -- that loss is turbulent and fluctuates by a few per cent of
//! itself, in a band set by the local speed over the local size.  So the
//! hiss exists only while gas is moving fast, rides on each pulse, grows as
//! the cube of the speed, and is filtered by whatever lies downstream of
//! where it was made.

use crate::gas::{GasModel, R_GAS};
use crate::math;
use crate::spec::SpecError;

/// How many `Control::orifice` channels there are.
pub const ORIFICE_CHANNELS: usize = 6;

/// How many `Control::length_scale` channels there are, and how far a
/// channelled pipe may be stretched or shrunk.
pub const LENGTH_CHANNELS: usize = 2;
pub const LENGTH_SCALE_MIN: f64 = 0.5;
pub const LENGTH_SCALE_MAX: f64 = 2.0;

/// The ground under every source of a network that gives its heights:
/// dense asphalt, acoustically hard (ISO 9613-2 counts it G = 0, a perfect
/// reflector); 0.95 leaves something for its texture and the spherical
/// wave at grazing angles.
pub const GROUND_REFLECTION: f64 = 0.95;
/// An open end whose height is not given stands this high (a road car's
/// tailpipe), m; the listener's ear, when not given.
pub const DEFAULT_SOURCE_HEIGHT: f64 = 0.33;
pub const DEFAULT_EAR_HEIGHT: f64 = 1.2;

/// A change the control block asks for is spread over this many samples.
const RAMP: u32 = crate::engine::CONTROL_BLOCK as u32;

/// The farthest an open end may be heard after the nearest, samples (a
/// power of two).
const LATE_MAX: usize = 4096;

/// A pipe is never shorter than this many samples (the interpolator needs
/// the room); a shorter one is lengthened to it.
pub const MIN_DELAY: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PipeSpec {
    /// m
    pub length: f64,
    /// acoustic cross-section, m^2
    pub area: f64,
    /// where its gas sits between the air outside (0) and the gas in the
    /// exhaust port (1)
    pub heat: f64,
    /// absorption beyond a bare wall, dB per metre at 1 kHz (packing, a
    /// brick, perforations); grows as the square root of frequency
    pub loss_db: f64,
    /// the nodes at its two ends
    pub a: u32,
    pub b: u32,
    /// >= 0: its length is multiplied by `Control::length_scale[channel]`
    /// (a variable-length intake runner); -1: fixed
    pub channel: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NodeSpec {
    Junction,
    /// the exhaust (or intake) valve of this cylinder
    Valve { cylinder: u32 },
    /// dp = r q + k q|q|; `channel` >= 0 multiplies both by
    /// `Control::orifice[channel]`.  The turbulent part fluctuates: `noise`
    /// is the rms of that as a fraction of k q|q|, `throat` (m^2) the
    /// passage whose speed and size set its band (0: silent).
    Orifice { r: f64, k: f64, channel: i32, throat: f64, noise: f64 },
    /// an open end of this radius, m; `noise` is the rms fluctuation of the
    /// dynamic head of the gas leaving it, as a fraction; `distance` is how
    /// far it is from the listener, m (<= 0: 1 m).  Two tailpipes are two
    /// sources: what cancels between them where they are equally far does
    /// not cancel anywhere else.
    ///
    /// `height`: m above the ground.  > 0 on any open end of a network: that
    /// network hears each of its ends twice, straight and off the ground
    /// from its own height (an end left at <= 0 then stands 0.33 m up);
    /// <= 0 on all of them: the engine's one fixed ground echo.
    ///
    /// `angle_deg`: between the pipe's outward axis and the line to the
    /// listener.  Above k a sin(angle) = 1 an end beams (piston directivity,
    /// 2 J1(x) / x with x = k a sin(angle)): off the axis the rise with
    /// frequency stops there, on it it goes on.  90 = side-on.
    Open { radius: f64, noise: f64, distance: f64, height: f64, angle_deg: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct NetworkSpec {
    pub pipes: Vec<PipeSpec>,
    pub nodes: Vec<NodeSpec>,
    /// the air outside, K
    pub t_ambient: f64,
    /// rms fluctuation of the flow through a valve seat, as a fraction
    pub valve_noise: f64,
    /// the listener's ear above the ground, m (<= 0: 1.2); used only where
    /// open ends give their heights
    pub ear_height: f64,
    /// do its open ends make the mixing noise of the jet they blow into the
    /// air (`jet_source`)
    pub jet: bool,
}

impl NetworkSpec {
    pub fn validate(&self, cylinders: usize) -> Result<(), SpecError> {
        let bad = |s: String| Err(SpecError(s));
        if self.pipes.is_empty() || self.pipes.len() > 4096 {
            return bad(format!("{} pipes", self.pipes.len()));
        }
        if !(self.t_ambient.is_finite() && (200.0..=400.0).contains(&self.t_ambient)) {
            return bad(format!("ambient temperature {}", self.t_ambient));
        }
        let mut ends = vec![0u32; self.nodes.len()];
        for (i, p) in self.pipes.iter().enumerate() {
            let ok = p.length.is_finite()
                && p.length > 0.0
                && p.length <= 50.0
                && p.area.is_finite()
                && p.area > 1.0e-7
                && p.area <= 10.0
                && (0.0..=1.0).contains(&p.heat)
                && (0.0..=2000.0).contains(&p.loss_db)
                && p.channel >= -1
                && (p.channel as i64) < LENGTH_CHANNELS as i64;
            if !ok {
                return bad(format!("pipe {i}: {p:?}"));
            }
            if p.a == p.b {
                return bad(format!("pipe {i} has both ends on node {}", p.a));
            }
            for n in [p.a, p.b] {
                match ends.get_mut(n as usize) {
                    Some(c) => *c += 1,
                    None => return bad(format!("pipe {i} names node {n}")),
                }
            }
        }
        let mut seen = vec![false; cylinders];
        for (i, n) in self.nodes.iter().enumerate() {
            let c = ends[i];
            let ok = match *n {
                NodeSpec::Junction => c >= 1,
                NodeSpec::Valve { cylinder } => {
                    let k = cylinder as usize;
                    if k >= cylinders || seen[k] {
                        return bad(format!("node {i}: cylinder {cylinder}"));
                    }
                    seen[k] = true;
                    c >= 1
                }
                NodeSpec::Orifice { r, k, channel, throat, noise } => {
                    c == 2
                        && r.is_finite()
                        && k.is_finite()
                        && r >= 0.0
                        && k >= 0.0
                        && (channel as i64) < ORIFICE_CHANNELS as i64
                        && (0.0..=10.0).contains(&throat)
                        && (0.0..=0.5).contains(&noise)
                }
                NodeSpec::Open { radius, noise, distance, height, angle_deg } => {
                    c == 1
                        && radius.is_finite()
                        && radius > 1.0e-4
                        && (0.0..=0.5).contains(&noise)
                        && distance.is_finite()
                        && distance <= 30.0
                        && height.is_finite()
                        && height <= 10.0
                        && (0.0..=180.0).contains(&angle_deg)
                }
            };
            if !ok {
                return bad(format!("node {i}: {n:?} with {c} pipe ends"));
            }
        }
        if seen.iter().any(|s| !s) {
            return bad("a cylinder has no valve node".into());
        }
        if !self.nodes.iter().any(|n| matches!(n, NodeSpec::Open { .. })) {
            return bad("no open end".into());
        }
        if !(0.0..=0.5).contains(&self.valve_noise) {
            return bad(format!("valve noise {}", self.valve_noise));
        }
        if !(self.ear_height.is_finite() && self.ear_height <= 10.0) {
            return bad(format!("ear height {}", self.ear_height));
        }
        Ok(())
    }
}

/// One sample sent into a steepening line, or several that have met in a
/// shock: when it (they) arrive, their mean value, how many samples it
/// holds, the first of them (a count of samples written), the values of its
/// first and last sample -- the states just before and just after the shock
/// -- and when those two would have arrived on their own (`at0`, `at1`: in
/// samples written, and `phi0`, `phi1`: in delays).
#[derive(Clone, Copy, Default)]
struct Char {
    at: f64,
    v: f64,
    n: f64,
    first: usize,
    v0: f64,
    v1: f64,
    at0: f64,
    at1: f64,
    phi0: f64,
    phi1: f64,
}

/// One direction of a pipe: a delay with a fractional tap (cubic Lagrange:
/// gain 1 at 0 Hz and never above 1) and the wall loss.
struct Line {
    buf: Vec<f64>,
    mask: usize,
    /// samples written so far
    w: usize,
    /// samples
    delay: f64,
    /// a change of delay is spread over a control block: per sample, and
    /// how many samples of it are left
    glide: f64,
    left: u32,
    /// age of the first of the four taps, and their weights
    first: usize,
    h: [f64; 4],
    /// the loss: one pole, gain 1 at 0 Hz
    b: f64,
    lp: f64,
    /// steepening: the fraction a small pascal of wave shortens the delay
    /// by ((gamma + 1) / (2 gamma p), 0: a linear pipe), and the steady part
    /// of what arrives (which is flow, not wave); for a large one, the
    /// pressure the gas stands at, (gamma - 1) / (2 gamma) and
    /// (gamma + 1) / (gamma - 1) (`arrival`)
    k_nl: f64,
    dc: f64,
    p_stand: f64,
    g_exp: f64,
    g_fac: f64,
    /// (1 + e)^g_exp as a [3/3] Pade approximant (`pade33`)
    pade: [f64; 6],
    /// the characteristics in flight, in the order they arrive: a ring
    /// (from `ch_at`, `ch_len` of them); the first is the last to have
    /// arrived
    ch: Vec<Char>,
    ch_mask: usize,
    ch_at: usize,
    ch_len: usize,
}

impl Line {
    fn new(max_delay: f64) -> Self {
        // a characteristic is in flight for at most 1.4 delays (`write`):
        // room for the taps to read that far back, and for that many
        // characteristics
        let n = (((1.45 * max_delay).ceil() as usize) + 8).next_power_of_two();
        let nc = n;
        let mut l = Line {
            buf: vec![0.0; n],
            mask: n - 1,
            w: 0,
            delay: 0.0,
            glide: 0.0,
            left: 0,
            first: 1,
            h: [0.0, 1.0, 0.0, 0.0],
            b: 0.0,
            lp: 0.0,
            k_nl: 0.0,
            dc: 0.0,
            p_stand: 101_325.0,
            g_exp: 0.2 / 2.8,
            g_fac: 2.4 / 0.4,
            pade: pade33(0.2 / 2.8),
            ch: vec![Char::default(); nc],
            ch_mask: nc - 1,
            ch_at: 0,
            ch_len: 0,
        };
        l.set_delay(MIN_DELAY);
        l
    }

    /// Move to a delay of `d` samples: at once, or gliding there over the
    /// next `over` samples (a step every control block would be a tone at
    /// the block rate).
    fn aim_delay(&mut self, d: f64, over: u32) {
        let d = d.max(MIN_DELAY).min(self.max_delay());
        if over == 0 {
            self.left = 0;
            self.set_delay(d);
        } else {
            self.glide = (d - self.delay) / over as f64;
            self.left = if self.glide != 0.0 { over } else { 0 };
        }
    }

    #[inline(always)]
    fn max_delay(&self) -> f64 {
        (self.buf.len() - 4) as f64
    }

    fn set_delay(&mut self, d: f64) {
        if d == self.delay {
            return;
        }
        self.delay = d;
        (self.first, self.h) = taps(d);
    }

    /// The four taps from age `first` on, with weights `h`.
    #[inline(always)]
    fn tap(&self, first: usize, h: &[f64; 4]) -> f64 {
        // the sample written last (at w - 1) is one sample old
        let i = self.w.wrapping_sub(first);
        let b = &self.buf;
        let m = self.mask;
        h[0] * b[i & m]
            + h[1] * b[i.wrapping_sub(1) & m]
            + h[2] * b[i.wrapping_sub(2) & m]
            + h[3] * b[i.wrapping_sub(3) & m]
    }

    /// What arrives at the far end this sample.  `k_mean`: per sample, for
    /// the slow mean that tells flow from wave.  (Slow -- a third of a
    /// second -- because a wave measured against a mean that follows it
    /// would not keep its mass: with a fixed reference, a steepening
    /// periodic wave carries exactly the mass it was sent with.)
    #[inline(always)]
    fn read(&mut self, k_mean: f64) -> f64 {
        if self.left > 0 {
            self.left -= 1;
            self.set_delay(self.delay + self.glide);
        }
        let y = if self.k_nl == 0.0 { self.tap(self.first, &self.h) } else { self.read_steep() };
        self.dc += k_mean * (y - self.dc);
        y
    }

    /// A steepening line, between the last characteristic to arrive and the
    /// next.  Two neighbouring samples still apart: the time between their
    /// arrivals maps onto the time between their sending, read there with
    /// the cubic taps (so a wave too small to steepen comes out as from a
    /// plain delay).  A shock on either side: straight across to it.
    #[inline(always)]
    fn read_steep(&mut self) -> f64 {
        let now = self.w as f64;
        let m = self.ch_mask;
        while self.ch_len >= 2 && self.ch[(self.ch_at + 1) & m].at <= now {
            self.ch_at = (self.ch_at + 1) & m;
            self.ch_len -= 1;
        }
        let l = self.ch[self.ch_at];
        if self.ch_len < 2 || l.at > now {
            // nothing has arrived yet (a line just started)
            return self.tap(self.first, &self.h);
        }
        let r = self.ch[(self.ch_at + 1) & m];
        let f = (now - l.at) / (r.at - l.at);
        if l.n == 1.0 && r.n == 1.0 {
            // sent at l.first + f: that many samples ago
            let d = self.w.wrapping_sub(l.first) as f64 - f;
            if (d - self.delay).abs() < 1.0e-9 {
                return self.tap(self.first, &self.h);
            }
            if d >= MIN_DELAY && d <= self.max_delay() {
                let (first, h) = taps(d);
                return self.tap(first, &h);
            }
            return l.v + f * (r.v - l.v);
        }
        // A shock on one side or both: the smooth wave runs from the state
        // just after the one behind to the state just before the one ahead
        // (no sample-wide ramp across a shock: the waves either side of a
        // strong one are samples apart).  A shock within half a sample
        // shares that sample by where it falls in it -- the step, box-
        // filtered, so its place is kept to a fraction of a sample.
        let mut y = l.v1 + f * (r.v0 - l.v1);
        if l.n > 1.0 && now - l.at < 0.5 {
            let part = 0.5 - (now - l.at);
            y += part * (l.v0 - y);
        }
        if r.n > 1.0 && r.at - now < 0.5 {
            let part = 0.5 - (r.at - now);
            y += part * (r.v1 - y);
        }
        y
    }

    /// When a part of the wave `dp` Pa above the gas arrives, in delays.
    ///
    /// A simple wave (Riemann, exact for one travelling one way in an
    /// isentropic gas) moves its gas at u = 2 (c - c0) / (gamma - 1), with
    /// c = c0 (p / p0)^((gamma - 1) / (2 gamma)), and travels at u + c =
    /// c0 + (gamma + 1) / (gamma - 1) (c - c0).  To first order in dp that
    /// is Earnshaw's delay x (1 - (gamma + 1) / (2 gamma) dp / p0); a pulse
    /// of half the pressure it stands at is 40 % slower to steepen than that
    /// says, a rarefaction faster.  (Between the arrival at once and 1.4
    /// delays: gas cannot be emptied faster than it can flow.)
    #[inline(always)]
    fn arrival(&self, dp: f64) -> f64 {
        let e = dp / self.p_stand;
        let a = self.k_nl * self.p_stand;
        if (a * e).abs() * self.delay < 1.0e-5 {
            // a wave this small moves its arrival by less than 1e-5 of a
            // sample: first order is exact to far below that
            return 1.0 - a * e;
        }
        let rg = if e > -0.5 && e < 1.0 {
            // (within 1e-5 of the power there, and cheap)
            let q = &self.pade;
            (1.0 + e * (q[0] + e * (q[1] + e * q[2]))) / (1.0 + e * (q[3] + e * (q[4] + e * q[5])))
        } else {
            math::powf((1.0 + e).max(0.02), self.g_exp)
        };
        (1.0 / (1.0 + self.g_fac * (rg - 1.0)).max(1.0e-3)).clamp(0.35, 1.4)
    }

    /// `a` and `b` (sent after it, arriving no later) as one shock.
    ///
    /// Where it stands is what keeps their mass.  Between the
    /// characteristics of the first and the last sample the wave holds what
    /// they held when sent, plus what the wave's law of motion moves across
    /// such a pair of characteristics, delay x [u phi(u) - integral of phi]
    /// from u0 to u1 (u: the wave above the steady part; phi: its arrival in
    /// delays).  Arriving as u0 up to the shock and u1 after it, that fixes
    /// the shock (the Rankine-Hugoniot condition of the same law; with
    /// Earnshaw's linear phi it is where the equal-area rule puts it).  Where
    /// the jump is too small to place it so, at the mean of their arrivals.
    #[inline(always)]
    fn merge(&self, a: &Char, b: &Char) -> Char {
        let n = a.n + b.n;
        let sum = a.v * a.n + b.v * b.n;
        let mean_at = (a.at * a.n + b.at * b.n) / n;
        let (u0, u1) = (a.v0 - self.dc, b.v1 - self.dc);
        let jump = u1 - u0;
        let mut at = mean_at;
        if jump.abs() > 1.0e-6 * self.p_stand {
            let (p0, p1) = (a.phi0, b.phi1);
            let pm = self.arrival(0.5 * (u0 + u1));
            // integral of phi from u0 to u1 (Simpson: phi is smooth)
            let int_phi = jump * (p0 + 4.0 * pm + p1) / 6.0;
            let moved = self.delay * (u1 * p1 - u0 * p0 - int_phi);
            let held = sum - n * self.dc;
            let t = (u1 * (b.at1 + 0.5) - u0 * (a.at0 - 0.5) - held - moved) / jump;
            let (lo, hi) = (a.at.min(b.at) - 1.0, a.at.max(b.at) + 1.0);
            if t >= lo && t <= hi {
                at = t;
            }
        }
        // (never before now: what has been heard stays heard)
        let at = at.max(self.w as f64 + 0.25);
        Char { at, v: sum / n, n, first: a.first, v0: a.v0, v1: b.v1, at0: a.at0, at1: b.at1, phi0: a.phi0, phi1: b.phi1 }
    }

    /// Send a wave in at the near end.
    #[inline(always)]
    fn write(&mut self, x: f64) {
        self.lp = x + self.b * (self.lp - x);
        let v = self.lp;
        self.buf[self.w & self.mask] = v;
        if self.k_nl != 0.0 {
            // When it arrives: the sooner the higher it is (Earnshaw).  If
            // that is no later than the one sent before it, it has caught
            // that one up: the two go on as one, a shock, at the mean of
            // both -- and so on back while that still overtakes.  (The one
            // that arrived last is never touched: what was heard stays.)
            let phi = self.arrival(v - self.dc);
            let at = self.w as f64 + self.delay * phi;
            let mut c = Char { at, v, n: 1.0, first: self.w, v0: v, v1: v, at0: at, at1: at, phi0: phi, phi1: phi };
            let m = self.ch_mask;
            let now = self.w as f64;
            while self.ch_len > 0 {
                let top = self.ch[(self.ch_at + self.ch_len - 1) & m];
                if top.at < c.at || (self.ch_len == 1 && top.at <= now) {
                    break;
                }
                c = self.merge(&top, &c);
                self.ch_len -= 1;
            }
            if self.ch_len == self.ch.len() {
                // (cannot happen: the ring holds two delays of samples)
                self.ch_at = (self.ch_at + 1) & m;
                self.ch_len -= 1;
            }
            self.ch[(self.ch_at + self.ch_len) & m] = c;
            self.ch_len += 1;
        }
        self.w = self.w.wrapping_add(1);
    }

    fn clear(&mut self) {
        self.buf.iter_mut().for_each(|v| *v = 0.0);
        self.lp = 0.0;
        self.dc = 0.0;
        self.ch_len = 0;
    }

    /// What has been sent in and has not yet come out, Pa samples: tap k
    /// has still to read the newest `first + k` samples, and the loss filter
    /// owes b / (1 - b) of its state.  (Exact for the linear pipe.)
    fn held(&self) -> f64 {
        let mut s = 0.0;
        let mut run = 0.0;
        let mut k = 0;
        for j in 1..=self.first + 3 {
            run += self.buf[self.w.wrapping_sub(j) & self.mask];
            if j >= self.first {
                s += self.h[k] * run;
                k += 1;
            }
        }
        s + self.b / (1.0 - self.b) * self.lp
    }
}

/// (1 + e)^a as the [3/3] Pade approximant: (1 + p1 e + p2 e^2 + p3 e^3) /
/// (1 + q1 e + q2 e^2 + q3 e^3), returned as [p1, p2, p3, q1, q2, q3]; it
/// matches the power's series to e^6.
fn pade33(a: f64) -> [f64; 6] {
    // the binomial series c_k = a (a - 1) ... (a - k + 1) / k!
    let mut c = [1.0; 7];
    for k in 1..7 {
        c[k] = c[k - 1] * (a - (k - 1) as f64) / k as f64;
    }
    // c_k + q1 c_{k-1} + q2 c_{k-2} + q3 c_{k-3} = 0 for k = 4, 5, 6
    let m = [[c[3], c[2], c[1]], [c[4], c[3], c[2]], [c[5], c[4], c[3]]];
    let r = [-c[4], -c[5], -c[6]];
    let det = |m: &[[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let d = det(&m);
    let mut q = [0.0; 3];
    for (j, qj) in q.iter_mut().enumerate() {
        let mut mj = m;
        for i in 0..3 {
            mj[i][j] = r[i];
        }
        *qj = det(&mj) / d;
    }
    let p1 = c[1] + q[0];
    let p2 = c[2] + q[0] * c[1] + q[1];
    let p3 = c[3] + q[0] * c[2] + q[1] * c[1] + q[2];
    [p1, p2, p3, q[0], q[1], q[2]]
}

/// The four taps of a delay of `d` samples: the age of the first, and the
/// cubic Lagrange weights (taps aged whole-1 .. whole+2, the point between
/// the middle two).
#[inline(always)]
fn taps(d: f64) -> (usize, [f64; 4]) {
    let whole = d.floor();
    let x = 1.0 + (d - whole);
    (
        whole as usize - 1,
        [
            -(x - 1.0) * (x - 2.0) * (x - 3.0) / 6.0,
            x * (x - 2.0) * (x - 3.0) / 2.0,
            -x * (x - 1.0) * (x - 3.0) / 2.0,
            x * (x - 1.0) * (x - 2.0) / 6.0,
        ],
    )
}

struct Pipe {
    spec: PipeSpec,
    /// its gas now, K
    t: f64,
    /// its delay at that temperature, samples, and the share of it the
    /// slug in it now takes (`Network::set_slug`; 1: the pipe's own gas)
    d0: f64,
    slug: f64,
}

#[derive(Clone, Copy)]
enum Kind {
    Junction,
    Valve { cylinder: usize },
    Orifice { r: f64, k: f64, channel: i32 },
    Open { radius: f64, b0: f64, b1: f64, a1: f64, x1: f64, y1: f64, q_prev: f64 },
}

/// Turbulence at one place: white noise shaped to the band the local speed
/// and size set, of unit variance.
#[derive(Clone, Copy, Default)]
struct Hiss {
    /// rms, as a fraction of the loss it rides on (0: silent)
    amount: f64,
    /// the passage: its area (m^2) and the density of the gas in it (kg/m^3)
    area: f64,
    rho: f64,
    /// flow through it, smoothed over 20 ms: signed, and its magnitude
    q_mean: f64,
    q_abs: f64,
    // the band: a two-pole low-pass (above the band turbulence falls
    // steeply), a high-pass, the gain that keeps unit variance
    a_lp: f64,
    a_hp: f64,
    gain: f64,
    lp: f64,
    lp2: f64,
    hp: f64,
}

impl Hiss {
    /// Once a control block: the band follows the flow speed U over the
    /// size d of the passage -- from 0.03 U/d to 0.2 U/d (a Strouhal
    /// number of 0.2 is where a jet is loudest), never narrower than
    /// 40-150 Hz.  Above the band it falls at two poles: a rush, not a hiss.
    fn retune(&mut self, rate: f64) {
        if self.amount <= 0.0 {
            return;
        }
        let d = (self.area * (4.0 / core::f64::consts::PI)).sqrt();
        let u = self.q_abs / (self.rho * self.area);
        let hi = (0.2 * u / d + 150.0).min(0.4 * rate);
        let lo = (0.03 * u / d + 40.0).min(0.5 * hi);
        self.set_band(lo, hi, rate);
    }

    /// The mixing noise of a jet of diameter `d`, m: centred on a Strouhal
    /// number f d / U of 0.2 (Tam, Golebiowski and Seiner 1996: the
    /// similarity spectra of jet noise peak at 0.1-0.3 and fall off about
    /// an octave and a half either side), two poles above, one below.
    fn retune_jet(&mut self, d: f64, rate: f64) {
        let u = self.q_abs / (self.rho * self.area).max(1.0e-12);
        let fp = 0.2 * u / d;
        let hi = (2.8 * fp + 60.0).min(0.4 * rate);
        let lo = (0.35 * fp + 20.0).min(0.5 * hi);
        self.set_band(lo, hi, rate);
    }

    fn set_band(&mut self, lo: f64, hi: f64, rate: f64) {
        let a_lp = 1.0 - math::exp(-2.0 * core::f64::consts::PI * hi / rate);
        let a_hp = 1.0 - math::exp(-2.0 * core::f64::consts::PI * lo / rate);
        // the band follows the 20 ms mean of the flow, itself eased over
        // some thirty blocks
        self.a_lp += 0.03 * (a_lp - self.a_lp);
        self.a_hp += 0.03 * (a_hp - self.a_hp);
        // white noise of unit variance through the two poles (each 1 - r
        // z^-1 below a) keeps a^4 (1 + r^2) / (1 - r^2)^3 of it
        let r2 = (1.0 - self.a_lp) * (1.0 - self.a_lp);
        let a2 = self.a_lp * self.a_lp;
        let d = 1.0 - r2;
        self.gain = (d * d * d / (a2 * a2 * (1.0 + r2))).sqrt();
    }

    /// One sample: `white` has unit variance, `q` is the flow now.
    #[inline(always)]
    fn next(&mut self, white: f64, q: f64, k_mean: f64) -> f64 {
        self.q_mean += k_mean * (q - self.q_mean);
        self.q_abs += k_mean * (q.abs() - self.q_abs);
        self.lp += self.a_lp * (white - self.lp);
        self.lp2 += self.a_lp * (self.lp - self.lp2);
        self.hp += self.a_hp * (self.lp2 - self.hp);
        (self.lp2 - self.hp) * self.gain
    }
}

struct Node {
    kind: Kind,
    /// its pipe ends are `ends[first .. first + count]`
    first: usize,
    count: usize,
    /// 1 / (the sum of the admittances of its ends); while a control block
    /// re-aims it, where it is going and its change per sample
    z: f64,
    z_to: f64,
    dz: f64,
    hiss: Hiss,
    /// an open end reflects less while gas streams out of it: (1 - M) / (1 + M)
    /// of the sound -- not of the steady part, `steady`, which stays whole
    /// (the static pressure at the end of a pipe is that of the air outside)
    mach_per_q: f64,
    steady: f64,
    /// an open end radiates as a point source (p ~ dq/dt) only while the
    /// wavelength is longer than its rim: above k a = 1 it beams, and to a
    /// listener off its axis the rise with frequency stops there.  One
    /// pole at c / (2 pi a) of the air outside, and its state.
    rad_k: f64,
    rad: f64,
    /// what the air outside is pushed by: the VOLUME the end puts out per
    /// kg of its gas, against a kg of the air outside -- rho_air / rho_gas,
    /// the gas in its pipe over the air outside at one pressure
    /// (`Network::scatter`; 1 for a cold pipe); re-aimed like `z`
    vol: f64,
    vol_to: f64,
    dvol: f64,
    /// an open end as the listener has it: 1 / distance, and the samples
    /// its sound takes to arrive after the nearest source's (of this
    /// network or, after `rebase`, of every network the engine has)
    near: f64,
    late: usize,
    /// its distance, m, and its echo off the ground: reflection / the
    /// image's distance, and how many samples after the direct sound
    /// (0, 0: no echo of its own)
    dist: f64,
    near_g: f64,
    lag_g: usize,
    /// mixing noise of the jet leaving it (`NetworkSpec::jet`): its band,
    /// the exit's diameter, m
    jet: Hiss,
    diam: f64,
    /// an orifice's resistance now, and its change per sample while a
    /// control block re-aims it
    r_now: f64,
    k_now: f64,
    d_r: f64,
    d_k: f64,
    ramp: u32,
}

/// What a valve node shows its cylinder this sample.
#[derive(Clone, Copy, Debug, Default)]
pub struct PortView {
    /// pressure there with no flow from the valve, Pa about the outside
    pub p: f64,
    /// Pa s/kg
    pub z: f64,
}

pub struct Network {
    rate: f64,
    t_ambient: f64,
    pipes: Vec<Pipe>,
    /// two per pipe: [2i] carries a -> b, [2i + 1] carries b -> a
    lines: Vec<Line>,
    nodes: Vec<Node>,
    /// pipe ends by node; end `2i` is pipe i at its node a, `2i + 1` at b.
    /// The line LEAVING end e is `lines[e]`.
    ends: Vec<u32>,
    /// by end: the wave arriving there this sample, and its admittance A / c
    arriving: Vec<f64>,
    y: Vec<f64>,
    /// a change of temperature reaches the admittances (and each node's
    /// `z` and `vol`) a little every sample over the control block after
    /// it, not at once: stepped once a block, the steady flow a pipe
    /// carries, y (a - b), would jump with every step -- an impulse at the
    /// open ends each block, a comb of lines at the block rate (1500 Hz at
    /// 48 kHz) while the pipes warm or cool.  Where they are going, their
    /// change per sample, and how many samples of it are left.
    y_to: Vec<f64>,
    dy: Vec<f64>,
    y_left: u32,
    /// by cylinder: its valve node
    valve_node: Vec<usize>,
    port: Vec<PortView>,
    /// the port gas temperature every pipe has settled to (0: not settled)
    t_port: f64,
    rng: u64,
    /// per sample, for the 20 ms flow averages
    k_mean: f64,
    /// per sample, for the 0.3 s mean a wave is measured against
    k_slow: f64,
    /// do large waves steepen (they do; off only to audit the linear pipe)
    steepening: bool,
    /// mass flow out of all open ends this sample, kg/s, and what the
    /// listener gets of its rate of change: the sum over the open ends of
    /// (dq/dt) x (T_gas / t_ambient) / distance -- the rate of change of the
    /// volume each puts out, as air's mass -- each as late as it is
    /// farther, kg/s^2/m
    pub q_out: f64,
    pub dq_out: f64,
    /// that sum, by the sample it arrives in
    later: [f64; LATE_MAX],
    later_at: usize,
    /// do the open ends carry their own ground echo (they gave heights)
    own_ground: bool,
    /// do the open ends make jet mixing noise
    jet_on: bool,
    /// the air outside: density, kg/m^3, and speed of sound, m/s
    rho_air: f64,
    c_air: f64,
    /// what `Control::length_scale` the channelled pipes stand at
    length_scale: [f64; LENGTH_CHANNELS],
    /// each cylinder's own pipe -- from its valve node through plain joins
    /// (a node of two pipe ends) to the first junction it shares -- as
    /// pipe indices: `primary[at .. at + count]` with (at, count) =
    /// `primary_at[cylinder]`
    primary: Vec<u32>,
    primary_at: Vec<(u32, u32)>,
    /// does some primary hold a slug other than its own gas
    slugged: bool,
    /// the gas model the pipes were last set with
    gas: GasModel,
}

/// The speed of sound, m/s.
#[inline]
fn c_of(gas: &GasModel, t: f64) -> f64 {
    (gas.gamma(t) * R_GAS * t).sqrt()
}

impl Network {
    pub fn new(spec: &NetworkSpec, cylinders: usize, rate: f64) -> Result<Self, SpecError> {
        spec.validate(cylinders)?;
        let gas = GasModel { gamma_const: 0.0 };
        let c_cold = c_of(&gas, spec.t_ambient.min(250.0));
        let mut lines = Vec::with_capacity(2 * spec.pipes.len());
        for p in &spec.pipes {
            let stretch = if p.channel >= 0 { LENGTH_SCALE_MAX } else { 1.0 };
            let d = stretch * p.length / c_cold * rate;
            lines.push(Line::new(d));
            lines.push(Line::new(d));
        }
        let mut nodes = Vec::with_capacity(spec.nodes.len());
        let mut ends = Vec::with_capacity(2 * spec.pipes.len());
        let mut valve_node = vec![0usize; cylinders];
        for (i, n) in spec.nodes.iter().enumerate() {
            let first = ends.len();
            for (j, p) in spec.pipes.iter().enumerate() {
                if p.a as usize == i {
                    ends.push(2 * j as u32);
                }
                if p.b as usize == i {
                    ends.push(2 * j as u32 + 1);
                }
            }
            let kind = match *n {
                NodeSpec::Junction => Kind::Junction,
                NodeSpec::Valve { cylinder } => {
                    valve_node[cylinder as usize] = i;
                    Kind::Valve { cylinder: cylinder as usize }
                }
                NodeSpec::Orifice { r, k, channel, .. } => Kind::Orifice { r, k, channel },
                NodeSpec::Open { radius, .. } => {
                    Kind::Open { radius, b0: -1.0, b1: 0.0, a1: 0.0, x1: 0.0, y1: 0.0, q_prev: 0.0 }
                }
            };
            let mut hiss = Hiss::default();
            match *n {
                NodeSpec::Valve { .. } => {
                    // a valve seat: sonic, millimetres -- white in the audio
                    // band, and the size plays no part
                    hiss.amount = spec.valve_noise;
                    hiss.area = 1.0e-6;
                }
                NodeSpec::Orifice { throat, noise, .. } if throat > 0.0 => {
                    hiss.amount = noise;
                    hiss.area = throat;
                }
                NodeSpec::Open { radius, noise, .. } => {
                    hiss.amount = noise;
                    hiss.area = core::f64::consts::PI * radius * radius;
                }
                _ => {}
            }
            hiss.rho = 1.0;
            hiss.a_lp = 1.0;
            hiss.gain = 1.0;
            nodes.push(Node {
                kind,
                first,
                count: ends.len() - first,
                z: 0.0,
                z_to: 0.0,
                dz: 0.0,
                hiss,
                mach_per_q: 0.0,
                steady: 0.0,
                rad_k: match *n {
                    NodeSpec::Open { radius, angle_deg, .. } => {
                        // the corner where k a sin(angle) = 1 (side-on: k a = 1)
                        let c_air = c_of(&gas, spec.t_ambient);
                        let (sin, _) = math::sincos_deg(angle_deg);
                        1.0 - math::exp(-c_air / (radius * sin.max(0.02) * rate))
                    }
                    _ => 1.0,
                },
                rad: 0.0,
                vol: 1.0,
                vol_to: 1.0,
                dvol: 0.0,
                near: match *n {
                    NodeSpec::Open { distance, .. } if distance > 0.0 => 1.0 / distance.max(0.05),
                    _ => 1.0,
                },
                late: 0,
                dist: 0.0,
                near_g: 0.0,
                lag_g: 0,
                jet: Hiss { amount: 1.0, rho: 1.0, a_lp: 1.0, gain: 1.0, ..Hiss::default() },
                diam: match *n {
                    NodeSpec::Open { radius, .. } => 2.0 * radius,
                    _ => 0.0,
                },
                r_now: 0.0,
                k_now: 0.0,
                d_r: 0.0,
                d_k: 0.0,
                ramp: 0,
            });
        }
        // the nearest open end is heard first; the others so many samples later
        let far = |n: &NodeSpec| match *n {
            NodeSpec::Open { distance, .. } => Some(if distance > 0.0 { distance.max(0.05) } else { 1.0 }),
            _ => None,
        };
        let nearest = spec.nodes.iter().filter_map(far).fold(f64::INFINITY, f64::min);
        let c_air = c_of(&gas, spec.t_ambient);
        let own_ground =
            spec.nodes.iter().any(|n| matches!(*n, NodeSpec::Open { height, .. } if height > 0.0));
        let ear = if spec.ear_height > 0.0 { spec.ear_height } else { DEFAULT_EAR_HEIGHT };
        for (node, n) in nodes.iter_mut().zip(spec.nodes.iter()) {
            if let Some(d) = far(n) {
                node.dist = d;
                if own_ground {
                    // the image of the end in the road: the same horizontal
                    // distance, the heights added instead of subtracted
                    let h = match *n {
                        NodeSpec::Open { height, .. } if height > 0.0 => height,
                        _ => DEFAULT_SOURCE_HEIGHT,
                    };
                    let dh2 = (d * d - (ear - h) * (ear - h)).max(0.0);
                    let r_g = (dh2 + (ear + h) * (ear + h)).sqrt().max(d);
                    node.near_g = GROUND_REFLECTION / r_g;
                    node.lag_g = (((r_g - d) / c_air * rate).round() as usize).clamp(1, LATE_MAX / 2);
                }
            }
        }
        // each cylinder's own pipe: from its valve node along plain joins
        let mut primary = Vec::new();
        let mut primary_at = Vec::with_capacity(cylinders);
        for &vn in &valve_node {
            let at = primary.len() as u32;
            let mut node = vn;
            let mut from: Option<usize> = None;
            loop {
                // the pipes at this node other than the one we came along
                let next: Vec<usize> = (0..spec.pipes.len())
                    .filter(|&j| Some(j) != from && (spec.pipes[j].a as usize == node || spec.pipes[j].b as usize == node))
                    .collect();
                let plain = node == vn || (matches!(spec.nodes[node], NodeSpec::Junction) && next.len() == 1);
                if !plain || next.len() != 1 || primary.len() as u32 - at >= 8 {
                    break;
                }
                let j = next[0];
                primary.push(j as u32);
                from = Some(j);
                node = if spec.pipes[j].a as usize == node { spec.pipes[j].b as usize } else { spec.pipes[j].a as usize };
            }
            primary_at.push((at, primary.len() as u32 - at));
        }
        let mut net = Network {
            rate,
            t_ambient: spec.t_ambient,
            pipes: spec.pipes.iter().map(|p| Pipe { spec: *p, t: 0.0, d0: 0.0, slug: 1.0 }).collect(),
            primary,
            primary_at,
            slugged: false,
            gas,
            lines,
            nodes,
            ends,
            arriving: vec![0.0; 2 * spec.pipes.len()],
            y: vec![0.0; 2 * spec.pipes.len()],
            y_to: vec![0.0; 2 * spec.pipes.len()],
            dy: vec![0.0; 2 * spec.pipes.len()],
            y_left: 0,
            valve_node,
            port: vec![PortView::default(); cylinders],
            t_port: 0.0,
            rng: 0x2545_F491_4F6C_DD1D,
            k_mean: 1.0 - math::exp(-1.0 / (0.020 * rate)),
            k_slow: 1.0 - math::exp(-1.0 / (0.3 * rate)),
            steepening: true,
            q_out: 0.0,
            dq_out: 0.0,
            later: [0.0; LATE_MAX],
            later_at: 0,
            own_ground,
            jet_on: spec.jet,
            rho_air: crate::gas::P_ATM / (R_GAS * spec.t_ambient),
            c_air,
            length_scale: [1.0; LENGTH_CHANNELS],
        };
        net.rebase(nearest);
        net.set_gas(&gas, 700.0, &[1.0; ORIFICE_CHANNELS], &[1.0; LENGTH_CHANNELS], true);
        Ok(net)
    }

    /// Silence, and no flow anywhere.
    pub fn clear(&mut self) {
        for l in &mut self.lines {
            l.clear();
        }
        for n in &mut self.nodes {
            if let Kind::Open { x1, y1, q_prev, .. } = &mut n.kind {
                *x1 = 0.0;
                *y1 = 0.0;
                *q_prev = 0.0;
            }
            n.hiss.q_mean = 0.0;
            n.hiss.q_abs = 0.0;
            n.hiss.lp = 0.0;
            n.hiss.lp2 = 0.0;
            n.hiss.hp = 0.0;
            n.jet.lp = 0.0;
            n.jet.lp2 = 0.0;
            n.jet.hp = 0.0;
            n.steady = 0.0;
            n.rad = 0.0;
        }
        self.rng = 0x2545_F491_4F6C_DD1D;
        self.later = [0.0; LATE_MAX];
        self.q_out = 0.0;
        self.dq_out = 0.0;
        // every primary holds its own gas again
        self.reset_slugs();
    }

    pub fn pipes(&self) -> usize {
        self.pipes.len()
    }

    /// The speed of sound in the air outside, m/s (the time base its open
    /// ends are heard on).
    pub fn c_air(&self) -> f64 {
        self.c_air
    }

    /// The distance of its nearest open end from the listener, m.
    pub fn nearest(&self) -> f64 {
        self.nodes
            .iter()
            .filter(|n| matches!(n.kind, Kind::Open { .. }))
            .map(|n| n.dist)
            .fold(f64::INFINITY, f64::min)
    }

    /// Time every open end from a source `nearest` m from the listener (the
    /// nearest of all the networks an engine has, so that its intake and
    /// its exhaust keep their true difference of path).  Not for the audio
    /// thread while sound is in flight: what is on its way is not moved.
    pub fn rebase(&mut self, nearest: f64) {
        let k = self.rate / self.c_air;
        for n in &mut self.nodes {
            if let Kind::Open { .. } = n.kind {
                let late = ((n.dist - nearest).max(0.0) * k).round() as usize;
                n.late = late.min(LATE_MAX / 2 - 1);
            }
        }
    }

    /// Does this network hear its open ends off the ground itself (they
    /// gave heights), or leave that to the engine's one echo?
    pub fn own_ground(&self) -> bool {
        self.own_ground
    }

    /// The wave arriving this sample at an end of pipe `i` (its downstream
    /// end if `downstream`), Pa.
    pub fn arriving(&self, i: usize, downstream: bool) -> f64 {
        self.arriving[2 * i + downstream as usize]
    }

    /// Large waves steepen unless this is turned off (the audits of the
    /// linear pipe: exact mass accounting, textbook transmission loss).
    pub fn set_steepening(&mut self, on: bool) {
        self.steepening = on;
        if !on {
            for l in &mut self.lines {
                l.k_nl = 0.0;
            }
        }
    }

    /// Pipe `i`: its gas temperature (K), its delay (samples) and the
    /// pressure at its upstream end (Pa about the outside) this sample.
    pub fn pipe_state(&self, i: usize) -> (f64, f64, f64) {
        // at end a: the wave arriving plus the one last sent
        let sent = self.lines[2 * i].buf[self.lines[2 * i].w.wrapping_sub(1) & self.lines[2 * i].mask];
        (self.pipes[i].t, self.lines[2 * i].delay, self.arriving[2 * i] + sent)
    }

    /// The gas in the pipes follows the gas in the port (`t_port`, K), and
    /// the controllable orifices follow their channels.  Called once a
    /// control block; a pipe warms or cools at most 0.05 K a call (75 K/s)
    /// unless `jump`, and its delay glides there.
    pub fn set_gas(
        &mut self,
        gas: &GasModel,
        t_port: f64,
        orifice: &[f64; ORIFICE_CHANNELS],
        length_scale: &[f64; LENGTH_CHANNELS],
        jump: bool,
    ) {
        let over = if jump { 0 } else { RAMP };
        self.gas = *gas;
        for n in &mut self.nodes {
            if let Kind::Orifice { r, k, channel } = n.kind {
                let m = if channel >= 0 { orifice[channel as usize] } else { 1.0 };
                if jump {
                    n.r_now = r * m;
                    n.k_now = k * m;
                    n.ramp = 0;
                } else {
                    n.d_r = (r * m - n.r_now) / RAMP as f64;
                    n.d_k = (k * m - n.k_now) / RAMP as f64;
                    n.ramp = if n.d_r != 0.0 || n.d_k != 0.0 { RAMP } else { 0 };
                }
            }
            n.hiss.retune(self.rate);
            if self.jet_on && n.diam > 0.0 {
                n.jet.retune_jet(n.diam, self.rate);
            }
        }
        if self.steepening {
            // (gamma + 1) / (2 gamma p) of the gas in each pipe, at the
            // pressure it stands at now: the outside plus its two waves'
            // steady parts
            for (i, p) in self.pipes.iter().enumerate() {
                if p.t <= 0.0 {
                    continue;
                }
                let g = gas.gamma(p.t);
                let stands = (101_325.0 + self.lines[2 * i].dc + self.lines[2 * i + 1].dc).max(30_000.0);
                let k = (g + 1.0) / (2.0 * g * stands);
                for l in &mut self.lines[2 * i..2 * i + 2] {
                    l.k_nl = k;
                    l.p_stand = stands;
                    let g_exp = (g - 1.0) / (2.0 * g);
                    if g_exp != l.g_exp {
                        l.pade = pade33(g_exp);
                    }
                    l.g_exp = g_exp;
                    l.g_fac = (g + 1.0) / (g - 1.0);
                }
            }
        }
        let rescale = *length_scale != self.length_scale;
        if t_port == self.t_port && !jump && !rescale {
            return;
        }
        self.length_scale = *length_scale;
        let mut settled = true;
        for (i, p) in self.pipes.iter_mut().enumerate() {
            let want = self.t_ambient + p.spec.heat * (t_port - self.t_ambient).max(0.0);
            let t = if jump { want } else { p.t + (want - p.t).clamp(-0.05, 0.05) };
            if t != want {
                settled = false;
            }
            if t == p.t && !(rescale && p.spec.channel >= 0) {
                continue;
            }
            p.t = t;
            let c = c_of(gas, t);
            let y = p.spec.area / c;
            self.y_to[2 * i] = y;
            self.y_to[2 * i + 1] = y;
            // the loss of one pass: the wall (visco-thermal,
            // 2.98e-5 sqrt(f) / a nepers per metre in air at 300 K, growing
            // as T^0.35) plus what the spec adds
            let radius = (p.spec.area / core::f64::consts::PI).sqrt();
            let wall = 9.42e-4 / radius * math::powf(t / 300.0, 0.35);
            let length = if p.spec.channel >= 0 {
                p.spec.length * length_scale[p.spec.channel as usize]
            } else {
                p.spec.length
            };
            let kappa = (wall + p.spec.loss_db / 8.686) * length;
            let b = loss_pole(kappa, self.rate);
            let d = length / c * self.rate;
            p.d0 = d;
            for l in &mut self.lines[2 * i..2 * i + 2] {
                l.aim_delay(d * p.slug, over);
                l.b = b;
            }
        }
        self.t_port = if settled { t_port } else { 0.0 };
        for n in &mut self.nodes {
            let e = &self.ends[n.first..n.first + n.count];
            let sum: f64 = e.iter().map(|&k| self.y_to[k as usize]).sum();
            n.z_to = 1.0 / sum;
            // the gas a hiss is made in: that of the first pipe at the node,
            // at the pressure outside
            let pipe = &self.pipes[(e[0] / 2) as usize];
            n.hiss.rho = 101_325.0 / (R_GAS * pipe.t);
            n.jet.rho = n.hiss.rho;
            n.jet.area = 0.25 * core::f64::consts::PI * n.diam * n.diam;
            // Mach number of the gas in that pipe per kg/s through it
            n.mach_per_q = 1.0 / (n.hiss.rho * pipe.spec.area * c_of(gas, pipe.t));
            // an open end moves the air outside by the volume it puts out:
            // a kg of gas at T fills T / t_ambient the room of a kg of air
            n.vol_to = pipe.t / self.t_ambient;
            if let Kind::Open { radius, b0, b1, a1, .. } = &mut n.kind {
                // An unflanged end at low ka (Levine and Schwinger 1948): the
                // air outside is a mass 0.6133 a long beside a resistance
                // 1.504 rho c / A, which gives the reflection
                //   R(s) = (s tau (r - 1) - r) / (s tau (r + 1) + r)
                // seen from the hot gas in the pipe (r, tau in its units).
                let pipe = &self.pipes[(e[0] / 2) as usize];
                let c = c_of(gas, pipe.t);
                let th = pipe.t / self.t_ambient;
                let res = 1.504 * th.sqrt();
                let tau = 0.6133 * *radius * th / c;
                let s = 2.0 * self.rate * tau;
                let d0 = s * (res + 1.0) + res;
                *b0 = (s * (res - 1.0) - res) / d0;
                *b1 = (-s * (res - 1.0) - res) / d0;
                *a1 = (-s * (res + 1.0) + res) / d0;
            }
        }
        // the admittances, each node's z and vol: there at once on a jump,
        // else a little each sample over the next `over` (`y_to`)
        if over == 0 {
            self.y.copy_from_slice(&self.y_to);
            for n in &mut self.nodes {
                n.z = n.z_to;
                n.vol = n.vol_to;
            }
            self.y_left = 0;
        } else {
            let k = 1.0 / over as f64;
            for ((d, to), now) in self.dy.iter_mut().zip(&self.y_to).zip(&self.y) {
                *d = (to - now) * k;
            }
            for n in &mut self.nodes {
                n.dz = (n.z_to - n.z) * k;
                n.dvol = (n.vol_to - n.vol) * k;
            }
            self.y_left = over;
        }
    }

    /// Start of a sample: what has arrived at every pipe end, and what each
    /// valve node shows its cylinder.
    #[inline]
    pub fn arrive(&mut self) {
        if self.y_left > 0 {
            self.y_left -= 1;
            if self.y_left == 0 {
                self.y.copy_from_slice(&self.y_to);
                for n in &mut self.nodes {
                    n.z = n.z_to;
                    n.vol = n.vol_to;
                }
            } else {
                for (y, d) in self.y.iter_mut().zip(&self.dy) {
                    *y += *d;
                }
                for n in &mut self.nodes {
                    n.z += n.dz;
                    n.vol += n.dvol;
                }
            }
        }
        for i in 0..self.pipes.len() {
            // line 2i left end 2i (node a): it arrives at end 2i + 1
            self.arriving[2 * i + 1] = self.lines[2 * i].read(self.k_slow);
            self.arriving[2 * i] = self.lines[2 * i + 1].read(self.k_slow);
        }
        for (k, &ni) in self.valve_node.iter().enumerate() {
            let n = &self.nodes[ni];
            let mut s = 0.0;
            for &e in &self.ends[n.first..n.first + n.count] {
                s += self.y[e as usize] * self.arriving[e as usize];
            }
            self.port[k] = PortView { p: 2.0 * s * n.z, z: n.z };
        }
    }

    #[inline(always)]
    pub fn port(&self, cylinder: usize) -> PortView {
        self.port[cylinder]
    }

    /// The gas in the pipe at a cylinder's valve node now, K (the first
    /// pipe there): what flows back through that valve.
    pub fn valve_gas_t(&self, cylinder: usize) -> f64 {
        let n = &self.nodes[self.valve_node[cylinder]];
        self.pipes[(self.ends[n.first] / 2) as usize].t
    }

    /// The pipes a cylinder fills on its own (its primary, from the valve
    /// to the first junction it shares), as pipe indices.
    pub fn primary(&self, cylinder: usize) -> &[u32] {
        let (at, n) = self.primary_at[cylinder];
        &self.primary[at as usize..(at + n) as usize]
    }

    /// The entropy wave: the slug a cylinder has just pushed into its
    /// primary is `dt` K hotter (colder: < 0) than the gas the network
    /// holds there -- as hot as its own burn left it -- so a wave crosses
    /// that pipe at the slug's speed of sound, c(T + dt), in L / c(T + dt):
    /// to first order dt / 2T sooner.  (Down the pipe the slug's excess
    /// cools as the mean does: x `heat` of the pipe.)  The delay glides
    /// there over a control block.  Allocates nothing.
    pub fn set_slug(&mut self, cylinder: usize, dt: f64) {
        let (at, n) = self.primary_at[cylinder];
        for &j in &self.primary[at as usize..(at + n) as usize] {
            let p = &mut self.pipes[j as usize];
            if p.t <= 0.0 || p.d0 <= 0.0 {
                continue;
            }
            let t = p.t;
            let t_slug = (t + p.spec.heat * dt).clamp(0.5 * t, 2.0 * t);
            let f = if t_slug == t { 1.0 } else { c_of(&self.gas, t) / c_of(&self.gas, t_slug) };
            if f != p.slug {
                p.slug = f;
                for l in &mut self.lines[2 * j as usize..2 * j as usize + 2] {
                    l.aim_delay(p.d0 * f, RAMP);
                }
            }
            if f != 1.0 {
                self.slugged = true;
            }
        }
    }

    /// Does any primary hold a slug other than its own gas?
    pub fn slugged(&self) -> bool {
        self.slugged
    }

    /// Every primary back to its own gas at once (a jump to an operating
    /// point: the slugs come back with the burns that follow it).
    pub fn reset_slugs(&mut self) {
        for (j, p) in self.pipes.iter_mut().enumerate() {
            if p.slug != 1.0 {
                p.slug = 1.0;
                for l in &mut self.lines[2 * j..2 * j + 2] {
                    l.aim_delay(p.d0, 0);
                }
            }
        }
        self.slugged = false;
    }

    /// Pipe `i`'s delay now and the share of it its slug takes (1: none).
    pub fn pipe_delay(&self, i: usize) -> (f64, f64) {
        (self.lines[2 * i].delay, self.pipes[i].slug)
    }

    /// End of a sample: every node sends its waves back into the pipes.
    /// `q_valve[k]` is what cylinder k pushed into its port, kg/s.
    #[inline]
    pub fn scatter(&mut self, q_valve: &[f64]) {
        let mut q_out = 0.0;
        let k_mean = self.k_mean;
        let at = self.later_at;
        for n in self.nodes.iter_mut() {
            let ends = &self.ends[n.first..n.first + n.count];
            // this place's turbulence, if it has any
            let hiss = if n.hiss.amount > 0.0 {
                // xorshift64*, to a uniform number of unit variance
                let mut x = self.rng;
                x ^= x >> 12;
                x ^= x << 25;
                x ^= x >> 27;
                self.rng = x;
                let u = (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64
                    * (1.0 / 9007199254740992.0);
                (u - 0.5) * 3.464_101_615_137_754_6
            } else {
                0.0
            };
            match n.kind {
                Kind::Junction | Kind::Valve { .. } => {
                    let mut s = 0.0;
                    for &e in ends {
                        s += self.y[e as usize] * self.arriving[e as usize];
                    }
                    let q = match n.kind {
                        // the jet through the seat is turbulent: what it
                        // delivers to the port fluctuates about what the
                        // cylinder lost (no mass on average)
                        Kind::Valve { cylinder } => {
                            let q = q_valve[cylinder];
                            if n.hiss.amount > 0.0 {
                                q + n.hiss.amount * q.abs() * n.hiss.next(hiss, q, k_mean)
                            } else {
                                q
                            }
                        }
                        _ => 0.0,
                    };
                    let p = (2.0 * s + q) * n.z;
                    for &e in ends {
                        self.lines[e as usize].write(p - self.arriving[e as usize]);
                    }
                }
                Kind::Orifice { .. } => {
                    if n.ramp > 0 {
                        n.ramp -= 1;
                        n.r_now += n.d_r;
                        n.k_now += n.d_k;
                    }
                    let (r_now, k_now) = (n.r_now, n.k_now);
                    // flow q from end 1 to end 2:
                    //   p1 = 2 a1 - z1 q,  p2 = 2 a2 + z2 q,  p1 - p2 = r q + k q|q|
                    let (e1, e2) = (ends[0] as usize, ends[1] as usize);
                    let (a1, a2) = (self.arriving[e1], self.arriving[e2]);
                    let (z1, z2) = (1.0 / self.y[e1], 1.0 / self.y[e2]);
                    let e = 2.0 * (a1 - a2);
                    let zs = z1 + z2 + r_now;
                    // the turbulent loss, fluctuating
                    let k = if n.hiss.amount > 0.0 {
                        let f = n.hiss.amount * n.hiss.next(hiss, n.hiss.q_mean, 0.0);
                        k_now * (1.0 + f).max(0.0)
                    } else {
                        k_now
                    };
                    let q = 2.0 * e / (zs + (zs * zs + 4.0 * k * e.abs()).sqrt());
                    n.hiss.q_mean += k_mean * (q - n.hiss.q_mean);
                    n.hiss.q_abs += k_mean * (q.abs() - n.hiss.q_abs);
                    self.lines[e1].write(a1 - z1 * q);
                    self.lines[e2].write(a2 + z2 * q);
                }
                Kind::Open { .. } => {
                    if let Kind::Open { b0, b1, a1, x1, y1, q_prev, .. } = &mut n.kind {
                        let e = ends[0] as usize;
                        // the dynamic head of the gas leaving is lost there,
                        // and that loss fluctuates: a pressure source s in
                        // series with the air outside,
                        //   back = R (a - s/2) + s/2
                        let a_in = self.arriving[e];
                        let was = *q_prev;
                        let s = if n.hiss.amount > 0.0 && was > 0.0 {
                            let head = was * was / (2.0 * n.hiss.rho * n.hiss.area * n.hiss.area);
                            n.hiss.amount * head * n.hiss.next(hiss, was, k_mean)
                        } else {
                            n.hiss.q_mean += k_mean * (was - n.hiss.q_mean);
                            n.hiss.q_abs += k_mean * (was.abs() - n.hiss.q_abs);
                            0.0
                        };
                        let a = a_in - 0.5 * s;
                        let refl = *b0 * a + *b1 * *x1 - *a1 * *y1;
                        *x1 = a;
                        *y1 = refl;
                        n.steady += k_mean * (refl - n.steady);
                        // gas streaming out at Mach M (its 20 ms mean) takes
                        // sound with it: (1 - M) / (1 + M) comes back
                        let m = (n.hiss.q_mean.max(0.0) * n.mach_per_q).min(0.6);
                        let back = n.steady + (1.0 - m) / (1.0 + m) * (refl - n.steady) + 0.5 * s;
                        self.lines[e].write(back);
                        let q = (a_in - back) * self.y[e];
                        q_out += q;
                        // the air outside is moved by the volume the end
                        // puts out (rho_air dQ/dt / 4 pi r, Q = q / rho_gas):
                        // a hot tailpipe pushes it T / t_ambient times as
                        // hard as the same kg/s of cold air would
                        n.rad += n.rad_k * ((q - *q_prev) * self.rate * n.vol - n.rad);
                        // and the jet it makes outside: Lighthill's eighth
                        // power, quasi-steady on the flow of this moment
                        let mut src = n.rad;
                        if self.jet_on {
                            let mut x = self.rng;
                            x ^= x >> 12;
                            x ^= x << 25;
                            x ^= x >> 27;
                            self.rng = x;
                            let u = (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64
                                * (1.0 / 9007199254740992.0);
                            let white = (u - 0.5) * 3.464_101_615_137_754_6;
                            let shaped = n.jet.next(white, q, k_mean);
                            src += jet_source(q, &n.jet, n.diam, self.rho_air, self.c_air) * shaped;
                        }
                        self.later[(at + n.late) & (LATE_MAX - 1)] += src * n.near;
                        if n.near_g > 0.0 {
                            self.later[(at + n.late + n.lag_g) & (LATE_MAX - 1)] += src * n.near_g;
                        }
                        *q_prev = q;
                    }
                }
            }
        }
        self.q_out = q_out;
        self.dq_out = self.later[at];
        self.later[at] = 0.0;
        self.later_at = (at + 1) & (LATE_MAX - 1);
    }

    /// Mass of gas the waves hold above the resting state, kg (for the
    /// conservation tests).  A wave of pressure w fills the c dt of pipe it
    /// crosses in a sample with w A / c^2 per metre: w (A / c) dt.
    pub fn stored_mass(&self) -> f64 {
        let mut m = 0.0;
        for i in 0..self.pipes.len() {
            let per = self.y[2 * i] / self.rate;
            m += (self.lines[2 * i].held() + self.lines[2 * i + 1].held()) * per;
        }
        m
    }
}

/// Jet mixing noise.  Lighthill's eighth-power law for the acoustic power
/// of a subsonic jet, W = K rho_a U^8 D^2 / c_a^5 with K = 3e-5 (Lighthill
/// 1954; the measured range is 3e-5 to 1.2e-4), times the density factor of
/// a hot jet, (rho_j / rho_a)^w with w = 3 M^3.5 / (0.6 + M^3.5) - 1 (SAE
/// ARP876, after Hoch et al. 1973: a hot jet at low Mach number is LOUDER
/// than a cold one), radiated evenly: p_rms^2 = rho_a c_a W / (4 pi r^2).
/// Quasi-steady in the flow of each sample (an exhaust pulse lasts some
/// milliseconds, an eddy at the exit a fraction of one), nothing while air
/// is drawn in.  Returned in the network's units (4 pi r p, kg/s^2) per unit
/// of the shaped noise.  Not modelled: the jet's directivity (loudest some
/// 30 degrees off its axis).
#[inline(always)]
fn jet_source(q: f64, jet: &Hiss, d: f64, rho_a: f64, c_a: f64) -> f64 {
    const K_LIGHTHILL: f64 = 3.0e-5;
    if q <= 0.0 || jet.area <= 0.0 {
        return 0.0;
    }
    let u = q / (jet.rho * jet.area);
    let m = (u / c_a).min(1.0);
    let m35 = math::powf(m, 3.5);
    let w = 3.0 * m35 / (0.6 + m35) - 1.0;
    let hot = math::powf(jet.rho / rho_a, 0.5 * w);
    let u2 = u * u;
    (4.0 * core::f64::consts::PI * K_LIGHTHILL).sqrt() * rho_a * d * u2 * u2 / (c_a * c_a) * hot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pade_power_is_the_power() {
        for a in [0.10, 0.125, 0.143, 0.2] {
            let q = pade33(a);
            let mut worst: f64 = 0.0;
            for i in 0..=1500 {
                let e = -0.5 + i as f64 * 0.001;
                let p = (1.0 + e * (q[0] + e * (q[1] + e * q[2]))) / (1.0 + e * (q[3] + e * (q[4] + e * q[5])));
                worst = worst.max((p / (1.0 + e).powf(a) - 1.0).abs());
            }
            assert!(worst < 1.0e-5, "a {a}: {worst}");
        }
    }
}

/// The pole of a one-pole low-pass (gain 1 at 0 Hz) that loses `kappa`
/// nepers at 1 kHz, standing for a loss that grows as sqrt(f): matched at
/// 2 kHz.
fn loss_pole(kappa: f64, rate: f64) -> f64 {
    if kappa <= 0.0 {
        return 0.0;
    }
    let f = 2000.0_f64.min(0.2 * rate);
    let rho2 = math::exp(-2.0 * kappa * (f / 1000.0).sqrt());
    let (_, cw) = math::sincos_deg(360.0 * f / rate);
    let a = 1.0 - rho2;
    if a < 1.0e-12 {
        return 0.0;
    }
    let h = 1.0 - rho2 * cw;
    ((h - (h * h - a * a).max(0.0).sqrt()) / a).clamp(0.0, 0.9995)
}
