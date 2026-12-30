//! Slider-crank forces of every cylinder, and what is left of them once the
//! crankshaft has been balanced the way that kind of crankshaft is balanced.
//!
//! Convention: crank angle grows towards +x (to the right, seen from the
//! front of the block); a cylinder leaning by beta has its axis
//! u = (sin b, cos b) in (x, z) and its thrust direction v = (cos b, -sin b).
//! At phase phi past its TDC its crankpin points along u cos phi + v sin phi.
//!
//!   piston:  m a = R - F_gas              R = rod force along the axis
//!   block :  head  + F_gas u
//!            liner - N v,  N = R tan psi
//!            mains - R u + N v            (sum = -m a u : only inertia leaves)
//!   torque:  T = R r (sin phi + lam sin phi cos phi / q)
//! The crank is a spring.  A burning charge does not push a rigid rod on a rigid
//! bearing: piston, rod and crankpin (some 2-3 kg) ride on the bending of
//! the throw between its mains (1.5-3e8 N/m) and on two oil films.  What the
//! bearing gets of the gas force's rise is therefore stronger near 1-2 kHz and
//! little above 3 kHz.  See `Spring`.
//! The block feels -T: the couple N makes over the height of the piston.

use crate::pulse::wrap;
use crate::size::Size;
use std::f64::consts::PI;
use v2_base::dsp::{Biquad, Rng};
use v2_base::{Bus, Cfg, Kind, Rig, MAX_CYL, P_ATM};

const N: usize = MAX_CYL;

#[derive(Clone, Copy, Debug)]
pub struct Throw {
    pub ux: f64,
    pub uz: f64,
    /// position along the crank (m)
    pub axial: f64,
    fire: f64,
    cf: f64,
    sf: f64,
    r: f64,
    lam: f64,
    area: f64,
    /// reciprocating mass: piston, rings, pin, small end
    pub mass: f64,
}

/// Forces of one sample.  Per cylinder in N; sums in N and Nm.
#[derive(Clone, Debug)]
pub struct Forces {
    /// gas on the head, along u
    pub gas: [f32; N],
    /// crank on the mains
    pub main_x: [f32; N],
    pub main_z: [f32; N],
    /// piston on the liner, along v
    pub side: [f32; N],
    /// throw on its bearing, along u (its counterweight included), and u
    pub rod: [f32; N],
    pub lean: [(f64, f64); N],
    /// front and rear bulkhead: imbalance left in the crank, balance shafts
    pub ends: [f32; 4],
    /// free force on the whole engine, across and up
    pub fx: f64,
    pub fz: f64,
    /// free couples: pitching (sum axial Fz) and yawing (sum axial Fx)
    pub pitch: f64,
    pub yaw: f64,
    /// torque on the crank
    pub torque: f64,
    /// each cylinder's phase, turns of 720 deg, 0..1
    pub phase: [f64; N],
}

/// How each throw hands the gas force down: unity at rest, resonant at the
/// throw's bending, isolating above.
struct Spring {
    n: usize,
    /// one low-pass a throw, laid out for the vector unit: b0 = b1/2 = b2
    b: [f32; N],
    a: [[f32; N]; 2],
    z: [[f32; N]; 2],
}

