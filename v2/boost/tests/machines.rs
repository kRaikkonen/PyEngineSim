//! The machines against closed form and published behaviour.
mod common;
use common::*;
use std::f64::consts::PI;
use v2_base::{testkit, Cfg, P_ATM};

const SR: f64 = 48e3;

/// Frequency of a slow oscillation from its rising crossings of the running mean.
fn rate(x: &[f32]) -> f64 {
    let mut mean = x[0] as f64;
    let (mut first, mut last, mut n) = (None, 0, 0);
    let mut below = false;
    for (i, v) in x.iter().enumerate() {
        mean += (*v as f64 - mean) / (0.06 * SR);
        if (*v as f64) < mean - 1e3 {
            below = true;
        } else if below && *v as f64 > mean + 1e3 {
            below = false;
            first.get_or_insert(i);
            last = i;
            n += 1;
        }
    }
    if n < 3 { 0.0 } else { (n - 1) as f64 * SR / (last - first.unwrap()) as f64 }
}

fn lift(key: &str, bov: Option<&str>, rpm: f64) -> (Car, Vec<f32>, Vec<f32>, Vec<f32>) {
    let fleet = testkit::fleet();
    let mut cfg = Cfg::from_fleet(&fleet, key).unwrap();
    if let Some(b) = bov {
        cfg.bov = b.into();
    }
    let mut c = Car::new(&cfg, SR);
    c.hold(rpm, 1.0, 4.0);
    let (mut p, mut mouth, mut vent) = (vec![], vec![], vec![]);
    for _ in 0..(1.0 * SR) as usize {
        c.step(rpm, 0.0);
        p.push(c.bus.boost.p_charge);
        mouth.push(c.bus.boost.at_intake);
        vent.push(c.bus.boost.bov);
    }
    (c, p, mouth, vent)
}

#[test]
fn no_blow_off_valve_means_surge_at_a_rate_the_pipes_set() {
    for (key, rpm) in [("gdb", 5500.0), ("2jzst", 6500.0), ("f40", 6800.0), ("930", 6800.0)] {
        let (_, p, mouth, _) = lift(key, None, rpm);
        let hz = rate(&p[2400..36000]);
        // deep surge runs below the Helmholtz frequency of pipe and volume;
        // measured on engines: 5-40 Hz
        assert!((10.0..40.0).contains(&hz), "{key}: {hz} Hz");
        // and it dies with the shaft
        assert!(db(&mouth[40000..]) < db(&mouth[2400..10400]) - 3.0, "{key}: does not die away");
        // the same car with a valve: one breath instead
        let (_, p, _, _) = lift(key, Some("recirc"), rpm);
        let swing = |x: &[f32]| x.windows(2400).step_by(2400).map(|w| w.iter().cloned().fold(f32::MIN, f32::max) - w[2399].max(w[0])).fold(0.0, f32::max);
        assert!(swing(&p[4800..]) < 0.06e5, "{key}: {}", swing(&p[4800..]));
        // vented outside, nothing of the flutter is left at the inlet (a
        // recirculating valve sends its own hiss there instead)
        let (_, _, quiet, _) = lift(key, Some("atmo"), rpm);
        assert!(db(&quiet[4800..24000]) < db(&mouth[4800..24000]) - 12.0, "{key}: valve does not help");
    }
}

#[test]
fn an_atmospheric_valve_is_a_jet_that_lasts_as_long_as_the_charge() {
    let (c, p, mouth, vent) = lift("rs3", Some("atmo"), 5500.0);
    let loud = db(&vent[1200..4800]);
    assert!((92.0..114.0).contains(&loud), "{loud} dB at 1 m");
    assert!(db(&mouth[1200..4800]) < loud - 15.0, "the vent, not the inlet, is heard");
    // closed form: volume V at p0, choked throat A(= 0.8 rated flow), empties
    // with tau = V / (A c 0.578); fully open that is
    let v = 2.0 * c.gas.rig.swept_total();
    let m = 1.18 * 2.3 * 0.88 * c.gas.rig.swept_total() * 7000.0 / 120.0;
    let area = 0.8 * m * (287.0f64 * 320.0).sqrt() / (0.6847 * 2.3e5);
    let tau = v / (area * (1.4 * 287.0f64 * 320.0).sqrt() * 0.578);
    let at = p.iter().position(|x| (*x as f64) < P_ATM + 0.45e5).unwrap() as f64 / SR;
    assert!(at > 0.7 * tau && at < 0.35, "1.3 to 0.45 bar in {at} s, bare volume tau {tau} s");
    // a wheel still turning feeds it for a while, then silence
    assert!(db(&vent[40000..]) < loud - 25.0);
}

#[test]
fn the_whistle_is_the_blade_frequency_of_the_real_shaft() {
    let mut c = car("2jzst", SR);
    c.hold(6500.0, 1.0, 5.0);
    let mut x = vec![];
    let mut w = 0.0;
    for _ in 0..24000 {
        c.step(6500.0, 1.0);
        x.push(c.bus.boost.casing);
        w += c.bus.boost.shaft[0] as f64 / 24000.0;
    }
    let bpf = 7.0 * w / (2.0 * PI);
    let near = (-300..=300).step_by(2).map(|d| line(&x, bpf + d as f64, SR)).fold(0.0, f64::max);
    let off = (-300..=300).step_by(20).map(|d| line(&x, bpf * 0.93 + d as f64, SR)).sum::<f64>() / 31.0;
    assert!((5e3..12e3).contains(&bpf), "{bpf}");
    assert!(near > 8.0 * off, "tone {near} floor {off} at {bpf} Hz");
    // subtle: a road turbo's housing at 1 m under full load, 60-90 dB
    assert!((60.0..92.0).contains(&db(&x)), "{} dB", db(&x));
}

