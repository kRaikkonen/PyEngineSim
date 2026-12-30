//! The assembled voice, whatever state the other crates are in: with their
//! sources silent these tests still check the glue, and synthetic sources
//! check the listener.

use std::f64::consts::PI;
use v2_base::{testkit, Bus, Cfg, Drive, Rig};
use v2_voice::listener::Listener;
use v2_voice::{View, Voice, VIEWS};

const SR: f64 = 48_000.0;

/// Runs `f` for every car, on all cores.
fn fleet(f: impl Fn(&str, &Cfg) + Sync) {
    let all = testkit::fleet();
    let keys = all.keys();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| {
              let _quiet = v2_voice::NoDenormals::new();
              loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(k) = keys.get(i) else { break };
                f(k, &Cfg::from_fleet(&all, k).unwrap());
              }
            });
        }
    });
}

/// Every source at once, at levels a hard-driven engine has.
fn noise(b: &mut Bus, r: &mut v2_base::dsp::Rng) {
    for t in b.gas.tip.iter_mut() {
        *t = 40.0 * r.white();
    }
    b.gas.intake = 20.0 * r.white();
    b.gas.screamer = 20.0 * r.white();
    b.gas.ac_plenum = 3000.0 * r.white();
    b.boost.at_intake = 5.0 * r.white();
    b.boost.casing = 2.0 * r.white();
    b.boost.bov = 20.0 * r.white();
    b.metal.block = 10.0 * r.white();
    b.metal.header_shell = 5.0 * r.white();
    b.metal.pipe_shell = 5.0 * r.white();
    b.metal.intake_shell = 3.0 * r.white();
    b.metal.gearbox = 3.0 * r.white();
    b.metal.mount = [300.0 * r.white(), 300.0 * r.white()];
    b.metal.strut = 200.0 * r.white();
    b.metal.hanger = 50.0 * r.white();
}

#[test]
fn every_listener_is_finite_and_sane() {
    fleet(|key, c| {
        let rig = Rig::new(c);
        for sr in [48_000.0, 24_000.0, 96_000.0] {
            if sr != 48_000.0 && !testkit::CHECK.contains(&key) {
                continue;
            }
            let mut l = Listener::new(c, &rig, sr);
            let mut r = v2_base::dsp::Rng::new(7);
            let mut b = Bus::default();
            for v in VIEWS {
                l.set_view(v);
                let n = (0.3 * sr) as usize;
                let (mut e, mut top) = (0.0f64, 0.0f32);
                for i in 0..n {
                    noise(&mut b, &mut r);
                    let y = l.step(&b);
                    assert!(y[0].is_finite() && y[1].is_finite(), "{key} {v:?}");
                    top = top.max(y[0].abs()).max(y[1].abs());
                    if i > n / 2 {
                        e += (y[0] as f64).powi(2);
                    }
                }
                let db = 10.0 * (e / (n / 2) as f64).log10() + 94.0;
                assert!((70.0..150.0).contains(&db), "{key} {v:?} sr {sr}: {db:.0} dB");
                assert!(top < 2000.0, "{key} {v:?}: {top} Pa");
                // and it dies away when the sources stop
                let quiet = Bus::default();
                for _ in 0..(1.5 * sr) as usize {
                    l.step(&quiet);
                }
                let rest = (0..200).map(|_| l.step(&quiet)[0].abs()).fold(0.0, f32::max);
                assert!(rest < 1e-3 * top, "{key} {v:?}: still {rest} of {top}");
            }
        }
    });
}

