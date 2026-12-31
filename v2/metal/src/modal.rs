//! A structure as a bank of modes: m q'' + eta w m q' + w^2 m q = sum(phi_j F_j).
//!
//! Each mode's velocity response to force is an exact band-pass (bilinear,
//! frequency-warped: zero at DC, so the huge static gas forces leak nothing),
//! run as a complex rotation, which keeps f32 clean at low frequency.
//! Structure of arrays: every loop below runs in vector lanes.

use std::f64::consts::PI;

const LANES: usize = 8;

/// Everything the modes need while they are being laid out.
pub struct Builder {
    sr: f64,
    inputs: usize,
    outputs: usize,
    pole: Vec<(f64, f64)>,
    phi_in: Vec<Vec<f64>>,
    phi_out: Vec<Vec<f64>>,
    pub modes: Vec<(f64, f64)>,
    masses: Vec<f64>,
    shapes: Vec<Vec<f64>>,
}

/// A mode as the parts bolted to it see it: pitch, loss, mass (kg) and shape
/// where they sit.
#[derive(Clone, Debug)]
pub struct Host {
    pub f: f64,
    pub eta: f64,
    pub mass: f64,
    pub shape: Vec<f64>,
}

/// What two coupled modes give each other back, as extra loss of the smaller.
///
/// The parts are run as a chain: casting, then cover, and no way back.  Where
/// both ring at one pitch the chain peaks at 1/(eta_host eta), but a real pair
/// splits in two and peaks at 1/(eta_host eta + mu), mu = grip^2 / (m_host m).
/// The same peak comes out of the chain if the part's loss grows by
/// mu / eta_host, and by less as the pitches move apart.
pub fn hands_back(hosts: &[Host], f: f64, eta: f64, mass: f64, grip: &dyn Fn(&[f64]) -> f64) -> f64 {
    let all: f64 = hosts
        .iter()
        .map(|h| {
            let apart = (f / h.f - h.f / f) / (h.eta + eta);
            grip(&h.shape).powi(2) / (h.mass * mass) / h.eta / (1.0 + apart * apart)
        })
        .sum();
    all.min(0.4)
}

