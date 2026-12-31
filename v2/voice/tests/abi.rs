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
        assert_eq!(s.mouths, 2.0);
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
    let row = Calibration::run(&c, &v2_base::Rig::new(&c), 48_000.0).row();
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