impl Spring {
    fn new(cfg: &Cfg, rig: &Rig, size: &Size, sr: f64, rng: &mut Rng) -> Spring {
        // Geometrically alike cranks: pitch falls as size grows.  1350 Hz at an
        // 86 mm bore (published first throw / rod modes 800-1800); the short
        // stroke and big pins of a race crank give a third more, two rods on
        // one pin a tenth less.
        let pins = if rig.banks == 2 && rig.bank_angle_deg.iter().all(|a| a.abs() < 89.0) { 0.9 } else { 1.0 };
        let squat = (cfg.cylinders[0].bore / cfg.cylinders[0].stroke).clamp(0.8, 1.9).sqrt();
        let f = 1350.0 * (0.086 / size.bore) * squat * pins * if size.race { 1.3 } else { 1.0 };
        // films, gaskets and the caps' joints damp it heavily: Q 1.7 (range 1-3)
        let mut s = Spring { n: rig.n, b: [0.0; N], a: [[0.0; N]; 2], z: [[0.0; N]; 2] };
        for k in 0..rig.n {
            let f = (f * (1.0 + 0.06 * rng.white() as f64)).min(0.4 * sr);
            let b = Biquad::lowpass(f, 1.7, sr);
            s.b[k] = b.b[0];
            (s.a[0][k], s.a[1][k]) = (b.a[0], b.a[1]);
        }
        s
    }
    /// what arrives below, less what went in
    #[inline]
    fn more(&mut self, gas: &[f32; N]) -> [f32; N] {
        let mut out = [0.0; N];
        let [z0, z1] = &mut self.z;
        let [a0, a1] = &self.a;
        for i in (0..self.n).step_by(4) {
            for k in i..(i + 4).min(N) {
                let half = self.b[k] * gas[k];
                let y = half + z0[k];
                z0[k] = 2.0 * half - a0[k] * y + z1[k];
                z1[k] = half - a1[k] * y;
                out[k] = y - gas[k];
            }
        }
        out
    }
}

pub struct Crank {
    pub throws: Vec<Throw>,
    spring: Spring,
    fours: Vec<Four>,
    rotary: bool,
    dt: f64,
    last_v: [f64; N],
    last_p: [f64; N],
    imbalance: [(f64, f64); 2],
    end: f64,
    /// force re omega^2 of the balance shafts: order, and the complex
    /// amplitudes of (fx, fz, pitch, yaw) they put against the crank's
    shaft: Option<(f64, [(f64, f64); 4])>,
    pub f: Forces,
}

/// First- and second-order free force and couple of a crank at 1 rad/s after
/// counterweighting: [order-1][fx, fz, pitch, yaw] as (cos, sin) amplitudes.
pub type Residual = [[(f64, f64); 4]; 2];

pub fn residual(throws: &[Throw]) -> Residual {
    const M: usize = 48;
    let mut out = [[(0.0, 0.0); 4]; 2];
    for i in 0..M {
        let th = 2.0 * PI * i as f64 / M as f64;
        let mut sum = [0.0; 4];
        for t in throws {
            let (fx, fz) = t.inertia(th);
            sum[0] += fx;
            sum[1] += fz;
            sum[2] += fz * t.axial;
            sum[3] += fx * t.axial;
        }
        for (o, row) in out.iter_mut().enumerate() {
            let a = (o + 1) as f64 * th;
            for (c, s) in row.iter_mut().zip(sum) {
                c.0 += s * a.cos() * 2.0 / M as f64;
                c.1 += s * a.sin() * 2.0 / M as f64;
            }
        }
    }
    out
}

/// Size of one order's (force, couple).
pub fn magnitude(r: &[(f64, f64); 4]) -> (f64, f64) {
    let m = |i: usize, j: usize| (r[i].0.powi(2) + r[i].1.powi(2) + r[j].0.powi(2) + r[j].1.powi(2)).sqrt();
    (m(0, 1), m(2, 3))
}

impl Throw {
    /// Counterweight on this throw, force along the pin / omega^2: it carries
    /// everything that rotates (which therefore appears nowhere here) and half
    /// of what reciprocates.  Half is what turns a cross-plane V8, a 90 deg V
    /// or a radial smooth, and what leaves an in-line three or five a couple
    /// that spins backwards.
    #[inline]
    fn counter(&self) -> f64 {
        -0.5 * self.mass * self.r
    }
    /// free inertia force on the block at crank angle th, omega = 1
    fn inertia(&self, th: f64) -> (f64, f64) {
        let (s, c) = (th - self.fire).sin_cos();
        let (a, _) = kin(self.lam, self.r, s, c);
        let (along, across) = (-self.mass * a + self.counter() * c, self.counter() * s);
        (along * self.ux + across * self.uz, along * self.uz - across * self.ux)
    }
    fn lean(&mut self, u: (f64, f64)) {
        (self.ux, self.uz) = u;
    }
    /// direction of the crankpin at crank angle 0
    fn pin(&self) -> f64 {
        (self.ux.atan2(self.uz) - self.fire).rem_euclid(2.0 * PI)
    }
}

