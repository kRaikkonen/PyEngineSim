//! What must hold while things change: starting, stopping, stepping, burning
//! in the wrong place -- and what must never be heard.

use v2_base::MAX_CYL;
use v2_gas::bench::{spl, Bench};

const SR: f64 = 48000.0;

fn tips(b: &Bench) -> f32 {
    b.bus.gas.tip.iter().sum()
}
fn record(b: &mut Bench, seconds: f64) -> Vec<f32> {
    (0..(seconds * b.sr) as usize)
        .map(|_| {
            b.tick();
            tips(b)
        })
        .collect()
}
/// rms of each 5 ms
fn windows(x: &[f32]) -> Vec<f64> {
    x.chunks(240).map(|c| (c.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / c.len() as f64).sqrt()).collect()
}
fn quantile(x: &[f64], q: f64) -> f64 {
    let mut v = x.to_vec();
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q) as usize]
}

#[test]
fn same_input_same_sound() {
    for key in ["aven", "rx7"] {
        let run = |plain: bool| {
            let mut b = Bench::car(key, SR);
            if plain {
                b.gas.plain();
            }
            b.command(4000.0, 0.7);
            record(&mut b, 0.4).iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        };
        let a = run(false);
        assert_eq!(a, run(false), "{key}: two runs differ");
        assert_eq!(a, run(true), "{key}: the wide build differs from the plain one");
    }
}

/// Standstill, starter, firing, idle; then ignition off, run down, silence.
#[test]
fn starts_and_stops() {
    for key in ["a3", "3", "merlin", "rx7", "7", "lfax"] {
        let mut b = Bench::car(key, SR);
        let still = record(&mut b, 0.3);
        assert!(spl(&still) < 15.0, "{key}: {} dB at standstill", spl(&still));
        let idle = b.cfg.idle_rpm;
        let ramp = |b: &mut Bench, from: f64, to: f64, t: f64| {
            let n = (t * SR) as usize;
            let mut x = Vec::with_capacity(n);
            for i in 0..n {
                if i % 64 == 0 {
                    b.command(from + (to - from) * i as f64 / n as f64, 0.05);
                }
                b.tick();
                x.push(tips(b));
            }
            x
        };
        ramp(&mut b, 0.0, 250.0, 0.2);
        // cranking without fuel, then with
        for c in &mut b.bus.ecu.cyl {
            c.fuel = 0.0;
        }
        let motored = b.read(0.8);
        assert!(motored.mean_imep() < 0.3e5, "{key}: motored imep {}", motored.mean_imep());
        ramp(&mut b, 250.0, idle, 0.4);
        b.command(idle, 0.05);
        b.settle(1.0);
        let fired = b.read(1.0);
        assert!(fired.mean_imep() > 0.6e5, "{key}: does not fire, imep {}", fired.mean_imep());
        assert!(spl(&fired.tips) > 55.0, "{key}: idle {} dB", spl(&fired.tips));

        b.bus.drive.ignition = false;
        ramp(&mut b, idle, 0.0, 0.8);
        b.command(0.0, 0.0);
        b.settle(8.0);
        let t = std::time::Instant::now();
        let after = record(&mut b, 0.5);
        let cost = t.elapsed().as_secs_f64() / 0.5;
        println!("{key:7} idle {:5.1} dB, silence {:6.1} dB, intake {:6.1} dB, cost at rest {:.0} %", spl(&fired.tips), spl(&after), spl(&[b.bus.gas.intake]), 100.0 * cost);
        assert!(spl(&after) < 15.0, "{key}: {} dB after the engine stopped", spl(&after));
        assert!(after.iter().all(|v| v.is_finite()));
        // no numbers too small for the processor to like
        assert!(cost < 1.0, "{key}: standstill costs {cost} of real time");
    }
}

