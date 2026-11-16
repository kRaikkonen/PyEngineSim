//! How the cylinders of one engine differ (spec, control), and the block.

mod common;

use common::*;
use es_sound::{Control, Engine, EngineSpec, NodeSpec};

const RATE: f64 = 48_000.0;

/// Heat each cylinder released over `cycles` cycles, J (its fresh charge,
/// with no cycle-to-cycle variation).
fn burns(e: &mut Engine, rpm: f64, cycles: f64) -> Vec<f64> {
    for k in 0..e.cylinders().len() {
        e.cylinder_mut(k).ledger = Default::default();
    }
    for _ in 0..samples_per(cycles, rpm, RATE) {
        e.tick();
    }
    e.cylinders().iter().map(|c| c.ledger.burn).collect()
}

fn charged(rpm: f64) -> Control {
    // the tables' charge: 0.35 g a cylinder
    Control { charge: 3.5e-4, ccv: 0.0, ..cruise(rpm, 0.8 * P_ATM) }
}

#[test]
fn the_engine_says_how_its_cylinders_differ() {
    let c = charged(2000.0);
    // none at all: every cylinder burns the same charge
    let alike = EngineSpec { cylinder_spread: 0.0, ..a3(4) };
    let mut e = running(&alike, RATE, &c, 10.0);
    let b = burns(&mut e, c.rpm, 10.0);
    println!("spread 0: {b:?}");
    for v in &b {
        assert!((v / b[0] - 1.0).abs() < 1.0e-9);
    }
    // a known 10 % more in cylinder 0 (and a burn 3 degrees late in 2,
    // which moves when it burns, not what)
    let known = EngineSpec {
        cylinder_spread: 0.0,
        charge_trim: vec![1.1, 1.0, 1.0, 1.0],
        burn_shift_deg: vec![0.0, 0.0, 3.0, 0.0],
        ..a3(4)
    };
    let mut e = running(&known, RATE, &c, 10.0);
    let b = burns(&mut e, c.rpm, 10.0);
    println!("trimmed: {b:?}");
    assert!((b[0] / b[1] - 1.1).abs() < 1.0e-9);
    assert!((b[2] / b[1] - 1.0).abs() < 1.0e-9);
    // the default: 3 % random
    let mut e = running(&a3(4), RATE, &c, 10.0);
    let b = burns(&mut e, c.rpm, 10.0);
    let mean = b.iter().sum::<f64>() / 4.0;
    let sd = (b.iter().map(|v| (v / mean - 1.0).powi(2)).sum::<f64>() / 4.0).sqrt();
    println!("default: {b:?}, spread {sd:.4}");
    assert!(sd > 0.003 && sd < 0.09);
    // and the operating point can override it (individual plates nearly
    // shut spread more, wide open less): 0 now
    let c0 = Control { spread: 0.0, ..c };
    let mut e = running(&a3(4), RATE, &c0, 10.0);
    let b = burns(&mut e, c.rpm, 10.0);
    for v in &b {
        assert!((v / b[0] - 1.0).abs() < 1.0e-9);
    }
    // bad values are refused
    assert!(Engine::new(&EngineSpec { charge_trim: vec![1.3, 1.0, 1.0, 1.0], ..a3(4) }, RATE).is_err());
    assert!(Engine::new(&EngineSpec { burn_shift_deg: vec![0.0; 3], ..a3(4) }, RATE).is_err());
    assert!(Engine::new(&EngineSpec { cylinder_spread: 0.5, ..a3(4) }, RATE).is_err());
}

