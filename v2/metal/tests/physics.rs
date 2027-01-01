//! Closed forms: crank balance, torque, resonators, plates, radiation, mounts.
mod common;
use common::*;
use std::f64::consts::PI;
use v2_base::dsp::Rng;
use v2_base::*;
use v2_metal::crank::{magnitude, residual, Crank, Residual};
use v2_metal::material::*;
use v2_metal::modal::*;
use v2_metal::pulse::Knocks;
use v2_metal::radiate::*;
use v2_metal::size::Size;

/// (what is left of orders 1 and 2, m r of one cylinder, r/l, bore pitch)
fn balance(key: &str) -> (Residual, f64, f64, f64) {
    let c = car(key);
    let rig = Rig::new(&c);
    let crank = Crank::new(&c, &rig, &Size::new(&c, &rig), 48e3, &mut Rng::new(1));
    let k = &c.cylinders[0];
    let mr = crank.throws.iter().map(|t| t.mass).sum::<f64>() / rig.n as f64 * 0.5 * k.stroke;
    (residual(&crank.throws), mr, 0.5 * k.stroke / k.rod_length, 1.12 * k.bore)
}
fn amp(c: (f64, f64)) -> f64 {
    c.0.hypot(c.1)
}

#[test]
fn inline_four_shakes_at_twice_the_speed() {
    // F2 = 4 m r w^2 (l + l^3/4 + 15 l^5/128), straight up; no first order
    let (r, mr, l, pitch) = balance("evo7");
    let want = 4.0 * mr * (l + l.powi(3) / 4.0 + 15.0 * l.powi(5) / 128.0);
    let got = amp(r[1][1]);
    println!("I4 second-order force {got:.5} vs {want:.5} (per w^2)");
    assert!((got / want - 1.0).abs() < 0.01);
    assert!(amp(r[1][0]) < 1e-3 * want);
    let (f1, c1) = magnitude(&r[0]);
    assert!(f1 < 0.02 * mr && c1 < 0.02 * mr * pitch, "{f1} {c1}");
}

#[test]
fn balance_shafts_remove_nine_tenths() {
    let run = |shaft: bool| {
        let mut c = car("2");
        c.balance_shaft = shaft;
        let rig = Rig::new(&c);
        let mut crank = Crank::new(&c, &rig, &Size::new(&c, &rig), 48e3, &mut Rng::new(1));
        let mut bus = Bus { omega: 600.0, ..Default::default() };
        let mut z = Vec::new();
        for i in 0..720 {
            bus.crank_deg = i as f64;
            crank.step(&bus, 1.0);
            z.push(crank.f.fz as f32);
        }
        // one 720 deg window: order 2 = 4 periods
        order(&[z.clone(), z].concat(), 720.0, 120.0, 2.0)
    };
    let (without, with) = (run(false), run(true));
    println!("order 2: {without:.0} N without shafts, {with:.0} N with");
    assert!((with / without - 0.1).abs() < 0.01);
}

#[test]
fn sixes_and_twelves_in_balance() {
    for key in ["2jzst", "aven", "6", "merlin", "pete"] {
        let (r, mr, _, pitch) = balance(key);
        for (o, row) in r.iter().enumerate() {
            let (f, c) = magnitude(row);
            println!("{key} order {}: force {:.4} m r, couple {:.4} m r pitch", o + 1, f / mr, c / mr / pitch);
            // half a per cent of piston weight scatter is all that is left
            assert!(f < 0.03 * mr && c < 0.08 * mr * pitch, "{key} order {}", o + 1);
        }
    }
}

