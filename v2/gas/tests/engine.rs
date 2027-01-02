//! Is it an engine?  Breathing, temperatures, work, levels, and the orders
//! that tell one layout from another.

use v2_base::{testkit, Cfg, P_ATM};
use v2_gas::bench::{spl, Bench, Reading};

const SR: f64 = 48000.0;

/// A steady point: 40 cycles, with the crank angle of every sample.
struct Point {
    b: Bench,
    r: Reading,
    ve: f64,
    xr: f64,
}

fn point(key: &str, rpm: f64, pedal: f64) -> Point {
    let mut b = Bench::car(key, SR);
    b.command(rpm, pedal);
    b.settle(2.0);
    let r = b.read((40.0 * 120.0 / rpm).max(0.5));
    let (ve, xr) = b.filling(&r);
    Point { b, r, ve, xr }
}

/// Amplitude of the half orders 0.5, 1, ... of a steady recording.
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
/// Share of the tonal energy in multiples of an order.
fn share(o: &[f64], base: f64) -> f64 {
    let k = (2.0 * base) as usize;
    let on: f64 = o.iter().enumerate().filter(|(i, _)| (i + 1) % k == 0).map(|(_, a)| a * a).sum();
    on / o.iter().map(|a| a * a).sum::<f64>()
}

#[test]
fn full_load_is_an_engine() {
    for (key, turbo) in [("aven", false), ("330i", false), ("3", false), ("gt3", false), ("viper", false), ("4", false), ("a3", true), ("rs3", true), ("2", true), ("gdb", true)] {
        let mut torque = Vec::new();
        for x in [0.35, 0.55, 0.75, 0.95] {
            let red = Bench::car(key, SR).cfg.redline_rpm;
            let p = point(key, x * red, 1.0);
            let bar = p.r.mean_imep() / 1e5;
            println!(
                "{key:6} {:5.0} rpm: VE {:.2} residual {:.3} imep {bar:.1} bar COV {:.1} % peak {:.0} bar, port {:.2} bar, out of the valve {:.0} K, at the collector {:.0} K, tips {:.1} dB",
                x * red, p.ve, p.xr, 100.0 * p.r.cov(), p.r.gross_peak_p / 1e5, p.r.port_peak / 1e5, p.r.t_port, p.b.bus.gas.t_coll[0], spl(&p.r.tips)
            );
            assert!((0.68..1.2).contains(&p.ve), "{key}: VE {}", p.ve);
            assert!(if turbo { (12.0..32.0).contains(&bar) } else { (9.5..17.5).contains(&bar) }, "{key}: imep {bar} bar");
            assert!(p.r.cov() < 0.05, "{key}: COV {}", p.r.cov());
            assert!((950.0..1650.0).contains(&p.r.t_port), "{key}: {} K", p.r.t_port);
            // turbines of petrol engines are built for up to 1050 C
            assert!((650.0..1300.0).contains(&p.b.bus.gas.t_coll[0]), "{key}: collector {} K", p.b.bus.gas.t_coll[0]);
            // (blow-down right at the valve of a WRX, 1 bar of boost: 4.8 bar)
            assert!(p.r.port_peak < if turbo { 5.0 } else { 2.0 } * P_ATM, "{key}: port peak {}", p.r.port_peak);
            assert!((45e5..230e5).contains(&p.r.gross_peak_p), "{key}: peak {}", p.r.gross_peak_p);
            torque.push(bar);
        }
        let (lo, hi) = (torque.iter().cloned().fold(f64::MAX, f64::min), torque.iter().cloned().fold(0.0, f64::max));
        assert!(hi / lo < 1.7, "{key}: torque curve {torque:?}");
    }
}

/// Intake mouth + fuel = exhaust ports, over whole cycles.
#[test]
fn mass_goes_through() {
    for key in ["330i", "4", "lfax", "7"] {
        let red = Bench::car(key, SR).cfg.redline_rpm;
        let mut p = point(key, 0.6 * red, 1.0);
        let n = (60.0 * 120.0 / (0.6 * red) * SR) as usize;
        let (mut air, mut gas) = (0.0, 0.0);
        for _ in 0..n {
            p.b.tick();
            let g = &p.b.bus.gas;
            air += g.air as f64 / n as f64;
            gas += g.cyl[..p.b.rig.n].iter().map(|c| c.mdot_ex as f64).sum::<f64>() / n as f64;
        }
        let want = air * (1.0 + 1.0 / (14.7 * 0.9));
        println!("{key}: {air:.4} kg/s of air in, {gas:.4} of gas out, {want:.4} expected");
        // the rings take up to 1 %, fuel follows the trapped air
        assert!((gas / want - 1.0).abs() < 0.03, "{key}: {gas} vs {want}");
    }
}