#[test]
fn the_charge_follows_what_each_cylinder_drew() {
    let c = Control { p_exhaust: P_ATM, ..charged(3000.0) };
    let spec = EngineSpec { cylinder_spread: 0.0, follow_flow: 1.0, ..a3(4) };
    let share = |d0: f64| {
        let mut e = Engine::new(&spec, RATE).unwrap();
        e.attach_exhaust(&a3_exhaust()).unwrap();
        e.attach_intake(&a3_intake(d0)).unwrap();
        e.force_control(&c);
        e.prime(40.0);
        let b = burns(&mut e, c.rpm, 20.0);
        let mean = b.iter().sum::<f64>() / 4.0;
        (b.iter().map(|v| v / mean).collect::<Vec<f64>>(), mean)
    };
    // identical runners, cylinders alike, an even firing: alike they stay
    let (same, m_same) = share(0.040);
    println!("identical runners: {same:?}");
    for s in &same {
        assert!((s - 1.0).abs() < 1.0e-3);
    }
    // one runner narrowed: that cylinder draws differently (more or less:
    // its runner is tuned to another speed) and gets that share of the
    // tables' charge; the engine's total stays the tables'
    let (narrow, m_narrow) = share(0.026);
    println!("runner 1 narrowed: {narrow:?}, total {:+.3} %", 100.0 * (m_narrow / m_same - 1.0));
    assert!((narrow[0] - 1.0).abs() > 0.005, "the narrow runner's cylinder differs");
    assert!(narrow.iter().all(|s| (s - 1.0).abs() <= 0.15 + 1.0e-9));
    assert!((m_narrow / m_same - 1.0).abs() < 2.0e-3);
}

#[test]
fn the_block_hears_each_cylinder_by_its_own_path() {
    // drawn when not given: mean square 1, a few dB apart
    let e = Engine::new(&a3(4), RATE).unwrap();
    let w = e.block_weights();
    let ms = w.iter().map(|x| x * x).sum::<f64>() / 4.0;
    let db: Vec<f64> = w.iter().map(|x| 20.0 * x.log10()).collect();
    println!("drawn: {db:.2?} dB");
    assert!((ms - 1.0).abs() < 1.0e-12);
    assert!(db.iter().all(|d| d.abs() < 9.0));
    assert!(db.iter().any(|d| (d - db[0]).abs() > 0.1));
    // given: kept in proportion, scaled to mean square 1
    let e = Engine::new(&EngineSpec { block_weights: vec![1.0, 2.0, 1.0, 1.0], ..a3(4) }, RATE).unwrap();
    let w = e.block_weights();
    assert!((w[1] / w[0] - 2.0).abs() < 1.0e-12);
    assert!((w.iter().map(|x| x * x).sum::<f64>() / 4.0 - 1.0).abs() < 1.0e-12);
    assert!(Engine::new(&EngineSpec { block_weights: vec![1.0, 5.0, 1.0, 1.0], ..a3(4) }, RATE).is_err());
}

#[test]
fn everything_new_is_block_length_independent() {
    // heights, a jet, a length channel, the charge following the flow
    let mut ex = a3_exhaust_with(1.0);
    ex.jet = true;
    for n in &mut ex.nodes {
        if let NodeSpec::Open { height, angle_deg, .. } = n {
            *height = 0.35;
            *angle_deg = 30.0;
        }
    }
    let mut inl = a3_intake(0.036);
    inl.pipes[0].channel = 0;
    let spec = EngineSpec { follow_flow: 0.7, ..a3(4) };
    // (ccv > 0: the entropy waves move the primaries' delays; a low floor
    //  and small dynamics: the loudness curve lifts quiet stretches hard)
    let c = Control { p_exhaust: P_ATM, ccv: 0.04, level_ref: 0.5, dynamics: 0.17, level_floor: 1.0e-3, ..charged(2600.0) };
    let render = |block: usize| {
        let mut e = Engine::new(&spec, RATE).unwrap();
        e.attach_exhaust(&ex).unwrap();
        e.attach_intake(&inl).unwrap();
        // the block placed, with its own image in the road
        e.place_block(&es_sound::BlockSpec { distance: 3.3, height: 0.45, ear_height: 1.2 }).unwrap();
        e.force_control(&c);
        e.prime(6.0);
        let inbox = e.inbox();
        let mut out = vec![0.0f32; 9000];
        let mut r = vec![0.0f32; 9000];
        let mut i = 0;
        while i < out.len() {
            if i >= 3000 && i < 3000 + block {
                inbox.publish(Control { rpm: 3400.0, length_scale: [1.4, 1.0], spread: 0.05, ..c });
            }
            let j = (i + block).min(out.len());
            e.render(&mut out[i..j], &mut r[i..j]);
            i = j;
        }
        out
    };
    let a = render(1);
    let b = render(3000);
    assert!(a == b, "block length changed the sound");
    assert!(a.iter().all(|v| v.is_finite()) && a.iter().any(|v| v.abs() > 1.0e-4));
}