#[test]
fn three_and_five_keep_a_couple() {
    // I3: sqrt 3 pitch m r along the cylinders; half-balancing leaves one half
    // of it, turning backwards: equal parts in pitch and yaw
    let (r, mr, _, pitch) = balance("focus3");
    let want = 0.5 * 3f64.sqrt() * mr * pitch;
    println!("I3 couple: pitch {:.4} yaw {:.4} want {want:.4} (1e-3)", amp(r[0][2]) * 1e3, amp(r[0][3]) * 1e3);
    assert!((amp(r[0][2]) / want - 1.0).abs() < 0.03);
    assert!((amp(r[0][3]) / want - 1.0).abs() < 0.03);
    assert!(magnitude(&r[0]).0 < 0.02 * mr);
    // I5, firing 1-2-4-5-3: 0.449 m r pitch at first order, 4.98 lambda m r
    // pitch at second (the figures in every textbook, lambda + lambda^3/4 for
    // lambda)
    let (r, mr, l, pitch) = balance("rs3");
    let (one, two) = (amp(r[0][2]) / (0.5 * mr * pitch), amp(r[1][2]) / (mr * (l + l.powi(3) / 4.0) * pitch));
    println!("I5 couples: first {one:.3} (0.449), second {two:.3} (4.98)");
    assert!((one - 0.449).abs() < 0.05 && (two - 4.98).abs() < 0.05);
}

#[test]
fn vee_eights() {
    // cross-plane, 90 deg: nothing left at either order, force or couple
    for key in ["8", "3", "amggt"] {
        let (r, mr, _, pitch) = balance(key);
        let (f1, c1) = magnitude(&r[0]);
        let (f2, _) = magnitude(&r[1]);
        println!("{key}: f1 {:.4} c1 {:.4} f2 {:.4}", f1 / mr, c1 / mr / pitch, f2 / mr);
        assert!(f1 < 0.03 * mr && c1 < 0.08 * mr * pitch && f2 < 0.02 * mr, "{key}");
    }
    // flat-plane: the two fours' second orders cancel up and add across:
    // sqrt 2 x 4 m r l w^2, sideways
    let (r, mr, l, _) = balance("4");
    let want = 2f64.sqrt() * 4.0 * mr * (l + l.powi(3) / 4.0 + 15.0 * l.powi(5) / 128.0);
    println!("flat-plane V8: across {:.5} want {want:.5}, up {:.5}", amp(r[1][0]), amp(r[1][1]));
    assert!((amp(r[1][0]) / want - 1.0).abs() < 0.01);
    assert!(amp(r[1][1]) < 0.02 * want);
}

#[test]
fn a_v10_keeps_a_couple_that_turns_backwards() {
    // Five throws, two rods on each, 72 deg between the banks.  Firing 1-5-2-3-4 along
    // a bank the throws make 4.98 pitch; two pistons on a pin move like 1 + cos 72 up
    // and 1 - cos 72 across, and counterweights take the even part, 1, of both.  Left is
    // cos 72 of it, turning against the crank: equal in pitch and yaw.
    let c = car("5");
    let (r, mr, _, pitch) = balance("5");
    let want = 72f64.to_radians().cos() * 4.98 * mr * pitch;
    println!("V10 couple: pitch {:.3} yaw {:.3} want {want:.3} (1e-3)", amp(r[0][2]) * 1e3, amp(r[0][3]) * 1e3);
    assert!((amp(r[0][2]) / want - 1.0).abs() < 0.03 && (amp(r[0][3]) / want - 1.0).abs() < 0.03);
    assert!(magnitude(&r[0]).0 < 0.02 * mr);
    // The LFA's first timing wheel, which turns that way, is weighted against it.
    let run = |weighted: bool| {
        let mut c = c.clone();
        c.balance_shaft = weighted;
        let rig = Rig::new(&c);
        let mut crank = Crank::new(&c, &rig, &Size::new(&c, &rig), 48e3, &mut Rng::new(1));
        let mut bus = Bus { omega: 800.0, ..Default::default() };
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for i in 0..720 {
            bus.crank_deg = i as f64;
            crank.step(&bus, 1.0);
            a.push(crank.f.pitch as f32);
            b.push(crank.f.yaw as f32);
        }
        let one = |x: &Vec<f32>| order(&[x.clone(), x.clone()].concat(), 720.0, 120.0, 1.0);
        one(&a).hypot(one(&b))
    };
    let (free, with) = (run(false), run(true));
    println!("order 1 couple at 7640 rpm: {free:.0} Nm, {with:.0} Nm with the weight");
    assert!(with < 0.35 * free, "{free} {with}");
    assert!(c.balance_shaft, "the preset has it");
}

