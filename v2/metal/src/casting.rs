//! Block, head and gearbox bell as one casting: the modes its forces excite.
//!
//! From low to high: bending of the whole powertrain (engine + gearbox), the
//! crankshaft bending in its bearings, bending and torsion of the block alone,
//! head and mains pulling apart ("breathing"), then the wall panels between
//! the bulkheads and the deck and camshaft carriers of the head.  Ricardo
//! (DOT-HS-805-832) finds panel vibration at 1-4 kHz; powertrain bending sits
//! at 150-350 Hz on road cars.
//!
//! A cylinder drives each mode by the shape's value where that cylinder sits.
//! That is why equal cylinders do not sound equal through the block, and one
//! of the places half orders come from.

use crate::modal::{free_beam, plate_hz, Bank, Builder, Host};
use crate::radiate::{gain, plate_sigma};
use crate::size::Size;
use std::f64::consts::PI;
use v2_base::dsp::Rng;
use v2_base::bus::{FACES, LEFT, RIGHT, SUMP, TOP};
use v2_base::{Kind, Rig};

/// Where other parts are bolted on; the bank reports the casting's velocity
/// there (m/s).
#[derive(Clone, Copy, Debug)]
#[repr(usize)]
pub enum At {
    /// head of bank 0 and bank 1, front and rear half, along the cylinders
    HeadLF,
    HeadLR,
    HeadRF,
    HeadRR,
    /// sump rail, vertical
    SumpF,
    SumpR,
    /// timing face
    Front,
    /// gearbox end
    Rear,
    /// mount bosses, vertical, and the strut's, across
    MountL,
    MountR,
    Strut,
}
pub const STATIONS: usize = 11;
/// outputs of the bank: the stations, then the two radiating sums
pub const DIPOLE: usize = STATIONS;
pub const MONOPOLE: usize = STATIONS + 1;
/// ... and what of the second each side of the engine gives off
pub const FACE: usize = STATIONS + 2;
pub const OUTPUTS: usize = FACE + FACES;

/// Breathing: share of the outer surface's motion, rms, all in step / in turns
/// (range 0.2-0.45).  The low end of it: with 0.30 and 0.24 the band round 1.2 kHz
/// stood 3-5 dB higher over its neighbours than in AVL's generic structure
/// attenuation (Dernotte et al., SAE 2014-01-1272, fig. 2 and 9), and a six in
/// step with its third firing multiple sang one note.
const BREATH: [f64; 2] = [0.23, 0.20];
/// ... of a rotary, a stack of housings on long bolts, whose sides are whole plates
const BREATH_ROTARY: [f64; 2] = [0.30, 0.24];

/// Hands a mode's sound to the sides that move with it.  Shares add up to 1, so
/// that all sides heard from one place are the engine as one point; their
/// squares do too, so that heard from many places, out of step, they carry the
/// same power.
fn hand_out(out: &mut [f64; OUTPUTS], sides: &[(usize, f64)]) {
    for (side, share) in sides {
        out[FACE + side] += share * out[MONOPOLE];
    }
}
/// A mode of the whole casting whose sense changes along the crank: its flanks
/// bulge while its top draws in.  (Where all of it moves in step it is a
/// pulsating body, which sounds alike to every side and has no lobes: that one
/// stays whole.)
const ALL_ROUND: [(usize, f64); 3] = [(LEFT, 2.0 / 3.0), (RIGHT, 2.0 / 3.0), (TOP, -1.0 / 3.0)];

/// Force inputs: five per cylinder, then the bulkheads and the front face.
pub struct Inputs {
    pub n: usize,
}
impl Inputs {
    pub fn gas(&self, k: usize) -> usize {
        k
    }
    pub fn main_x(&self, k: usize) -> usize {
        self.n + k
    }
    pub fn main_z(&self, k: usize) -> usize {
        2 * self.n + k
    }
    pub fn liner(&self, k: usize) -> usize {
        3 * self.n + k
    }
    pub fn tick(&self, k: usize) -> usize {
        4 * self.n + k
    }
    /// front x, front z, rear x, rear z
    pub fn end(&self, i: usize) -> usize {
        5 * self.n + i
    }
    pub fn front(&self) -> usize {
        5 * self.n + 4
    }
    pub fn count(&self) -> usize {
        5 * self.n + 5
    }
}

