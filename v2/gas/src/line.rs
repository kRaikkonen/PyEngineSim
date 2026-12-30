//! One length of duct as a pair of travelling waves.
//!
//! State: gauge pressure waves p+ and p- (Pa re ambient, mean INCLUDED), with
//! p = p+ + p-  and mass flow m = Y (p+ - p-),  Y = A/c.  Carried this way the
//! mean flow and the mean back-pressure travel in the same lines as the
//! sound, and nothing in a line can create or destroy mass.
//!
//! In a line, each wave
//!   * takes L/(c+u) or L/(c-u) (mean-flow convection; both glide),
//!   * steepens: the crest of a pulse of tens of kPa overtakes its foot,
//!   * loses high frequencies to the wall (visco-thermal layer).
//! The turbulent friction, which costs mean pressure, is a series resistance
//! and lives in the nodes, where it can be exact about mass.

use crate::thermo::{exp_fast, pow_fast, Glide, R_GAS};
use v2_base::P_ATM;

/// Finite-amplitude steepening: the inviscid Burgers equation
///     dp/dx = K p dp/dt
/// marched along the duct in `m` stages with the Engquist-Osher flux.  That
/// scheme is conservative (mass), monotone (no overshoot, no ringing) and
/// satisfies the entropy condition (a shock dissipates exactly the energy a
/// real one does), so it cannot make noise or gain.
///
/// Every stage holds two samples of delay, and can take away at most one:
/// the crest speed saturates at twice the speed of sound.
pub struct Steepener {
    /// Inputs of all stages: this sample's, last sample's, and the next one's
    /// being written (what a stage puts out, the next takes in a sample
    /// later).  The three change roles instead of being copied.
    u: [Vec<f32>; 3],
    now: usize,
    /// last fluxes
    f1: Vec<f32>,
}

/// Stages worked on together.
const LANES: usize = 8;

impl Steepener {
    /// `stages`: a multiple of `LANES`.
    pub fn new(stages: usize) -> Steepener {
        let u = || vec![0.0; stages + 1];
        Steepener { u: [u(), u(), u()], now: 0, f1: vec![0.0; stages] }
    }
    pub fn stages(&self) -> usize {
        self.f1.len()
    }
    /// Delay of an infinitesimal wave, in samples.
    pub fn delay(&self) -> f64 {
        (2 * self.stages()) as f64
    }
    /// `lam`: samples of advance per pascal per stage; `mean`: the slow
    /// pressure the crest speed counts from.  Only the flux sees it: taking it
    /// off the wave and adding it back later would feed the mean's own ripple
    /// round a loop with gain.
    #[inline(always)]
    pub fn step(&mut self, x: f32, lam: f32, mean: f32) -> f32 {
        let m = self.f1.len();
        if m == 0 {
            return x;
        }
        let [a, b, c] = &mut self.u;
        let (now, last, next) = match self.now {
            0 => (a, b, c),
            1 => (b, c, a),
            _ => (c, a, b),
        };
        self.now = (self.now + 2) % 3;
        // taken in next sample: nothing here waits for x
        next[0] = x;
        let inv = 1.0 / lam;
        let (next, now, last) = (&mut next[1..=m], &now[..m], &last[..m]);
        let old = next.chunks_exact_mut(LANES).zip(now.chunks_exact(LANES)).zip(last.chunks_exact(LANES));
        for (((next, u), u1), f1) in old.zip(self.f1.chunks_exact_mut(LANES)) {
            // Fixed sizes, and everything loaded before anything is stored:
            // one trip through the vector unit.
            let get = |s: &[f32]| -> [f32; LANES] { s.try_into().unwrap_or([0.0; LANES]) };
            let (u, u1, g) = (get(u), get(u1), get(f1));
            let mut f = [0.0f32; LANES];
            let mut out = [0.0f32; LANES];
            for j in 0..LANES {
                let w = (u[j] - mean) * lam;
                let v = (u1[j] - mean) * lam;
                let a = if w > 0.0 { w } else { 0.0 };
                let a = if a < 1.0 { a } else { 1.0 };
                let b = if v < 0.0 { v } else { 0.0 };
                let b = if b > -1.0 { b } else { -1.0 };
                // Engquist-Osher flux between this sample and the one before
                // it, linear beyond a Courant number of 1
                f[j] = (a * (w - 0.5 * a) + b * (v - 0.5 * b)) * inv;
            }
            for j in 0..LANES {
                out[j] = u1[j] + (f[j] - g[j]);
            }
            next.copy_from_slice(&out);
            f1.copy_from_slice(&f);
        }
        next[m - 1]
    }
}

/// Delay in samples as a gliding fixed-point number (32 fractional bits):
/// integers neither drift nor need rounding.
#[derive(Clone, Copy)]
struct Length {
    d: i64,
    step: i64,
    to: i64,
}

impl Length {
    fn new(d: f64) -> Length {
        let d = (d * 4294967296.0) as i64;
        Length { d, step: 0, to: d }
    }
    fn aim(&mut self, to: f64, n: f64) {
        self.d = self.to;
        // a target the glide reaches exactly
        self.step = (to * 4294967296.0) as i64;
        self.step = (self.step - self.d) / n as i64;
        self.to = self.d + self.step * n as i64;
    }
}

