//! Where things are: the block placed where the listener has it (engine.rs,
//! `Engine::place_block`), and a shut valve between two pipes (network.rs,
//! an orifice), against their closed forms.

mod common;

use common::*;
use es_sound::gas::GasModel;
use es_sound::{BlockSpec, Control, Engine, Network, NodeSpec, BLOCK_AT_1M};

const RATE: f64 = 48_000.0;

fn c_of(t: f64) -> f64 {
    let g = GasModel { gamma_const: 0.0 };
    (g.gamma(t) * 287.0 * t).sqrt()
}

fn held() -> Control {
    Control { p_exhaust: P_ATM, ..wot(3200.0, 1.3 * P_ATM) }
}

/// The A3 with its exhaust (one open end, 1 m from the listener), the block
/// placed as asked (None: not placed); the block's share of what the
/// listener hears, sample by sample, after a run-in.
fn block_heard(place: Option<BlockSpec>, n: usize) -> (Vec<f64>, Engine) {
    let mut e = Engine::new(&a3(4), RATE).unwrap();
    e.attach_exhaust(&a3_exhaust()).unwrap();
    if let Some(b) = place {
        e.place_block(&b).unwrap();
    }
    e.force_control(&held());
    e.prime(4.0);
    let x = (0..n).map(|_| e.tick().p_block).collect();
    (x, e)
}

fn peak(x: &[f64]) -> f64 {
    x.iter().fold(0.0f64, |a, v| a.max(v.abs()))
}

#[test]
fn the_block_falls_as_one_over_distance_and_keeps_its_time() {
    // p = BLOCK_AT_1M / d x (the cylinders' pressure in the structure's
    // band), heard (d - nearest) / c after the nearest source: here the
    // tailpipe, 1 m off.  Two distances: the same sound, d1 / d2 as loud,
    // round((d2 - d1) / c) samples later.
    let n = 6000;
    let (d1, d2) = (2.0, 3.5);
    let at = |d: f64| BlockSpec { distance: d, height: 0.0, ear_height: 1.2 };
    let (x1, e1) = block_heard(Some(at(d1)), n);
    let (x2, e2) = block_heard(Some(at(d2)), n);
    let c = c_of(293.0);
    let late = |d: f64| ((d - 1.0) / c * RATE).round() as usize;
    assert_eq!(e1.block_lags(), Some((late(d1), 0)));
    assert_eq!(e2.block_lags(), Some((late(d2), 0)));
    let shift = late(d2) - late(d1);
    let scale = peak(&x1);
    assert!(scale > 0.0, "the block is silent");
    let mut worst: f64 = 0.0;
    for i in shift..n {
        worst = worst.max((x2[i] - d1 / d2 * x1[i - shift]).abs() / scale);
    }
    println!("{d1} m -> {d2} m: {shift} samples later, x {:.4}; off by {worst:.1e}", d1 / d2);
    assert!(worst < 1.0e-12, "off by {worst}");
}

#[test]
fn an_unplaced_block_is_the_block_placed_one_and_a_half_metres_away() {
    // the 1 / r law against the block as it was: not placed, it is heard
    // 1.5 m away (with no delay of its own); placed at 1.5 m it is the same
    // sound, half a metre / c behind the 1 m tailpipe
    let n = 4000;
    let (legacy, e0) = block_heard(None, n);
    let (placed, e1) = block_heard(Some(BlockSpec { distance: 1.5, height: 0.0, ear_height: 1.2 }), n);
    assert_eq!(e0.block_place(), None);
    let late = (0.5 / c_of(293.0) * RATE).round() as usize;
    assert_eq!(e1.block_lags(), Some((late, 0)));
    for i in late..n {
        assert_eq!(placed[i].to_bits(), legacy[i - late].to_bits(), "sample {i}");
    }
    // and at 1 m it is 1.5 times as loud as unplaced
    let (one, _) = block_heard(Some(BlockSpec { distance: 1.0, height: 0.0, ear_height: 1.2 }), n);
    let mut worst: f64 = 0.0;
    for i in 0..n {
        worst = worst.max((one[i] - 1.5 * legacy[i]).abs() / peak(&legacy));
    }
    assert!(worst < 1.0e-12, "off by {worst}");
    assert!((BLOCK_AT_1M - 1.8e-6).abs() < 1.0e-18);
}

