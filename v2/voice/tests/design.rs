//! The player's own exhaust: cfg `exhaust_design`.
use v2_base::{testkit, Cfg, Drive, Json};
use v2_voice::Voice;

const SR: f64 = 48_000.0;

fn car(key: &str, design: &str) -> Cfg {
    let fleet = testkit::fleet();
    let Some(Json::Obj(mut m)) = fleet.get(key).cloned() else { panic!("{key}") };
    if !design.is_empty() {
        m.insert("exhaust_design".into(), Json::parse(design).unwrap());
    }
    Cfg::from_json(&Json::Obj(m)).unwrap()
}
/// The mouths' own sound (Pa at 1 m, all together) at a held speed.
fn mouths(c: &Cfg, rpm: f64, secs: f64) -> Vec<f64> {
    let mut v = Voice::in_pascal(c, SR);
    v.set_drive(Drive { rpm: rpm as f32, pedal: 1.0, gear: 3, speed: 20.0, ..Drive::default() });
    let n = (secs * SR) as usize;
    (0..2 * n)
        .map(|_| {
            v.step();
            v.bus().gas.tip.iter().map(|x| *x as f64).sum()
        })
        .skip(n)
        .collect()
}
fn db(x: &[f64]) -> f64 {
    10.0 * (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64 / 4e-10).log10()
}
fn above(x: &[f64], f: f64) -> Vec<f64> {
    let mut q = v2_base::dsp::Biquad::highpass(f, 0.7, SR);
    x.iter().map(|v| q.run(*v as f32) as f64).collect()
}
fn straight(len: f64, more: &str) -> String {
    format!(r#"{{"paths":[[[0.3,{},0.25],[0.4,{},0.2],[0.5,-2.2,0.33]]],"radius_m":0.03,"cat":false{more}}}"#, len - 2.2, 0.5 * len - 2.2)
}
fn with(kind: &str) -> String {
    straight(3.0, &format!(r#","boxes":[{{"at":0.6,"kind":"{kind}","length_m":0.45,"diameter_m":0.16,"hole_mm":3.5,"porosity":0.3}}]"#))
}

#[test]
fn absent_is_the_car_itself() {
    let (a, b) = (car("aven", ""), car("aven", "null"));
    assert!(b.exhaust_design.is_none());
    assert!(mouths(&a, 5000.0, 0.2) == mouths(&b, 5000.0, 0.2));
}

#[test]
fn every_box_is_quieter_than_none() {
    for key in ["ek9", "aven"] {
        let of = |d: &str| {
            let c = car(key, d);
            // three speeds, so that no single resonance decides
            let x: Vec<f64> = [0.45, 0.65, 0.85].iter().flat_map(|s| mouths(&c, s * c.redline_rpm, 0.5)).collect();
            (db(&x), db(&above(&x, 800.0)))
        };
        let open = of(&straight(3.0, ""));
        println!("{key}: straight {:.1} dB, {:.1} above 800 Hz", open.0, open.1);
        for kind in ["perforated", "chambered", "resonator"] {
            let x = of(&with(kind));
            println!("  {kind:10} {:+.1}, {:+.1}", x.0 - open.0, x.1 - open.1);
            assert!(x.0 < open.0 - 0.4 && x.1 < open.1 - 2.0, "{key} {kind}");
        }
        // finer, fewer holes let the wool hear less of the top
        let shut = of(&with("perforated").replace("0.3}", "0.03}"));
        assert!(shut.1 > of(&with("perforated")).1 + 0.5, "{key}");
    }
}

#[test]
fn a_perforated_tip_is_softer_on_top() {
    for key in ["ek9", "aven"] {
        let of = |tip: &str| {
            let c = car(key, &straight(3.0, &format!(r#","tip":{{"radius_m":0.04,"length_m":0.15{tip}}}"#)));
            mouths(&c, 0.8 * c.redline_rpm, 0.6)
        };
        let (shut, holes) = (of(""), of(r#","perforated":true,"hole_mm":8,"porosity":0.25"#));
        let (a, b) = (db(&shut), db(&holes));
        let (c, d) = (db(&above(&shut, 4000.0)), db(&above(&holes, 4000.0)));
        println!("{key}: tip {a:.1} dB, with holes {b:.1}; above 4 kHz {c:.1}, {d:.1}");
        assert!((0.5..7.0).contains(&(a - b)) && d < c - 1.0, "{key}");
    }
}

/// Any sane drawing on any car: finite, bounded, no second start.
#[test]
fn every_car_takes_every_pipe() {
    let fleet = testkit::fleet();
    let keys = fleet.keys();
    let b = |at: f64, k: &str, l: f64, d: f64, h: f64, p: f64| format!(r#"{{"at":{at},"kind":"{k}","length_m":{l},"diameter_m":{d},"hole_mm":{h},"porosity":{p}}}"#);
    let designs = [
        // half a metre of 15 mm, nothing on it
        r#"{"paths":[[[0.8,0.4,0.2],[0.9,-0.1,0.2]]],"radius_m":0.015,"cat":false,"tip":{"radius_m":0.015,"length_m":0}}"#.to_string(),
        // seven metres of 70 mm with three boxes
        format!(r#"{{"paths":[[[0,2.5,0.2],[0,0,0.2],[0.6,-2,0.3],[0.6,-4.3,0.3]]],"radius_m":0.07,"material":"titanium","wall_mm":0.8,"boxes":[{},{},{}],"tip":{{"radius_m":0.1,"length_m":0.4,"perforated":true,"slash":true}},"cat":true}}"#,
            b(0.2, "resonator", 0.5, 0.2, 3.0, 0.05), b(0.5, "perforated", 1.5, 0.4, 2.0, 0.5), b(0.9, "chambered", 0.6, 0.3, 3.0, 0.3)),
        // two short ones to the sides, crowded
        format!(r#"{{"paths":[[[-0.3,0.2,0.2],[-0.5,-0.2,0.2],[-0.95,-0.3,0.2]],[[0.3,0.2,0.2],[0.5,-0.2,0.2],[0.95,-0.3,0.2]]],"radius_m":0.025,"boxes":[{},{}],"cat":true}}"#,
            b(0.5, "chambered", 0.6, 0.12, 3.0, 0.3), b(0.5, "perforated", 0.6, 0.12, 0.5, 0.01)),
        // up and over, folded, wide and thin
        r#"{"paths":[[[0,0,0.2],[0,-1,0.2],[0,-1,1.4],[0,-0.2,1.4],[0,-2.4,1.5]]],"radius_m":0.045,"material":"inconel","cat":false,"tip":{"radius_m":0.02,"length_m":0.3,"perforated":true,"hole_mm":30,"porosity":0.8}}"#.to_string(),
    ];
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..12 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(key) = keys.get(i / designs.len()) else { break };
                let c = car(key, &designs[i % designs.len()]);
                let sr = [48_000.0, 44_100.0, 96_000.0, 24_000.0][i / designs.len() % 4];
                let mut v = Voice::uncalibrated(&c, sr);
                let _quiet = v2_voice::NoDenormals::new();
                for (rpm, pedal, secs) in [(c.idle_rpm, 0.0, 0.15), (c.redline_rpm, 1.0, 0.35), (1.3 * c.redline_rpm, 0.0, 0.15)] {
                    v.set_drive(Drive { rpm: rpm as f32, pedal: pedal as f32, gear: 2, speed: 20.0, ..Drive::default() });
                    for _ in 0..(secs * sr) as usize {
                        v.step();
                        let g = &v.bus().gas;
                        assert!(g.tip.iter().all(|x| x.is_finite() && x.abs() < 6e3), "{key} {}: {:?}", i % designs.len(), g.tip);
                    }
                }
                assert_eq!(v.faults(), 0, "{key} {}", i % designs.len());
            });
        }
    });
}