#[test]
fn idle_runs_and_is_uneven() {
    for key in ["a3", "330i", "3", "gt3", "rs3", "8", "viper", "2jzst"] {
        let idle = Bench::car(key, SR).cfg.idle_rpm;
        let p = point(key, idle, 0.0);
        println!(
            "{key:6} idle: imep {:.2} bar COV {:.0} % residual {:.2} plenum {:.2} bar tips {:.1} dB",
            p.r.mean_imep() / 1e5, 100.0 * p.r.cov(), p.xr, p.r.plenum / 1e5, spl(&p.r.tips)
        );
        assert!((0.4e5..5.0e5).contains(&p.r.mean_imep()), "{key}: imep {}", p.r.mean_imep());
        assert!((0.02..0.45).contains(&p.r.cov()), "{key}: COV {}", p.r.cov());
        let full = point(key, 0.5 * p.b.cfg.redline_rpm, 1.0);
        assert!(spl(&full.r.tips) > spl(&p.r.tips) + 3.0, "{key}: idle as loud as full load");
        assert!(p.r.cov() > 1.5 * full.r.cov(), "{key}: idle runs as evenly as full load");
    }
}

/// Which orders come out is the layout's signature.
#[test]
fn layouts_have_their_orders() {
    // (car, base order, least share of its multiples in the sum of the tips: at 0.45,
    // 0.65 and 0.85 of redline, and the mean over eleven speeds).  One speed alone is
    // something of a lottery: a tail pipe's own note picks now one order and now the
    // next, 50 Hz further on.  The BMW's does, at 850 Hz: near redline orders 8 and 8.5
    // stand there, 7 dB under a third order that its full-size silencer leaves at
    // 78 dB.  Hence its 0.60 at the top (0.90 until the silencer had its real size; the
    // orders in between are 8 dB quieter since).
    let cars = [
        ("a3", 2.0, [0.90; 3], 0.94),
        ("330i", 3.0, [0.90, 0.90, 0.60], 0.87),
        ("2jzst", 3.0, [0.75; 3], 0.97),
        ("aven", 3.0, [0.75; 3], 0.84),
        ("lfax", 2.5, [0.85; 3], 0.95),
        ("4", 2.0, [0.85; 3], 0.96),
        ("7", 2.5, [0.85; 3], 0.90),
        ("rs3", 2.5, [0.65; 3], 0.91),
        ("rx7", 2.0, [0.75; 3], 0.95),
    ];
    std::thread::scope(|s| {
        for (key, base, each, least) in cars {
            s.spawn(move || {
                let red = Bench::car(key, SR).cfg.redline_rpm;
                let all: Vec<f64> = (0..11)
                    .map(|i| {
                        let rpm = (0.40 + 0.05 * i as f64) * red;
                        share(&orders(&point(key, rpm, 1.0).r.tips, rpm, 40), base)
                    })
                    .collect();
                let mean = all.iter().sum::<f64>() / 11.0;
                println!("{key:6} multiples of {base}: {mean:.3} of the tone; {all:.2?}");
                assert!(mean > least, "{key}: only {mean:.3} in multiples of {base}");
                assert!(all.iter().all(|s| *s > 0.5), "{key}: another order leads: {all:.2?}");
                assert!((0..3).all(|k| all[1 + 4 * k] > each[k]), "{key}: {all:.2?} in multiples of {base}");
            });
        }
    });
    // ... and one tail pipe of a cross-plane V8 is all half orders, as is a
    // boxer four with an unequal header
    for (key, base, most) in [("3", 2.0, 0.60), ("8", 2.0, 0.65), ("audiv8", 2.0, 0.70), ("gdb", 2.0, 0.85)] {
        let mut sum = 0.0;
        for x in [0.4, 0.55, 0.7, 0.85] {
            let rpm = x * Bench::car(key, SR).cfg.redline_rpm;
            let p = point(key, rpm, 1.0);
            let s = share(&orders(&p.r.tip0, rpm, 40), base);
            println!("{key:6} {rpm:5.0}: {:.0} % of one pipe's tone in multiples of {base}", 100.0 * s);
            sum += 0.25 * s;
        }
        assert!(sum < most, "{key}: {sum} in multiples of {base}: where is the burble?");
    }
}