#[test]
fn every_car_survives_every_drive() {
    fleet(|key, c| {
        let mut v = Voice::uncalibrated(c, SR);
        let top = c.redline_rpm as f32;
        let mut buf = vec![0.0f32; 2 * 512];
        let points = [
            (0.0, 0.0, 0, false),
            (0.27 * c.idle_rpm as f32, 0.0, 0, false),
            (c.idle_rpm as f32, 0.0, 0, false),
            (0.4 * top, 1.0, 2, false),
            (0.4 * top, 0.0, 2, false),
            (top, 1.0, 3, false),
            (top, 0.0, 4, true),
            (1.2 * top, 1.0, 1, false),
            (0.6 * top, 0.5, -1, false),
            (0.0, 1.0, 1, false),
        ];
        for (rpm, pedal, gear, cut) in points {
            for view in VIEWS {
                v.set_view(view);
                for _ in 0..3 {
                    v.set_drive(Drive { rpm, pedal, gear, cut, speed: rpm * 0.004, ..Drive::default() });
                    v.render(&mut buf);
                    assert!(buf.iter().all(|x| x.is_finite() && x.abs() <= 1.0), "{key} at {rpm} {pedal}");
                }
            }
        }
        // nonsense from the caller is ignored, not passed on
        v.set_drive(Drive { rpm: f32::NAN, pedal: f32::INFINITY, speed: -5.0, clutch: f32::NAN, ..Drive::default() });
        v.render(&mut buf);
        assert!(buf.iter().all(|x| x.is_finite()));
        assert_eq!(v.faults(), 0, "{key}: a module produced a non-finite number");
    });
}

#[test]
fn same_car_same_drive_same_sound() {
    let c = Cfg::from_fleet(&testkit::fleet(), "aven").unwrap();
    let play = || {
        let mut v = Voice::new(&c, SR);
        let mut all = Vec::new();
        let mut buf = vec![0.0f32; 2 * 512];
        for i in 0..40 {
            v.set_drive(Drive { rpm: 1000.0 + 120.0 * i as f32, pedal: (i % 10) as f32 / 10.0, gear: 2, speed: 10.0, ..Drive::default() });
            v.render(&mut buf);
            all.extend(buf.iter().map(|x| x.to_bits()));
        }
        all
    };
    assert!(play() == play());
}

#[test]
fn parts_add_up_to_the_whole() {
    let c = Cfg::from_fleet(&testkit::fleet(), "rs3").unwrap();
    let mut v = Voice::uncalibrated(&c, SR);
    v.set_drive(Drive { rpm: 3000.0, pedal: 0.6, gear: 3, speed: 20.0, ..Drive::default() });
    for _ in 0..48_000 {
        let y = v.step();
        let s: f32 = v.parts().iter().map(|p| p[0]).sum();
        if y[0].abs() < 0.8 {
            assert!((s - y[0]).abs() < 1e-5, "{s} vs {}", y[0]);
        }
    }
}

/// Energy of `x` at `f` Hz re the whole, dB.
fn line(x: &[f64], f: f64, sr: f64) -> f64 {
    let n = x.len() as f64;
    let (mut a, mut b, mut e, mut w2) = (0.0, 0.0, 0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        let w = 0.5 - 0.5 * (2.0 * PI * i as f64 / n).cos();
        let p = 2.0 * PI * f * i as f64 / sr;
        a += w * v * p.cos();
        b += w * v * p.sin();
        e += w * w * v * v;
        w2 += w * w;
    }
    10.0 * (2.0 * (a * a + b * b) / (e * w2).max(1e-30)).log10()
}

/// A steady tone locked to the crank, through the tracked drive, the listener
/// and the output stage, while the caller keeps talking at his own rate: no
/// line may appear at that rate or beside the tone.
#[test]
fn the_callers_rate_is_not_heard() {
    use v2_voice::crank::Crank;
    use v2_voice::track::Track;
    let c = Cfg::from_fleet(&testkit::fleet(), "aven").unwrap();
    let rig = Rig::new(&c);
    for rate in [15.0, 60.0, 94.0] {
        let mut track = Track::new(true, 0.010, SR);
        let mut crank = Crank::new(0.3, SR);
        let mut ear = Listener::new(&c, &rig, SR);
        let mut b = Bus::default();
        let mut next = 0.0;
        // a climb of 1500 rpm/s, analysed against its own crank angle
        let n = 96_000usize;
        let mut x = Vec::new();
        let mut warp = Vec::new();
        for i in 0..n {
            let t = i as f64 / SR;
            if t >= next {
                next += 1.0 / rate;
                track.set(3000.0 + 1500.0 * t);
            }
            let rpm = track.step();
            crank.step(&mut b, rpm);
            // phase error against the true climb
            let truth = 6.0 * (3000.0 * t + 750.0 * t * t);
            warp.push(((b.crank_deg - truth + 360.0).rem_euclid(720.0) - 360.0).to_radians());
            b.gas.tip[0] = (6.0 * b.crank_deg.to_radians()).sin() as f32;
            x.push(ear.step(&b)[0] as f64);
        }
        assert!(x.iter().all(|v| v.is_finite()));
        // sixth-order phase wobble at the caller's rate, radians
        let w = &warp[24_000..];
        let mean = w.iter().sum::<f64>() / w.len() as f64;
        let w: Vec<f64> = w.iter().map(|v| v - mean).collect();
        for k in 1..=4 {
            let e = w.iter().map(|v| v * v).sum::<f64>() / w.len() as f64;
            let amp = (2.0 * e * 10f64.powf(line(&w, k as f64 * rate, SR) / 10.0)).sqrt();
            // sidebands of a phase wobble a: 20 lg(a/2)
            let side = 20.0 * (6.0 * amp / 2.0).max(1e-12).log10();
            assert!(side < -60.0, "{rate} Hz x{k}: sidebands at {side:.0} dB");
        }
    }
}

