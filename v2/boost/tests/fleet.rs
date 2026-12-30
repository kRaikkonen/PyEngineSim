//! Every car, every abuse: finite, bounded, repeatable, and no trace of the
//! rate at which slow things are recomputed.
mod common;
use common::*;
use v2_base::{testkit, Bus, Cfg};

fn sane(key: &str, at: &str, cfg: &Cfg, b: &Bus) {
    let o = &b.boost;
    let e = &b.ecu;
    let fin = |x: f32, lo: f32, hi: f32, what: &str| assert!(x >= lo && x <= hi, "{key} {at}: {what} = {x}");
    fin(e.throttle, 0.0, 1.0, "throttle");
    fin(e.exhaust_valve, 0.0, 1.0, "flap");
    fin(e.vvt, 0.0, 1.0, "vvt");
    fin(e.high_cam, 0.0, 1.0, "cam");
    for c in &e.cyl[..cfg.n()] {
        fin(c.fuel, 0.0, 1.3, "fuel");
        fin(c.spark_adv_deg, -45.0, 60.0, "spark");
        fin(c.lambda, 0.6, 12.0, "lambda");
    }
    fin(o.p_charge, 4.0e4, 6.5e5, "p_charge");
    fin(o.t_charge, 240.0, 520.0, "t_charge");
    fin(o.blower_pr, 1.0, 3.0, "blower_pr");
    fin(o.turbine_t_ratio, 0.6, 1.0, "t ratio");
    for c in 0..4 {
        assert!(o.turbine_area[c] > 0.0, "{key} {at}: turbine area {}", o.turbine_area[c]);
        fin(o.wastegate_area[c], 0.0, 0.01, "wastegate");
        fin(o.shaft[c], 0.0, 4e4, "shaft");
    }
    // Pa at 1 m: nothing here is louder than ~130 dB
    fin(o.at_intake, -70.0, 70.0, "at_intake");
    fin(o.casing, -30.0, 30.0, "casing");
    fin(o.bov, -60.0, 60.0, "bov");
    fin(o.electric, -2.0, 2.0, "electric");
}

fn each_car(f: impl Fn(&str, &Cfg) + Sync) {
    let fleet = testkit::fleet();
    let keys = fleet.keys();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).min(16) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(key) = keys.get(i) else { break };
                f(key, &Cfg::from_fleet(&fleet, key).unwrap());
            });
        }
    });
}

#[test]
fn nothing_breaks() {
    each_car(|key, cfg| {
        let sr = 48e3;
        let mut c = Car::new(cfg, sr);
        let (idle, red) = (cfg.idle_rpm, cfg.redline_rpm);
        // (rpm, pedal, seconds, gear, cut, coolant)
        let script = [
            (0.0, 0.0, 0.2, 0, false, 10.0),
            (280.0, 0.0, 0.6, 0, false, 10.0),
            (idle, 0.0, 0.8, 0, false, 10.0),
            (idle, 0.0, 0.5, 0, false, 90.0),
            (0.5 * red, 1.0, 0.8, 3, false, 90.0),
            (red, 1.0, 0.8, 3, false, 90.0),
            (red, 1.0, 0.1, 4, true, 90.0),
            (0.8 * red, 1.0, 0.3, 4, false, 90.0),
            (1.2 * red, 1.0, 0.4, 4, false, 90.0),
            (1.2 * red, 0.0, 0.4, 1, false, 90.0),
            (0.6 * red, 0.0, 0.6, -1, false, 90.0),
            (0.6 * red, 1.0, 0.3, 2, false, 90.0),
            (0.0, 1.0, 0.3, 2, false, 90.0),
            (red, 0.3, 0.4, 0, false, 90.0),
        ];
        for (i, (rpm, pedal, t, gear, cut, coolant)) in script.into_iter().enumerate() {
            c.bus.drive.gear = gear;
            c.bus.drive.cut = cut;
            c.bus.drive.coolant_c = coolant;
            for _ in 0..(t * sr) as usize {
                c.step(rpm, pedal);
                sane(key, &format!("leg {i}"), cfg, &c.bus);
            }
        }
    });
}