#[test]
fn boxers_and_radials() {
    for key in ["gdb", "gt3", "917", "wildcat"] {
        let (r, mr, _, _) = balance(key);
        let (f1, _) = magnitude(&r[0]);
        println!("{key}: free first-order force {:.4} m r, second {:.4}", f1 / mr, magnitude(&r[1]).0 / mr);
        assert!(f1 < 0.04 * mr, "{key}");
    }
}

#[test]
fn no_car_has_a_free_first_order_force() {
    let fleet = testkit::fleet();
    for key in fleet.keys() {
        let (r, mr, _, _) = balance(key);
        if mr > 0.0 {
            let (f1, _) = magnitude(&r[0]);
            assert!(f1 < 0.12 * mr, "{key}: {:.3} m r", f1 / mr);
        }
    }
}

#[test]
fn torque_is_the_work_of_the_gas() {
    // mean torque x 4 pi = sum of closed loops of p dV; inertia adds nothing
    for (key, fired) in [("evo7", 1.0), ("8", 1.0), ("evo7", 0.0)] {
        let c = car(key);
        let rpm = 3000.0;
        let mut b = Bench::new(c, 48e3);
        b.fired = fired;
        let rig = Rig::new(&b.cfg);
        let mut crank = Crank::new(&b.cfg, &rig, &Size::new(&b.cfg, &rig), 48e3, &mut Rng::new(1));
        let cycles = 20;
        let per = (48e3 * 120.0 / rpm) as usize;
        let (mut torque, mut work) = (0.0, 0.0);
        let mut v = [0.0; MAX_CYL];
        for i in 0..per * (cycles + 1) {
            let before: Vec<f64> = b.bus.gas.cyl.iter().map(|c| c.p as f64).collect();
            b.gas(rpm, 1.0);
            crank.step(&b.bus, 1.0);
            for k in 0..rig.n {
                let c = &b.bus.gas.cyl[k];
                if i >= per {
                    work += (0.5 * (c.p as f64 + before[k]) - P_ATM) * (c.volume as f64 - v[k]);
                }
                v[k] = c.volume as f64;
            }
            if i >= per {
                torque += crank.f.torque / (per * cycles) as f64;
            }
        }
        let want = work / cycles as f64 / (4.0 * PI);
        println!("{key} fired {fired}: mean torque {torque:.1} Nm, from the p-V loops {want:.1} Nm");
        assert!((torque - want).abs() < 0.01 * want.abs().max(100.0));
    }
}

#[test]
fn a_mode_answers_like_its_equation() {
    // velocity / force = j w / (m (w0^2 - w^2 + j eta w0 w))
    let (sr, f0, eta, m) = (48e3, 400.0, 0.05, 3.0);
    for f in [50.0, 200.0, 392.0, 400.0, 600.0, 2000.0] {
        let mut b = Builder::new(sr, 1, 1);
        b.add(f0, eta, m, &[1.0], &[1.0]);
        let mut bank = b.build();
        let mut out = [0.0];
        let y: Vec<f32> = (0..96_000)
            .map(|i| {
                bank.step(&[(2.0 * PI * f * i as f64 / sr).sin() as f32 * 100.0], &mut out);
                out[0]
            })
            .skip(48_000)
            .collect();
        let got = order(&y, sr, 60.0 * f / 4.0, 4.0) / 100.0;
        let (w, w0) = (2.0 * PI * f, 2.0 * PI * f0);
        let want = w / (m * ((w0 * w0 - w * w).powi(2) + (eta * w0 * w).powi(2)).sqrt());
        println!("{f:5} Hz: {got:.3e} want {want:.3e}");
        assert!((got / want - 1.0).abs() < 0.02, "{f}");
    }
    // a steady 100 kN leaves nothing behind
    let mut b = Builder::new(sr, 1, 1);
    b.add(f0, eta, m, &[1.0], &[1.0]);
    let mut bank = b.build();
    let mut out = [0.0];
    for _ in 0..48_000 {
        bank.step(&[1e5], &mut out);
    }
    assert!(out[0].abs() < 1e-9, "{}", out[0]);
}