#[test]
fn steady_state_has_no_lines_of_its_own() {
    // white sources in, white (coloured) sound out: nothing at 60, 100, 187.5,
    // 375 (48000/128 ..) or any other multiple a block rate could leave
    let c = Cfg::from_fleet(&testkit::fleet(), "a3").unwrap();
    let rig = Rig::new(&c);
    for v in VIEWS {
        let mut l = Listener::new(&c, &rig, SR);
        l.set_view(v);
        let mut r = v2_base::dsp::Rng::new(3);
        let mut b = Bus::default();
        let mut x = Vec::new();
        for i in 0..5 * 48_000 {
            noise(&mut b, &mut r);
            let y = l.step(&b)[0] as f64;
            if i >= 48_000 {
                x.push(y);
            }
        }
        for base in [60.0, 93.75, 100.0, 187.5, 375.0, 750.0, 1500.0, 3000.0] {
            for k in 1..=3 {
                let f = base * k as f64;
                let here = line(&x, f, SR);
                let near: f64 = [-7.0, -5.0, -3.0, 3.0, 5.0, 7.0].iter().map(|d| 10f64.powf(line(&x, f + d, SR) / 10.0)).sum::<f64>() / 6.0;
                let over = here - 10.0 * near.log10();
                assert!(over < 12.0, "{v:?} {f} Hz stands {over:.1} dB out");
            }
        }
    }
}

#[test]
fn a_change_of_place_does_not_click() {
    let c = Cfg::from_fleet(&testkit::fleet(), "4").unwrap();
    let rig = Rig::new(&c);
    let mut l = Listener::new(&c, &rig, SR);
    let mut b = Bus::default();
    let (mut prev, mut calm, mut worst) = (0.0f32, 0.0f32, 0.0f32);
    for i in 0..96_000 {
        b.gas.tip[0] = (2.0 * PI * 180.0 * i as f64 / SR).sin() as f32 * 5.0;
        b.metal.mount[0] = b.gas.tip[0] * 10.0;
        match i {
            40_000 => l.set_view(View::Cabin),
            60_000 => l.set_view(View::Bay),
            61_000 => l.set_view(View::Cabin), // in mid-fade, back again
            80_000 => l.set_view(View::Chase),
            _ => {}
        }
        let y = l.step(&b)[0];
        let d = (y - prev).abs();
        prev = y;
        if (20_000..40_000).contains(&i) || (50_000..59_000).contains(&i) || (70_000..79_000).contains(&i) || i > 90_000 {
            calm = calm.max(d);
        } else if i >= 40_000 {
            worst = worst.max(d);
        }
    }
    assert!(worst < 1.8 * calm, "step {worst} against {calm} in the steady state");
}

#[test]
fn starts_and_stops_softly() {
    let c = Cfg::from_fleet(&testkit::fleet(), "2").unwrap();
    let mut v = Voice::uncalibrated(&c, SR);
    v.set_drive(Drive { rpm: 5000.0, pedal: 1.0, gear: 3, speed: 40.0, ..Drive::default() });
    let first = v.step();
    assert!(first[0].abs() < 1e-3);
    for _ in 0..20_000 {
        v.step();
    }
    v.set_open(false);
    for _ in 0..3000 {
        v.step();
    }
    assert!(v.silent());
    assert_eq!(v.step(), [0.0, 0.0]);
    v.set_open(true);
    v.reset();
    assert!(v.step()[0].abs() < 1e-3);
}