/// Four throws side by side, for the vector unit.  Fewer than four: the rest
/// weigh nothing and have no bore.
struct Four {
    cf: [f64; 4],
    sf: [f64; 4],
    ux: [f64; 4],
    uz: [f64; 4],
    axial: [f64; 4],
    lam: [f64; 4],
    r: [f64; 4],
    mass: [f64; 4],
    counter: [f64; 4],
}

impl Four {
    fn new(t: &[Throw]) -> Four {
        let of = |get: &dyn Fn(&Throw) -> f64| std::array::from_fn(|l| t.get(l).map_or(0.0, get));
        Four {
            cf: of(&|t| t.cf),
            sf: of(&|t| t.sf),
            ux: of(&|t| t.ux),
            uz: of(&|t| t.uz),
            axial: of(&|t| t.axial),
            lam: of(&|t| t.lam),
            r: of(&|t| t.r),
            mass: of(&|t| t.mass),
            counter: of(&|t| t.counter()),
        }
    }
    /// The forces listed at the top of this file, from the gas forces already in
    /// `f.gas`; `sum` = torque, fx, fz, pitch, yaw.
    #[inline(always)]
    fn add(&self, s0: f64, c0: f64, w2: f64, at: usize, f: &mut Forces, sum: &mut [f64; 5]) {
        let gas: [f32; 4] = f.gas[at..at + 4].try_into().expect("room for four");
        let (mut side, mut main_x, mut main_z) = ([0f32; 4], [0f32; 4], [0f32; 4]);
        let mut free = [[0.0; 4]; 5];
        for l in 0..4 {
            let (lam, r, ux, uz) = (self.lam[l], self.r[l], self.ux[l], self.uz[l]);
            let s = s0 * self.cf[l] - c0 * self.sf[l];
            let c = c0 * self.cf[l] + s0 * self.sf[l];
            let (acc, sec) = kin(lam, r, s, c);
            let ma = self.mass[l] * acc * w2;
            let rod = gas[l] as f64 + ma;
            let n = rod * lam * s * sec;
            let cw = self.counter[l] * w2;
            let (along, across) = (cw * c - rod, cw * s + n);
            side[l] = -n as f32;
            main_x[l] = (along * ux + across * uz) as f32;
            main_z[l] = (along * uz - across * ux) as f32;
            let (along, across) = (cw * c - ma, cw * s);
            let (fx, fz) = (along * ux + across * uz, along * uz - across * ux);
            free[0][l] = rod * r * (s + lam * s * c * sec);
            free[1][l] = fx;
            free[2][l] = fz;
            free[3][l] = fz * self.axial[l];
            free[4][l] = fx * self.axial[l];
        }
        f.side[at..at + 4].copy_from_slice(&side);
        f.main_x[at..at + 4].copy_from_slice(&main_x);
        f.main_z[at..at + 4].copy_from_slice(&main_z);
        for (s, x) in sum.iter_mut().zip(&free) {
            *s += (x[0] + x[1]) + (x[2] + x[3]);
        }
    }
}

#[inline(always)]
fn add_each(fours: &[Four], s0: f64, c0: f64, w2: f64, f: &mut Forces) -> [f64; 5] {
    let mut sum = [0.0; 5];
    for (g, t) in fours.iter().enumerate() {
        t.add(s0, c0, w2, 4 * g, f, &mut sum);
    }
    sum
}

/// The same with four lanes of f64, where the processor has them.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn add_wide(fours: &[Four], s0: f64, c0: f64, w2: f64, f: &mut Forces) -> [f64; 5] {
    add_each(fours, s0, c0, w2, f)
}

fn add_all(fours: &[Four], s0: f64, c0: f64, w2: f64, f: &mut Forces) -> [f64; 5] {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: just checked (the answer is cached: one load, one branch)
        return unsafe { add_wide(fours, s0, c0, w2, f) };
    }
    add_each(fours, s0, c0, w2, f)
}

