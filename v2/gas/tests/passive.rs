//! No node makes mass, and none gives out more energy than it was given.

use v2_base::dsp::Rng;
use v2_base::{testkit, BoostOut, Cfg, Rig, P_ATM};
use v2_gas::exhaust::Exhaust;
use v2_gas::intake::Intake;
use v2_gas::nodes::{Branch, Gate, Junction, Loss, Mouth, Rim, Waves};
use v2_gas::sizes::Sizes;
use v2_gas::warmth::T_REF;
use v2_gas::thermo::HOT;

const SR: f64 = 48000.0;

/// Flow into the node and power into the node, over all its ends.
fn balance(w: &Waves) -> (f64, f64) {
    (0..w.y.len()).fold((0.0, 0.0), |s, e| {
        let (i, o, y) = (w.inc[e], w.out[e], w.y[e]);
        (s.0 + y * (i - o), s.1 + y * (i * i - o * o))
    })
}

fn random(rng: &mut Rng, ends: usize) -> Waves {
    let y: Vec<f64> = (0..ends).map(|_| 10f64.powf(-6.5 + 2.0 * rng.uniform())).collect();
    let inc = (0..ends).map(|_| (rng.uniform() - 0.4) * 10f64.powf(1.0 + 4.0 * rng.uniform())).collect();
    Waves { inc, out: vec![0.0; ends], z: y.iter().map(|y| 1.0 / y).collect(), y }
}

#[test]
fn nodes_without_memory() {
    let mut rng = Rng::new(1);
    for i in 0..20000 {
        let mut w = random(&mut rng, 3);
        match i % 3 {
            0 => {
                let k = 3.0 * rng.uniform();
                let mut n = Loss::new(0, 1, 1e3 * rng.uniform(), k, 2.0 * k, 1e-3);
                w.out[2] = w.inc[2];
                n.scatter(&mut w);
            }
            1 => {
                let mut n = Junction::new(vec![0, 1, 2], 0.0, SR);
                for a in &mut n.ends {
                    a.k = [1.0, 1.5];
                    a.m = rng.uniform() - 0.5;
                }
                n.control(|_| (0.5, 1e-3), 1.0);
                n.scatter(&mut w);
                assert!(n.ends.iter().all(|a| a.m.is_finite()));
            }
            _ => {
                let mut n = Gate::new(Some(0), 1, HOT, 0.0, 7, SR);
                n.vent = Some(2);
                n.area = 1e-3 * rng.uniform();
                n.vent_area = 3e-4 * rng.uniform();
                n.t = [1100.0, 900.0];
                n.scatter(&mut w);
            }
        }
        let flow: f64 = (0..3).map(|e| w.y[e] * (w.inc[e].abs() + w.out[e].abs())).sum();
        let power: f64 = (0..3).map(|e| w.y[e] * w.inc[e] * w.inc[e]).sum();
        let (m, e) = balance(&w);
        assert!(m.abs() < 1e-9 * flow + 1e-12, "node {} makes mass: {m} of {flow}", i % 3);
        assert!(e > -1e-9 * power, "node {} makes energy: {e} of {power}", i % 3);
    }
}

#[test]
fn nodes_with_memory() {
    let mut rng = Rng::new(2);
    for case in 0..60 {
        let mut w = random(&mut rng, 2);
        let mut j = Junction::new(vec![0, 1], 10f64.powf(-10.0 + 2.0 * rng.uniform()), SR);
        if case % 2 == 0 {
            j = j.with_branch(Branch::new(30.0 * rng.uniform(), 1e4 * rng.uniform(), 1e-8, SR));
        }
        let mut mouth = Mouth::new(0, 0.01 + 0.04 * rng.uniform(), SR);
        let is_mouth = case % 3 == 0;
        let (mut mass, mut energy, mut scale) = (0.0, 0.0, 0.0);
        for i in 0..20000 {
            for e in 0..2 {
                w.inc[e] = if i < 5000 { 2e4 * (rng.uniform() - 0.45) } else { 0.0 };
            }
            if is_mouth {
                (w.inc[1], w.out[1]) = (0.0, 0.0);
                mouth.scatter(&mut w);
            } else {
                j.scatter(&mut w);
            }
            let (m, e) = balance(&w);
            mass += m / SR;
            energy += e;
            scale += w.y[0] * w.inc[0] * w.inc[0];
            // never more given back than taken so far
            assert!(energy > -1e-6 * scale, "case {case}: energy {energy} of {scale}");
            if !is_mouth && i % 997 == 0 {
                assert!((mass - j.stored()).abs() < 1e-9 + 1e-6 * mass.abs(), "case {case}: took {mass}, holds {}", j.stored());
            }
        }
        if !is_mouth {
            assert!(mass.abs() < 1e-7, "case {case}: {mass} kg never came back out");
        }
    }
}