#[test]
fn a_knock_hands_over_its_momentum() {
    // however it falls between the samples: area = J, and a free mass leaves
    // with v = J / m
    for late in [0.0, 0.3, 0.77] {
        let mut k = Knocks::new(48e3);
        k.strike(0, late / 48e3, 0.03, 0.15e-3);
        let mut sum = 0.0;
        let mut b = Builder::new(48e3, 1, 1);
        b.add(150.0, 0.001, 2.0, &[1.0], &[1.0]);
        let mut bank = b.build();
        let (mut out, mut top) = ([0.0], 0f32);
        for _ in 0..200 {
            let mut f = [0.0f32];
            k.add_to(&mut f);
            sum += f[0] as f64 / 48e3;
            bank.step(&f, &mut out);
            top = top.max(out[0]);
        }
        println!("late {late}: J {sum:.5}, v {top:.5}");
        assert!((sum / 0.03 - 1.0).abs() < 0.02);
        assert!((top as f64 / 0.015 - 1.0).abs() < 0.02);
    }
}

#[test]
fn plates_rings_and_beams() {
    // 300 x 200 x 1.5 mm steel: f11 = pi/2 sqrt(D/m") (1/a^2 + 1/b^2) = 132 Hz
    let d: f64 = 205e9 * 1.5e-3f64.powi(3) / (12.0 * 0.91);
    let want = PI / 2.0 * (d / (7850.0 * 1.5e-3)).sqrt() * (1.0 / 0.09 + 1.0 / 0.04);
    let got = plate_hz(STEEL.c_plate(), 1.5e-3, 0.3, 0.2, 1, 1, f64::INFINITY);
    println!("plate {got:.1} Hz, want {want:.1}");
    assert!((got / want - 1.0).abs() < 1e-6 && (130.0..135.0).contains(&got));
    // Hoppe's ring: w^2 = E I n^2 (n^2-1)^2 / (rho A R^4 (n^2+1))
    let (h, r) = (1.6e-3f64, 0.0215f64);
    let e = 200e9 / 0.91;
    let want = (e * h * h / 12.0 / (7850.0 * r.powi(4)) * 4.0 * 9.0 / 5.0).sqrt() / (2.0 * PI);
    assert!((ring_hz(STAINLESS.c_plate(), h, r, 2) / want - 1.0).abs() < 1e-6);
    // free beam: antinode 1 at the ends, node at 0.2242, mean square 1/4
    assert!((free_beam(1, 0.0) - 1.0).abs() < 1e-6);
    assert!(free_beam(1, 0.224_16).abs() < 1e-3);
    for n in 1..=3 {
        let ms: f64 = (0..2000).map(|i| free_beam(n, (i as f64 + 0.5) / 2000.0).powi(2)).sum::<f64>() / 2000.0;
        assert!((ms - 0.25).abs() < 1e-3, "{n}: {ms}");
    }
}

#[test]
fn titanium_and_steel_differ_by_their_numbers() {
    // the same 43 mm header tube, both as they are made, at 650 C
    let (ti, th) = Material::exhaust("titanium");
    let (st, sh) = Material::exhaust("steel");
    let f = |m: Material, h: f64| ring_hz(m.hot(650.0).c_plate(), h * 1e-3, 0.0215, 2);
    let (a, b) = (f(ti, th), f(st, sh));
    // weight per area: the lighter wall moves further for the same pressure
    let light = (st.rho * sh) / (ti.rho * th);
    println!("oval mode: Ti 1.0 mm {a:.0} Hz, steel 1.6 mm {b:.0} Hz; wall mass ratio {light:.2}");
    assert!((0.45..0.75).contains(&(a / b)) && (2.5..3.1).contains(&light));
    assert!(ti.eta < st.eta);
}