impl Builder {
    pub fn new(sr: f64, inputs: usize, outputs: usize) -> Builder {
        Builder { sr, inputs, outputs, pole: vec![], phi_in: vec![], phi_out: vec![], modes: vec![], masses: vec![], shapes: vec![] }
    }
    /// One mode: frequency (Hz), loss factor, modal mass (kg), the shape at
    /// every force input, and the weight of its velocity in every output.
    pub fn add(&mut self, f: f64, eta: f64, mass: f64, shape: &[f64], out: &[f64]) {
        assert!(shape.len() == self.inputs && out.len() == self.outputs);
        // beyond the band (24 kHz rendering): nothing to hear, nothing to alias
        if f > 0.42 * self.sr || !(f > 1.0) || !(mass > 0.0) {
            return;
        }
        let w = 2.0 * PI * f / self.sr;
        let alpha = w.sin() * eta * 0.5;
        let (b0, a1, a2) = (alpha / (1.0 + alpha), -2.0 * w.cos() / (1.0 + alpha), (1.0 - alpha) / (1.0 + alpha));
        let r = a2.sqrt();
        let c = (-a1 / (2.0 * r)).clamp(-1.0, 1.0);
        let s = (1.0 - c * c).sqrt();
        // peak mobility 1/(m eta w0); Im z of the rotation carries r s z^-1
        let g = 1.0 / (mass * eta * 2.0 * PI * f) * b0 / (r * s);
        self.pole.push((r * c, r * s));
        self.phi_in.push(shape.to_vec());
        self.phi_out.push(out.iter().map(|o| o * g).collect());
        self.modes.push((f, eta));
        self.masses.push(mass);
        self.shapes.push(out.to_vec());
    }
    /// The modes laid so far that weigh `least` or more, with their shapes at
    /// the first `n` outputs.
    pub fn hosts(&self, least: f64, n: usize) -> Vec<Host> {
        (0..self.modes.len())
            .filter(|i| self.masses[*i] >= least)
            .map(|i| Host { f: self.modes[i].0, eta: self.modes[i].1, mass: self.masses[i], shape: self.shapes[i][..n].to_vec() })
            .collect()
    }
    pub fn build(self) -> Bank {
        let len = self.pole.len();
        let n = len.next_multiple_of(LANES);
        let row = |get: &dyn Fn(usize) -> f64| -> Vec<f32> { (0..n).map(|i| if i < len { get(i) as f32 } else { 0.0 }).collect() };
        // Eight modes and four inputs make a patch.  Most modes sit at one
        // cylinder and hear only it and its neighbours; patches of zeros are
        // left out.
        // To leave out many, inputs are taken in the order of the modes they reach.
        let centre = |i: usize| {
            let (mut sum, mut at) = (1e-30, 0.0);
            for (m, shape) in self.phi_in.iter().enumerate() {
                let w = (shape[i] != 0.0) as u8 as f64;
                sum += w;
                at += w * m as f64;
            }
            at / sum
        };
        let mut order: Vec<usize> = (0..self.inputs).collect();
        order.sort_by(|a, b| centre(*a).total_cmp(&centre(*b)));
        let mut patches: Vec<Patch> = Vec::new();
        let mut patches_of = Vec::new();
        for b in 0..n / LANES {
            let before = patches.len();
            for g in 0..self.inputs.div_ceil(4) {
                let phi: [[f32; LANES]; 4] = std::array::from_fn(|j| {
                    std::array::from_fn(|l| match (self.phi_in.get(b * LANES + l), order.get(4 * g + j)) {
                        (Some(shape), Some(input)) => shape[*input] as f32,
                        _ => 0.0,
                    })
                });
                if phi.iter().flatten().any(|p| *p != 0.0) {
                    patches.push(Patch { group: g, phi });
                }
            }
            patches_of.push(patches.len() - before);
        }
        Bank {
            cr: row(&|i| self.pole[i].0),
            ci: row(&|i| self.pole[i].1),
            zr: vec![0.0; n],
            zi: vec![0.0; n],
            patches,
            patches_of,
            // an output that only some rows feed is summed over those alone
            phi_out: (0..self.outputs)
                .map(|o| {
                    let all = row(&|i| self.phi_out[i][o]);
                    let fed = |r: &usize| all[r * LANES..(r + 1) * LANES].iter().any(|w| *w != 0.0);
                    let rows = (0..n / LANES).filter(fed).map(|r| (r, std::array::from_fn(|l| all[r * LANES + l])));
                    rows.collect()
                })
                .collect(),
            order,
            list: self.modes,
            hist: vec![[0.0; 2]; self.inputs],
            diff: vec![0.0; self.inputs.next_multiple_of(4)],
            len,
            #[cfg(target_arch = "x86_64")]
            wide: std::arch::is_x86_feature_detected!("avx2"),
        }
    }
}

/// How strongly eight modes hear four inputs.
#[derive(Clone, Debug)]
#[repr(align(32))]
struct Patch {
    phi: [[f32; LANES]; 4],
    group: usize,
}

#[derive(Clone, Debug)]
pub struct Bank {
    cr: Vec<f32>,
    ci: Vec<f32>,
    zr: Vec<f32>,
    zi: Vec<f32>,
    /// row after row of eight modes, and how many belong to each row
    patches: Vec<Patch>,
    patches_of: Vec<usize>,
    /// each output: the rows it hears, and how strongly
    phi_out: Vec<Vec<(usize, [f32; LANES])>>,
    order: Vec<usize>,
    /// the last two samples of every force (the band-pass's 1 - z^-2)
    hist: Vec<[f32; 2]>,
    diff: Vec<f32>,
    pub len: usize,
    /// pitch and loss of every mode, for reports
    pub list: Vec<(f64, f64)>,
    #[cfg(target_arch = "x86_64")]
    wide: bool,
}

