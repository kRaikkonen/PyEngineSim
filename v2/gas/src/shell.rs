//! The sideways sound in a silencer's chambers.
//!
//! A duct in one dimension knows a chamber only as a wide piece of pipe.  Above
//! the pitch at which half a wave fits across it (1.5-2 kHz in the hot gas of a
//! car's rear box) sound also runs from side to side, and since tubes never sit
//! in the middle of both dimensions, they feed it and hear it.
//!
//! Each mode of the box, cos(m pi y / a) cos(n pi z / b) cos(l pi x / L) with m + n
//! > 0, is one oscillator.  Flow into the chamber through a tube's mouth pushes
//! it, and its pressure at the mouth stands against that flow:
//!     q'' + 2 s q' + w^2 q = c^2 / (V <psi^2>) sum psi_i m_i',   p_i = sum psi_i q.
//! What is NOT here, because something else carries it:
//!   * m = n = 0: the chamber's lines (modes are orthogonal: nothing counts twice);
//!   * modes above `LIMIT_HZ`, and those hardly coupled: far below their own
//!     pitch they are only a mass, and that is what is left to the tube's `Rim`.
//! The mass at a rim is the static sum over ALL cross modes (Karal's correction
//! is that sum for a tube in the middle).  `Cross::new` adds it up for the tube
//! where it is, takes off the static mass of the modes that are run, and hands
//! the rest to the rim: the end correction at low frequency stays right.
//!
//! A packed box needs none of this.  Its cross modes would stand in the wool:
//! 24 kPa s/m^2 hot takes 230 dB/m at 1.5 kHz and 400 at 6 (Delany and Bazley
//! 1970), so that a wave is gone within one crossing, T60 0.4-1 ms.
//!
//! In discrete time a mode is a rotation of (x, y), |x, y|^2 / 2 being its energy,
//! turned once a sample and pushed at mid-sample: x += B d, with the mean
//! pressure B (x + B d / 2) against the push.  What the flows give is, to the
//! rounding, what the energy gains, whatever the pitch does meanwhile; a loss is
//! a shorter arrow.  Unconditionally stable.  Pole exactly at w and s.  The two
//! tubes of a chamber are solved together with it.

use crate::net::c2;
use crate::nodes::{Loss, Waves};
use crate::thermo::{gamma, pow_fast, Glide};
use crate::warmth::c2_ref;
use std::f64::consts::PI;

/// Modes up to this pitch at `T_BOX` are run.  Above, a dozen new ones come with
/// every kHz, the tubes carry more than plane waves (from 4-5 kHz) and take the
/// sound out in ways the lines do not know: there the rim's resistance, sound that
/// leaves and does not come back, is the better picture.
const LIMIT_HZ: f64 = 7000.0;
/// Gas in a rear box at load (K): 650-900.
const T_BOX: f64 = 750.0;

/// Loss at the walls re the visco-thermal layers of the bare, smooth box.  The
/// layer theory holds for a cross mode of a smooth tube (Romero et al. 2017,
/// against a test rig); a silencer has tubes crossing the chamber (+20-40 % of
/// wall), spot-welded seams, a double skin and soot.  Estimate, 1.2-2.5.
const LAYERS: f64 = 1.6;

/// Width over height of the shell: rear silencers, oval or rounded, 1.3-2.2.
/// They count as rectangles of the same area and proportion, whose modes are
/// closed formulas; the first eight of an ellipse lie within 11 % of them, 4 % on average
/// (tools/v2_box.py), less than one car's box differs from the next.
const ASPECT: f64 = 1.6;
/// How far tube ends stand into a chamber, clear of the baffle's weld (m):
/// 10-40 mm.  The lines leave it out (a quarter-wave slot at 7 kHz).
pub const REACH: f64 = 0.020;

/// Where a tube goes through the end plates, as shares of the way from the
/// middle to where it would touch the shell, sideways and up.  Inlet and
/// connecting tube stand on opposite sides, or the jet of one would blow
/// straight into the other; the outlet goes back towards the middle, to the tail
/// pipe.  The plate needs 12-20 mm of flange between hole and shell, of the
/// 35-45 mm there are: 0.6 of the way is left.  Pressed plates are seldom symmetric in
/// height: a little up or down.  Estimates: sideways 0.4-0.8, up 0-0.6.  They decide
/// how deep single bands are cut (+-5 dB in a third of an octave above 1 kHz), not how
/// loud or how long a car sounds.
pub const INLET: [f64; 2] = [-0.60, 0.30];
pub const TRANSFER: [f64; 2] = [0.60, -0.30];
pub const OUTLET: [f64; 2] = [-0.35, 0.45];

