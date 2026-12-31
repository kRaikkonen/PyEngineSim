//! Uneven gas temperature along the exhaust, against closed forms and fine grids.

use std::f64::consts::PI;
use v2_base::{testkit, BoostOut, Cfg, Rig, P_ATM};
use v2_gas::exhaust::Exhaust;
use v2_gas::line::{Line, LineSpec};
use v2_gas::nodes::{Junction, Loss, Waves};
use v2_gas::sizes::Sizes;
use v2_gas::thermo::{gamma, R_GAS};
use v2_gas::warmth::T_REF;

const SR: f64 = 48000.0;

fn line(length: f64, area: f64, t: [f64; 2], flow: f64) -> Line {
    let mut l = Line::new(&LineSpec { length, area, wall_radius: (area / PI).sqrt(), roughness: 0.0, t0: 0.5 * (t[0] + t[1]), crest: 0.0 }, SR);
    l.warm = Some(t);
    // a mean flow to go with it: the slow means are set by running it dry
    for i in 0..(3.0 * SR) as usize {
        if i % 128 == 0 {
            l.control(128.0);
        }
        l.arrive();
        let p = 0.5 * flow / l.y.v;
        l.depart(p, -p);
    }
    l
}
fn waves(ends: usize) -> Waves {
    Waves { inc: vec![0.0; ends], out: vec![0.0; ends], y: vec![1.0; ends], z: vec![1.0; ends] }
}
fn arrive(l: &mut [Line], w: &mut Waves) {
    for (i, l) in l.iter_mut().enumerate() {
        (w.inc[2 * i], w.inc[2 * i + 1]) = l.arrive();
        for k in 0..2 {
            w.y[2 * i + k] = l.y.v;
            w.z[2 * i + k] = 1.0 / l.y.v;
        }
    }
}
fn depart(l: &mut [Line], w: &Waves) {
    for (i, l) in l.iter_mut().enumerate() {
        l.depart(w.out[2 * i], w.out[2 * i + 1]);
    }
}
fn tone(x: &[f64], f: f64) -> f64 {
    let (c, s) = x.iter().enumerate().fold((0.0, 0.0), |s, (i, v)| {
        let a = 2.0 * PI * f * i as f64 / SR;
        (s.0 + v * a.cos(), s.1 + v * a.sin())
    });
    2.0 / x.len() as f64 * c.hypot(s)
}

/// A front between hot and cold gas: what comes back is (Z2 - Z1) / (Z2 + Z1)
/// with Z = rho c / S.  At one gamma that is (sqrt T1 - sqrt T2) / (sqrt T1 + sqrt T2):
/// POSITIVE from hot to cold.  (With mass passed on it was negative.)
#[test]
fn contact_front() {
    for (t1, t2) in [(1200.0, 900.0), (1200.0, 400.0), (500.0, 1000.0)] {
        let area = 0.002;
        let mut l = [line(0.5, area, [t1; 2], 0.0), line(0.5, area, [t2; 2], 0.0)];
        let mut w = waves(4);
        let mut n = Loss::new(1, 2, 0.0, 0.0, 0.0, area);
        let (mut back, mut on) = (0.0f64, 0.0f64);
        for i in 0..160 {
            arrive(&mut l, &mut w);
            // a smooth hump goes in at the left, nothing comes back in
            w.out[0] = 50.0 * (1.0 - (2.0 * PI * i.min(32) as f64 / 32.0).cos());
            w.out[3] = 0.0;
            n.scatter(&mut w);
            back = if w.inc[0].abs() > back.abs() { w.inc[0] } else { back };
            on = on.max(w.inc[3]);
            depart(&mut l, &w);
        }
        let z = |t: f64| (P_ATM / (R_GAS * t)) * (gamma(t) * R_GAS * t).sqrt();
        let r = (z(t2) - z(t1)) / (z(t2) + z(t1));
        println!("{t1} | {t2} K: back {:.4}, theory {r:.4}; on {:.4}, theory {:.4}", back / 100.0, on / 100.0, 1.0 + r);
        assert!((back / 100.0 - r).abs() < 0.003 && (on / 100.0 - 1.0 - r).abs() < 0.003);
    }
}

