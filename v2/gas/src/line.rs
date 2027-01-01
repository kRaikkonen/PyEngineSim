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
use crate::warmth::{Cool, T_REF};
use v2_base::P_ATM;

/// Finite-amplitude steepening: the inviscid Burgers equation
///     dp/dx = K p dp/dt
/// marched along the duct in `m` stages with the Engquist-Osher flux and a
/// limited second-order correction (Sweby 1984).  It is conservative (mass)
/// and dissipates at a shock what a real one does.  The plain first-order flux
/// is not enough: its numerical viscosity takes 5 dB at 4 kHz and 20 dB at 8 kHz
/// from the sound that rides on a 20 kPa wave through 0.6 m of pipe, where
/// theory takes nothing at all and the wall 0.6 dB.
///
/// Every stage holds two samples of delay, and can take away at most one:
/// the crest speed saturates at twice the speed of sound.
pub struct Steepener {
    blocks: Vec<Block>,
    /// where in the last block the last stage sits
    last: usize,
}

/// Stages worked on together.
const LANES: usize = 8;
type Lanes = [f32; LANES];

/// `LANES` stages in a row: one trip through the vector unit.
#[repr(align(32))]
#[derive(Clone, Copy)]
struct Block {
    /// input of each stage, this sample's and the last one's (what a stage puts
    /// out, the next takes in a sample later)
    u: Lanes,
    u1: Lanes,
    /// last fluxes
    f1: Lanes,
    /// u1 less the input before it
    d1: Lanes,
}

/// The lanes moved up by one, `x` in front.
#[inline(always)]
fn shift(x: f32, l: &Lanes) -> Lanes {
    [x, l[0], l[1], l[2], l[3], l[4], l[5], l[6]]
}