/// Friction, bends and jets that lag behind the flow: over any stretch they
/// have taken at least as much as they gave back.
#[test]
fn lagging_losses_never_drive() {
    let mut rng = Rng::new(3);
    for case in 0..90 {
        let mut w = random(&mut rng, 3);
        let k = 2.0 * rng.uniform();
        let ks = 2.0 * rng.uniform();
        let mut loss = Loss::new(0, 1, 0.0, k, 0.6 * k, 1e-3);
        loss.ks = ks;
        if case % 4 > 1 {
            loss.rim = Some(Rim::new(1, 1e-3, 1e-2, SR));
        }
        let mut j = Junction::new(vec![0, 1, 2], 0.0, SR);
        for a in &mut j.ends {
            a.k = [k, 1.3 * k];
            a.ks = ks;
        }
        let mut mouth = Mouth::new(0, 0.02 + 0.03 * rng.uniform(), SR);
        let rho = 0.3 + 0.9 * rng.uniform();
        // from a hiss to a slow heave, with and without a mean flow
        let smooth = 10f64.powf(-3.0 * rng.uniform());
        let mean = if case % 2 == 0 { 0.0 } else { 1e4 * rng.uniform() };
        let mut x = [0.0; 3];
        let (mut energy, mut scale) = (0.0, 0.0);
        for i in 0..30000 {
            if i % 128 == 0 {
                loss.control(rho, SR, 128.0);
                j.control(|_| (rho, 1e-3), 128.0);
                mouth.control(rho, 128.0);
            }
            for e in 0..3 {
                x[e] += smooth * (6e4 * (rng.uniform() - 0.5) / smooth.sqrt() - x[e]);
                w.inc[e] = if i < 25000 { x[e] + if e == 0 { mean } else { 0.0 } } else { 0.0 };
                w.out[e] = w.inc[e];
            }
            match case % 3 {
                0 => loss.scatter(&mut w),
                1 => j.scatter(&mut w),
                _ => {
                    mouth.scatter(&mut w);
                }
            }
            energy += balance(&w).1;
            scale += w.y.iter().zip(&w.inc).map(|(y, i)| y * i * i).sum::<f64>();
            assert!(energy > -1e-6 * scale, "case {case} at {i}: {energy} of {scale}");
        }
    }
}

/// The whole exhaust and the whole intake of several cars: what is pushed in
/// at the ports comes out at the mouths, and then there is silence.  The exhaust
/// is weighed once its walls are warm, over whole rounds of the pushes: a pipe
/// holds less gas hot than cold.
#[test]
fn whole_systems_conserve_mass() {
    let fleet = testkit::fleet();
    for key in testkit::CHECK {
        let cfg = Cfg::from_fleet(&fleet, key).unwrap();
        let rig = Rig::new(&cfg);
        let s = Sizes::new(&cfg, &rig);
        let mut ex = Exhaust::new(&cfg, &rig, &s, 1, SR);
        let mut boost = BoostOut::default();
        boost.turbine_area = [6e-4; 4];
        let n = s.collectors.len();
        let t = vec![800.0; rig.ports];
        ex.net.source_t.fill(800.0);
        // temperatures first: a duct that warms up breathes out
        for _ in 0..12000 {
            ex.control(&t, &boost, 1.0, 128.0);
        }
        let (mut given, mut left) = (0.0, 0.0);
        let mut rng = Rng::new(5);
        let mut m = vec![0.0; rig.ports];
        let mut last: f64 = 0.0;
        let (stop, round) = (60 * 48000, 128 * 75);
        let from = stop - 20 * round;
        for i in 0..stop + 168000 {
            if i % 128 == 0 {
                ex.control(&t, &boost, 1.0, 128.0);
            }
            if i % round == 0 {
                rng = Rng::new(5);
            }
            if i % 400 == 0 {
                for x in &mut m {
                    *x = if i < stop { s.rated / rig.ports as f64 * (2.5 * rng.uniform() - 0.4) } else { 0.0 };
                }
            }
            ex.net.arrive();
            ex.step(&m, &vec![0.0; n], &vec![0.0; n], &vec![[0.0; 2]; n], &boost);
            ex.net.depart();
            // the exhaust counts at T_REF: at the valves the gas has 800 K, at
            // the mouths what the walls have left it
            if (from..stop).contains(&i) {
                given += m.iter().sum::<f64>() * T_REF / 800.0 / SR;
                left += ex.net.mouths.iter().map(|m| m.m * T_REF / ex.net.outlet_t(m.end / 2)).sum::<f64>() / SR;
            }
            last = ex.net.mouths.iter().map(|m| m.m.abs()).fold(0.0, f64::max);
        }
        println!("{key:8} exhaust: in {given:.6} kg, out {left:.6} kg; mouth flow after 3.5 s {last:.1e} kg/s");
        assert!((left / given - 1.0).abs() < 0.01, "{key}: {given} in, {left} out");
        assert!(last < 2e-3 * s.rated, "{key} still moves: {last}");

        let mut inl = Intake::new(&cfg, &rig, &s, 1, SR);
        let (mut drawn, mut came) = (0.0, 0.0);
        for i in 0..3 * 48000 {
            if i % 128 == 0 {
                inl.control(&BoostOut::default(), 3000.0, 128.0);
            }
            let x = if i < 24000 { 0.2 * s.rated / rig.ports as f64 * (1.0 + (i as f64 * 0.02).sin()) } else { 0.0 };
            let m = vec![x; rig.ports];
            inl.net.arrive();
            inl.step(&m, 0.5, &BoostOut::default());
            inl.net.depart();
            drawn += x * rig.ports as f64 / SR;
            came -= inl.net.mouths[0].m / SR;
        }
        println!("{key:8} intake: drawn {drawn:.6} kg, came {came:.6} kg");
        assert!((came / drawn - 1.0).abs() < 0.015, "{key}: {drawn} drawn, {came} came");
        let p = inl.net.p(inl.port_end[0]);
        assert!(p.abs() < 0.03 * P_ATM, "{key}: plenum left at {p}");
    }
}
