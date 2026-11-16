//! The entropy waves (Core B, 2026-11-16): each cylinder's exhaust slug is
//! as hot as that cycle's burn left it, and a wave crosses the primary it
//! fills at the slug's speed of sound.

mod common;

use common::*;
use es_sound::{Control, Engine, EngineSpec, NodeSpec};

const RATE: f64 = 48_000.0;

/// One cylinder: a primary (valve to a plain join), a second length of it
/// cooler, a junction with a closed side branch, a tail.
fn exhaust() -> (es_sound::NetworkSpec, [usize; 3]) {
    let mut p = Plumber::new();
    let v = p.node(NodeSpec::Valve { cylinder: 0 });
    let a = p.pipe(v, 0.40, circle(0.035), 1.0, 0.0); // pipe 0: the primary
    let b = p.pipe(a, 0.30, circle(0.035), 0.9, 0.0); // pipe 1: still its own
    let _ = p.pipe(b, 0.20, circle(0.04), 0.8, 0.0); // pipe 2: a side branch (shared node)
    let t = p.pipe(b, 0.80, circle(0.05), 0.7, 0.0); // pipe 3: the tail
    p.make(t, NodeSpec::Open { radius: 0.025, noise: 0.0, distance: 0.0, height: 0.0, angle_deg: 90.0 });
    (p.spec, [0, 1, 3])
}

fn engine(ccv: f64) -> Engine {
    // a constant gamma, so that c goes exactly as sqrt(T)
    let spec = EngineSpec { gamma_const: 1.30, ..a3(1) };
    let mut e = Engine::new(&spec, RATE).unwrap();
    e.attach_exhaust(&exhaust().0).unwrap();
    let c = Control { p_exhaust: P_ATM, t_exhaust: 1000.0, ccv, ..wot(4000.0, P_ATM) };
    e.force_control(&c);
    e.prime(4.0);
    e
}

/// The delay of the primary after each slug, against L / c x dt / 2T.
#[test]
fn a_hot_slug_crosses_its_primary_sooner() {
    let mut e = engine(0.08);
    let (spec, [pri, second, tail]) = exhaust();
    assert_eq!(e.exhaust().unwrap().primary(0), &[0, 1], "the cylinder's own pipe runs to the shared junction");
    let t0: f64 = 1000.0;
    let c0 = (1.30 * 287.0 * t0).sqrt();
    let d0 = spec.pipes[pri].length / c0 * RATE;
    let d0_second = spec.pipes[second].length / (1.30 * 287.0 * (293.0 + 0.9 * (t0 - 293.0))).sqrt() * RATE;
    let d0_tail = spec.pipes[tail].length / (1.30 * 287.0 * (293.0 + 0.7 * (t0 - 293.0))).sqrt() * RATE;
    let mut seen = e.slug(0);
    let (mut checked, mut worst, mut biggest) = (0, 0.0f64, 0.0f64);
    let mut pending: Option<(f64, usize)> = None;
    for i in 0..samples_per(40.0, 4000.0, RATE) {
        e.tick();
        let s = e.slug(0);
        if s != seen {
            // a new slug: dt against the mean of the slugs before it (the
            // first is its own mean)
            let dt = if seen.1 > 0.0 { s.0 - seen.1 } else { 0.0 };
            pending = Some((dt, i));
            seen = s;
        }
        if let Some((dt, at)) = pending {
            // the delay has glided there after a control block
            if i == at + 40 {
                let net = e.exhaust().unwrap();
                let (d, f) = net.pipe_delay(pri);
                let x = dt / t0;
                let want_first = d0 * (1.0 - 0.5 * x);
                let exact = d0 * (t0 / (t0 + dt)).sqrt();
                assert!((d - exact).abs() < 1.0e-9 * d0, "slug {dt:.2} K: delay {d} exact {exact}");
                let err = ((d - d0) - (want_first - d0)).abs() / (0.5 * x.abs() * d0).max(1e-12);
                if x.abs() > 1.0e-4 {
                    // (sqrt(1 / (1 + x)) = 1 - x/2 + 3x^2/8 - 5x^3/16: the first-order
                    //  law is off by 3x/4 - 5x^2/8 of itself)
                    worst = worst.max(err / (0.75 * x.abs() + 0.7 * x * x + 1.0e-3));
                    biggest = biggest.max(x.abs());
                }
                // the second length cools the slug's excess as it cools the mean
                let (d2, _) = net.pipe_delay(second);
                let t2 = 293.0 + 0.9 * (t0 - 293.0);
                let exact2 = d0_second * (t2 / (t2 + 0.9 * dt)).sqrt();
                assert!((d2 - exact2).abs() < 1.0e-9 * d0_second, "second length {d2} against {exact2}");
                // past the junction it shares, the slug has mixed: no change
                let (dt3, f3) = net.pipe_delay(tail);
                assert_eq!(f3, 1.0);
                assert!((dt3 - d0_tail).abs() < 1.0e-9 * d0_tail);
                let _ = f;
                checked += 1;
                pending = None;
            }
        }
    }
    println!("{checked} slugs, |dt/T| up to {:.2} %, first-order law within {worst:.2} of its second-order term", 100.0 * biggest);
    assert!(checked >= 30, "only {checked} slugs");
    assert!(biggest > 2.0e-3, "the burn should vary the slug: {biggest}");
    assert!(worst < 1.0, "L/c x dt/2T: {worst}");
}

/// Without cycle-to-cycle variation the primaries keep their own gas:
/// every delay is the network's, bit for bit.
#[test]
fn no_variation_no_entropy_waves() {
    let mut e = engine(0.0);
    for _ in 0..samples_per(20.0, 4000.0, RATE) {
        e.tick();
        let net = e.exhaust().unwrap();
        for i in 0..net.pipes() {
            assert_eq!(net.pipe_delay(i).1, 1.0);
        }
    }
    assert!(!e.exhaust().unwrap().slugged());
    assert!(e.slug(0).0 > 500.0, "the cylinder still reports its slugs");
}