/// One cylinder's seat, as the crank decided it.
#[derive(Clone, Copy)]
pub struct Seat {
    pub ux: f64,
    pub uz: f64,
    pub axial: f64,
    pub second_bank: bool,
}

/// Which side a cylinder head and its cover belong to.
pub fn head_side(vee: bool, second: bool) -> usize {
    match (vee, second) {
        (false, _) => TOP,
        (_, false) => LEFT,
        _ => RIGHT,
    }
}

/// Two stiff bodies, `a` and `b` long, `ma` and `mb` heavy, joined by a spring that
/// gives in bending, free at both ends: the shape they swing in, by distance from
/// a's free end.  Neither momentum nor spin in it; mean square a quarter, like
/// `free_beam`; positive at that end.
fn hinged(a: f64, b: f64, ma: f64, mb: f64) -> impl Fn(f64) -> f64 {
    // at the joint 1, leaning by p (into a) and q (into b)
    let (p1, q1, r1) = (0.5 * ma * a, 0.5 * mb * b, -(ma + mb));
    let (p2, q2, r2) = (ma * a * a / 3.0, -mb * b * b / 3.0, -(0.5 * ma * a - 0.5 * mb * b));
    let d = p1 * q2 - p2 * q1;
    let (p, q) = ((r1 * q2 - r2 * q1) / d, (p1 * r2 - p2 * r1) / d);
    let square = |lean: f64, l: f64| 1.0 + lean * l + lean * lean * l * l / 3.0;
    let size = ((ma * square(p, a) + mb * square(q, b)) / (ma + mb)).sqrt();
    let k = 0.5 / size * (1.0 + p * a).signum();
    move |x: f64| k * if x < a { 1.0 + p * (a - x) } else { 1.0 + q * (x - a) }
}

