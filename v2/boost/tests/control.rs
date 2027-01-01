//! What the ecu does, and when.
mod common;
use common::*;
use v2_base::{testkit, Cfg};
use v2_boost::{Character, Crackle};

const SR: f64 = 48e3;

fn fuelled(c: &Car) -> usize {
    c.bus.ecu.cyl[..c.gas.rig.n].iter().filter(|k| k.fuel > 0.0).count()
}

/// Share of samples in which cylinder 0 is fed and lit / stray, over a stretch.
fn strays(c: &mut Car, rpm: f64, seconds: f64) -> usize {
    let mut n = 0;
    let mut last = vec![false; c.gas.rig.n];
    for _ in 0..(seconds * SR) as usize {
        c.step(rpm, 0.0);
        for k in 0..c.gas.rig.n {
            let y = &c.bus.ecu.cyl[k];
            let odd = y.fuel > 0.0 && (!y.spark || y.spark_adv_deg < -10.0);
            n += (odd && !last[k]) as usize;
            last[k] = odd;
        }
    }
    n
}

#[test]
fn idle_breathes_what_its_friction_asks_for() {
    // air per cycle re one filling; a wild cam wants more
    for (key, want) in [("rs3", 0.142), ("audiv8", 0.142), ("singer", 0.152), ("wildcat", 0.135)] {
        let mut c = car(key, SR);
        let rpm = c.cfg.idle_rpm;
        c.hold(rpm, 0.0, 4.0);
        let filling = 1.185 * c.gas.rig.swept_total() * rpm / 120.0;
        let share = c.mean(rpm, 0.0, 0.5, |b| b.gas.air as f64) / filling;
        assert!((share / want - 1.0).abs() < 0.08, "{key}: {share}");
    }
}

#[test]
fn fuel_stops_on_the_overrun_and_returns_before_idle() {
    let mut c = car("rs3", SR);
    c.hold(5000.0, 1.0, 1.0);
    c.hold(4900.0, 0.0, 0.1);
    assert_eq!(fuelled(&c), 5, "not at once");
    // cylinder by cylinder
    let mut seen = [false; 6];
    for _ in 0..(1.5 * SR) as usize {
        c.step(4800.0, 0.0);
        seen[fuelled(&c)] = true;
    }
    assert!(seen[1..5].iter().filter(|s| **s).count() >= 2, "{seen:?}");
    c.hold(4000.0, 0.0, 2.0);
    assert_eq!(fuelled(&c), 0);
    c.hold(1000.0, 0.0, 0.5);
    assert_eq!(fuelled(&c), 5);
    // pedal in: back within two cycles
    c.hold(4000.0, 0.0, 1.0);
    c.hold(4000.0, 0.5, 0.07);
    assert_eq!(fuelled(&c), 5);
    // a carburettor has no cut
    let mut c = car("countach", SR);
    c.hold(5000.0, 1.0, 1.0);
    c.hold(5000.0, 0.0, 1.0);
    assert_eq!(fuelled(&c), 12);
}

#[test]
fn crackle_is_sparse_and_dies_away() {
    for key in ["ftype", "aven", "giulia", "countach"] {
        let mut c = car(key, SR);
        let r = 0.8 * c.cfg.redline_rpm;
        c.hold(r, 1.0, 2.0);
        let early = strays(&mut c, r, 1.0);
        c.hold(r, 0.0, 1.0);
        let late = strays(&mut c, r, 1.0);
        assert!((2..=30).contains(&early), "{key}: {early}");
        assert!(late <= early / 2 + 1 && late <= 4, "{key}: {early} then {late}");
    }
    // a quiet car, a diesel: none
    for key in ["a3", "pete", "merlin"] {
        let mut c = car(key, SR);
        let r = 0.8 * c.cfg.redline_rpm;
        c.hold(r, 1.0, 1.0);
        assert_eq!(strays(&mut c, r, 2.0), 0, "{key}");
    }
}