/// Piston acceleration / omega^2, and 1 / cos psi of the rod, at (sin, cos) of
/// the crank angle past TDC.
#[inline(always)]
fn kin(l: f64, r: f64, s: f64, c: f64) -> (f64, f64) {
    // 1 / sqrt(1 - x) as a series: x stays below 0.12, error below 1e-6
    let x = l * l * s * s;
    let i = 1.0 + x * (0.5 + x * (0.375 + x * (0.3125 + x * (0.273_437_5 + x * 0.246_093_75))));
    let li = l * i;
    (-r * (c + li * (c * c - s * s) + li * li * li * s * s * c * c), i)
}

fn apart(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(2.0 * PI);
    d.min(2.0 * PI - d)
}

impl Crank {
    pub fn new(cfg: &Cfg, rig: &Rig, size: &Size, sr: f64, rng: &mut Rng) -> Crank {
        let rotary = rig.kind == Kind::Rotary;
        // Piston, pin and rings over bore^3 (kg/m^3): 660 for a road petrol
        // piston (420 g at 86 mm; range 500-800), 1150 for a diesel's.  The
        // peak acceleration it must stand makes it lighter: 0.45 of that in F1.
        let accel = 0.5 * size.stroke * size.omega_max.powi(2);
        let duty = (22e3 / accel.max(1.0)).sqrt().clamp(0.45, 1.15);
        let piston = if rig.diesel { 1150.0 } else { 660.0 * duty };
        // rod: 580 g at 86 x 144 mm; one third of it goes up and down
        let rod = 545.0 * if rig.diesel { 1.9 } else { duty };
        let throws: Vec<Throw> = (0..rig.n)
            .map(|k| {
                let c = &cfg.cylinders[k];
                let beta = rig.bank_angle_deg[k].to_radians();
                let fire = rig.fire_deg[k].to_radians();
                let axial = if rotary {
                    (0.5 * (rig.ports as f64 - 1.0) - rig.port[k] as f64) * 0.13
                } else {
                    rig.axial[k]
                };
                // 13B: eccentricity 15 mm, rotor radius 105, width 80.  The gas
                // pushes on a flank sqrt(3) R wide; nothing reciprocates.
                let (r, lam, area, mass) = if rotary {
                    (0.015, 0.0, 3f64.sqrt() * 0.105 * 0.080, 0.0)
                } else {
                    let m = piston * c.bore.powi(3) + rod * c.bore.powi(2) * c.rod_length / 3.0;
                    // pistons are weight-matched to about half a per cent
                    (0.5 * c.stroke, 0.5 * c.stroke / c.rod_length, PI / 4.0 * c.bore * c.bore, m * (1.0 + 0.004 * rng.gauss()))
                };
                Throw { ux: beta.sin(), uz: beta.cos(), axial, fire, cf: fire.cos(), sf: fire.sin(), r, lam, area, mass }
            })
            .collect();
        let mut throws = throws;
        if rig.banks == 2 {
            seat(&mut throws, &rig.bank);
        }
        let end = (0.5 * size.length).max(0.1);
        // ISO 1940: complete crank drives of cars are balanced to G 16 (e w =
        // 16 mm/s), race engines to about G 6.3; a good one uses half of it.
        let grade = if size.race { 6.3e-3 } else { 16.0e-3 };
        let rotor = 0.11 * size.engine_mass;
        let imbalance = std::array::from_fn(|_| {
            let e = 0.5 * rotor * grade / size.omega_max * (0.4 + 0.4 * rng.uniform());
            let (s, c) = (2.0 * PI * rng.uniform()).sin_cos();
            (e * c, e * s)
        });
        // Balance shafts take out the larger of what is left: the second-order
        // force of a four, the first-order couple of a 90 deg V6.  Real ones
        // hit about nine tenths of it.
        let shaft = cfg.balance_shaft.then(|| {
            let r = residual(&throws);
            let size_of = |o: usize| {
                let (f, c) = magnitude(&r[o]);
                f + c / end
            };
            let o = (size_of(1) > size_of(0)) as usize;
            ((o + 1) as f64, r[o].map(|(c, s)| (-0.9 * c, -0.9 * s)))
        });
        let f = Forces {
            gas: [0.0; N],
            main_x: [0.0; N],
            main_z: [0.0; N],
            side: [0.0; N],
            rod: [0.0; N],
            lean: std::array::from_fn(|k| throws.get(k).map_or((0.0, 1.0), |t| (t.ux, t.uz))),
            ends: [0.0; 4],
            fx: 0.0,
            fz: 0.0,
            pitch: 0.0,
            yaw: 0.0,
            torque: 0.0,
            phase: [0.0; N],
        };
        let fours = throws.chunks(4).map(Four::new).collect();
        Crank { throws, spring: Spring::new(cfg, rig, size, sr, rng), fours, rotary, dt: 1.0 / sr, last_v: [f64::NAN; N], last_p: [P_ATM; N], imbalance, end, shaft, f }
    }