/// Coupling (psi^2 / <psi^2>, both tubes) under which a mode is not worth
/// running: it holds under a hundredth of what its neighbours do.
const FAINT: f64 = 0.02;

const LANES: usize = 8;
type Lanes = [f32; LANES];

#[derive(Clone, Copy)]
#[repr(align(32))]
struct Eight {
    x: Lanes,
    y: Lanes,
    /// decay x cosine and sine of the turn per sample, and their glides
    c: Lanes,
    s: Lanes,
    dc: Lanes,
    ds: Lanes,
    /// coupling to the way in and the way out
    e: [Lanes; 2],
}

#[inline(always)]
fn total(x: &Lanes) -> f64 {
    (((x[0] + x[4]) + (x[1] + x[5])) + ((x[2] + x[6]) + (x[3] + x[7]))) as f64
}

/// One mode as built.
#[derive(Clone, Copy, Debug)]
pub struct Mode {
    pub m: [usize; 3],
    /// wave number (1/m)
    pub k: f64,
    /// psi / sqrt(<psi^2>), mean over each tube's mouth
    pub e: [f64; 2],
    /// wall area per volume that counts (1/m): 1/Q = layer x wall
    wall: f64,
    to: [f64; 2],
}

/// A tube's mouth in an end plate: area, place from the middle (m).
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub area: f64,
    pub at: [f64; 2],
}

/// Width, height and length of a chamber.
#[derive(Clone, Copy, Debug)]
pub struct Shape(pub [f64; 3]);

impl Shape {
    pub fn oval(section: f64, length: f64) -> Shape {
        Shape([(ASPECT * section).sqrt(), (section / ASPECT).sqrt(), length])
    }
    pub fn hole(&self, area: f64, place: [f64; 2]) -> Hole {
        let r = (area / PI).sqrt();
        Hole { area, at: [0, 1].map(|i| place[i] * (0.5 * self.0[i] - r).max(0.0)) }
    }
}

/// 2 J1(x) / x: the mean of a wave field over a disc re its middle.
pub fn disc(x: f64) -> f64 {
    if x < 1e-3 {
        return 1.0;
    }
    // Abramowitz & Stegun 9.4.4, 9.4.6
    if x < 3.0 {
        let t = (x / 3.0) * (x / 3.0);
        return 2.0 * (0.5 + t * (-0.56249985 + t * (0.21093573 + t * (-0.03954289 + t * (0.00443319 + t * (-0.00031761 + t * 0.00001109))))));
    }
    let t = 3.0 / x;
    let f = 0.79788456 + t * (0.00000156 + t * (0.01659667 + t * (0.00017105 + t * (-0.00249511 + t * (0.00113653 - t * 0.00020033)))));
    let a = x - 2.35619449 + t * (0.12499612 + t * (0.00005650 + t * (-0.00637879 + t * (0.00074348 + t * (0.00079824 - t * 0.00029166)))));
    2.0 * f * a.cos() / (x * x.sqrt())
}

pub struct Cross {
    /// the losses at which gas enters and leaves the chamber
    pub ends: [usize; 2],
    /// the line that holds its gas
    pub line: usize,
    pub modes: Vec<Mode>,
    lanes: Vec<Eight>,
    /// sums over the modes of e_i e_j
    sum: [f64; 3],
    /// sqrt(c^2 dt / V)
    b: Glide,
    volume: f64,
    length: f64,
    dt: f64,
    /// flow through both ends, last sample
    m: [f64; 2],
}