#[test]
fn spheres_radiate_as_they_should() {
    let sr = 96e3;
    let a = 0.3;
    for ka in [0.1, 0.5, 1.0, 3.0] {
        let f = ka * C / (2.0 * PI * a);
        let mut mono = Monopole::new(a, sr);
        let mut di = dipole(a, sr);
        let n = 192_000;
        let x: Vec<f32> = (0..n).map(|i| (2.0 * PI * f * i as f64 / sr).sin() as f32).collect();
        let m: Vec<f32> = x.iter().map(|v| mono.run(*v)).skip(n / 2).collect();
        let d: Vec<f32> = x.iter().map(|v| di.run(*v)).skip(n / 2).collect();
        let level = |y: &[f32]| order(y, sr, 60.0 * f / 4.0, 4.0);
        // pulsating: ka / sqrt(1 + ka^2); shaking: ka^2 / |2 - ka^2 + 2 j ka|
        let wm = ka / (1.0f64 + ka * ka).sqrt();
        let wd = ka * ka / ((2.0 - ka * ka).powi(2) + 4.0 * ka * ka).sqrt();
        println!("ka {ka}: pulsating {:.4} ({wm:.4}), shaking {:.4} ({wd:.4})", level(&m), level(&d));
        assert!((level(&m) / wm - 1.0).abs() < 0.02 && (level(&d) / wd - 1.0).abs() < 0.03);
    }
    // a big panel well above coincidence radiates like a piston, a small one
    // far below hardly at all
    assert!(plate_sigma(8000.0, 0.4, 0.3, 1, 1) > 0.9);
    assert!(plate_sigma(200.0, 0.1, 0.1, 2, 2) < 1e-4);
}

#[test]
fn the_mounting_is_tuned_like_one() {
    let fleet = testkit::fleet();
    for key in fleet.keys() {
        let c = car(key);
        let rig = Rig::new(&c);
        let a = v2_metal::Metal::new(&c, &rig, 48e3).anatomy();
        if rig.body == Body::Car && !(c.straight_cut && !c.has_cat) {
            assert!((6.0..12.5).contains(&a.bounce_hz) && (8.0..15.5).contains(&a.roll_hz), "{key}: {a:?}");
        }
        if rig.kind != Kind::Rotary {
            assert!((0.15..6.0).contains(&a.reciprocating), "{key}: {a:?}");
        }
        let total = a.casting_modes + a.cover_modes + a.exhaust_modes + a.gearcase_modes;
        assert!((150..420).contains(&total), "{key}: {total} modes");
    }
}

#[test]
fn torque_leans_on_the_mounts() {
    // hold the crank still with one cylinder pressed 90 deg past TDC: the
    // mounts and the strut must carry exactly that torque
    let c = car("evo7");
    let rig = Rig::new(&c);
    let mut m = v2_metal::Metal::new(&c, &rig, 48e3);
    let mut bus = Bus { crank_deg: 90.0, ..Default::default() };
    bus.gas.cyl[0].p = 30e5;
    for _ in 0..96_000 {
        m.step(&mut bus);
    }
    let size = Size::new(&c, &rig);
    let k = &c.cylinders[0];
    let l = 0.5 * k.stroke / k.rod_length;
    let torque = (30e5 - P_ATM) * PI / 4.0 * k.bore * k.bore * 0.5 * k.stroke;
    let half = (0.5 * size.width + 0.06).clamp(0.22, 0.45);
    let (share, arm) = if size.transverse { (0.6, 0.42) } else { (0.12, 0.35) };
    let left_right = (bus.metal.mount[1] - bus.metal.mount[0]) as f64 * half;
    println!("torque {torque:.0} Nm: mounts {left_right:.0}, strut {:.0}; lambda {l:.2}", bus.metal.strut as f64 * arm);
    assert!((left_right / (torque * (1.0 - share)) - 1.0).abs() < 0.02);
    assert!((-bus.metal.strut as f64 * arm / (torque * share) - 1.0).abs() < 0.02);
    // and nothing sounds: no motion, no sound
    assert!(airborne(&bus.metal).abs() < 1e-4, "{}", airborne(&bus.metal));
}