/// A pipe shut at the hot end, open at the cold one, its gas cooling steadily:
/// resonances of a few pieces of line against 4000 thin slices.  Five pieces of
/// one temperature each are 8-12 cents sharp, twelve 2: the staircase, and it goes.
#[test]
fn resonances_of_a_cooling_pipe() {
    let (len, area, hot, cold) = (1.2, 0.002, 1150.0, 500.0);
    // fine: p = 0 at the mouth, U = 0 at the valve; Z = rho c / A
    let fine = |f: f64, by_volume: bool| {
        let (mut p, mut u) = (1.0, 0.0);
        let n = 4000;
        for i in 0..n {
            let t = hot + (cold - hot) * (i as f64 + 0.5) / n as f64;
            let c = (gamma(t) * R_GAS * t).sqrt();
            let z = if by_volume { P_ATM / (R_GAS * t) * c } else { c } / area;
            let k = 2.0 * PI * f * len / (n as f64 * c);
            // standing waves, in quadrature: p cos, u sin
            (p, u) = (p * k.cos() - u * z * k.sin(), u * k.cos() + p / z * k.sin());
        }
        p
    };
    let roots = |by_volume: bool| {
        let mut r = Vec::new();
        let mut last = fine(20.0, by_volume);
        for i in 0..8000 {
            let f = 20.0 + 0.25 * (i + 1) as f64;
            let v = fine(f, by_volume);
            if v * last < 0.0 {
                r.push(f - 0.125);
            }
            last = v;
        }
        r
    };
    let (want, mass) = (roots(true), roots(false));
    for (n, near) in [(5, 15.0), (12, 3.0)] {
    let mut l: Vec<Line> = (0..n).map(|i| { let t = hot + (cold - hot) * (i as f64 + 0.5) / n as f64; line(len / n as f64, area, [t; 2], 0.0) }).collect();
    let mut joints: Vec<Loss> = (1..n).map(|i| Loss::new(2 * i - 1, 2 * i, 0.0, 0.0, 0.0, area)).collect();
    let mut w = waves(2 * n);
    let mut shut = Junction::new(vec![0], 0.0, SR);
    let mut x = Vec::new();
    for i in 0..48000 {
        arrive(&mut l, &mut w);
        shut.source = if i < 2 { 1e-5 } else { 0.0 };
        shut.scatter(&mut w);
        for j in &mut joints {
            j.scatter(&mut w);
        }
        w.out[2 * n - 1] = -0.98 * w.inc[2 * n - 1];
        depart(&mut l, &w);
        x.push(shut.p);
    }
    for k in 0..5 {
        let best = (0..240).map(|i| want[k] * (0.97 + 0.00025 * i as f64)).max_by(|a, b| tone(&x, *a).total_cmp(&tone(&x, *b))).unwrap();
        let cents = |f: f64| 1200.0 * (f / want[k]).log2();
        println!("{n} pieces, mode {k}: {best:.1} Hz, fine {:.1} ({:+.0} cents); had mass been passed on {:+.0} cents", want[k], cents(best), cents(mass[k]));
        assert!(cents(best).abs() < near, "mode {k}: {best} vs {}", want[k]);
    }
    }
}