/// The note stands well clear of the noise, and the level falls off towards
/// high frequency.
#[test]
fn note_over_noise() {
    let fleet = testkit::fleet();
    for key in testkit::CHECK {
        let red = Cfg::from_fleet(&fleet, key).unwrap().redline_rpm;
        for x in [0.4, 0.8] {
            let rpm = x * red;
            let p = point(key, rpm, 1.0);
            // cycle to cycle difference: what does not repeat
            let period = SR * 120.0 / rpm * if key == "rx7" { 1.5 } else { 1.0 };
            let t = &p.r.tips;
            let (mut same, mut diff) = (0.0, 0.0);
            let mean = t.iter().map(|v| *v as f64).sum::<f64>() / t.len() as f64;
            for i in 0..t.len() - period as usize - 2 {
                let at = i as f64 + period;
                let (k, f) = (at as usize, at.fract());
                let next = t[k] as f64 * (1.0 - f) + t[k + 1] as f64 * f;
                same += (t[i] as f64 - mean).powi(2);
                diff += (t[i] as f64 - next).powi(2);
            }
            let clear = 10.0 * (2.0 * same / diff).log10();
            let rush = spl(t) - clear - 10.0 * (1.0 + 10f64.powf(-clear / 10.0)).log10();
            println!("{key:6} {rpm:5.0}: note {clear:.1} dB over what does not repeat, {:.1} dB, the rest {rush:.1}", spl(t));
            // where 12 or 16 cylinders cancel each other's note in one pipe,
            // the burn's scatter from cycle to cycle, which does not cancel,
            // stands closer to it
            // OPEN: the W16 (four turbos, short manifolds) is weak here,
            // 5 dB at 2600 and 2 at 5200 rpm; it had over 7 on long runners.
            // And where the silencers swallow the note down to what a quiet road car
            // has, the rush of the gas in them comes near it.  The packed silencer of
            // Obata and Hirata (`exhaust_stand.rs`), scaled by its section and the sixth
            // power of the Mach number, has 77 dB(A) of it at 1 m behind a 54 mm pipe at
            // Mach 0.17 and 81 at 0.2, which is an A3 or a Golf R near rated power.
            // (Films from a dynamometer cannot settle it: what lies between their lines
            // is mostly the echo of the room.)
            let quiet = x > 0.5 && spl(t) < 92.0;
            let least = if p.b.rig.n >= 16 { 2.0 } else if p.b.rig.stubs { 4.0 } else if quiet { 0.0 } else { 7.0 };
            assert!(clear > least, "{key} at {rpm}: {clear} dB");
            assert!(!quiet || rush < 87.0, "{key} at {rpm}: {rush:.1} dB of hiss");
        }
    }
}

/// What shakes the walls has no mean in it.
#[test]
fn wall_pressures_are_acoustic() {
    for key in ["rs3", "aven", "sf25"] {
        let red = Bench::car(key, SR).cfg.redline_rpm;
        let mut p = point(key, 0.6 * red, 1.0);
        let (mut m, mut q) = ([0.0; 4], [0.0; 4]);
        let n = 48000;
        for _ in 0..n {
            p.b.tick();
            let g = &p.b.bus.gas;
            for (i, v) in [g.ac_header[0], g.ac_pipe[0], g.ac_silencer, g.ac_plenum].iter().enumerate() {
                m[i] += *v as f64 / n as f64;
                q[i] += (*v as f64).powi(2) / n as f64;
            }
        }
        let rms: Vec<f64> = q.iter().map(|q| q.sqrt()).collect();
        println!("{key}: header {:.0} Pa, pipe {:.0} Pa, silencer {:.0} Pa, plenum {:.0} Pa rms", rms[0], rms[1], rms[2], rms[3]);
        for i in 0..4 {
            assert!(m[i].abs() < 0.05 * rms[i] + 1.0, "{key}: mean {} in signal {i} of rms {}", m[i], rms[i]);
        }
        assert!((2e3..1.5e5).contains(&rms[0]), "{key}: header {}", rms[0]);
    }
}