impl Steepener {
    pub fn new(stages: usize) -> Steepener {
        let z = [0.0; LANES];
        Steepener { blocks: vec![Block { u: z, u1: z, f1: z, d1: z }; stages.div_ceil(LANES)], last: (stages + LANES - 1) % LANES }
    }
    pub fn stages(&self) -> usize {
        (self.blocks.len() * LANES).saturating_sub(LANES - 1 - self.last)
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
        let inv = 1.0 / lam;
        // what enters the first stage (next sample), and the step it makes
        let mut into = x;
        let Some(first) = self.blocks.first() else { return x };
        let mut front = x - first.u[0];
        let mut out = [0.0f32; LANES];
        for k in &mut self.blocks {
            let Block { u, u1, f1, d1 } = *k;
            // The steps on either side of the one a flux stands on.  The newer
            // one has not come this far yet: it is read a stage back, where
            // it differs by one stage's steepening.
            let (newer, older) = (shift(front, &d1), d1);
            let mut f = [0.0f32; LANES];
            let mut step = [0.0f32; LANES];
            for j in 0..LANES {
                let w = (u[j] - mean) * lam;
                let v = (u1[j] - mean) * lam;
                let a = if w > 0.0 { w } else { 0.0 };
                let a = if a < 1.0 { a } else { 1.0 };
                let b = if v < 0.0 { v } else { 0.0 };
                let b = if b > -1.0 { b } else { -1.0 };
                // Engquist-Osher flux between this sample and the one before
                // it, linear beyond a Courant number of 1
                let first = (a * (w - 0.5 * a) + b * (v - 0.5 * b)) * inv;
                // What it smears, |c| (1 - |c|) / 2 of the step, is taken back,
                // except where the steps next to it say that this is a
                // shock or a crest.
                let c = 0.5 * (w + v);
                // (written with a mask, or it becomes eight branches)
                let up = if c > 0.0 { u32::MAX } else { 0 };
                let up = 2.0 * f32::from_bits(newer[j].to_bits() & up | older[j].to_bits() & !up);
                let c = if c < 0.0 { -c } else { c };
                let c = if c < 1.0 { c } else { 1.0 };
                let s = u[j] - u1[j];
                step[j] = s;
                let lo = if s < 0.0 { s } else { 0.0 };
                let hi = if s > 0.0 { s } else { 0.0 };
                let l = if up > lo { up } else { lo };
                let l = if l < hi { l } else { hi };
                f[j] = first - 0.5 * c * (1.0 - c) * l;
                out[j] = u1[j] + (f[j] - f1[j]);
            }
            *k = Block { u: shift(into, &out), u1: u, f1: f, d1: step };
            into = out[LANES - 1];
            front = older[LANES - 1];
        }
        out[self.last % LANES]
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

/// The wall's visco-thermal loss, both ways: for each wave two shelves side by
/// side, unit gain at DC.
#[derive(Clone, Copy, Default)]
struct WallLoss {
    /// low-passed waves: low shelf there, back, high shelf there, back
    y: [f32; 4],
}

impl WallLoss {
    #[inline(always)]
    fn step(&mut self, a: [f32; 2], k: [f32; 2], x: [f32; 2]) -> [f32; 2] {
        // four lanes of one vector
        let (x4, a4, k4) = ([x[0], x[1], x[0], x[1]], [a[0], a[0], a[1], a[1]], [k[0], k[0], k[1], k[1]]);
        let mut off = [0.0f32; 4];
        for i in 0..4 {
            let d = x4[i] - self.y[i];
            self.y[i] += a4[i] * d;
            // what is left after this sample's step
            off[i] = k4[i] * (d - a4[i] * d);
        }
        [x[0] - (off[0] + off[2]), x[1] - (off[1] + off[3])]
    }
}

/// Corners of the two shelves (Hz) and their depths, x the loss at 6 kHz.
/// Together they keep to the sqrt(f) law within 17 % from 40 Hz to 9 kHz.
/// (One shelf at 1200 Hz had half the loss at 500 Hz, a fifth at 250.)
const WALL_HZ: [f64; 2] = [53.0, 1900.0];
const WALL_DEPTH: [f64; 2] = [0.191, 1.007];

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
    pub wall_radius: f64,
    pub roughness: f64,
    sr: f64,
    ab: Delay,
    ba: Delay,
    w: usize,
    d_ab: Length,
    d_ba: Length,
    /// admittance A/c (kg/s/Pa)
    pub y: Glide,
    k: [Glide; 2],
    lp_a: [f32; 2],
    lam: Glide,
    /// one over the number of stages, each way
    share: [f32; 2],
    st_ab: Steepener,
    st_ba: Steepener,
    wall: WallLoss,
    /// slow means of the two incoming waves
    m_ab: f64,
    m_ba: f64,
    mean_a: f64,
    /// gas temperature (K), written by the owner at the control rate
    pub t: f64,
    /// area factor for ducts that close partly (gliding), 1 = as built
    pub open: f64,
    /// Some: the flow is counted at `T_REF` (see warmth.rs), and this is the
    /// temperature its heat enters and leaves with; None: plain mass flow
    pub warm: Option<[f64; 2]>,
    cool: Cool,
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
        let room = ((shortest - 3.5) / 2.0).max(0.0).floor().min((6 * LANES) as f64);
        // As many as the crest needs, eight at least, as far as there is room; none
        // for what would not move it by two samples.  Counted one by one: in eights,
        // headers of 575 and 580 mm got 8 and 16 of them, the crests of 47 cars came
        // early from some cylinders and late from others, and a V12 growled.
        let stages = |advance: f64| if advance < 1.6 { 0 } else { advance.ceil().max(LANES as f64).min(room) as usize };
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
            k: [Glide::new(0.0); 2],
            lp_a: WALL_HZ.map(|f| (1.0 - (-2.0 * std::f64::consts::PI * f / sr).exp()) as f32),
            lam: Glide::new(1e-9),
            share: [advance, 0.5 * advance].map(|x| 1.0 / stages(x).max(1) as f32),
            st_ab: Steepener::new(stages(advance)),
            // what comes back is a reflection: at most half as high
            st_ba: Steepener::new(stages(0.5 * advance)),
            wall: WallLoss::default(),
            m_ab: 0.0,
            m_ba: 0.0,
            // Slow against the lowest resonance of a long system (15-30 Hz):
            // a delay that followed the oscillation itself would pump it.
            mean_a: 1.0 - (-1.0 / (0.25 * sr)).exp(),
            t: s.t0,
            open: 1.0,
            warm: None,
            cool: Cool::default(),
        };
        // twice: a glide starts from its last target
        l.control(1.0);
        l.control(1.0);
        l
    }

    /// Mean mass flow a -> b (kg/s).
    pub fn mean_flow(&self) -> f64 {
        let f = self.y.v * (self.m_ab - self.m_ba);
        self.warm.map_or(f, |[a, b]| f * 2.0 * T_REF / (a + b))
    }
    /// Mass per unit of the flow the line carries: 1, or T_REF / T.
    pub fn heavy(&self) -> f64 {
        if self.warm.is_some() { T_REF / self.t } else { 1.0 }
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
        for v in &mut self.wall.y {
            if v.abs() < 1e-12 {
                *v = 0.0;
            }
        }
        let c = sound(self.t);
        let u = self.velocity().clamp(-0.35 * c, 0.35 * c);
        let max = (self.ab.mask - 3) as f64;
        self.d_ab.aim((self.length / (c + u) * self.sr - self.st_ab.delay()).clamp(2.0, max), n);
        self.d_ba.aim((self.length / (c - u) * self.sr - self.st_ba.delay()).clamp(2.0, max), n);
        self.y.aim(self.area * self.open / (c * self.heavy()), n);
        if let Some([a, b]) = self.warm {
            self.cool.aim(a, b, u, 2.0 * self.wall_radius, self.m_ab + self.m_ba, self.sr, n);
        }

        // Kirchhoff wall attenuation at 6 kHz, alpha = sqrt(w nu / 2)/(r c)
        // (1 + (g-1)/sqrt(Pr)); viscosity by Sutherland's 0.7 power
        let nu = 1.85e-5 * pow_fast(self.t / 298.0, 0.7) / self.rho();
        let alpha = (std::f64::consts::PI * 6000.0 * nu).sqrt() / (self.wall_radius * c) * 1.45;
        let loss = alpha * self.length * self.roughness;
        let left = exp_fast(-WALL_DEPTH[1] * loss);
        self.k[1].aim(1.0 - left, n);
        // In a catalyst's channels the layers of the walls meet at low
        // frequency: what they cost there is the brick's flow resistance,
        // which its faces carry.
        // (the two together take no more than all of it)
        let low = if self.wall_radius > 3e-3 { (1.0 - exp_fast(-WALL_DEPTH[0] * loss)).min(left) } else { 0.0 };
        self.k[0].aim(low, n);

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
        let k = [self.k[0].step() as f32, self.k[1].step() as f32];
        let mut at_b = self.ab.read(self.w, &mut self.d_ab);
        let mut at_a = self.ba.read(self.w, &mut self.d_ba);
        if self.st_ab.stages() > 0 {
            let lam = self.lam.step() as f32;
            let (lam_ab, lam_ba) = (lam * self.share[0], lam * self.share[1]);
            at_b = self.st_ab.step(at_b, lam_ab, self.m_ab as f32);
            at_a = self.st_ba.step(at_a, lam_ba, self.m_ba as f32);
        }
        let [at_b, at_a] = self.wall.step(self.lp_a, k, [at_b, at_a]);
        let (at_a, at_b) = (at_a as f64, at_b as f64);
        self.m_ab += self.mean_a * (at_b - self.m_ab);
        self.m_ba += self.mean_a * (at_a - self.m_ba);
        let s = if self.warm.is_some() { self.cool.step(at_a, at_b) } else { 0.0 };
        (at_a - s, at_b - s)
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

    /// Test stand: a pressure impulse (one sample, Pa) on the wave that has
    /// just left end a.
    pub fn strike(&mut self, x: f32) {
        self.ab.write(self.w, self.ab.buf[self.w] + x);
    }

    /// Stages of steepening, both ways.
    pub fn stages(&self) -> usize { // stand
        self.st_ab.stages() + self.st_ba.stages()
    }
}