/// Sound through gas that cools from 1071 to 579 K at Mach 0.2, against
/// tools/v2_euler.py: slow changes are passed on as mass, sound as volume.
#[test]
fn sound_through_cooling_gas() {
    let (len, r, hot, cold) = (2.9, 0.03, 1071.0f64, 579.0f64);
    let area = PI * r * r;
    let n = 8;
    // mass flow at Mach 0.2 in the hot gas
    let m = 0.2 * (gamma(hot) * R_GAS * hot).sqrt() * P_ATM / (R_GAS * hot) * area;
    let through = |f: f64, cold: f64| {
        let at = |i: usize| hot * (cold / hot).powf(i as f64 / n as f64);
        let mut l: Vec<Line> = (0..n).map(|i| { let t = [at(i), at(i + 1)]; line(len / n as f64, area, t, m * 0.5 * (t[0] + t[1]) / T_REF) }).collect();
        for l in &mut l {
            // keep what cools, let the waves out
            for _ in 0..4000 {
                l.arrive();
                l.depart(0.0, 0.0);
            }
        }
        let mut joints: Vec<Loss> = (1..n).map(|i| Loss::new(2 * i - 1, 2 * i, 0.0, 0.0, 0.0, area)).collect();
        let mut w = waves(2 * n);
        let mut y = Vec::new();
        let hold = ((100.0 / f).max(3.0) * SR / 100.0) as usize * if f < 1.0 { 1 } else { 8 };
        for i in 0..4 * hold {
            arrive(&mut l, &mut w);
            w.out[0] = 100.0 * (2.0 * PI * f * i as f64 / SR).sin();
            w.out[2 * n - 1] = 0.0;
            for j in &mut joints {
                j.scatter(&mut w);
            }
            if i >= 2 * hold {
                y.push(w.inc[2 * n - 1]);
            }
            depart(&mut l, &w);
        }
        20.0 * (tone(&y, f) / 100.0).log10()
    };
    // a wave much longer than the pipe: a joint that passes mass on, between
    // the first piece and the last
    let y = |t: f64| (gamma(t) * R_GAS * t).sqrt() / gamma(t);
    let half = 0.5 * (1.0 + (cold / hot).powf(1.0 / n as f64));
    let (y0, y1) = (y(hot * half), y(cold / (cold / hot).powf(1.0 / n as f64) * half));
    let slow = 20.0 * (2.0 * y0 / (y0 + y1 * hot / cold)).log10();
    // the grid's numbers where the heat cannot follow, less the 0.42 dB that the
    // change of Mach number alone makes of a pressure; the slow limit is what
    // keeps the mean mass
    for (f, want) in [(0.1, slow), (250.0, 1.79 - 0.42), (1000.0, 1.75 - 0.42), (2000.0, 1.78 - 0.42)] {
        // (re a pipe that is hot all along: the walls' friction is not the matter)
        let g = through(f, cold) - through(f, hot);
        println!("{f} Hz: {g:+.2} dB, wanted {want:+.2}");
        assert!((g - want).abs() < 0.2, "{f} Hz: {g}");
    }
}

fn quiet(ex: &mut Exhaust) {
    for n in &mut ex.net.losses {
        n.turb = None;
    }
    // (a turbine nozzle's roar is a steady sound, and a true one)
    for g in &mut ex.net.gates {
        g.unsteady = 0.0;
    }
}

/// Heat that follows the flow late can drive a pipe (a Bosscha tube).  No
/// exhaust here may sing by itself at any steady flow.
#[test]
fn no_steady_flow_sings() {
    let fleet = testkit::fleet();
    for key in ["aven", "7", "5", "8", "a3", "merlin", "rx7", "audiv8", "rs3", "2jzst"] {
        let cfg = Cfg::from_fleet(&fleet, key).unwrap();
        let rig = Rig::new(&cfg);
        let s = Sizes::new(&cfg, &rig);
        let mut boost = BoostOut::default();
        boost.turbine_area = [8e-4; 4];
        let n = s.collectors.len();
        for share in [0.004, 0.01, 0.03, 0.1, 0.3, 1.0] {
            let mut ex = Exhaust::new(&cfg, &rig, &s, 1, SR);
            quiet(&mut ex);
            let t = vec![1000.0; rig.ports];
            ex.net.source_t.fill(1100.0);
            let each = share * s.rated / rig.ports as f64;
            let push = each * 1100.0 / T_REF;
            // (2e-2 kg/s^2 from peak to peak are under 40 dB at a metre)
            // sway about the mean: the walls still warm up, so the flow creeps
            let mut seen = [[f64::MAX, f64::MIN]; 2];
            for i in 0..5 * 48000 {
                if i % 128 == 0 {
                    ex.control(&t, &boost, 1.0, 128.0);
                }
                ex.net.arrive();
                let hit = if (2 * 48000..2 * 48000 + 24).contains(&i) { s.rated / rig.ports as f64 } else { 0.0 };
                ex.step(&vec![push + hit; rig.ports], &vec![0.0; n], &vec![0.0; n], &vec![[each * 1100.0, each]; n], &boost);
                ex.net.depart();
                // 0.3-0.8 s and 2.5-3 s after a blow
                let v: f64 = ex.net.mouth_out.iter().sum();
                for (k, from) in [110400, 216000].into_iter().enumerate() {
                    if (from..from + 24000).contains(&i) {
                        seen[k] = [seen[k][0].min(v), seen[k][1].max(v)];
                    }
                }
            }
            let size = seen.map(|s| s[1] - s[0]);
            println!("{key:7} {share:5.3} of rated flow: {:.1e} kg/s^2 half a second after a blow, {:.1e} after two and a half", size[0], size[1]);
            assert!(size[1] < 0.25 * size[0] + 2e-2, "{key} sings at {share}: {size:?}");
        }
    }
}
