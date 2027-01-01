//! The C door, used the way a C caller would.

use std::ffi::{CStr, CString};
use v2_base::{testkit, Json};
use v2_voice::abi::*;

/// A car's cfg as text, cut out of the fleet file by brace counting (the
/// reader has no writer).
fn text(key: &str) -> CString {
    let all = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/presets.json")).unwrap();
    let at = all.find(&format!("\n  \"{key}\": {{")).unwrap();
    let from = at + all[at..].find('{').unwrap();
    let mut depth = 0;
    let end = all[from..]
        .char_indices()
        .find_map(|(i, c)| {
            depth += (c == '{') as i32 - (c == '}') as i32;
            (depth == 0).then_some(i + 1)
        })
        .unwrap();
    let t = &all[from..from + end];
    assert_eq!(Json::parse(t).unwrap(), *testkit::fleet().get(key).unwrap());
    CString::new(t).unwrap()
}

#[test]
fn a_voice_from_birth_to_death() {
    unsafe {
        assert_eq!(v2_abi(), ABI);
        assert!(CStr::from_ptr(v2_version()).to_str().unwrap().starts_with("v2-voice"));
        let v = v2_create(text("aven").as_ptr(), 48_000.0);
        assert!(!v.is_null(), "{:?}", CStr::from_ptr(v2_last_error()));
        v2_set_drive(v, 4000.0, 1.0, 3, 40.0, 1.0, 1, 0, 88.0);
        let mut out = vec![0.0f32; 2 * 480];
        for view in 0..4 {
            v2_set_view(v, view);
            v2_set_layer_gain(v, view, -6.0);
            for _ in 0..20 {
                assert_eq!(v2_render(v, out.as_mut_ptr(), 480), 480);
                assert!(out.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
            }
        }
        let mut stems = vec![0.0f32; 10 * 480];
        assert_eq!(v2_render_stems(v, stems.as_mut_ptr(), 480), 480);
        let mut s = V2Status::default();
        assert_eq!(v2_status(v, &mut s), 0);
        assert!((s.rpm - 4000.0).abs() < 450.0, "{s:?}");
        assert_eq!(s.faults, 0.0);
        // its four pipes stand together in the middle of the tail
        assert_eq!(s.mouths, 1.0);
        v2_reset(v);
        assert_eq!(v2_render(v, out.as_mut_ptr(), 480), 480);
        v2_set_open(v, 0);
        for _ in 0..10 {
            v2_render(v, out.as_mut_ptr(), 480);
        }
        assert!(out.iter().all(|x| *x == 0.0));
        v2_destroy(v);
    }
}

#[test]
fn bad_calls_are_answered_not_obeyed() {
    unsafe {
        for (json, sr) in [("{", 48_000.0), ("{}", 48_000.0), ("{\"cylinders\": []}", 48_000.0)] {
            let t = CString::new(json).unwrap();
            assert!(v2_create(t.as_ptr(), sr).is_null());
            assert!(!CStr::from_ptr(v2_last_error()).to_bytes().is_empty());
        }
        assert!(v2_create(std::ptr::null(), 48_000.0).is_null());
        assert!(v2_create(text("a3").as_ptr(), 8000.0).is_null());
        assert_eq!(v2_render(std::ptr::null_mut(), std::ptr::null_mut(), 10), -1);
        assert_eq!(v2_status(std::ptr::null(), std::ptr::null_mut()), -1);
        v2_set_drive(std::ptr::null_mut(), 0.0, 0.0, 0, 0.0, 0.0, 0, 0, 0.0);
        v2_destroy(std::ptr::null_mut());
    }
}

#[test]
fn a_kept_calibration_gives_the_same_voice() {
    use v2_voice::master::Calibration;
    let c = v2_base::Cfg::from_fleet(&testkit::fleet(), "ek9").unwrap();
    let row = Calibration::run(&c, &v2_base::Rig::new(&c), 48_000.0, None).row();
    unsafe {
        let play = |v: *mut V2Voice| {
            assert!(!v.is_null(), "{:?}", CStr::from_ptr(v2_last_error()));
            v2_set_drive(v, 5000.0, 1.0, 3, 30.0, 1.0, 1, 0, 88.0);
            let mut out = vec![0.0f32; 2 * 9600];
            v2_render(v, out.as_mut_ptr(), 9600);
            v2_destroy(v);
            out
        };
        let j = text("ek9");
        assert!(play(v2_create(j.as_ptr(), 48_000.0)) == play(v2_create_calibrated(j.as_ptr(), 48_000.0, row.as_ptr())));
        assert!(v2_create_calibrated(j.as_ptr(), 48_000.0, std::ptr::null()).is_null());
        let p = v2_alloc(13);
        assert_eq!(p as usize % 8, 0);
        v2_free(p, 13);
    }
}

#[test]
fn a_bad_drawing_is_refused_with_a_reason() {
    let all = text("ek9").into_string().unwrap();
    let with = |d: &str| CString::new(format!("{{\"exhaust_design\": {d}, {}", &all[all.find('{').unwrap() + 1..])).unwrap();
    let p = r#""paths":[[[0.3,0.5,0.2],[0.5,-2.2,0.3]]]"#;
    unsafe {
        for bad in [
            "{}".to_string(),
            "3".into(),
            r#"{"paths":[]}"#.into(),
            r#"{"paths":[[[0,0,0]]]}"#.into(),
            r#"{"paths":[[[0,0,0],[0,0,0]]]}"#.into(),
            r#"{"paths":[[[0,0,0],[0,"x",0]]]}"#.into(),
            r#"{"paths":[[[0,0,0],[0,900,0]]]}"#.into(),
            format!("{{{p},\"radius_m\":-1}}"),
            format!("{{{p},\"material\":\"cheese\"}}"),
            format!("{{{p},\"boxes\":[{{\"at\":0.5,\"kind\":\"hat\"}}]}}"),
            format!("{{{p},\"boxes\":[{{\"at\":7,\"kind\":\"resonator\"}}]}}"),
            format!("{{{p},\"tip\":{{\"porosity\":9}}}}"),
        ] {
            assert!(v2_create(with(&bad).as_ptr(), 48_000.0).is_null(), "{bad}");
            let why = CStr::from_ptr(v2_last_error()).to_str().unwrap();
            println!("{bad}\n    {why}");
            assert!(why.contains("exhaust_design"), "{bad}: {why}");
        }
        let v = v2_create(with(&format!("{{{p}}}")).as_ptr(), 48_000.0);
        assert!(!v.is_null(), "{:?}", CStr::from_ptr(v2_last_error()));
        v2_destroy(v);
    }
}

#[test]
fn the_engine_can_be_drawn() {
    assert_eq!(std::mem::size_of::<V2Status>(), 84);
    let run = |key: &str, rpm: f32, pedal: f32, cut: i32, secs: usize| unsafe {
        let v = v2_create(text(key).as_ptr(), 48_000.0);
        v2_set_place(v, 2);
        v2_set_drive(v, rpm, pedal, 3, 30.0, 1.0, 1, cut, 88.0);
        let mut out = vec![0.0f32; 2 * 480];
        for _ in 0..100 * secs {
            v2_render(v, out.as_mut_ptr(), 480);
        }
        let (mut s, mut r) = (V2Status::default(), vec![[0.0f32; 8]; 256]);
        v2_status(v, &mut s);
        assert_eq!(v2_scope(v, r.as_mut_ptr() as *mut f32, 256), 256);
        assert_eq!(v2_scope(v, std::ptr::null_mut(), 256), -1);
        v2_destroy(v);
        (s, r)
    };
    let (s, r) = run("ek9", 7500.0, 1.0, 0, 2);
    let c = v2_base::Cfg::from_fleet(&testkit::fleet(), "ek9").unwrap();
    println!("{s:?}");
    for i in (0..256).step_by(16) {
        println!("{:4.0} {:.1?}", i as f32 * 2.8125, r[i]);
    }
    let most = |k: usize| (0..256).max_by(|a, b| r[*a][k].total_cmp(&r[*b][k])).unwrap();
    let deg = |i: usize| i as f32 * 2.8125;
    // burns just after row 0, breathes where it should, fills its swept volume
    assert!(deg(most(0)) < 40.0 && (40.0..120.0).contains(&r[most(0)][0]), "{} at {}", r[most(0)][0], deg(most(0)));
    assert!((220.0..290.0).contains(&deg(most(3))) && (430.0..510.0).contains(&deg(most(2))));
    let swept = (r[most(1)][1] - r.iter().map(|x| x[1]).fold(f32::MAX, f32::min)) as f64 * 1e-6;
    assert!((swept / (c.displacement() / c.n() as f64) - 1.0).abs() < 0.01);
    // what goes in comes out, over the cycle
    let sum = |k: usize| r.iter().map(|x| x[k]).sum::<f32>();
    assert!((sum(5) / sum(4) - 1.07).abs() < 0.08, "{} {}", sum(4), sum(5));
    assert!((sum(6) / (sum(5) * c.n() as f32) - 1.0).abs() < 0.15, "{} {}", sum(6), sum(5));
    assert!(s.cam_profile > 0.9 && s.limiting == 0.0 && s.cranking == 0.0);
    assert!(run("ek9", 3000.0, 1.0, 0, 1).0.cam_profile < 0.1);
    assert_eq!(run("ek9", 7500.0, 1.0, 2, 1).0.limiting, 1.0);
    assert_eq!(run("ek9", 250.0, 0.0, 0, 1).0.cranking, 1.0);
    let b = run("330i", 2500.0, 1.0, 0, 2).0;
    assert!((5.0..70.0).contains(&b.intake_advance_deg) && b.exhaust_retard_deg >= 0.0, "{b:?}");
    for key in ["787b", "merlin", "boneshaker"] {
        let r = run(key, 2400.0, 1.0, 0, 1).1;
        assert!(r.iter().flatten().all(|x| x.is_finite()) && r.iter().all(|x| x[1] > 0.0 && x[7] > 200.0), "{key}");
    }
}