    /// `wake` 0..1 eases the engine's weight on at the very first samples.
    #[inline]
    pub fn step(&mut self, bus: &Bus, wake: f64) {
        let om = bus.omega as f64;
        let om = if om.is_finite() { om.clamp(-3000.0, 3000.0) } else { 0.0 };
        let w2 = om * om * wake;
        // turns of 720 deg; the caller keeps it wrapped, a stray value is not fatal
        let turn = bus.crank_deg / 720.0;
        let turn = if (0.0..1.0).contains(&turn) { turn } else if turn.is_finite() { turn.rem_euclid(1.0) } else { 0.0 };
        let (s0, c0) = (turn * 4.0 * PI).sin_cos();
        let f = &mut self.f;
        (f.fx, f.fz, f.pitch, f.yaw, f.torque) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (k, t) in self.throws.iter().enumerate() {
            const TURN: f64 = 1.0 / (4.0 * PI);
            f.phase[k] = wrap(turn - t.fire * TURN);
            let p = bus.gas.cyl[k].p as f64;
            if p.is_finite() {
                self.last_p[k] = p.clamp(0.0, 5e7);
            }
            let gas = (self.last_p[k] - P_ATM) * t.area * wake;
            f.gas[k] = gas as f32;
            if self.rotary {
                // the rotor hands the whole push to the eccentric; torque by
                // virtual work on the chamber the gas side actually solved
                let v = bus.gas.cyl[k].volume as f64;
                let dth = om * self.dt;
                let dv = (v - self.last_v[k]) / dth;
                let dv = if dv.is_finite() && dth.abs() > 1e-6 { dv } else { 0.0 };
                self.last_v[k] = v;
                f.main_x[k] = (-gas * t.ux) as f32;
                f.main_z[k] = (-gas * t.uz) as f32;
                // a chamber cannot sweep faster than half its 654 cc per 90 deg
                f.torque += gas / t.area * dv.clamp(-3e-4, 3e-4);
            }
        }
        if !self.rotary {
            [f.torque, f.fx, f.fz, f.pitch, f.yaw] = add_all(&self.fours, s0, c0, w2, f);
            let more = self.spring.more(&f.gas);
            for (k, t) in self.throws.iter().enumerate() {
                f.rod[k] = f.main_x[k] * t.ux as f32 + f.main_z[k] * t.uz as f32;
                f.main_x[k] -= more[k] * t.ux as f32;
                f.main_z[k] -= more[k] * t.uz as f32;
            }
        }
        let mut ends = [0.0; 4];
        for (e, (a, b)) in self.imbalance.iter().enumerate() {
            // a vector turning with the crank
            ends[2 * e] = w2 * (a * c0 + b * s0);
            ends[2 * e + 1] = w2 * (b * c0 - a * s0);
        }
        if let Some((order, amp)) = &self.shaft {
            let (s, c) = if *order == 1.0 { (s0, c0) } else { (2.0 * s0 * c0, c0 * c0 - s0 * s0) };
            let [fx, fz, pitch, yaw] = amp.map(|(a, b)| w2 * (a * c + b * s));
            let arm = 0.5 / self.end;
            ends[0] += 0.5 * fx + arm * yaw;
            ends[1] += 0.5 * fz + arm * pitch;
            ends[2] += 0.5 * fx - arm * yaw;
            ends[3] += 0.5 * fz - arm * pitch;
        }
        f.fx += ends[0] + ends[2];
        f.fz += ends[1] + ends[3];
        f.pitch += (ends[1] - ends[3]) * self.end;
        f.yaw += (ends[0] - ends[2]) * self.end;
        f.ends = ends.map(|e| e as f32);
    }
}