impl Cross {
    /// -> the oscillators, and the end correction (m) left to each hole's rim.
    pub fn new(shape: Shape, holes: [Hole; 2], reach: f64, ends: [usize; 2], line: usize, sr: f64) -> (Cross, [f64; 2]) {
        let [a, b, len] = shape.0;
        let volume = a * b * len;
        let c = c2(T_BOX).sqrt();
        // never near half the sample rate, not even in the hottest gas
        let limit = 2.0 * PI * LIMIT_HZ.min(0.33 * sr) / c;
        let r = holes.map(|h| (h.area / PI).sqrt());
        // psi / sqrt(<psi^2>) of a section's mode over a hole
        let across = |m: usize, n: usize, k: f64, i: usize| {
            let f = |m: usize, x: f64, w: f64| if m == 0 { 1.0 } else { 2f64.sqrt() * (m as f64 * PI * (x / w + 0.5)).cos() };
            f(m, holes[i].at[0], a) * f(n, holes[i].at[1], b) * disc(k * r[i])
        };
        // (the disc's mean has long put an end to the sum there)
        let top = (40.0 / r[0].min(r[1])).min(80.0 * PI / b);
        let mut left = [0.0; 2];
        let mut modes = Vec::new();
        for m in 0..(top * a / PI) as usize {
            for n in 0..(top * b / PI) as usize {
                let (km, kn) = (m as f64 * PI / a, n as f64 * PI / b);
                let k2 = km * km + kn * kn;
                if m + n == 0 || k2 > top * top {
                    continue;
                }
                let k = k2.sqrt();
                let psi = [0, 1].map(|i| across(m, n, k, i));
                // all lengthwise members of this family at rest, at the plate:
                // sum of eps_l / (V k_l^2) = coth(k L) / (k S)
                for i in 0..2 {
                    left[i] += holes[i].area * psi[i] * psi[i] / ((k * len).tanh() * k * a * b);
                }
                for l in 0.. {
                    let kl = l as f64 * PI / len;
                    let k = (k2 + kl * kl).sqrt();
                    if k > limit {
                        break;
                    }
                    let lengthwise = if l == 0 { 1.0 } else { 2f64.sqrt() * (kl * reach).cos() };
                    let e = [psi[0] * lengthwise, psi[1] * lengthwise * if l % 2 == 1 { -1.0 } else { 1.0 }];
                    if e[0] * e[0] + e[1] * e[1] < FAINT {
                        continue;
                    }
                    // Layers on three pairs of walls: friction goes with the
                    // motion along a wall, heat with the pressure at it (which
                    // is twice the mean square of the rest of the box, where
                    // the mode varies towards that wall).
                    let heat = 0.34 / 0.84;
                    let pair = |kw: f64, w: f64| if kw > 0.0 { 2.0 } else { 1.0 } / w * (1.0 - kw * kw / (k * k) + heat);
                    let wall = LAYERS * (pair(km, a) + pair(kn, b) + pair(kl, len));
                    for i in 0..2 {
                        // static mass, as the discrete mode has it
                        let half = 0.5 * c * k / sr;
                        left[i] -= holes[i].area * e[i] * e[i] / (volume * k * k) * (half / half.sin()).powi(2);
                    }
                    modes.push(Mode { m: [m, n, l], k, e, wall, to: [1.0, 0.0] });
                }
            }
        }
        let z = [0.0; LANES];
        let mut lanes = vec![Eight { x: z, y: z, c: z, s: z, dc: z, ds: z, e: [z; 2] }; modes.len().div_ceil(LANES)];
        let mut sum = [0.0; 3];
        for (i, m) in modes.iter().enumerate() {
            for j in 0..2 {
                lanes[i / LANES].e[j][i % LANES] = m.e[j] as f32;
            }
            sum[0] += m.e[0] * m.e[0];
            sum[1] += m.e[0] * m.e[1];
            sum[2] += m.e[1] * m.e[1];
        }
        let mut x = Cross { ends, line, modes, lanes, sum, b: Glide::new((c2_ref(T_BOX) / (sr * volume)).sqrt()), volume, length: len, dt: 1.0 / sr, m: [0.0; 2] };
        x.control(T_BOX, 0.45, 1.0);
        x.control(T_BOX, 0.45, 1.0);
        (x, left.map(|l| l.max(1e-4)))
    }

    /// Angular frequency and decay rate (1/s) of a mode, no tubes.
    pub fn pitch(m: &Mode, t: f64, rho: f64) -> (f64, f64) {
        let w = c2(t).sqrt() * m.k;
        let nu = 1.85e-5 * pow_fast(t / 298.0, 0.7) / rho;
        (w, 0.5 * w * (2.0 * nu / w).sqrt() * m.wall)
    }