impl Bank {
    #[inline]
    pub fn step(&mut self, force: &[f32], out: &mut [f32]) {
        #[cfg(target_arch = "x86_64")]
        if self.wide {
            // SAFETY: `wide` is only set where the processor has AVX2
            return unsafe { self.run_wide(force, out) };
        }
        self.run(force, out)
    }
    /// The same operations in the same order, eight lanes at once instead of
    /// four: bit for bit the same result.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn run_wide(&mut self, force: &[f32], out: &mut [f32]) {
        self.run(force, out)
    }
    #[inline(always)]
    fn run(&mut self, force: &[f32], out: &mut [f32]) {
        if self.zr.is_empty() {
            out.fill(0.0);
            return;
        }
        for ((i, h), d) in self.order.iter().zip(self.hist.iter_mut()).zip(self.diff.iter_mut()) {
            let f = force[*i];
            *d = f - h[1];
            *h = [f, h[0]];
        }
        let (diff, _) = self.diff.as_chunks::<4>();
        let mut patches = self.patches.iter();
        let rows = self.zr.as_chunks_mut::<LANES>().0.iter_mut().zip(self.zi.as_chunks_mut::<LANES>().0);
        let poles = self.cr.as_chunks::<LANES>().0.iter().zip(self.ci.as_chunks::<LANES>().0);
        for (((zr, zi), (cr, ci)), count) in rows.zip(poles).zip(&self.patches_of) {
            // a floor far below audibility: states never decay into denormals
            let mut u = [1e-20f32; LANES];
            for p in patches.by_ref().take(*count) {
                let d = diff[p.group];
                for l in 0..LANES {
                    u[l] += p.phi[0][l] * d[0] + p.phi[1][l] * d[1] + p.phi[2][l] * d[2] + p.phi[3][l] * d[3];
                }
            }
            // copies: the compiler must see that nothing overlaps
            let (x, y, c, s) = (*zr, *zi, *cr, *ci);
            for l in 0..LANES {
                zr[l] = c[l] * x[l] - s[l] * y[l] + u[l];
            }
            for l in 0..LANES {
                zi[l] = s[l] * x[l] + c[l] * y[l];
            }
        }
        let speeds = self.zi.as_chunks::<LANES>().0;
        for (o, rows) in out.iter_mut().zip(&self.phi_out) {
            let mut acc = [0f32; LANES];
            for (r, w) in rows {
                let z = &speeds[*r];
                for l in 0..LANES {
                    acc[l] += z[l] * w[l];
                }
            }
            *o = acc.iter().sum();
        }
    }
}

/// Free-free beam bending shape n = 1.., 1 at the ends; its modal mass is a
/// quarter of the beam's.
pub fn free_beam(n: usize, xi: f64) -> f64 {
    let bl = match n {
        1 => 4.730_041,
        2 => 7.853_205,
        3 => 10.995_608,
        _ => (n as f64 + 0.5) * PI,
    };
    let s: f64 = (f64::cosh(bl) - f64::cos(bl)) / (f64::sinh(bl) - f64::sin(bl));
    let x = bl * xi.clamp(0.0, 1.0);
    0.5 * (x.cosh() + x.cos() - s * (x.sinh() + x.sin()))
}

/// Simply supported plate, thickness h: natural frequency of mode (m, n).
/// `curve` is the radius of curvature across the m direction (INFINITY = flat):
/// membrane stiffness lifts a curved panel (Donnell's shallow shell).
pub fn plate_hz(c: f64, h: f64, a: f64, b: f64, m: usize, n: usize, curve: f64) -> f64 {
    let (kx, ky) = (m as f64 * PI / a, n as f64 * PI / b);
    let k2 = kx * kx + ky * ky;
    let bend = c * h / 12f64.sqrt() * k2;
    let shell = c / curve * kx * kx / k2;
    (bend * bend + shell * shell).sqrt() / (2.0 * PI)
}

/// Ovalling (n >= 2) of a tube of mean radius r, wall h (inextensional ring).
pub fn ring_hz(c: f64, h: f64, r: f64, n: usize) -> f64 {
    let n2 = (n * n) as f64;
    c * h / 12f64.sqrt() / (r * r) * (n2 * (n2 - 1.0).powi(2) / (n2 + 1.0)).sqrt() / (2.0 * PI)
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;

    #[test]
    fn both_widths_give_the_same_bits() {
        let mut b = Builder::new(48e3, 7, 3);
        for i in 0..21 {
            let shape: Vec<f64> = (0..7).map(|j| if (i + j) % 3 == 0 { 0.0 } else { 0.1 * (i * j + 1) as f64 }).collect();
            b.add(180.0 * (i + 1) as f64, 0.03, 2.0, &shape, &[1.0, 0.3, -0.7]);
        }
        let mut one = b.build();
        let mut two = one.clone();
        two.wide = false;
        let (mut x, mut y) = ([0.0; 3], [0.0; 3]);
        let mut loudest = 0f32;
        for n in 0..5000 {
            let f: [f32; 7] = std::array::from_fn(|j| ((n * (j + 3)) % 17) as f32 - 8.0);
            one.step(&f, &mut x);
            two.step(&f, &mut y);
            loudest = loudest.max(x[0].abs());
            assert_eq!(x.map(f32::to_bits), y.map(f32::to_bits));
        }
        assert!(loudest > 0.0);
    }
}
