//! Does it behave like a published engine?  Levels, growth, spectra, what
//! load, cold, gears and gauge do; and no artefacts of the machinery.
mod common;
use common::*;
use v2_base::*;

const SR: f64 = 48e3;

fn listen(b: &mut Bench, rpm: f64, load: f64, keep: usize, part: fn(&MetalOut) -> f32) -> Vec<f32> {
    b.hold(rpm, load, 0.4, keep).iter().map(part).collect()
}
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

#[test]
fn levels_follow_ricardo() {
    // DOT-HS-805-832 fig. 12, dB(A) at 1 m, full load, rated speed:
    // petrol 50 lg N + 60 lg B - 116.5, diesel 43 lg N + 60 lg B - 98
    let fleet = testkit::fleet();
    let keys = fleet.keys();
    let off: Vec<(String, f64)> = std::thread::scope(|s| {
        let work: Vec<_> = (0..12)
            .map(|t| {
                let keys = &keys;
                s.spawn(move || {
                    let mut out = Vec::new();
                    for key in keys.iter().skip(t).step_by(12) {
                        let mut b = Bench::new(car(key), SR);
                        if b.rig.kind != Kind::Piston {
                            continue;
                        }
                        let rpm = b.cfg.redline_rpm;
                        let (n, bore) = (rpm / 60.0, b.cfg.cylinders[0].bore * 1e3);
                        let want = if b.rig.diesel { 43.0 * n.log10() + 60.0 * bore.log10() - 98.0 } else { 50.0 * n.log10() + 60.0 * bore.log10() - 116.5 };
                        b.drive(3, rpm);
                        let x = listen(&mut b, rpm, 1.0, 1 << 14, airborne);
                        out.push((key.to_string(), dba(&x, SR) - want));
                    }
                    out
                })
            })
            .collect();
        work.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    let mid = median(off.iter().map(|o| o.1).collect());
    let mut far = off.clone();
    far.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    println!("{} cars: median {mid:+.1} dB re Ricardo; furthest {:?}", off.len(), &far[..6]);
    assert!(mid.abs() < 5.0);
    // the fit's own scatter is about 3 dB, and it knows no engine beyond 6000 rpm
    let within = off.iter().filter(|o| o.1.abs() < 10.0).count();
    println!("{within} within 10 dB");
    assert!(within as f64 > 0.95 * off.len() as f64, "{within}");
}

#[test]
fn noise_grows_with_speed() {
    // petrol engines 30-60 dB(A) per decade of speed (EPA and Ricardo: 50)
    for key in ["a3", "2", "rs3", "gt3", "8", "audiv8", "aven"] {
        let mut pts = Vec::new();
        for i in 0..9 {
            let mut b = Bench::new(car(key), SR);
            let rpm = b.cfg.redline_rpm * (0.3 + 0.7 * i as f64 / 8.0);
            let x = listen(&mut b, rpm, 1.0, 1 << 14, airborne);
            pts.push((rpm.log10(), dba(&x, SR)));
        }
        let n = pts.len() as f64;
        let (mx, my) = (pts.iter().map(|p| p.0).sum::<f64>() / n, pts.iter().map(|p| p.1).sum::<f64>() / n);
        let slope = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum::<f64>() / pts.iter().map(|p| (p.0 - mx).powi(2)).sum::<f64>();
        println!("{key}: {slope:.0} dB(A) per decade, {:.0} .. {:.0}", pts[0].1, pts[8].1);
        assert!((28.0..68.0).contains(&slope), "{key} {slope}");
    }
}

#[test]
fn load_idle_and_diesel() {
    let level = |key: &str, frac: f64, load: f64, fired: f64| {
        let mut b = Bench::new(car(key), SR);
        b.fired = fired;
        let rpm = if frac == 0.0 { b.cfg.idle_rpm } else { frac * b.cfg.redline_rpm };
        let x = listen(&mut b, rpm, load, 1 << 15, airborne);
        (dba(&x, SR), x)
    };
    let mut falls = Vec::new();
    for key in ["2", "rs3", "8", "audiv8", "aven", "gdb"] {
        let (full, _) = level(key, 0.5, 1.0, 1.0);
        let (lift, _) = level(key, 0.5, 0.0, 0.0);
        let (idle, _) = level(key, 0.0, 0.03, 1.0);
        println!("{key}: full {full:.1}, motored {lift:.1}, idle {idle:.1}");
        // this stand-in burns more softly than an engine does: a car whose
        // moving parts lead at one speed may show nearly nothing
        assert!(full > lift - 1.0 && (50.0..76.0).contains(&idle), "{key}");
        falls.push(full - lift);
    }
    assert!(median(falls) > 3.0);
    let (d, x) = level("f450", 0.0, 0.03, 1.0);
    let (p, _) = level("3", 0.0, 0.03, 1.0);
    let s = spectrum(&x);
    let df = SR / x.len() as f64;
    let (mid, all) = (db(band(&s, df, 800.0, 4500.0)), db(band(&s, df, 20.0, 20e3)));
    println!("idle: diesel V8 {d:.1}, petrol V8 {p:.1}; diesel 0.8-4.5 kHz {mid:.1} of {all:.1} dB");
    assert!(d > p + 5.0 && mid > all - 3.0);
}

#[test]
fn cold_pistons_slap_harder() {
    let level = |c: f64| {
        let mut b = Bench::new(car("2jzst"), SR);
        b.coolant = c;
        let rpm = b.cfg.idle_rpm;
        let x = listen(&mut b, rpm, 0.15, 1 << 16, |m| m.block);
        let s = spectrum(&x);
        db(band(&s, SR / x.len() as f64, 1000.0, 4000.0))
    };
    let (cold, warm) = (level(0.0), level(90.0));
    println!("1-4 kHz at idle: cold {cold:.1}, warm {warm:.1} dB");
    assert!(cold > warm + 0.7);
}

#[test]
fn straight_cut_gears_sing_and_helical_ones_do_not() {
    let level = |straight: bool, gear: i32| {
        let mut c = car("evo7");
        c.straight_cut = straight;
        let mut b = Bench::new(c, SR);
        b.drive(gear, 5000.0);
        dba(&listen(&mut b, 5000.0, 1.0, 1 << 15, |m| m.gearbox), SR)
    };
    let (road, race, neutral) = (level(false, 3), level(true, 3), level(true, 0));
    println!("gearbox: helical {road:.1}, straight {race:.1}, straight in neutral {neutral:.1} dB(A)");
    assert!(road < 88.0 && race > road + 7.0 && neutral < race - 8.0);
}

#[test]
fn a_car_known_for_its_whine_has_it_in_every_gear() {
    // a Murcielago: order 19.5 out of the noise at 6000 rpm and loud at the top
    let line = |sings: bool, gear: i32, rpm: f64| {
        let mut c = car("6");
        assert!(c.whine().iter().any(|(o, _)| *o == 19.5));
        if !sings {
            c.whine_lines.clear();
        }
        let mut b = Bench::new(c, SR);
        b.drive(gear, rpm);
        let x = listen(&mut b, rpm, 1.0, 1 << 15, |m| m.gearbox);
        let at = |o: f64| db(order(&x, SR, rpm, o).powi(2));
        (at(19.5), at(19.25).max(at(19.75)))
    };
    for gear in [2, 4] {
        let ((top, beside), (low, _), (none, _)) = (line(true, gear, 7300.0), line(true, gear, 3500.0), line(false, gear, 7300.0));
        println!("gear {gear}: 19.5 at 7300 rpm {top:.0} dB, beside it {beside:.0}; at 3500 {low:.0}; of a car without {none:.0}");
        assert!(top > beside + 10.0 && top > none + 10.0 && top > low + 10.0);
    }
    // nobody else has one he does not know of
    let fleet = testkit::fleet();
    for key in fleet.keys().into_iter().filter(|k| *k != "6") {
        assert!(car(key).whine().is_empty(), "{key}");
    }
}

#[test]
fn a_shift_is_an_event() {
    // the same drive with and without the gear going in: the difference is it
    let run = |shift: bool| {
        let mut b = Bench::new(car("aven"), SR);
        b.drive(2, 5000.0);
        b.hold(5000.0, 0.0, 0.5, 1);
        b.bus.drive.gear = if shift { 3 } else { 2 };
        b.hold(5000.0, 0.0, 0.0, 4800)
    };
    let (with, without) = (run(true), run(false));
    let peak = |part: fn(&MetalOut) -> f32| with.iter().zip(&without).map(|(a, b)| (part(a) - part(b)).abs()).fold(0.0, f32::max);
    let (air, strut) = (peak(|m| m.gearbox), peak(|m| m.strut));
    println!("shift: {air:.2} Pa from the case, {strut:.0} N at the gearbox mount");
    assert!((0.2..20.0).contains(&air) && (10.0..5000.0).contains(&strut));
}

#[test]
fn thin_titanium_is_louder_than_thick_steel() {
    // to the sound inside it, that is; the head shakes both alike
    let level = |wall: &str| {
        let mut c = car("aven");
        c.wall_material = wall.into();
        let rig = Rig::new(&c);
        let mut metal = v2_metal::Metal::new(&c, &rig, SR);
        let mut rng = dsp::Rng::new(3);
        let mut bus = Bus::default();
        let x: Vec<f32> = (0..40_000)
            .map(|_| {
                for g in &mut bus.gas.cyl {
                    (g.p, g.p_port_ex) = (P_ATM as f32, P_ATM as f32 + 3e3 * rng.white());
                }
                metal.step(&mut bus);
                bus.metal.header_shell
            })
            .collect();
        dba(&x[x.len() - (1 << 15)..], SR)
    };
    let (ti, st) = (level("titanium"), level("steel"));
    println!("header shell: titanium {ti:.1}, steel {st:.1} dB(A)");
    assert!((3.0..16.0).contains(&(ti - st)));
}

#[test]
fn hot_pipes_tick_as_they_cool() {
    // twenty seconds after the key is turned
    let ticks = |coolant: f64| {
        let mut b = Bench::new(car("aven"), SR);
        b.coolant = coolant;
        let x: Vec<f32> = b.hold(0.0, 0.0, 0.5, 20 * SR as usize).iter().map(|m| m.header_shell + m.pipe_shell).collect();
        let peaks: Vec<f32> = x.chunks(2400).map(|c| c.iter().fold(0f32, |a, v| a.max(v.abs()))).collect();
        let loud = peaks.iter().cloned().fold(0f32, f32::max);
        (peaks.windows(2).filter(|p| p[1] > 1e-3 && p[1] > 3.0 * p[0]).count(), 20.0 * (loud.max(1e-9) / 2e-5).log10())
    };
    let ((hot, loud), (cold, _)) = (ticks(90.0), ticks(15.0));
    println!("ticks in 20 s: hot {hot} (loudest {loud:.0} dB peak at 1 m), cold {cold}");
    assert!((3..60).contains(&hot) && (45.0..75.0).contains(&loud) && cold < 2);
}

#[test]
fn no_part_whistles() {
    // over a pull from half speed to the redline no twelfth of an octave above
    // 1 kHz stands far out of its neighbourhood
    for key in ["aven", "wildcat", "cgt", "pista", "2", "gt3", "8", "lfax"] {
        let mut b = Bench::new(car(key), SR);
        let red = b.cfg.redline_rpm;
        b.drive(3, 0.5 * red);
        let n = 1 << 17;
        let x: Vec<f32> = (0..n + 9600).map(|i| airborne(&b.step(red * (0.5 + 0.5 * (i as f64 - 9600.0).max(0.0) / n as f64), 1.0))).skip(9600).collect();
        let s = spectrum(&x);
        let half = 2f64.powf(1.0 / 24.0);
        let at: Vec<f64> = (0..60).map(|i| 600.0 * 2f64.powf(i as f64 / 12.0)).collect();
        let p: Vec<f64> = at.iter().map(|f| band(&s, SR / n as f64, f / half, f * half)).collect();
        let (over, f) = (6..p.len() - 6)
            .filter(|i| (1000.0..9000.0).contains(&at[*i]))
            .map(|i| {
                let around = [3, 4, 5, 6].iter().map(|d| p[i - d] + p[i + d]).sum::<f64>() / 8.0;
                (10.0 * (p[i] / around).log10(), at[i])
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        println!("{key}: {over:.1} dB at {f:.0} Hz");
        assert!(over < 10.0, "{key}: {over:.1} dB at {f:.0} Hz");
    }
}

#[test]
fn rubber_hardens_under_load_in_gear() {
    // the same engine pulling in second and in neutral
    let push = |gear: i32| {
        let mut b = Bench::new(car("2"), SR);
        b.drive(gear, 3000.0);
        let x: Vec<f32> = b.hold(3000.0, 1.0, 1.0, 1 << 15).iter().map(|m| m.strut).collect();
        let s = spectrum(&x);
        band(&s, SR / x.len() as f64, 20.0, 2000.0).sqrt()
    };
    let (gear, neutral) = (push(2), push(0));
    println!("strut: {gear:.0} N rms in second, {neutral:.0} N in neutral");
    assert!(gear > 1.8 * neutral && gear < 1000.0);
}

#[test]
fn unequal_cylinders_make_half_orders() {
    // a V8 at constant speed: orders the firing alone does not have, felt on
    // the mounts and heard from the block
    let mut b = Bench::new(car("8"), SR);
    let x = b.hold(3000.0, 1.0, 0.5, 96_000);
    let block: Vec<f32> = x.iter().map(|m| m.block).collect();
    let mount: Vec<f32> = x.iter().map(|m| m.mount[0]).collect();
    let at = |y: &[f32], o: f64| order(y, SR, 3000.0, o);
    for (name, y) in [("block", &block), ("mount", &mount)] {
        let row: Vec<String> = (1..=16).map(|i| format!("{:.1}", 20.0 * (at(y, i as f64 * 0.5) / at(y, 4.0)).log10())).collect();
        println!("{name}: orders 0.5..8 re order 4, dB: {}", row.join(" "));
    }
    let half: f64 = [1.5, 2.5, 3.5, 4.5].iter().map(|o| at(&mount, *o)).fold(0.0, f64::max);
    assert!(half > 0.05 * at(&mount, 4.0));
}

#[test]
fn knocks_come_and_go() {
    // At 1000 rpm the 2-8 kHz band must rise and fall with the events: a
    // steady noise has 1 ms levels within ~2 dB of each other.
    for key in ["2", "8", "aven", "rs3"] {
        let mut b = Bench::new(car(key), SR);
        let x = listen(&mut b, 1000.0, 0.2, 1 << 15, airborne);
        let mut hp = dsp::Biquad::highpass(2000.0, 0.7, SR);
        let mut again = hp;
        let hf: Vec<f64> = x.iter().map(|v| again.run(hp.run(*v)) as f64).collect();
        let mut e: Vec<f64> = hf.chunks(48).map(|c| 10.0 * (c.iter().map(|v| v * v).sum::<f64>() / 48.0 + 1e-20).log10()).collect();
        e.sort_by(f64::total_cmp);
        let swing = e[e.len() * 95 / 100] - e[e.len() * 20 / 100];
        println!("{key}: 95 % to 20 % of the 1 ms levels above 2 kHz: {swing:.1} dB");
        // twelve cylinders leave shorter gaps than four
        assert!(swing > if b.rig.n > 8 { 5.0 } else { 7.0 }, "{key}");
    }
}

#[test]
fn no_lines_at_control_rates() {
    // Nothing is recomputed in blocks.  A speed whose orders avoid sr/2^n, then
    // look for power standing out of its neighbourhood there.
    for key in ["2", "aven", "7"] {
        let mut b = Bench::new(car(key), SR);
        let rpm = 0.413_77 * b.cfg.redline_rpm;
        let n = 1 << 17;
        let x = listen(&mut b, rpm, 1.0, n, airborne);
        let s = spectrum(&x);
        for div in [16, 32, 64, 128, 256, 512, 1024] {
            for h in 1..=3 {
                let bin = n / div * h;
                if bin >= n / 2 {
                    continue;
                }
                let here = s[bin - 1..=bin + 1].iter().sum::<f64>();
                let around = median((bin.saturating_sub(200).max(2)..(bin + 200).min(n / 2 - 1)).filter(|i| i.abs_diff(bin) > 4).map(|i| s[i - 1] + s[i] + s[i + 1]).collect());
                let over = 10.0 * (here / around).log10();
                // half orders are 25-60 bins apart; one may lie close by
                let f = bin as f64 * SR / n as f64;
                let o = f / (rpm / 120.0);
                let near = (o - o.round()).abs() * rpm / 120.0 * n as f64 / SR < 4.0;
                assert!(near || over < 15.0, "{key}: {over:.1} dB line at {f:.1} Hz (sr/{div} x {h})");
            }
        }
    }
}

#[test]
fn the_same_twice() {
    let run = || {
        let mut b = Bench::new(car("rs3"), SR);
        b.drive(2, 4000.0);
        b.hold(4000.0, 0.7, 0.1, 9600).iter().map(|m| (airborne(m).to_bits(), m.mount[0].to_bits(), m.hanger.to_bits())).collect::<Vec<_>>()
    };
    assert!(run() == run());
}
