//! Headers and lobe changes: what the parts are must be heard in the way the
//! books say.

use v2_base::{testkit, Cfg};
use v2_gas::bench::{spl, Bench};

const SR: f64 = 48000.0;

fn cfg(key: &str) -> Cfg {
    Cfg::from_fleet(&testkit::fleet(), key).unwrap()
}

/// Amplitude of the half orders 0.5, 1, ...
fn orders(x: &[f32], rpm: f64, count: usize) -> Vec<f64> {
    let cycle = SR * 120.0 / rpm;
    let n = ((x.len() as f64 / cycle).floor() * cycle) as usize;
    (1..=count)
        .map(|k| {
            let w = 2.0 * std::f64::consts::PI * k as f64 / cycle;
            let (c, s) = x[..n].iter().enumerate().fold((0.0, 0.0), |a, (i, v)| {
                let p = w * i as f64;
                (a.0 + *v as f64 * p.cos(), a.1 + *v as f64 * p.sin())
            });
            c.hypot(s) * 2.0 / n as f64
        })
        .collect()
}

/// (filling, orders of the sum of the tips, their level)
fn full_load(c: &Cfg, rpm: f64) -> (f64, Vec<f64>, f64) {
    let mut b = Bench::new(c, SR);
    b.command(rpm, 1.0);
    b.settle(1.5);
    let r = b.read((40.0 * 120.0 / rpm).max(0.5));
    let (ve, _) = b.filling(&r);
    (ve, orders(&r.tips, rpm, 32), spl(&r.tips))
}

fn db(x: f64) -> f64 {
    20.0 * x.max(1e-12).log10()
}

/// Several cases at once, six threads at most.
fn each<T: Send, R: Send>(cases: Vec<T>, f: impl Fn(T) -> R + Sync) -> Vec<R> {
    let mut out = Vec::new();
    let mut cases = cases.into_iter().peekable();
    while cases.peek().is_some() {
        let batch: Vec<T> = cases.by_ref().take(6).collect();
        std::thread::scope(|s| {
            let h: Vec<_> = batch.into_iter().map(|c| { let f = &f; s.spawn(move || f(c)) }).collect();
            out.extend(h.into_iter().map(|h| h.join().unwrap()));
        });
    }
    out
}

/// `header_unequal_deg` was a voicing choice of the old synthesiser.  It is
/// not a length.
#[test]
fn a_long_bank_only_where_it_was_measured() {
    let fleet = testkit::fleet();
    let mut long = Vec::new();
    for key in fleet.keys() {
        let c = Cfg::from_fleet(&fleet, key).unwrap();
        let b = Bench::new(&c, SR);
        let run = b.gas.sizes.unequal_run;
        assert!(run == 0.0 || c.header_unequal_phys_deg > 0.0 || run == c.bank_offset_m, "{key}: {run} m from nowhere");
        if c.header_unequal_m > 0.0 {
            long.push(key.to_string());
        }
    }
    println!("measured: {long:?}");
    assert!(long.iter().any(|k| k == "gdb"));
}

/// The boxer's rumble is its header.  With even runners it keeps some of it
/// here, because each collector still joins two cylinders that fire 180 and
/// 540 degrees apart; a real equal-length manifold pairs them across the banks,
/// which the layout of the collectors (Rig) does not know.
#[test]
fn an_unequal_boxer_rumbles_and_an_equal_one_does_not() {
    let uneven = |unequal: f64| {
        let v = each(vec![0.4, 0.5, 0.6, 0.7], |x| {
            let mut c = cfg("gdb");
            c.header_unequal_m = unequal;
            c.header_equal = if unequal > 0.0 { -1.0 } else { 1.0 };
            let o = full_load(&c, x * c.redline_rpm).1;
            // orders that an evenly firing four does not have, re those it has
            let off: f64 = o.iter().enumerate().filter(|(i, _)| (i + 1) % 4 != 0).map(|(_, a)| a * a).sum();
            let on: f64 = o.iter().enumerate().filter(|(i, _)| (i + 1) % 4 == 0).map(|(_, a)| a * a).sum();
            10.0 * (off / on).log10()
        });
        v.iter().sum::<f64>() / v.len() as f64
    };
    let (long, even) = (uneven(0.45), uneven(0.0));
    println!("orders off the firing order: {long:.1} dB unequal, {even:.1} dB equal");
    assert!(long > even + 3.0, "{long} {even}");
}