#[test]
fn the_block_is_heard_off_the_ground_from_its_own_height() {
    // its image in the road: the same horizontal distance, the heights
    // added; 0.95 d / r_g as loud, (r_g - d) / c later
    let n = 6000;
    let (d, h, ear) = (3.0, 0.5, 1.2);
    let (plain, _) = block_heard(Some(BlockSpec { distance: d, height: 0.0, ear_height: ear }), n);
    let (echoed, e) = block_heard(Some(BlockSpec { distance: d, height: h, ear_height: ear }), n);
    let dh2 = d * d - (ear - h) * (ear - h);
    let r_g = (dh2 + (ear + h) * (ear + h)).sqrt();
    let lag = ((r_g - d) / c_of(293.0) * RATE).round() as usize;
    let gain = 0.95 * d / r_g;
    let late = ((d - 1.0) / c_of(293.0) * RATE).round() as usize;
    assert_eq!(e.block_lags(), Some((late, lag)));
    println!("block image {r_g:.3} m: {lag} samples after the direct sound, x {gain:.3}");
    let scale = peak(&plain);
    let mut worst: f64 = 0.0;
    for i in lag..n {
        let want = plain[i] + gain * plain[i - lag];
        worst = worst.max((echoed[i] - want).abs() / scale);
    }
    assert!(worst < 1.0e-12, "off by {worst}");
}

#[test]
fn the_block_can_be_the_nearest_source() {
    // nearer than every open end (an onboard camera): it sets the time
    // base, and the tailpipe (1 m off) is heard (1 m - 0.8 m) / c after it
    let mut e = Engine::new(&a3(4), RATE).unwrap();
    e.attach_exhaust(&a3_exhaust()).unwrap();
    e.place_block(&BlockSpec { distance: 0.8, height: 0.3, ear_height: 1.0 }).unwrap();
    let (late, lag) = e.block_lags().unwrap();
    assert_eq!(late, 0);
    assert!(lag >= 1);
    // a network attached after the block is timed from it too
    let mut f = Engine::new(&a3(4), RATE).unwrap();
    f.place_block(&BlockSpec { distance: 2.0, height: 0.0, ear_height: 1.2 }).unwrap();
    assert_eq!(f.block_lags(), Some((0, 0)));
    f.attach_exhaust(&a3_exhaust()).unwrap();
    assert_eq!(f.block_lags(), Some((((2.0 - 1.0) / c_of(293.0) * RATE).round() as usize, 0)));
}

#[test]
fn a_block_out_of_reach_is_refused() {
    let mut e = Engine::new(&a3(4), RATE).unwrap();
    for (d, h, ear) in [(0.0, 0.5, 1.2), (-1.0, 0.5, 1.2), (f64::NAN, 0.5, 1.2), (31.0, 0.5, 1.2),
                        (5.0, f64::NAN, 1.2), (5.0, 11.0, 1.2), (5.0, 0.5, f64::INFINITY)] {
        assert!(e.place_block(&BlockSpec { distance: d, height: h, ear_height: ear }).is_err(),
                "{d} {h} {ear}");
    }
    assert_eq!(e.block_place(), None, "a refused placement changes nothing");
}

// ------------------------------------------------------------ a shut valve