#[test]
fn rubbish_from_the_neighbours_is_survived() {
    each_car(|key, cfg| {
        let mut c = Car::new(cfg, 24e3);
        let mut rng = v2_base::dsp::Rng::new(5);
        c.hold(0.6 * cfg.redline_rpm, 1.0, 0.2);
        for i in 0..12_000 {
            c.step(0.6 * cfg.redline_rpm, 1.0);
            if i % 7 == 0 {
                let bad = [f32::NAN, f32::INFINITY, -1e9, 0.0, 1e9][(rng.next() % 5) as usize];
                match rng.next() % 6 {
                    0 => c.bus.gas.p_coll[0] = bad,
                    1 => c.bus.gas.air = bad,
                    2 => c.bus.gas.p_plenum = bad,
                    3 => c.bus.gas.t_coll[0] = bad,
                    4 => c.bus.gas.mdot_coll[1] = bad,
                    _ => c.bus.gas.p_down[0] = bad,
                }
                c.ecu.step(&mut c.bus);
                c.boost.step(&mut c.bus);
                let o = &c.bus.boost;
                for x in [o.p_charge, o.t_charge, o.at_intake, o.casing, o.bov, o.shaft[0], c.bus.ecu.throttle] {
                    assert!(x.is_finite(), "{key}: {o:?}");
                }
            }
        }
    });
}

#[test]
fn other_sample_rates_give_the_same_machine() {
    for key in ["rs3", "gdb", "8", "sf25", "deltas4"] {
        let at = |sr: f64| {
            let mut c = car(key, sr);
            let r = 0.8 * c.cfg.redline_rpm;
            c.hold(r, 1.0, 3.0);
            (c.boost_bar(), c.bus.boost.shaft[0] as f64)
        };
        let a = at(48e3);
        for sr in [24e3, 32e3, 96e3] {
            let b = at(sr);
            assert!((a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.03 * a.1.max(100.0), "{key} {sr}: {a:?} {b:?}");
        }
    }
}

#[test]
fn same_drive_same_samples() {
    for key in testkit::CHECK {
        let run = || {
            let mut c = car(key, 48e3);
            let mut h = 0u64;
            for i in 0..60_000 {
                c.step(0.7 * c.cfg.redline_rpm, if i < 40_000 { 1.0 } else { 0.0 });
                let o = &c.bus.boost;
                for x in [o.at_intake, o.casing, o.bov, o.electric, o.p_charge, c.bus.ecu.throttle, c.bus.ecu.cyl[0].spark_adv_deg] {
                    h = h.rotate_left(5) ^ x.to_bits() as u64;
                }
            }
            h
        };
        assert_eq!(run(), run(), "{key}");
    }
}

#[test]
fn no_lines_at_the_control_rate() {
    // slow things are looked at every 8 samples: 6, 12, 18 kHz at 48 kHz.
    // Average over neighbouring bins, compare with the surroundings.
    for key in ["rs3", "gdb", "veyron", "sf25", "8", "merlin", "2jzst", "rx7"] {
        let sr = 48e3;
        let mut c = car(key, sr);
        let r = 0.8 * c.cfg.redline_rpm;
        c.hold(r, 1.0, 3.0);
        let n = 48_000;
        let (mut a, mut b, mut p, mut th) = (vec![], vec![], vec![], vec![]);
        for _ in 0..n {
            c.step(r, 1.0);
            a.push(c.bus.boost.at_intake);
            b.push(c.bus.boost.casing);
            p.push(c.bus.boost.p_charge - 1.5e5);
            th.push(c.bus.boost.wastegate_area[0] * 1e4);
        }
        for (what, x) in [("at_intake", &a), ("casing", &b), ("p_charge", &p), ("wastegate", &th)] {
            for f in [6e3, 12e3, 18e3] {
                let at = line(x, f, sr);
                let mut around: Vec<f64> = (1..=40).flat_map(|k| [f - 7.0 * k as f64, f + 7.0 * k as f64]).map(|g| line(x, g, sr)).collect();
                around.sort_by(f64::total_cmp);
                let floor = around[60];
                // 1e-7 of the signal's own scale counts as nothing
                let scale = x.iter().fold(0.0f32, |m, v| m.max(v.abs())) as f64;
                assert!(at <= 4.0 * floor + 2e-7 * scale, "{key} {what} {f} Hz: {at:e} over {floor:e}");
            }
        }
    }
}