#[test]
fn limiter_hard_and_soft() {
    // race: all or nothing, several times a second, fuel on
    let mut c = car("7", SR);
    c.hold(18500.0, 1.0, 0.5);
    let lit = |c: &Car| c.bus.ecu.cyl[..c.gas.rig.n].iter().filter(|k| k.spark).count();
    assert_eq!(lit(&c), 10, "the redline itself pulls");
    let (mut flips, mut was) = (0, true);
    for _ in 0..SR as usize {
        c.step(18700.0, 1.0);
        let now = lit(&c) > 5;
        flips += (now != was) as usize;
        was = now;
        assert_eq!(fuelled(&c), 10);
    }
    assert!((8..=42).contains(&flips), "{flips} edges a second");
    // road: some cylinders, never the same ones
    let mut c = car("audiv8", SR);
    let r = 1.008 * c.cfg.redline_rpm;
    c.hold(r, 1.0, 0.5);
    let mut rested = [false; 8];
    for _ in 0..(0.5 * SR) as usize {
        c.step(r, 1.0);
        for k in 0..8 {
            rested[k] |= c.bus.ecu.cyl[k].fuel == 0.0;
        }
        assert!(fuelled(&c) > 0);
    }
    assert!(rested.iter().all(|r| *r), "{rested:?}");
}

#[test]
fn shift_cut_by_gearbox() {
    for (key, no_spark, no_fuel) in [("7", true, false), ("aven", false, true), ("0", false, false)] {
        let mut c = car(key, SR);
        let r = 0.85 * c.cfg.redline_rpm;
        c.hold(r, 1.0, 0.5);
        let before = c.bus.ecu.cyl[0].spark_adv_deg;
        c.bus.drive.cut = true;
        c.hold(r, 1.0, 0.08);
        let y = c.bus.ecu.cyl[0];
        assert_eq!((!y.spark, y.fuel == 0.0), (no_spark, no_fuel), "{key}: {y:?}");
        // where the mixture is still lit it is lit late
        assert!(!y.spark || y.spark_adv_deg < before - 4.0, "{key}: {} after {before}", y.spark_adv_deg);
        c.bus.drive.cut = false;
        c.hold(r, 1.0, 0.15);
        assert_eq!(fuelled(&c), c.gas.rig.n, "{key}");
    }
}

#[test]
fn starting_and_stopping() {
    let mut c = car("audiv8", SR);
    c.hold(0.0, 0.0, 0.2);
    assert_eq!(fuelled(&c), 0);
    // a turn or two of the starter before anything is lit
    c.hold(280.0, 0.0, 0.15);
    assert_eq!(fuelled(&c), 0);
    c.hold(280.0, 0.0, 0.8);
    assert!(fuelled(&c) >= 7);
    assert!(c.bus.ecu.cyl[0].lambda < 0.95, "start enrichment");
    c.hold(1000.0, 0.0, 1.0);
    assert_eq!(fuelled(&c), 8);
    c.bus.drive.ignition = false;
    c.hold(600.0, 0.0, 0.4);
    assert_eq!(fuelled(&c), 0);
}

#[test]
fn a_diesel_has_no_plate_and_governs_by_fuel() {
    let mut c = car("pete", SR);
    c.hold(600.0, 0.0, 2.0);
    assert!(c.bus.ecu.throttle > 0.98);
    let idle = c.bus.ecu.cyl[0].lambda;
    c.hold(1600.0, 1.0, 5.0);
    let full = c.bus.ecu.cyl[0].lambda;
    assert!(idle > 4.0 && (1.2..1.6).contains(&full), "{idle} {full}");
}

#[test]
fn a_race_cam_idles_unevenly() {
    let scatter = |key: &str| {
        let mut c = car(key, SR);
        let rpm = c.cfg.idle_rpm;
        c.hold(rpm, 0.0, 2.0);
        let (mut a, mut last) = (vec![], 0.0);
        for _ in 0..(6.0 * SR) as usize {
            c.step(rpm, 0.0);
            let x = c.bus.ecu.cyl[0].spark_adv_deg;
            if x != last {
                a.push(x as f64);
                last = x;
            }
        }
        let m = a.iter().sum::<f64>() / a.len() as f64;
        (a.iter().map(|x| (x - m).powi(2)).sum::<f64>() / a.len() as f64).sqrt()
    };
    let (stock, race) = (scatter("rs3"), scatter("gt3"));
    assert!(race > 2.0 * stock && stock > 0.5, "{stock} {race}");
}