/// A valve, pipe A, a node between (an orifice of `r`, `k`, or a plain
/// junction), pipe B, an open end.  The wave arriving at B's far end over
/// the window where only the first passage can be there, for a small click
/// sent from the valve at sample `at` on top of a flow ramped up to `q0`
/// (the run without the click subtracted).
fn passed(orifice: Option<(f64, f64)>, q0: f64, at: usize) -> f64 {
    let (len, d) = (1.5, 0.04);
    let mut p = Plumber::new();
    let v = p.node(NodeSpec::Valve { cylinder: 0 });
    let x = p.pipe(v, len, circle(d), 0.0, 0.0);
    if let Some((r, k)) = orifice {
        p.make(x, NodeSpec::Orifice { r, k, channel: -1, throat: 0.0, noise: 0.0 });
    }
    let y = p.pipe(x, len, circle(d), 0.0, 0.0);
    p.make(y, NodeSpec::Open { radius: 0.5 * d, noise: 0.0, distance: 1.0, height: 0.0, angle_deg: 90.0 });
    let run = |click: f64| -> Vec<f64> {
        let mut net = Network::new(&p.spec, 1, RATE).unwrap();
        net.set_steepening(false);
        let ramp = (at / 2).max(1);
        (0..at + 1200)
            .map(|i| {
                let s = (i.min(ramp) as f64 / ramp as f64 * core::f64::consts::PI).cos();
                let q = q0 * 0.5 * (1.0 - s) + if i == at { click } else { 0.0 };
                net.arrive();
                net.scatter(&[q]);
                net.arriving(1, true)
            })
            .collect()
    };
    let (with, without) = (run(1.0e-6), run(0.0));
    // first passage: two pipe delays after the click; the next arrivals (back
    // and forth in A or in B) come two pipe delays after that
    let delay = (len / c_of(293.0) * RATE) as usize;
    (at + 2 * delay - 8..at + 4 * delay - 8).map(|i| with[i] - without[i]).sum()
}

#[test]
fn a_shut_valve_passes_what_its_resistance_lets_through() {
    // a series resistance R between two pipes of impedance Z = c / A passes
    // T = 2Z / (2Z + R) of a small wave; a shut butterfly stated as a
    // transmission loss is R = 2Z (10^(TL/20) - 1) (core_exhaust.butterfly)
    let z = c_of(293.0) / circle(0.04);
    let open = passed(None, 0.0, 400);
    assert!(open > 0.0);
    for tl in [20.0, 30.0, 40.0] {
        let r = 2.0 * z * (10f64.powf(tl / 20.0) - 1.0);
        // its turbulent part as well: 1200 dynamic heads (x3000 of an open
        // butterfly's 0.4), negligible for a small wave with no flow
        let k = 1200.0 / (2.0 * 1.205 * circle(0.04) * circle(0.04));
        let t = passed(Some((r, k)), 0.0, 400) / open;
        let got = -20.0 * t.log10();
        println!("stated {tl:.0} dB: passes {t:.5} ({got:.3} dB)");
        assert!((got - tl).abs() < 0.01, "stated {tl} dB, passes {got} dB");
    }
}

#[test]
fn under_a_held_flow_the_square_law_adds_to_the_resistance() {
    // held at a mean flow q, dp = r q + k q|q| resists a small wave with
    // r + 2 k q: T = 2Z / (2Z + r + 2 k q).  Here r = Z and 2 k q = Z.
    let z = c_of(293.0) / circle(0.04);
    let q0 = 0.01;
    let (r, k) = (z, z / (2.0 * q0));
    let at = 40_000;
    let open = passed(None, q0, at);
    let t = passed(Some((r, k)), q0, at) / open;
    let want = 2.0 * z / (2.0 * z + r + 2.0 * k * q0);
    println!("held at {q0} kg/s: passes {t:.5}, closed form {want:.5}");
    assert!((t / want - 1.0).abs() < 2.0e-3, "{t} against {want}");
    // and without the flow, the resistance alone
    let t0 = passed(Some((r, k)), 0.0, 400) / passed(None, 0.0, 400);
    assert!((t0 / (2.0 / 3.0) - 1.0).abs() < 1.0e-4, "{t0}");
}