/// Circular delay, read with third-order Lagrange interpolation in its
/// centred interval, where |H| <= 1 at every frequency.
struct Delay {
    /// the first few samples are repeated behind the end, so that a read is
    /// always one piece
    buf: Vec<f32>,
    mask: usize,
}

const WRAP: usize = 4;

impl Delay {
    fn new(max: f64) -> Delay {
        let n = (max.ceil() as usize + 6).next_power_of_two();
        Delay { buf: vec![0.0; n + WRAP], mask: n - 1 }
    }
    #[inline(always)]
    fn write(&mut self, w: usize, x: f32) {
        self.buf[w] = x;
        if w < WRAP {
            self.buf[w + self.mask + 1] = x;
        }
    }
    /// Value written `d` samples ago (d >= 2; d = 1 is the newest).
    #[inline(always)]
    fn read(&self, w: usize, d: &mut Length) -> f32 {
        d.d += d.step;
        let f = (d.d as u32 >> 1) as i32 as f32 * (1.0 / 2147483648.0);
        let at = w.wrapping_sub(1).wrapping_sub((d.d >> 32) as usize) & self.mask;
        let [e, c, b, a]: [f32; 4] = self.buf[at..at + 4].try_into().unwrap_or([0.0; 4]);
        let c1 = c - a * (1.0 / 3.0) - 0.5 * b - e * (1.0 / 6.0);
        let c2 = 0.5 * (a + c) - b;
        let c3 = (e - a) * (1.0 / 6.0) + 0.5 * (b - c);
        ((c3 * f + c2) * f + c1) * f + b
    }
}

/// Unit gain at DC, 1-k at high frequency: the wall's visco-thermal loss.
#[derive(Clone, Copy, Default)]
struct WallLoss {
    y: f32,
}

/// Corner of the wall-loss shelf (Hz).  With it a first-order shelf stays
/// within 30 % of the sqrt(f) law from 0.9 to 8 kHz; below, it falls
/// short, and the nodes' resistances take over.
const WALL_HZ: f64 = 1200.0;

pub struct LineSpec {
    pub length: f64,
    /// flow area (m^2)
    pub area: f64,
    /// radius that sets the wall loss (a catalyst channel's own, for a brick)
    pub wall_radius: f64,
    /// loss relative to a smooth wall (1 = smooth)
    pub roughness: f64,
    /// starting gas temperature (K)
    pub t0: f64,
    /// highest crest expected in it (Pa): how much steepening to provide for;
    /// 0 = none
    pub crest: f64,
}

pub struct Line {
    pub length: f64,
    pub area: f64,
    wall_radius: f64,
    roughness: f64,
    sr: f64,
    ab: Delay,
    ba: Delay,
    w: usize,
    d_ab: Length,
    d_ba: Length,
    /// admittance A/c (kg/s/Pa)
    pub y: Glide,
    k: Glide,
    lp_a: f32,
    lam: Glide,
    /// one over the number of stages, each way
    share: [f32; 2],
    st_ab: Steepener,
    st_ba: Steepener,
    l_ab: WallLoss,
    l_ba: WallLoss,
    /// slow means of the two incoming waves
    m_ab: f64,
    m_ba: f64,
    mean_a: f64,
    /// gas temperature (K), written by the owner at the control rate
    pub t: f64,
    /// area factor for ducts that close partly (gliding), 1 = as built
    pub open: f64,
}

fn sound(t: f64) -> f64 {
    (crate::thermo::gamma(t) * R_GAS * t).sqrt()
}

impl Line {
    pub fn new(s: &LineSpec, sr: f64) -> Line {
        // the longest it can get: cold gas, against the flow
        let slowest = 300.0 * 0.6;
        // the shortest: 1100-1200 K gas, with the mean flow (650-700 + 80-120
        // m/s; the lengths are clamped if it ever gets faster)
        let shortest = s.length / 780.0 * sr;
        // a stage can advance a crest by one sample
        let advance = 0.876 * s.length / 560.0 * sr * s.crest / P_ATM;
        let room = ((shortest - 3.5) / (2 * LANES) as f64).max(0.0).floor().min(6.0);
        let stages = |advance: f64| (advance / LANES as f64 + 0.3).round().min(room) as usize * LANES;
        let max = s.length / slowest * sr + 8.0;
        let c = sound(s.t0);
        let d = s.length / c * sr;
        let mut l = Line {
            length: s.length,
            area: s.area,
            wall_radius: s.wall_radius,
            roughness: s.roughness,
            sr,
            ab: Delay::new(max),
            ba: Delay::new(max),
            w: 0,
            d_ab: Length::new(d),
            d_ba: Length::new(d),
            y: Glide::new(s.area / c),
            k: Glide::new(0.0),
            lp_a: (1.0 - (-2.0 * std::f64::consts::PI * WALL_HZ / sr).exp()) as f32,
            lam: Glide::new(1e-9),
            share: [advance, 0.5 * advance].map(|x| 1.0 / stages(x).max(1) as f32),
            st_ab: Steepener::new(stages(advance)),
            // what comes back is a reflection: at most half as high
            st_ba: Steepener::new(stages(0.5 * advance)),
            l_ab: WallLoss::default(),
            l_ba: WallLoss::default(),
            m_ab: 0.0,
            m_ba: 0.0,
            // Slow against the lowest resonance of a long system (15-30 Hz):
            // a delay that followed the oscillation itself would pump it.
            mean_a: 1.0 - (-1.0 / (0.25 * sr)).exp(),
            t: s.t0,
            open: 1.0,
        };
        // twice: a glide starts from its last target
        l.control(1.0);
        l.control(1.0);
        l
    }