/// A race header at 8500 rpm and a stock one at 8490 are not two kinds of thing.  (They
/// were: 13 cm between the cylinders of a Murcielago, and order 5.5 level with its
/// multiples.)
#[test]
fn equal_enough_goes_by_speed_without_a_step() {
    let spread = |rpm: f64| {
        let mut c = cfg("enzo");
        c.header_equal = -1.0;
        c.header_equality = -1.0;
        // (past 8500 "auto" goes from 3-into-1 pairs to six into one: another thing)
        c.header_layout = "4-2-1".into();
        c.redline_rpm = rpm;
        let s = Bench::new(&c, SR).gas.sizes;
        let (a, b) = s.primary.iter().fold((f64::MAX, 0.0f64), |(a, b), l| (a.min(*l), b.max(*l)));
        b - a
    };
    let all: Vec<(f64, f64)> = (60..=95).map(|r| (r as f64 * 100.0, spread(r as f64 * 100.0))).collect();
    println!("{}", all.iter().step_by(5).map(|(r, s)| format!("{r:.0}: {:.0} mm", 1e3 * s)).collect::<Vec<_>>().join(", "));
    assert!(all.windows(2).all(|w| (w[1].1 - w[0].1).abs() < 0.012), "{all:?}");
    assert!(all[0].1 > 2.0 * all[all.len() - 1].1);
    // what is known goes before the rule
    let c = cfg("5");
    let s = Bench::new(&c, SR).gas.sizes;
    let mean = s.primary.iter().sum::<f64>() / s.primary.len() as f64;
    let most = s.primary.iter().map(|l| (l - mean).abs()).fold(0.0, f64::max);
    println!("LFA: {:.0} mm +-{:.0}", 1e3 * mean, 1e3 * most);
    // (+-40 is what the maker allows; order 7 of a game's recording would do with
    // +-12, a car filmed from outside wants more: see _HEADERS in the presets)
    assert!(most > 0.018 && most < 0.022, "{most}");
}

/// Three and three along a bank, each with its own manifold, meet after ways that
/// differ: that is order 1.5, 4.5 and 7.5.  Without the difference a V12 has none.
#[test]
fn two_manifolds_to_a_bank_are_heard_between_the_notes() {
    let speeds = [0.7, 0.8, 0.9];
    let of = |apart: f64| {
        let r = each(speeds.to_vec(), |x| {
            let mut c = cfg("6");
            c.manifold_offset_m = apart;
            (c.manifold_offset_m, full_load(&c, x * c.redline_rpm).1)
        });
        let mean = |k: usize| r.iter().map(|(_, o)| db(o[k - 1] / o[11])).sum::<f64>() / speeds.len() as f64;
        // orders 4.5, and 5.5, which it has nothing to do with
        (mean(9), mean(11))
    };
    let (even, odd, far) = (of(0.0), of(0.13), of(0.25));
    println!("re order 6: 4.5 {:.0} / {:.0} / {:.0} dB with 0 / 13 / 25 cm; 5.5 {:.0} / {:.0} / {:.0}", even.0, odd.0, far.0, even.1, odd.1, far.1);
    assert!(odd.0 > even.0 + 3.0 && far.0 > odd.0);
    assert!(odd.1 < -12.0, "a growl beside the note");
}

/// Nothing about the headers is needed for a cross-plane V8 to be uneven.
#[test]
fn a_cross_plane_v8_is_uneven_with_equal_banks() {
    for key in ["3", "8", "audiv8"] {
        let mut c = cfg(key);
        c.header_equal = 1.0;
        let mut b = Bench::new(&c, SR);
        assert_eq!(b.gas.sizes.unequal_run, 0.0);
        let rpm = 0.5 * c.redline_rpm;
        b.command(rpm, 1.0);
        b.settle(1.5);
        let r = b.read(1.0);
        let o = orders(&r.tip0, rpm, 16);
        let best = [1, 2, 3, 5, 6, 7].iter().map(|i| o[i - 1]).fold(0.0, f64::max);
        println!("{key}: strongest order below 4 off the firing order {:.1} dB re the 4th", db(best / o[7]));
        assert!(db(best / o[7]) > -6.0, "{key}: {}", db(best / o[7]));
    }
}