/// The bank, and those of its modes that move the whole casting.
pub fn build(rig: &Rig, size: &Size, seats: &[Seat], sr: f64, rng: &mut Rng) -> (Bank, Vec<Host>) {
    let ports = Inputs { n: seats.len() };
    let mut b = Builder::new(sr, ports.count(), OUTPUTS);
    let zero_in = vec![0.0; ports.count()];
    let zero_out = [0.0; OUTPUTS];
    let mat = size.metal;
    let c = mat.c_bar();
    let (len, me) = (size.length, size.engine_mass);
    let whole = len + size.gearbox_length;
    // 0 at the front of the engine .. 1 at the back of the gearbox / engine
    let along_all = |x: f64| (0.5 * len - x) / whole;
    let along = |x: f64| (0.5 * len - x) / len;
    let body = gain(size.surface, 1.0);
    // scatter of real castings: ribs, bosses, pumps bolted on
    let mut irregular = |spread: f64| 1.0 + spread * rng.white() as f64;

    // Applies a transverse shape to every force: (dx, dz) = the direction the
    // mode moves in, phi(axial position).
    let transverse = |dir: (f64, f64), phi: &dyn Fn(f64) -> f64, crank_only: f64| -> Vec<f64> {
        let mut s = zero_in.clone();
        for (k, t) in seats.iter().enumerate() {
            let p = phi(t.axial);
            let along_u = (t.ux * dir.0 + t.uz * dir.1) * p;
            let along_v = (t.uz * dir.0 - t.ux * dir.1) * p;
            s[ports.gas(k)] = along_u * (1.0 - crank_only);
            s[ports.tick(k)] = along_u * (1.0 - crank_only);
            s[ports.liner(k)] = along_v * (1.0 - crank_only);
            s[ports.main_x(k)] = dir.0 * p;
            s[ports.main_z(k)] = dir.1 * p;
        }
        for (i, x) in [0.5 * len, 0.5 * len, -0.5 * len, -0.5 * len].into_iter().enumerate() {
            s[ports.end(i)] = phi(x) * if i % 2 == 0 { dir.0 } else { dir.1 };
        }
        s
    };
    let head = |second: bool| {
        let t = seats.iter().find(|t| t.second_bank == second).unwrap_or(&seats[0]);
        (t.ux, t.uz)
    };
    let (hl, hr) = (head(false), head(true));
    let rides = |dir: (f64, f64), phi: &dyn Fn(f64) -> f64| -> [f64; OUTPUTS] {
        let mut o = zero_out;
        let q = 0.25 * len;
        let on = |u: (f64, f64)| u.0 * dir.0 + u.1 * dir.1;
        o[At::HeadLF as usize] = on(hl) * phi(q);
        o[At::HeadLR as usize] = on(hl) * phi(-q);
        o[At::HeadRF as usize] = on(hr) * phi(q);
        o[At::HeadRR as usize] = on(hr) * phi(-q);
        o[At::SumpF as usize] = dir.1 * phi(q);
        o[At::SumpR as usize] = dir.1 * phi(-q);
        o[At::Front as usize] = 0.7 * (dir.0 + dir.1) * phi(0.5 * len);
        o[At::Rear as usize] = 0.7 * (dir.0 + dir.1) * phi(-0.5 * len);
        o[At::MountL as usize] = dir.1 * phi(0.1 * len);
        o[At::MountR as usize] = dir.1 * phi(0.1 * len);
        o[At::Strut as usize] = dir.0 * phi(-0.5 * len - 0.7 * size.gearbox_length);
        o
    };

    let rotary = rig.kind == Kind::Rotary;
    let planes = [(0.0, 1.0), (1.0, 0.0)];

    // --- powertrain bending ------------------------------------------------
    // f = 3.56 kappa c / L^2 with the bell housing's soft section: calibrated
    // to 170-200 Hz for a six in line with a rear-drive box and 300 Hz for a
    // transverse four (published 150-350).  A single-seater's gearbox is a
    // structural casting: 1.5 x.
    // Whatever the length, a powertrain is laid out so that this mode stays
    // clear of the crank's own turning speed at the redline.
    let f1 = (0.0477 * c / (whole * whole) * if size.stressed { 1.5 } else { 1.0 }).max(1.35 * size.omega_max / (2.0 * PI));
    // A block is as deep as it is long: shear, not slenderness, sets its pitch,
    // so f goes with c/L.  1300 Hz for an aluminium four (range 1000-1800).
    let fb = 0.113 * c / len;
    // The first of them has its give in that soft section: engine and gearbox
    // swing against each other round it, each all but straight.  That matters for a
    // crank whose throws balance each other, a six's or a twelve's: they bend the
    // block between them, and on a straight line their sum does no work.  (Drawn as
    // a beam that bends evenly, a V12 shook its mounts at crank speed 15 dB above
    // what is heard in two recordings from its cabin.)  How far the engine itself
    // bends with it goes by how much lower than its own this mode lies.
    let hinge = hinged(len, size.gearbox_length, me, size.gearbox_mass);
    let bent = (f1 / fb).powi(2).min(1.0);
    for (n, ratio) in [(1, 1.0), (2, 2.3), (3, 3.9)] {
        for (dir, plane) in planes.iter().zip([1.0, 1.17]) {
            let phi = |x: f64| {
                let beam = free_beam(n, along_all(x));
                if n == 1 { hinge(0.5 * len - x) * (1.0 - bent) + beam * bent } else { beam }
            };
            let mut out = rides(*dir, &phi);
            // the halves of a bending body move against each other: what is
            // left radiates like a dipole of its longest piece
            out[DIPOLE] = body * 0.5 / 3f64.sqrt() / n as f64;
            b.add(f1 * ratio * plane * irregular(0.05), 0.08, 0.25 * size.total_mass(), &transverse(*dir, &phi, 0.0), &out);
        }
    }

    // --- crankshaft and flywheel whirling in the bearings -------------------
    // The one part the gas force does not cancel on.  Each throw is held by the
    // mains next to it, so only a few per cent of its load leaks into the whirl
    // of the overhung flywheel, most from the throw beside it (range 3-10 %).
    // 250-450 Hz, the classic seat of half-order rumble; the oil film damps it.
    // The block's rear bulkhead takes the reaction.
    if !rotary {
        let wheel = 0.055 * me;
        let show = wheel / me * 2.0;
        let fw = 330.0 * (0.45 / len.max(0.3)).powf(0.4) * if size.race { 1.35 } else { 1.0 };
        for (ratio, leak, reach) in [(1.0, 0.07, 0.16), (2.4, 0.05, 0.40)] {
            for (dir, plane) in planes.iter().zip([1.06, 0.92]) {
                let phi = |x: f64| leak * (-(0.5 * len + x) / reach).exp();
                let mut out = zero_out;
                for (i, s) in [(At::SumpR, 0.8), (At::Rear, 1.0), (At::SumpF, 0.2)] {
                    out[i as usize] = show * s;
                }
                out[DIPOLE] = body * 0.7 / 3f64.sqrt() * show;
                b.add(fw * ratio * plane * irregular(0.04), 0.09, wheel, &transverse(*dir, &phi, 1.0), &out);
            }
        }
    }

    // --- the block itself: bending, torsion ----------------------------------
    // The whole casting works its bolted joints; a wall panel does not.
    // 0.03-0.06 measured on assembled engines (bare castings 0.002): the
    // joints, oil and gaskets decide, iron adds a little of its own.
    let bolted = if mat.rho > 5000.0 { 0.055 } else { 0.048 };
    // The big motions also carry pumps, brackets, manifolds, covers and sump,
    // each on its own small resonance.  They hear the casting here but do not
    // push back, so what they drink from it is written into its loss.  Soize's
    // "fuzzy structure": resonances spread evenly in pitch over a band take
    // eta = pi/2 mu / ln(band), mu = their mass, as the shape carries it, over
    // the mode's own.  A fifth of the engine's mass (0.15-0.3), moving with a
    // third of the shape's height, on a mode of 0.22 of it: mu = 0.11; over
    // 300-3000 Hz that is 0.075 (range 0.03-0.15).
    let joints = bolted + 0.5 * PI * (0.20 * 0.12 / 0.22) / 10f64.ln();
    for n in 1..=3usize {
        // a third half-wave in so stubby a body is no beam any more: what it
        // does up there the breathing shapes and the panels do
        for (dir, plane) in planes.iter().zip([1.0, 0.88]).take(if n < 3 { 2 } else { 0 }) {
            let phi = |x: f64| free_beam(n, along(x));
            let mut out = rides(*dir, &phi);
            out[DIPOLE] = body * 0.5 / 3f64.sqrt() / n as f64;
            b.add(fb * (n as f64).powf(0.85) * plane * irregular(0.06), joints, 0.25 * me, &transverse(*dir, &phi, 0.0), &out);
        }
        // torsion: forces act by their height above the shear centre
        let gyr = (size.height.powi(2) + size.width.powi(2)).sqrt() * 0.30;
        let (low, high) = (-0.28 * size.height / gyr, 0.15 * size.height / gyr);
        let phi = |x: f64| (n as f64 * PI * along(x)).cos();
        let mut s = zero_in.clone();
        for (k, t) in seats.iter().enumerate() {
            s[ports.main_x(k)] = low * phi(t.axial);
            s[ports.liner(k)] = high * phi(t.axial);
        }
        s[ports.end(0)] = low * phi(0.5 * len);
        s[ports.end(2)] = low * phi(-0.5 * len);
        let mut out = zero_out;
        out[At::MountL as usize] = 0.8 * phi(0.1 * len);
        out[At::MountR as usize] = -0.8 * phi(0.1 * len);
        out[At::Strut as usize] = 0.8 * phi(-0.5 * len);
        // the faces turn about the crank: what sits there moves with its radius
        out[At::Front as usize] = 0.4 * phi(0.5 * len);
        out[At::Rear as usize] = 0.4 * phi(-0.5 * len);
        out[DIPOLE] = body * 0.6 / 3f64.sqrt() / n as f64;
        b.add(0.78 * fb * n as f64 * irregular(0.05), joints, 0.5 * me, &s, &out);
    }

    // --- breathing: head up, mains down ------------------------------------------
    // Here the gas force pulls at both ends of the same casting and works in
    // full.  n = how many times the sense changes along the crank.  Every n
    // comes twice: once with the crankcase doing more of it and once with the
    // head and the cylinders; in a V the second is one bank against the other.
    let f0 = 0.105 * c / size.height.max(0.3);
    let vee = seats.iter().any(|t| t.second_bank);
    for n in 0..=3usize {
        for upper in [false, true].into_iter().take(if n < 3 { 2 } else { 1 }) {
            let phi = |x: f64| (n as f64 * PI * along(x)).cos();
            let (head_w, main_w, wall_w) = if !upper {
                (0.45, 0.90, 0.30)
            } else if vee {
                (0.75, 0.35, 0.40)
            } else {
                (0.70, 0.40, 0.45)
            };
            let side = |second: bool| if upper && vee && second { -1.0 } else { 1.0 };
            let mut s = zero_in.clone();
            for (k, t) in seats.iter().enumerate() {
                let p = phi(t.axial);
                let q = p * side(t.second_bank);
                s[ports.gas(k)] = head_w * q;
                s[ports.tick(k)] = head_w * q;
                s[ports.main_x(k)] = main_w * t.ux * q;
                s[ports.main_z(k)] = main_w * t.uz * q;
                // the walls bulge as the block stretches
                s[ports.liner(k)] = wall_w * q;
            }
            s[ports.front()] = 0.3 * phi(0.5 * len);
            let mut out = zero_out;
            let q = 0.25 * len;
            for (i, x, w) in [
                (At::HeadLF, q, head_w),
                (At::HeadLR, -q, head_w),
                (At::HeadRF, q, head_w * side(true)),
                (At::HeadRR, -q, head_w * side(true)),
                (At::SumpF, q, -main_w),
                (At::SumpR, -q, -main_w),
                (At::MountL, 0.1 * len, -0.3),
                (At::MountR, 0.1 * len, -0.3),
            ] {
                out[i as usize] = w * phi(x);
            }
            // Share of the outer surface's motion: ends 0.4-0.9 over two
            // fifths of it, flanks 0.3 or less.  Up here (ka > 3) what
            // one half pushes the other cannot swallow, so the higher ones
            // radiate as well as the first.
            out[MONOPOLE] = body * if rotary { BREATH_ROTARY } else { BREATH }[n.min(1)];
            hand_out(&mut out, if n == 0 { &[] } else { &ALL_ROUND });
            let k = (1.0 + 0.09 * (n * n) as f64) * if upper { 1.24 } else { 1.0 };
            b.add(f0 * k * irregular(0.05), joints, 0.22 * me * if n == 0 { 1.0 } else { 0.5 }, &s, &out);
        }
    }

    let hosts = b.hosts(0.1 * me, STATIONS);

    // its own dice: what was there before keeps its individual tuning
    let mut dice = Rng::new(0x5eed ^ (size.length * 1e6) as u64);
    let mut own = |spread: f64| 1.0 + spread * dice.white() as f64;
    // The same stretching with two more nodes between deck and mains: a column
    // free at both ends has its overtones at 2 f0, 3 f0.  In the second both ends
    // go the same way and the gas, pulling them apart, does no work; in the
    // third it works in full again.  Shear in the open walls holds it to about
    // 2.6 f0 (2.3-3).  The skin moves as much as in
    // the first, in belts of opposite sense a tenth of a metre and more high: at
    // 3 kHz each of them is three waves round and radiates for itself.
    for n in (0..=2usize).take(if rotary { 0 } else { 3 }) {
        let phi = |x: f64| (n as f64 * PI * along(x)).cos();
        let mut s = zero_in.clone();
        for (k, t) in seats.iter().enumerate() {
            let p = phi(t.axial);
            s[ports.gas(k)] = 0.6 * p;
            s[ports.tick(k)] = 0.6 * p;
            s[ports.main_x(k)] = 0.6 * t.ux * p;
            s[ports.main_z(k)] = 0.6 * t.uz * p;
            s[ports.liner(k)] = 0.3 * p;
        }
        let mut out = zero_out;
        out[MONOPOLE] = body * BREATH[n.min(1)];
        hand_out(&mut out, if n == 0 { &[] } else { &ALL_ROUND });
        b.add(2.6 * f0 * (1.0 + 0.04 * (n * n) as f64) * own(0.05), joints, 0.22 * me * if n == 0 { 1.0 } else { 0.5 }, &s, &out);
    }

    // --- panels -----------------------------------------------------------------
    // Outer walls between the main bulkheads: one per cylinder on the block's
    // flank and one on the skirt, each its own size.  They ride on the
    // bulkhead, which gives by F / K under its bearing: motion P = k_p/K.
    let wall = match rig.body {
        v2_base::Body::Truck => 7.0e-3,
        _ if size.race => 3.5e-3,
        // die-cast 3.5-4.5 on an 86 mm bore
        _ => 4.0e-3,
    } * (size.bore / 0.086).powf(0.4)
        * if mat.rho > 5000.0 { 0.85 } else { 1.0 };
    // A main bearing's seat as its bulkhead, cap and oil film hold it:
    // 0.4-1.0e9 N/m in an aluminium four, twice that in iron; caps tied together by a
    // bedplate or cross bolts give a third less.
    let bearing = 0.55e9 * (size.bore / 0.086) * mat.e / 71e9 * if size.bedplate { 1.4 } else { 1.0 };
    // The cylinder against the piston's side push.  Tied to a closed deck
    // 0.4e9; standing free at the top about half of that (0.15-0.35e9).
    let liner = if size.closed_deck { 0.40e9 } else { 0.21e9 } * (size.bore / 0.086) * mat.e / 71e9;
    let pitch = 1.12 * size.bore;
    // The crankcase opening and closing like a mouth: its two walls hang from the
    // deck and only the bulkheads tie them, so the caps, pulled down, draw them
    // in.  The first note of an open block's crankcase, well under the breathing:
    // 0.6 f0, 500-900 Hz (estimate), a quarter higher over a bedplate.  Pumps and
    // filter on one side, mounts on the other: each wall has its own note (+-12 %).
    // Little of the pull on the caps works on each, 0.07 (0.05-0.2: more would lift
    // the engine at 1 m off the published regressions), and twice that of the
    // sideways push.  Together they are a third of the skin.
    if !rotary {
        for side in [-1.0, 1.0] {
            for n in 0..=1usize {
                let phi = |x: f64| (n as f64 * PI * along(x)).cos();
                let mut s = zero_in.clone();
                for (k, t) in seats.iter().enumerate() {
                    s[ports.main_z(k)] = -0.07 * phi(t.axial);
                    s[ports.main_x(k)] = 0.14 * side * phi(t.axial);
                }
                let mut out = zero_out;
                out[MONOPOLE] = body * 0.16;
                hand_out(&mut out, &[(if side < 0.0 { LEFT } else { RIGHT }, 1.0)]);
                let f = 0.60 * f0 * if size.bedplate { 1.25 } else { 1.0 } * (1.0 + 0.25 * n as f64) * own(0.12);
                b.add(f, joints, 0.075 * me * if n == 0 { 1.0 } else { 0.5 }, &s, &out);
            }
        }
    }
    // A crank throw (with its cap and foot of the bulkhead: crank and caps are
    // some 13 % of an engine, range 11-16) stands on that seat like a weight on a
    // spring: 1.8-2.5 kHz upright, a fifth lower sideways, where the bulkhead is
    // thin.  The oil film eats 0.10 of it (0.06-0.15).  It takes the skirts on
    // both sides of its bay along, their upper half: 0.35 of its speed (0.2-0.5).
    if !rotary {
        let throws = (seats.len() / rig.banks.max(1)).max(1) as f64;
        let mass = 0.13 * me / throws;
        for t in seats.iter().filter(|t| rig.banks < 2 || !t.second_bank) {
            for (dir, soft) in [((0.0, 1.0), 1.0), ((1.0, 0.0), 0.8)] {
                let f = (bearing / mass).sqrt() / (2.0 * PI) * soft * own(0.08);
                let mut s = zero_in.clone();
                for (k, o) in seats.iter().enumerate() {
                    let near = (-(t.axial - o.axial).abs() / (0.5 * pitch)).exp();
                    if near < 0.12 {
                        continue;
                    }
                    s[ports.main_x(k)] = near * dir.0;
                    s[ports.main_z(k)] = near * dir.1;
                }
                let mut out = zero_out;
                let sign = if own(1.0) > 1.0 { 1.0 } else { -1.0 };
                out[MONOPOLE] = sign * 0.35 * gain(2.0 * pitch * (0.9 * size.stroke + 0.05), 1.0);
                // 2/3, 2/3 and -1/3 again: the oil pan hangs between the skirts
                hand_out(&mut out, &[(LEFT, 2.0 / 3.0), (RIGHT, 2.0 / 3.0), (SUMP, -1.0 / 3.0)]);
                b.add(f, 0.10, mass, &s, &out);
            }
        }
    }
    // neighbours in the metal are neighbours in the bank of modes (see modal.rs)
    let mut in_place: Vec<&Seat> = seats.iter().collect();
    in_place.sort_by(|a, b| a.second_bank.cmp(&b.second_bank).then(b.axial.total_cmp(&a.axial)));
    for skirt in [false, true] {
        for (bay, t) in in_place.iter().enumerate() {
            // no two bays are alike: a filter boss here, a mount or a core plug
            // there
            let (pa, pb) = (pitch * irregular(0.12), if skirt { 0.9 * size.stroke + 0.05 } else { 1.0 * size.stroke + 0.035 } * irregular(0.18));
            let h = wall * irregular(0.14);
            // water and bosses add a third to the bare plate
            let mass = 1.35 * mat.rho * h * pa * pb / 4.0;
            // with five and more cylinders the panels' own modes are dense enough
            // without the third of each
            let kept = if seats.len() > 4 { 2 } else { 3 };
            // reach: what a unit shake of its edges does to the shape, 16/pi^2 for
            // the first; edges that rock and are not alike still move the even
            // ones, a third as much (0.2-0.8)
            for (m, n, reach) in [(1usize, 1usize, 1.62), (2, 1, 0.5), (1, 2, 0.5)].into_iter().take(kept) {
                let f = plate_hz(mat.c_plate(), h, pa, pb, m, n, f64::INFINITY) / 1.35f64.sqrt() * irregular(0.06);
                let kp = mass * (2.0 * PI * f).powi(2);
                let mut s = zero_in.clone();
                for (k, o) in seats.iter().enumerate() {
                    let near = (-(t.axial - o.axial).abs() / (0.8 * pitch)).exp()
                        * if o.second_bank == t.second_bank { 1.0 } else { 0.4 };
                    if near < 0.12 {
                        continue;
                    }
                    let near = near * irregular(0.3) * reach;
                    if skirt {
                        s[ports.main_x(k)] = near * kp / bearing;
                        s[ports.main_z(k)] = 0.6 * near * kp / bearing;
                    } else {
                        s[ports.liner(k)] = near * kp / liner;
                        s[ports.gas(k)] = 0.25 * near * kp / liner;
                        s[ports.tick(k)] = 0.25 * near * kp / liner;
                    }
                }
                let mut out = zero_out;
                // each panel is a small piston in a large wall; mean square of
                // the shape = 1/4
                let sign = if irregular(1.0) > 1.0 { 1.0 } else { -1.0 };
                out[MONOPOLE] = sign * 0.5 * gain(pa * pb, plate_sigma(f, pa, pb, m, n));
                // a vee's bays look out on their own side, in line they take turns
                let right = if vee { t.second_bank } else { (bay + skirt as usize) % 2 == 1 };
                hand_out(&mut out, &[(if right { RIGHT } else { LEFT }, 1.0)]);
                // water or oil stands against its other side
                b.add(f, bolted, mass, &s, &out);
            }
        }
    }

    // --- deck and cam carrier -------------------------------------------------------
    // Where valves land.  Thick, short-spanned: 2-6 kHz, irregular.
    if !rotary {
        let own = 0.16 * me / seats.len() as f64;
        for t in &in_place {
            for lo in [1900.0, 3100.0, 4600.0] {
                let f = lo * irregular(0.22) * (c / 5130.0) * (0.086 / size.bore).powf(0.7);
                let mut s = zero_in.clone();
                for (k, o) in seats.iter().enumerate() {
                    if o.second_bank != t.second_bank {
                        continue;
                    }
                    let near = (-(t.axial - o.axial).abs() / (0.7 * pitch)).exp();
                    if near < 0.12 {
                        continue;
                    }
                    s[ports.tick(k)] = near * irregular(0.35);
                    // the flame deck is the stiff floor of this box: little of
                    // the gas force bends its upper storeys (range 0.1-0.3)
                    s[ports.gas(k)] = 0.15 * near * irregular(0.35);
                }
                let mut out = zero_out;
                let front = t.axial >= 0.0;
                let i = match (t.second_bank, front) {
                    (false, true) => At::HeadLF,
                    (false, false) => At::HeadLR,
                    (true, true) => At::HeadRF,
                    (true, false) => At::HeadRR,
                };
                // what is bolted there spans several of these local shapes and
                // sees their average
                out[i as usize] = 0.25 / (0.5 * seats.len() as f64 / rig.banks as f64).max(1.0).sqrt();
                // the head's bare flank; its top is under the cam cover
                out[MONOPOLE] = 0.35 * gain(1.2 * size.bore * pitch, 1.0) * if irregular(1.0) > 1.0 { 1.0 } else { -1.0 };
                hand_out(&mut out, &[(head_side(vee, t.second_bank), 1.0)]);
                // bolted full of bearings, seats and guides, and wet with oil
                b.add(f, 1.2 * bolted, 0.3 * own, &s, &out);
            }
        }
    }

    (b.build(), hosts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_bodies_on_a_joint_swing_about_nothing() {
        for (a, b, ma, mb) in [(0.66, 0.60, 255.0, 98.0), (0.45, 0.38, 130.0, 50.0), (0.5, 0.5, 100.0, 100.0)] {
            let w = hinged(a, b, ma, mb);
            let n = 20_000;
            let (mut mass, mut lin, mut ang, mut sq) = (0.0, 0.0, 0.0, 0.0);
            for i in 0..n {
                let x = (i as f64 + 0.5) / n as f64 * (a + b);
                let m = if x < a { ma / a } else { mb / b };
                mass += m;
                lin += m * w(x);
                ang += m * w(x) * (x - a);
                sq += m * w(x) * w(x);
            }
            assert!((lin / mass).abs() < 1e-3 && (ang / mass).abs() < 1e-3, "{lin} {ang}");
            assert!((sq / mass - 0.25).abs() < 1e-3, "{}", sq / mass);
            // the free ends one way, the joint the other, and straight in between
            assert!(w(0.0) > 0.0 && w(a + b) > 0.0 && w(a) < 0.0);
            assert!((w(0.0) + w(a) - 2.0 * w(0.5 * a)).abs() < 1e-9);
        }
    }
}