#[test]
fn a_roots_blower_whines_at_its_lobe_order_and_only_when_it_works() {
    let mut c = car("8", SR);
    let order = |c: &mut Car, pedal: f64| {
        c.hold(4000.0, pedal, 1.5);
        let x: Vec<f32> = (0..24000).map(|_| { c.step(4000.0, pedal); c.bus.boost.casing }).collect();
        line(&x, 9.0 * 4000.0 / 60.0, SR)
    };
    let full = order(&mut c, 1.0);
    assert!((c.boost_bar() - 0.78).abs() < 0.06, "{}", c.boost_bar());
    let cruise = order(&mut c, 0.12);
    assert!(c.bus.boost.blower_pr < 1.05, "bypass: {}", c.bus.boost.blower_pr);
    assert!(full > 10.0 * cruise, "{full} {cruise}");
}

#[test]
fn boost_settles_where_the_cfg_says() {
    let fleet = testkit::fleet();
    let mut out = String::new();
    std::thread::scope(|s| {
        let jobs: Vec<_> = fleet.keys().into_iter().map(|key| {
            let cfg = Cfg::from_fleet(&fleet, key).unwrap();
            s.spawn(move || {
                if cfg.boost_bar <= 0.0 {
                    return None;
                }
                let red = cfg.redline_rpm;
                let rpm = if cfg.is_turbo() { 0.85 * red } else { red };
                let mut c = Car::new(&cfg, SR);
                let limited = cfg.torque_limit_nm > 0.0;
                c.hold(rpm, 1.0, 4.0);
                let got = c.mean(rpm, 1.0, 0.3, |b| (b.boost.p_charge * b.boost.blower_pr) as f64) - P_ATM;
                let want = if limited && cfg.is_turbo() { c.boost.target(rpm) - P_ATM } else { cfg.boost_bar * 1e5 };
                let tol = if cfg.is_turbo() { 0.05 } else { 0.16 };
                ((got / want - 1.0).abs() > tol && (got - want).abs() > 0.04e5).then(|| format!("{key}: {:.2} for {:.2} bar\n", got / 1e5, want / 1e5))
            })
        }).collect();
        for j in jobs {
            if let Some(l) = j.join().unwrap() {
                out += &l;
            }
        }
    });
    assert!(out.is_empty(), "{out}");
}

#[test]
fn a_bigger_turbo_spools_later() {
    let fleet = testkit::fleet();
    let time = |size: f64| {
        let mut cfg = Cfg::from_fleet(&fleet, "rs3").unwrap();
        cfg.turbo_size = size;
        let mut c = Car::new(&cfg, SR);
        c.hold(3200.0, 0.15, 1.5);
        let mut n = 0;
        while c.boost_bar() < 0.9 * cfg.boost_bar && n < 480_000 {
            c.step(3200.0, 1.0);
            n += 1;
        }
        n as f64 / SR
    };
    let (small, stock, big) = (time(0.85), time(1.0), time(1.25));
    assert!(small < stock && stock < big, "{small} {stock} {big}");
    assert!((0.2..2.5).contains(&stock), "{stock} s");
}

#[test]
fn the_mgu_h_fills_the_lag() {
    let fleet = testkit::fleet();
    let time = |with: bool| {
        let mut cfg = Cfg::from_fleet(&fleet, "sf25").unwrap();
        cfg.mgu_h = with;
        let mut c = Car::new(&cfg, SR);
        c.hold(11000.0, 0.1, 1.5);
        let want = 0.8 * (c.boost.target(11000.0) - P_ATM) / 1e5;
        let mut n = 0;
        while c.boost_bar() < want && n < 240_000 {
            c.step(11000.0, 1.0);
            n += 1;
        }
        n as f64 / SR
    };
    let (with, without) = (time(true), time(false));
    assert!(with < 0.5 && with < 0.5 * without, "{with} {without}");
}

#[test]
fn naturally_aspirated_cars_say_nothing_here() {
    let mut c = car("gt3", SR);
    for _ in 0..48000 {
        c.step(6000.0, 1.0);
        let b = &c.bus.boost;
        assert_eq!((b.at_intake, b.casing, b.bov, b.electric, b.blower_pr), (0.0, 0.0, 0.0, 0.0, 1.0));
        assert_eq!(b.p_charge, P_ATM as f32);
    }
}

#[test]
fn the_second_turbo_joins_without_a_hole_or_a_bump() {
    for key in ["9", "rx7"] {
        let mut c = car(key, SR);
        let (on, full) = (c.cfg.seq_rpm_on, c.cfg.seq_rpm_full);
        c.hold(0.9 * on, 1.0, 3.0);
        for i in 0..(1.5 * SR) as usize {
            let rpm = 0.9 * on + (1.1 * full - 0.9 * on) * i as f64 / (1.5 * SR);
            c.step(rpm, 1.0);
            let off = c.boost_bar() - (c.boost.target(rpm) - P_ATM) / 1e5;
            assert!((-0.2..0.25).contains(&off), "{key} at {rpm:.0}: {off:.2} bar off");
        }
    }
}