/// 4-1, 4-2-1 and log on one engine.  A 4-1 pulls at one speed near the top;
/// pairing the cylinders that fire 360 degrees apart keeps their pulses out of
/// each other's overlap lower down; a log hands every pulse to the neighbours.
#[test]
fn header_layouts_differ_as_they_should() {
    let speeds = [0.35, 0.45, 0.55, 0.65, 0.75, 0.85, 0.95];
    let mut line = Vec::new();
    for layout in ["4-1", "4-2-1", "log"] {
        let r = each(speeds.to_vec(), |x| {
            let mut c = cfg("ep3");
            c.header_layout = layout.into();
            full_load(&c, x * c.redline_rpm)
        });
        println!("{layout:6} VE {} | dB {}", r.iter().map(|r| format!("{:.3}", r.0)).collect::<Vec<_>>().join(" "), r.iter().map(|r| format!("{:.1}", r.2)).collect::<Vec<_>>().join(" "));
        line.push(r);
    }
    let mean = |i: usize, a: usize, b: usize| line[i][a..b].iter().map(|r| r.0).sum::<f64>() / (b - a) as f64;
    // the log fills worst at speed
    assert!(mean(2, 3, 7) < mean(0, 3, 7) && mean(2, 3, 7) < mean(1, 3, 7), "log {} 4-1 {} 4-2-1 {}", mean(2, 3, 7), mean(0, 3, 7), mean(1, 3, 7));
    // and each has its own note: the firing order's multiples move
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        let d: f64 = (0..speeds.len())
            .map(|k| [4, 8, 12, 16, 20].iter().map(|o| (db(line[a][k].1[o - 1]) - db(line[b][k].1[o - 1])).abs()).sum::<f64>() / 5.0)
            .sum::<f64>()
            / speeds.len() as f64;
        println!("layouts {a} and {b}: orders 2-10 differ by {d:.1} dB on average");
        assert!(d > 1.0, "{a} {b}: {d} dB");
    }
}

/// From the word of the ecu to the last cylinder: whole lobes only, in the
/// firing order, within two turns of the cams.
#[test]
fn the_lobes_change_cylinder_by_cylinder() {
    for key in ["ek9", "nsx", "rs3"] {
        let mut b = Bench::car(key, SR);
        let c = b.cfg.clone();
        let rpm = c.switch_rpm();
        let (ex, _) = c.switched_sides();
        b.command(rpm, 1.0);
        b.bus.ecu.high_cam = 0.0;
        b.settle(1.0);
        let n = b.rig.n;
        let cycle = SR * 120.0 / rpm;
        // open time of each cylinder's exhaust valve, cycle by cycle
        let (mut open, mut done) = (vec![0usize; n], vec![Vec::new(); n]);
        assert!(ex);
        for i in 0..(12.0 * cycle) as usize {
            // the ecu's own glide: 18 ms
            if i as f64 > 4.0 * cycle {
                let t = (i as f64 - 4.0 * cycle) / SR;
                b.bus.ecu.high_cam = (1.0 - (-t / 0.018).exp()) as f32;
            }
            b.tick();
            for k in 0..n {
                if b.bus.gas.cyl[k].lift_ex > 0.02 {
                    open[k] += 1;
                } else if open[k] > 0 {
                    done[k].push((i as f64 / cycle - 4.0, open[k] as f64 / cycle * 720.0));
                    open[k] = 0;
                }
            }
        }
        let mut changed = Vec::new();
        for d in &done {
            let d = &d[1..]; // the first may have been cut
            let (lo, hi) = (d[0].1, d[d.len() - 1].1);
            assert!(hi > lo + 15.0, "{key}: {lo} {hi}");
            for (at, w) in d {
                assert!((w - lo).abs() < 2.0 || (w - hi).abs() < 2.0, "{key}: {w} deg open, between {lo} and {hi}, at cycle {at}");
            }
            changed.push(d.iter().find(|d| (d.1 - hi).abs() < 2.0).unwrap().0);
        }
        let (first, last) = changed.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
        println!("{key}: cylinders on the big lobe {first:.2} .. {last:.2} cam turns after the ecu's word");
        assert!(last - first < 1.0 && last - first > 0.3, "{key}: not in the firing order");
        // the pins' oil, up to a turn until the valves are shut, and the
        // valve's own opening until it can be seen to have changed
        assert!(last < 3.2, "{key}: {last}");
    }
}