    /// Mean mass flow a -> b (kg/s).
    pub fn mean_flow(&self) -> f64 {
        self.y.v * (self.m_ab - self.m_ba)
    }
    /// Mean gauge pressure.
    pub fn mean_p(&self) -> f64 {
        self.m_ab + self.m_ba
    }
    /// Mean density.
    pub fn rho(&self) -> f64 {
        (P_ATM + self.mean_p()).max(0.05 * P_ATM) / (R_GAS * self.t)
    }
    /// Mean velocity (m/s, a -> b).
    pub fn velocity(&self) -> f64 {
        self.mean_flow() / (self.rho() * self.area * self.open)
    }

    /// Control rate: temperature and mean flow into delays and losses; `n`
    /// samples until the next call.
    pub fn control(&mut self, n: f64) {
        for v in [&mut self.m_ab, &mut self.m_ba] {
            if v.abs() < 1e-12 {
                *v = 0.0;
            }
        }
        for v in [&mut self.l_ab.y, &mut self.l_ba.y] {
            if v.abs() < 1e-12 {
                *v = 0.0;
            }
        }
        let c = sound(self.t);
        let u = self.velocity().clamp(-0.35 * c, 0.35 * c);
        let max = (self.ab.mask - 3) as f64;
        self.d_ab.aim((self.length / (c + u) * self.sr - self.st_ab.delay()).clamp(2.0, max), n);
        self.d_ba.aim((self.length / (c - u) * self.sr - self.st_ba.delay()).clamp(2.0, max), n);
        self.y.aim(self.area * self.open / c, n);

        // Kirchhoff wall attenuation at 6 kHz, alpha = sqrt(w nu / 2)/(r c)
        // (1 + (g-1)/sqrt(Pr)); viscosity by Sutherland's 0.7 power
        let nu = 1.85e-5 * pow_fast(self.t / 298.0, 0.7) / self.rho();
        let alpha = (std::f64::consts::PI * 6000.0 * nu).sqrt() / (self.wall_radius * c) * 1.45;
        // the shelf has reached 0.962 of its depth there
        self.k.aim(((1.0 - exp_fast(-alpha * self.length * self.roughness)) / 0.962).min(0.9), n);

        // crest advance: dt/dx = (g+1)/(2 g) p / (P c), shared by the stages
        if self.st_ab.stages() > 0 {
            let total = 0.876 * self.length / c * self.sr / (P_ATM + self.mean_p()).max(0.2 * P_ATM);
            self.lam.aim(total, n);
        }
    }

    /// The waves arriving this sample: (at end a, at end b).
    #[inline(always)]
    pub fn arrive(&mut self) -> (f64, f64) {
        self.y.step();
        let k = self.k.step() as f32;
        let mut at_b = self.ab.read(self.w, &mut self.d_ab);
        let mut at_a = self.ba.read(self.w, &mut self.d_ba);
        if self.st_ab.stages() > 0 {
            let lam = self.lam.step() as f32;
            let (lam_ab, lam_ba) = (lam * self.share[0], lam * self.share[1]);
            at_b = self.st_ab.step(at_b, lam_ab, self.m_ab as f32);
            at_a = self.st_ba.step(at_a, lam_ba, self.m_ba as f32);
        }
        self.l_ab.y += self.lp_a * (at_b - self.l_ab.y);
        self.l_ba.y += self.lp_a * (at_a - self.l_ba.y);
        at_b -= k * (at_b - self.l_ab.y);
        at_a -= k * (at_a - self.l_ba.y);
        let (at_a, at_b) = (at_a as f64, at_b as f64);
        self.m_ab += self.mean_a * (at_b - self.m_ab);
        self.m_ba += self.mean_a * (at_a - self.m_ba);
        (at_a, at_b)
    }

    /// The waves leaving the two ends this sample.
    #[inline(always)]
    pub fn depart(&mut self, from_a: f64, from_b: f64) {
        self.w = (self.w + 1) & self.ab.mask;
        // anything below a nanopascal is silence (and would end in denormals)
        let f = |x: f64| if x.abs() < 1e-9 { 0.0 } else { x as f32 };
        self.ab.write(self.w, f(from_a));
        self.ba.write(self.w, f(from_b));
    }
}