/// Fuel without spark goes off in the hot pipe, irregularly; with a clean cut,
/// or in a cold pipe, it does not.
#[test]
fn unburnt_fuel_bangs() {
    std::thread::scope(|s| {
        for key in ["aven", "2jzst", "lfax"] {
            s.spawn(move || bangs(key));
        }
    });
}
fn bangs(key: &str) {
    let cut = |spark: bool, fuel: f32, hot: bool| {
        let mut b = Bench::car(key, SR);
        let red = b.cfg.redline_rpm;
        b.command(0.7 * red, 1.0);
        // Twelve seconds of full load: the skin is at 900 K.  (After six it is at 820,
        // where a lucky first bang decides over two or thirty of them.)
        b.settle(if hot { 12.0 } else { 0.05 });
        b.command(0.55 * red, 0.15);
        for (i, c) in b.bus.ecu.cyl.iter_mut().enumerate() {
            // Some cylinders bring the fuel, all bring air.  (Into a cold pipe all
            // bring both, twice as much to light: one in two would make the pulses
            // alternate, which an even engine's pipe passes on: 1.6 dB, no fire.)
            c.spark = spark;
            c.fuel = if i % 2 == 0 || !hot { fuel } else { 0.0 };
        }
        b.settle(0.3);
        // fuel that vanishes between two samples has lit
        let (mut out, mut lit) = (Vec::new(), Vec::new());
        let mut before = b.gas.exhaust.unburnt();
        for i in 0..(4.0 * SR) as usize {
            b.tick();
            out.push(tips(&b));
            let now = b.gas.exhaust.unburnt();
            if before - now > 15.0 {
                lit.push(i as f64 / SR * 1e3);
            }
            before = now;
        }
        (windows(&out), lit)
    };
    let (bang, lit) = cut(false, 1.0, true);
    let (clean, none) = cut(true, 0.0, true);
    let (cold, few) = cut(false, 1.0, false);
    // a cold system has other resonances: it is its own yardstick
    let (still, _) = cut(true, 0.0, false);
    let over = 20.0 * (quantile(&bang, 1.0) / quantile(&clean, 1.0)).log10();
    let gaps: Vec<f64> = lit.windows(2).map(|w| w[1] - w[0]).collect();
    let mean = gaps.iter().sum::<f64>() / gaps.len().max(1) as f64;
    let spread = (gaps.iter().map(|g| (g - mean).powi(2)).sum::<f64>() / gaps.len().max(1) as f64).sqrt() / mean;
    println!(
        "{key:6} loudest 5 ms: bang over clean {over:.1} dB, in a cold pipe {:.1} dB; {} fires in 4 s ({} cold), gaps {:.0} ms +- {:.0} %",
        20.0 * (quantile(&cold, 1.0) / quantile(&still, 1.0)).log10(),
        lit.len(),
        few.len(),
        mean,
        100.0 * spread
    );
    assert!(over > 3.0, "{key}: burning in the pipe is not heard ({over} dB)");
    assert!(lit.len() >= 20 && spread > 0.4, "{key}: {} fires, gaps +- {spread}", lit.len());
    // (what full load left unburnt may still light, for half a second)
    assert!(none.iter().all(|ms| *ms < 200.0), "{key}: something burns without fuel");
    assert!(10 * few.len() < lit.len(), "{key}: {} fires in a cold pipe", few.len());
    assert!(quantile(&cold, 1.0) < 1.15 * quantile(&still, 1.0), "{key}: fuel lights in a cold pipe");
}

/// Energy above 9 kHz (a click has it, a pulse in a duct does not), per 5 ms.
fn hiss(x: &[f32]) -> Vec<f64> {
    let mut h = [0.0f64; 4];
    let y: Vec<f32> = x
        .iter()
        .map(|v| {
            // four differences in a row
            let mut d = *v as f64;
            for s in &mut h {
                let n = d - *s;
                *s = d;
                d = n;
            }
            d as f32
        })
        .collect();
    windows(&y[8..])
}

/// Steps of every command, in the middle of running: no click.
#[test]
fn steps_do_not_click() {
    type Step = fn(&mut Bench);
    let steps: [(&str, Step); 7] = [
        ("lift", |b| b.command(b.bus.drive.rpm as f64, 0.0)),
        ("cut", |b| b.bus.ecu.cyl.iter_mut().for_each(|c| c.fuel = 0.0)),
        ("flap", |b| b.bus.ecu.exhaust_valve = 0.0),
        ("cams", |b| {
            b.bus.ecu.high_cam = 1.0 - b.bus.ecu.high_cam;
            b.bus.ecu.vvt = 1.0 - b.bus.ecu.vvt;
        }),
        ("gate", |b| {
            b.bus.boost.wastegate_area = [4e-4; 4];
            b.bus.boost.wastegate_external = true;
        }),
        ("blower", |b| b.bus.boost.blower_pr += 0.3),
        ("speed", |b| b.command(0.7 * b.bus.drive.rpm as f64, 1.0)),
    ];
    for key in ["aven", "2jzst", "audiv8", "8", "lfax"] {
        for (name, step) in steps {
            let mut b = Bench::car(key, SR);
            // nothing ever blows into a naturally aspirated car
            if name == "blower" && b.cfg.induction == "na" {
                continue;
            }
            b.command(0.6 * b.cfg.redline_rpm, 1.0);
            b.settle(1.0);
            let mut x = record(&mut b, 0.4);
            step(&mut b);
            let n = x.len();
            x.extend(record(&mut b, 0.8));
            let w = hiss(&x);
            let k = n / 240;
            // the change itself, against the louder of before and after
            let normal = w[..k - 1].iter().chain(&w[k + 60..]).cloned().fold(0.0, f64::max);
            let at = w[k - 1..k + 12].iter().cloned().fold(0.0, f64::max);
            let over = 20.0 * (at / normal.max(1e-12)).log10();
            assert!(over < 6.0, "{key}, {name}: {over:.1} dB of click");
        }
    }
}