#[test]
fn characters_of_the_fleet() {
    let fleet = testkit::fleet();
    let of = |k: &str| {
        let c = Cfg::from_fleet(&fleet, k).unwrap();
        Character::new(&c, &v2_base::Rig::new(&c))
    };
    assert_eq!(of("ftype").crackle, Crackle::Calibrated);
    assert!(of("ftype").crackle_strength > 0.8 && !of("ftype").anti_lag);
    assert_eq!(of("a3").crackle, Crackle::None);
    assert_eq!(of("917").crackle, Crackle::Carburettor);
    assert_eq!(of("pete").crackle, Crackle::None);
    assert!(of("rs200").anti_lag);
    assert!(of("lfax").flap && of("4").flap && !of("nsx").flap && !of("7").flap);
    // what is known of a car goes before the rule by its age
    assert!(of("f355").flap && !of("e92m3").flap && !of("e60m5").flap);
    assert!(!of("930").by_wire && of("rs3").by_wire);
}

#[test]
fn big_lobes_come_with_speed_and_load_and_go_with_a_margin() {
    for (key, up) in [("ek9", 6100.0), ("ep3", 6000.0), ("nsx", 5800.0), ("rs3", 3800.0)] {
        let mut c = car(key, SR);
        let high = |c: &mut Car, rpm: f64, pedal: f64| {
            c.hold(rpm, pedal, 1.0);
            c.bus.ecu.high_cam > 0.5
        };
        assert!(!high(&mut c, up - 60.0, 1.0), "{key} too early");
        assert!(high(&mut c, up + 60.0, 1.0), "{key} not at {up}");
        assert!(high(&mut c, 0.98 * up, 1.0), "{key}: hunts at its threshold");
        assert!(!high(&mut c, 0.95 * up, 1.0), "{key}: stays");
        assert!(!high(&mut c, 1.1 * up, 0.05), "{key}: on a shut plate");
    }
}

#[test]
fn economy_lobes_go_by_load() {
    for key in ["rs5", "gt2rs"] {
        let mut c = car(key, SR);
        let rpm = 0.35 * c.cfg.redline_rpm;
        c.hold(rpm, 0.08, 2.0);
        assert!(c.bus.ecu.high_cam < 0.1, "{key}: cruising on the big lobe");
        c.hold(rpm, 1.0, 1.5);
        assert!(c.bus.ecu.high_cam > 0.9, "{key}: full load on the small lobe");
    }
}

#[test]
fn phasers_follow_the_published_map() {
    for key in ["gt3", "aven", "2jzst", "2"] {
        let mut c = car(key, SR);
        let (idle, red) = (c.cfg.idle_rpm, c.cfg.redline_rpm);
        let mut at = |rpm: f64, pedal: f64| {
            c.hold(rpm, pedal, 2.0);
            c.bus.ecu.vvt
        };
        let (rest, light) = (at(idle, 0.0), at(0.45 * red, 0.03));
        let (low, top) = (at(0.45 * red, 1.0), at(red, 1.0));
        assert!(rest < 0.03, "{key}: overlap at idle {rest}");
        assert!(light < 0.35, "{key}: at light load {light}");
        assert!(low > 0.7, "{key}: at full load {low}");
        assert!((0.15..0.4).contains(&top), "{key}: at redline {top}");
    }
    // nothing there to turn
    for key in ["1", "ek9", "nsx"] {
        let mut c = car(key, SR);
        c.hold(4000.0, 1.0, 1.0);
        assert_eq!(c.bus.ecu.vvt, 0.0, "{key}");
    }
}
