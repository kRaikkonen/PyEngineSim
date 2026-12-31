//! The intake on its own: what the ducts between plenum, airbox and mouth lose,
//! and what a road car's resonators do.
use std::f64::consts::PI;
use v2_base::{testkit, BoostOut, Cfg, Rig};
use v2_gas::intake::Intake;
use v2_gas::sizes::Sizes;

const SR: f64 = 48000.0;

fn build(key: &str, resonators: bool, lossless_ends: bool) -> (Intake, f64, usize) {
    let c = Cfg::from_fleet(&testkit::fleet(), key).unwrap();
    let rig = Rig::new(&c);
    let mut s = Sizes::new(&c, &rig);
    s.resonators &= resonators;
    let mut i = Intake::new(&c, &rig, &s, 1, SR);
    if lossless_ends {
        for e in i.net.junctions.iter_mut().flat_map(|j| &mut j.ends) {
            (e.k, e.ks) = ([0.0; 2], 0.0);
        }
    }
    (i, s.rated, rig.ports)
}

/// Full-load flow with a sway of 2 % at `f` on it.  Returns the mouth's sound (dB,
/// 1 m) and the mean pressure in the airbox, behind its filter (Pa).
fn drive(i: &mut Intake, rated: f64, ports: usize, f: f64) -> (f64, f64) {
    let settle = 24000;
    let round = (SR / f * (0.25 * f).round()) as usize;
    let (mut re, mut im, mut mean) = (0.0, 0.0, 0.0);
    let mut out = v2_base::GasOut::default();
    for n in 0..settle + round {
        if n % 128 == 0 {
            i.control(&BoostOut::default(), 5000.0, 128.0);
        }
        let w = 2.0 * PI * f * n as f64 / SR;
        let ramp = (n as f64 / 8000.0).min(1.0);
        let m = vec![rated / ports as f64 * ramp * (1.0 + 0.02 * w.sin()); ports];
        i.net.arrive();
        i.step(&m, 1.0, &BoostOut::default());
        i.write(&mut out, 0.024);
        i.net.depart();
        if n >= settle {
            re += out.intake as f64 * w.cos();
            im += out.intake as f64 * w.sin();
            mean += i.upstream() / round as f64;
        }
    }
    let p = 2.0 * re.hypot(im) / round as f64;
    (20.0 * (p / 2f64.sqrt() / 2e-5).log10(), mean)
}

fn peak(key: &str, resonators: bool, lossless: bool) -> (f64, f64, f64, f64) {
    let at = |f: f64| {
        let (mut i, rated, ports) = build(key, resonators, lossless);
        drive(&mut i, rated, ports, f)
    };
    let curve: Vec<(f64, f64)> = std::thread::scope(|t| {
        let h: Vec<_> = (0..8).map(|k| t.spawn(move || (0..7).map(|j| 300.0 + 5.0 * (8 * j + k) as f64).map(|f| (f, at(f).0)).collect::<Vec<_>>())).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let (f, top) = curve.iter().fold((0.0, -99.0), |b, x| if x.1 > b.1 { *x } else { b });
    let half: Vec<f64> = curve.iter().filter(|x| x.1 > top - 3.0).map(|x| x.0).collect();
    let wide = half.iter().fold(0.0f64, |m, f| m.max(*f)) - half.iter().fold(1e9f64, |m, f| m.min(*f)) + 5.0;
    (f, top, f / wide, at(f).1)
}

/// Hose and snorkel are open at both ends and equally long to a few per cent.
/// The air that rushes out of them into plenum and box takes the ring away, and a
/// road car's resonators the rest.
#[test]
fn the_half_wave_is_damped() {
    for key in ["ek9", "ep3"] {
        let [bare, lossy, road] = [(false, true), (false, false), (true, false)].map(|(r, l)| peak(key, r, l));
        for (what, x) in [("no loss at the ends", bare), ("losses", lossy), ("resonators too", road)] {
            println!("{key} {what:20}: {:.0} Hz {:.1} dB, Q {:.1}, airbox {:.0} Pa", x.0, x.1, x.2, x.3);
        }
        assert!(lossy.1 < bare.1 - 3.0 && road.1 < bare.1 - 10.0, "{key}");
        // full load: the way to the throttle costs a production intake 2-5 kPa
        assert!((-5000.0..-2000.0).contains(&road.3), "{key}: {} Pa", road.3);
    }
}

#[test]
#[ignore]
fn curves() {
    for key in ["ek9", "ep3", "nsx", "330i", "4", "gt3", "1", "ae86", "5"] {
        for (what, r, l) in [("bare", false, true), ("loss", false, false), ("road", true, false)] {
            let at = |f: f64| {
                let (mut i, rated, ports) = build(key, r, l);
                drive(&mut i, rated, ports, f).0
            };
            let v: Vec<f64> = std::thread::scope(|t| (0..10).map(|k| t.spawn(move || (0..3).map(|j| at(80.0 + 30.0 * (10 * j + k) as f64)).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>()).concat();
            let mut w: Vec<(usize, f64)> = v.iter().enumerate().map(|(i, x)| ((i / 3) + 10 * (i % 3), *x)).collect();
            w.sort_by_key(|x| x.0);
            println!("{key:5} {what} {}", w.iter().map(|x| format!("{:3.0}", x.1)).collect::<Vec<_>>().join(" "));
        }
    }
    println!("Hz         {}", (0..30).map(|k| format!("{:3.0}", 80 + 30 * k)).collect::<Vec<_>>().join(" "));
}

/// Which cars carry resonators goes by the cfg.
#[test]
fn race_cars_and_open_cones_have_no_resonators() {
    let fleet = testkit::fleet();
    let has = |key: &str| {
        let c = Cfg::from_fleet(&fleet, key).unwrap();
        Sizes::new(&c, &Rig::new(&c)).resonators
    };
    assert!(has("ek9") && has("a3") && has("aven"));
    assert!(!has("7") && !has("sf25") && !has("2jzst") && !has("merlin"));
}