    /// Control rate: the chamber's temperature and density.
    pub fn control(&mut self, t: f64, rho: f64, n: f64) {
        self.b.aim((gamma(t) / gamma(T_BOX) * c2_ref(T_BOX) * self.dt / self.volume).sqrt(), n);
        for (i, m) in self.modes.iter_mut().enumerate() {
            let (w, s) = Cross::pitch(m, t, rho);
            let r = 1.0 / (1.0 + s * self.dt);
            let (sin, cos) = (w * self.dt).sin_cos();
            let to = [r * cos, r * sin];
            let (k, j) = (&mut self.lanes[i / LANES], i % LANES);
            (k.c[j], k.s[j]) = (m.to[0] as f32, m.to[1] as f32);
            (k.dc[j], k.ds[j]) = (((to[0] - m.to[0]) / n) as f32, ((to[1] - m.to[1]) / n) as f32);
            m.to = to;
        }
        for v in self.lanes.iter_mut().flat_map(|k| k.x.iter_mut().chain(&mut k.y)) {
            if v.abs() < 1e-12 {
                *v = 0.0;
            }
        }
    }

    /// Both ends of the chamber, together with what stands in it.
    #[inline(always)]
    pub fn scatter(&mut self, losses: &mut [Loss], w: &mut Waves) {
        let b = self.b.step();
        let (mut s0, mut s1) = ([0.0f32; LANES], [0.0f32; LANES]);
        for k in &mut self.lanes {
            let Eight { mut x, mut y, mut c, mut s, dc, ds, e } = *k;
            for j in 0..LANES {
                c[j] += dc[j];
                s[j] += ds[j];
                let t = c[j] * x[j] - s[j] * y[j];
                y[j] = s[j] * x[j] + c[j] * y[j];
                x[j] = t;
                s0[j] += e[0][j] * t;
                s1[j] += e[1][j] * t;
            }
            (k.x, k.y, k.c, k.s) = (x, y, c, s);
        }
        let h0 = b * total(&s0);
        let h1 = b * total(&s1);
        let half = 0.5 * b * b;
        let (r0, r01, r1) = (half * self.sum[0], half * self.sum[1], half * self.sum[2]);
        let i = losses[self.ends[0]].ask(w);
        let o = losses[self.ends[1]].ask(w);
        // Flow in m0, flow out m1:
        //   z0 m0 + q0 m0|m0| = x0 + r01 m1,   z1 m1 + q1 m1|m1| = x1 + r01 m0
        let (x0, z0) = (i.x - h0, i.z + r0);
        let (x1, z1) = (o.x + h1, o.z + r1);
        // The square laws as resistances set by the flow of the last sample, as
        // at a junction: never negative, and the rest is solved exactly, so
        // nothing is made.
        let z0 = z0 + i.q(self.m[0]) * self.m[0].abs();
        let z1 = z1 + o.q(self.m[1]) * self.m[1].abs();
        let id = 1.0 / (z0 * z1 - r01 * r01);
        let m0 = (x0 * z1 + r01 * x1) * id;
        let m1 = (x1 * z0 + r01 * x0) * id;
        losses[self.ends[0]].give(w, &i, m0);
        losses[self.ends[1]].give(w, &o, m1);
        self.m = [m0, m1];
        let (d0, d1) = ((b * m0) as f32, (-b * m1) as f32);
        for k in &mut self.lanes {
            let Eight { mut x, e, .. } = *k;
            for j in 0..LANES {
                x[j] += e[0][j] * d0 + e[1][j] * d1;
            }
            k.x = x;
        }
    }

    pub fn length(&self) -> f64 {
        self.length
    }
    /// Pressure of each mode now, rms over the chamber (Pa).
    pub fn pressures(&self) -> impl Iterator<Item = f64> + '_ {
        self.lanes.iter().flat_map(|k| k.x).take(self.modes.len()).map(|x| x as f64 * self.b.v)
    }
    /// Pressure of the first mode, for the tests.
    pub fn first(&self) -> f64 {
        self.lanes.first().map_or(0.0, |k| k.x[0] as f64 * self.b.v)
    }
    /// Energy held, in the units of flow x pressure x samples.
    pub fn energy(&self) -> f64 {
        self.lanes.iter().flat_map(|k| k.x.into_iter().chain(k.y)).map(|x| 0.5 * (x as f64).powi(2)).sum()
    }
}