/// Puts the cylinders of a two-bank engine where its crankshaft needs them.
///
/// The cfg gives every cylinder's firing angle and bank, but its list order
/// within a bank is not the order along the crank: read literally, facing
/// cylinders of a cross-plane V8 would not share a crankpin, and one flat four
/// would have all four pistons flying the same way at once.  Nobody makes such
/// a crank.  So: bank 0 keeps the listed order, and bank 1 is dealt to it so
/// that facing cylinders sit at one constant pin offset (0 in a V, 180 deg in a
/// boxer), choosing the least shaky such crank.  If a free first-order FORCE
/// remains, one cylinder of each bank changes places first: no engine of four
/// or more cylinders is built with one.
fn seat(throws: &mut [Throw], bank: &[usize]) {
    let side = |b: usize| -> Vec<usize> {
        let mut v: Vec<usize> = (0..throws.len()).filter(|k| bank[*k] == b).collect();
        v.sort_by(|a, b| throws[*b].axial.total_cmp(&throws[*a].axial).then(a.cmp(b)));
        v
    };
    let (left, right) = (side(0), side(1));
    if left.len() != right.len() {
        return;
    }
    let one: f64 = throws.iter().map(|t| t.mass * t.r).sum();
    let shaky = |t: &[Throw]| magnitude(&residual(t)[0]).0 > 0.1 * one;
    let mut tries: Vec<Vec<Throw>> = vec![throws.to_vec()];
    if shaky(throws) {
        for a in &left {
            for b in &right {
                let mut t = throws.to_vec();
                let (ta, tb) = (t[*a], t[*b]);
                t[*a].lean((tb.ux, tb.uz));
                t[*b].lean((ta.ux, ta.uz));
                (t[*a].axial, t[*b].axial) = (tb.axial, ta.axial);
                tries.push(t);
            }
        }
        tries.retain(|t| !shaky(t));
        if tries.is_empty() {
            tries.push(throws.to_vec());
        }
    }
    let mut best = (f64::MAX, throws.to_vec());
    for start in &tries {
        let row = |sign: f64| -> Vec<usize> {
            let mut v: Vec<usize> = (0..start.len()).filter(|k| start[*k].ux * sign > 0.0).collect();
            v.sort_by(|a, b| start[*b].axial.total_cmp(&start[*a].axial).then(a.cmp(b)));
            v
        };
        let (left, right) = (row(-1.0), row(1.0));
        let place: Vec<f64> = right.iter().map(|k| start[*k].axial).collect();
        for first in &right {
            let offset = start[*first].pin() - start[left[0]].pin();
            let mut free = right.clone();
            let mut t = start.clone();
            let mut miss = 0.0;
            for (slot, l) in left.iter().enumerate() {
                let want = start[*l].pin() + offset;
                let (i, d) = free
                    .iter()
                    .enumerate()
                    .map(|(i, k)| (i, apart(start[*k].pin(), want)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .expect("banks of equal length");
                miss += d;
                t[free.remove(i)].axial = place[slot];
            }
            let r = residual(&t);
            let span = place[0].abs().max(0.05);
            let shake: f64 = r.iter().map(|o| magnitude(o)).map(|(f, c)| f + c / span).sum::<f64>() / one;
            let cost = miss + shake;
            if cost < best.0 - 1e-6 {
                best = (cost, t);
            }
        }
    }
    throws.copy_from_slice(&best.1);
}
