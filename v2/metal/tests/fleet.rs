//! Every car of the fleet through everything a driver can do to it.
mod common;
use common::*;
use v2_base::*;

fn each_car(run: impl Fn(&str) + Sync) {
    let fleet = testkit::fleet();
    let keys = fleet.keys();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(12);
    std::thread::scope(|scope| {
        for t in 0..threads {
            let (keys, run) = (&keys, &run);
            scope.spawn(move || keys.iter().skip(t).step_by(threads).for_each(|k| run(k)));
        }
    });
}

fn sane(key: &str, what: &str, m: &MetalOut) {
    let air = [m.block, m.header_shell, m.pipe_shell, m.intake_shell, m.gearbox];
    let push = [m.mount[0], m.mount[1], m.strut, m.hanger];
    // 2000 Pa = 160 dB; 60 kN = three times the weight of a truck's engine
    assert!(air.iter().all(|x| x.is_finite() && x.abs() < 2e3), "{key} {what}: {m:?}");
    assert!(push.iter().all(|x| x.is_finite() && x.abs() < 6e4), "{key} {what}: {m:?}");
    assert!(m.torque_ripple.is_finite() && m.torque_ripple.abs() < 6e4, "{key} {what}: {m:?}");
}

#[test]
fn every_car_everywhere() {
    each_car(|key| {
        let sr = 48e3;
        let mut b = Bench::new(car(key), sr);
        let red = b.cfg.redline_rpm;
        let idle = b.cfg.idle_rpm;
        let secs = |s: f64| (s * sr) as usize;
        // standing still: silence, once the bench's intake has filled
        for i in 0..secs(0.25) {
            let m = b.step(0.0, 0.0);
            sane(key, "rest", &m);
            assert!(i < secs(0.2) || airborne(&m).abs() < 1e-3, "{key} makes noise at rest: {m:?}");
        }
        // the starter, then catching
        for i in 0..secs(0.3) {
            let rpm = if i < secs(0.15) { 250.0 } else { idle };
            sane(key, "start", &b.step(rpm, 0.05));
        }
        // held points
        for (rpm, load, lo, hi) in [(idle, 0.03, 45.0, 95.0), (0.5 * red, 1.0, 65.0, 125.0), (red, 1.0, 80.0, 138.0), (1.2 * red, 1.0, 80.0, 142.0)] {
            let mut air = Vec::new();
            for i in 0..secs(0.3) {
                let m = b.step(rpm, load);
                sane(key, "held", &m);
                if i >= secs(0.3) - 8192 {
                    air.push(airborne(&m));
                }
            }
            let level = dba(&air, sr);
            assert!((lo..hi).contains(&level), "{key} at {rpm:.0}: {level:.1} dB(A)");
        }
        // pedal and gears in steps, a missed shift, clutch in, ignition off
        for (gear, load, rpm) in [(1, 1.0, 0.6), (2, 0.0, 0.9), (3, 1.0, 0.5), (0, 0.0, 1.2), (6, 1.0, 0.2), (-1, 0.3, 0.1), (9, 1.0, 1.0)] {
            b.drive(gear.max(0), rpm * red);
            b.bus.drive.gear = gear;
            b.bus.drive.clutch = if gear == 0 { 0.0 } else { 1.0 };
            for _ in 0..secs(0.05) {
                sane(key, "steps", &b.step(rpm * red, load));
            }
        }
        // ... and it goes quiet again
        b.bus.drive.ignition = false;
        b.drive(0, 0.0);
        let (mut last, mut tick) = (0f32, 0f32);
        for i in 0..secs(1.2) {
            let m = b.step(0.0, 0.0);
            sane(key, "stop", &m);
            if i > secs(1.1) {
                // cooling pipes may tick; nothing else may be left
                last = last.max((airborne(&m) - m.header_shell - m.pipe_shell).abs());
                tick = tick.max((m.header_shell + m.pipe_shell).abs());
            }
        }
        assert!(last < 2e-3, "{key} rings on after 1.1 s: {last}");
        assert!(tick < 0.12, "{key} ticks at {tick} Pa");
    });
}

#[test]
fn nonsense_on_the_bus_does_no_lasting_harm() {
    for key in ["aven", "rx7", "wildcat", "sf25"] {
        let mut b = Bench::new(car(key), 48e3);
        for _ in 0..4800 {
            b.step(3000.0, 1.0);
        }
        for bad in [f32::NAN, f32::INFINITY, -1e30] {
            b.gas(3000.0, 1.0);
            let g = &mut b.bus.gas;
            g.cyl[0].p = bad;
            g.cyl[1].p_port_ex = bad;
            g.cyl[1].lift_ex = bad;
            g.cyl[0].volume = bad;
            g.ac_header[0] = bad;
            g.ac_pipe[0] = bad;
            g.ac_silencer = bad;
            g.ac_plenum = bad;
            b.bus.omega = bad;
            b.bus.crank_deg = bad as f64;
            b.bus.drive.speed = bad;
            b.bus.drive.clutch = bad;
            b.bus.drive.coolant_c = bad;
            b.bus.ecu.throttle = bad;
            b.metal.step(&mut b.bus);
            b.bus.crank_deg = 10.0;
        }
        for _ in 0..4800 {
            let m = b.step(3000.0, 1.0);
            sane(key, "after nonsense", &m);
        }
    }
}

#[test]
fn other_sample_rates() {
    // the same engine at 24, 48 and 96 kHz: same level within 2.5 dB
    for key in ["rs3", "aven", "pete"] {
        let level = |sr: f64| {
            let mut b = Bench::new(car(key), sr);
            let rpm = 0.6 * b.cfg.redline_rpm;
            let keep = 1usize << ((sr * 0.7).log2() as u32);
            let x: Vec<f32> = b.hold(rpm, 1.0, 0.4, keep).iter().map(airborne).collect();
            // compare what all three can carry
            let s = spectrum(&x);
            db(band(&s, sr / keep as f64, 30.0, 9000.0))
        };
        let l = [level(24e3), level(48e3), level(96e3)];
        println!("{key}: {l:.1?} dB at 24/48/96 kHz");
        assert!(l.iter().all(|x| (x - l[1]).abs() < 2.5), "{key} {l:?}");
    }
}