/// Nothing may sound at the rate the slow quantities are updated.
#[test]
fn no_control_rate_lines() {
    for (key, rpm) in [("aven", 3137.0), ("a3", 2417.0), ("sf25", 9011.0), ("330i", 5171.0)] {
        for pedal in [1.0, 0.1] {
            let mut b = Bench::car(key, SR);
            b.command(rpm, pedal);
            b.settle(2.0);
            let r = b.read(2.8);
            for (what, x) in [("tips", &r.tips), ("intake", &r.intake)] {
                let n = 1 << 17;
                let w = |i: usize| {
                    let a = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
                    0.42 - 0.5 * a.cos() + 0.08 * (2.0 * a).cos()
                };
                let level = |f: f64| {
                    let (mut c, mut s) = (0.0, 0.0);
                    let (dc, ds) = ((2.0 * std::f64::consts::PI * f / SR).cos(), (2.0 * std::f64::consts::PI * f / SR).sin());
                    let (mut pc, mut ps) = (1.0, 0.0);
                    for i in 0..n {
                        let v = x[i] as f64 * w(i);
                        c += v * pc;
                        s += v * ps;
                        (pc, ps) = (pc * dc - ps * ds, pc * ds + ps * dc);
                    }
                    20.0 * (c.hypot(s) / n as f64 * 2.0 / 0.42).max(1e-12).log10() + 94.0
                };
                for rate in [375.0, 750.0, 1125.0, 1500.0, 3000.0, 6000.0, 12000.0] {
                    // stay off the engine's own half orders
                    let half = rpm / 120.0;
                    let off = (rate / half - (rate / half).round()).abs() * half;
                    if off < 4.0 {
                        continue;
                    }
                    let line = level(rate);
                    // bins at the same distance from the orders, either side
                    let mut near: Vec<f64> = [-3.0, -2.2, -1.5, 1.5, 2.2, 3.0].iter().map(|d| level(rate + d)).collect();
                    near.sort_by(f64::total_cmp);
                    let over = line - near[4];
                    assert!(over < 12.0 || line < 0.0, "{key} {what} {rpm} rpm pedal {pedal}: line at {rate} Hz, {over:.1} dB over its surroundings ({line:.1} dB)");
                }
            }
        }
    }
}

/// The physics does not depend on the sample rate.
#[test]
fn sample_rates_agree() {
    for key in ["aven", "a3", "7"] {
        let at = |sr: f64| {
            let mut b = Bench::car(key, sr);
            b.command(0.6 * b.cfg.redline_rpm, 1.0);
            b.settle(1.5);
            let r = b.read(0.6);
            (r.mean_imep() / 1e5, spl(&r.tips))
        };
        let base = at(48000.0);
        for sr in [44100.0, 96000.0] {
            let x = at(sr);
            println!("{key} {sr}: imep {:.2} / {:.2} bar, tips {:.1} / {:.1} dB", x.0, base.0, x.1, base.1);
            assert!((x.0 / base.0 - 1.0).abs() < 0.04 && (x.1 - base.1).abs() < 2.0, "{key} at {sr}: {x:?} vs {base:?}");
        }
    }
}

/// Nonsense from outside must not reach the ducts.
#[test]
fn survives_bad_neighbours() {
    let mut b = Bench::car("2jzst", SR);
    b.command(5000.0, 1.0);
    b.settle(0.2);
    b.bus.boost.turbine_area = [f32::INFINITY; 4];
    b.bus.ecu.throttle = 7.0;
    b.settle(0.2);
    b.bus.boost.turbine_area = [0.0; 4];
    b.bus.boost.wastegate_area = [0.0; 4];
    b.bus.boost.p_charge = 0.0;
    for c in &mut b.bus.ecu.cyl[..MAX_CYL] {
        c.lambda = 0.0;
        c.spark_adv_deg = 200.0;
    }
    b.settle(0.5);
    let mut x = record(&mut b, 0.2);
    b.command(9000.0, 1.0);
    x.extend(record(&mut b, 0.3));
    assert!(x.iter().all(|v| v.is_finite() && v.abs() < 5e3));
}
