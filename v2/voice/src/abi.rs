//! The door for other languages (C ABI).
//!
//! One thread renders; any thread may talk to the voice meanwhile.  What the
//! callers say is left in a letter box of atomics that the renderer empties at
//! the start of each block, so nobody waits and nothing is locked.  No panic
//! crosses the border: a call that fails returns an error value, and
//! `v2_last_error` says why.
//!
//! Create, destroy: not while a render call of the same voice is running.

use crate::master::{Calibration, ROW};
use crate::scene::LAYERS;
use crate::{Voice, VIEWS};
use std::cell::{RefCell, UnsafeCell};
use std::ffi::{c_char, c_float, c_int, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use v2_base::{Cfg, Drive};

/// Bump when a signature or `V2Status` changes.
pub const ABI: c_int = 4;

pub struct V2Voice {
    voice: UnsafeCell<Voice>,
    n_tips: usize,
    drive: [AtomicU32; 8],
    fresh: AtomicBool,
    view: AtomicU32,
    place: AtomicU32,
    layer: [AtomicU32; LAYERS],
    tone: AtomicU32,
    volume: AtomicU32,
    open: AtomicBool,
    reset: AtomicBool,
    dead: AtomicBool,
    status: [AtomicU32; STATUS],
}

/// Numbers in `V2Status`, all f32.
const STATUS: usize = 21;

/// The state after the last block.  Every field is a float, so that no
/// language has to think about padding.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct V2Status {
    pub rpm: c_float,
    /// charge pressure before the throttle, bar over atmosphere
    pub boost_bar: c_float,
    /// manifold pressure, bar absolute
    pub plenum_bar: c_float,
    /// shaft speeds of up to four turbos / blowers, rpm
    pub shaft_rpm: [c_float; 4],
    /// 1 while unlit charge is going into the exhaust
    pub afterfire: c_float,
    pub throttle: c_float,
    pub exhaust_valve: c_float,
    /// playback gain, dB (1 Pa -> full scale), and what the limiter takes off now
    pub gain_db: c_float,
    pub trim_db: c_float,
    /// level of the last block, dB re 20 uPa, as at the ear before playback
    pub spl_db: c_float,
    /// times the voice had to start over after a bad number
    pub faults: c_float,
    pub crank_deg: c_float,
    pub mouths: c_float,
    /// 0 the low lobe .. 1 the high one (VTEC, VarioCam, AVS), or the share of
    /// full lift asked for (Valvetronic); 0 for a car with one lobe
    pub cam_profile: c_float,
    /// intake cam earlier, exhaust cam later than where they park, crank deg
    pub intake_advance_deg: c_float,
    pub exhaust_retard_deg: c_float,
    /// 1 while the rev limiter, the voice's or the caller's, cuts
    pub limiting: c_float,
    /// 1 while the starter turns the engine
    pub cranking: c_float,
}

thread_local! {
    static ERROR: RefCell<CString> = RefCell::new(CString::default());
}

fn complain(why: impl Into<String>) {
    let s = CString::new(why.into().replace('\0', " ")).unwrap_or_default();
    ERROR.with(|e| *e.borrow_mut() = s);
}

/// Runs `f`; a panic becomes `bad` and an error text.
fn guard<T>(bad: T, f: impl FnOnce() -> T) -> T {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => v,
        Err(p) => {
            let why = p
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "panic".into());
            complain(format!("internal: {why}"));
            bad
        }
    }
}

fn put(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Relaxed);
}
fn get(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Relaxed))
}

/// The ABI's number.
#[no_mangle]
pub extern "C" fn v2_abi() -> c_int {
    ABI
}

/// "v2-voice 0.1.0", valid for ever.
#[no_mangle]
pub extern "C" fn v2_version() -> *const c_char {
    concat!("v2-voice ", env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}

/// Why the last call on this thread failed.  Valid until the next one fails.
#[no_mangle]
pub extern "C" fn v2_last_error() -> *const c_char {
    ERROR.with(|e| e.borrow().as_ptr())
}

/// A voice for one car: its cfg as JSON text (UTF-8), the output's sample
/// rate.  Null on failure.  Takes a second or so of one-off calibration.
///
/// # Safety
/// `json` must be a valid, NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn v2_create(json: *const c_char, sample_rate: c_float) -> *mut V2Voice {
    unsafe { create(json, sample_rate, None) }
}

/// As `v2_create`, but with the 76 numbers an earlier silent run gave (probe
/// --calibration, `v2_calibrate`): ready at once, and without threads.
///
/// # Safety
/// `json` must be a valid, NUL-terminated string, `row` 76 doubles.
#[no_mangle]
pub unsafe extern "C" fn v2_create_calibrated(json: *const c_char, sample_rate: c_float, row: *const f64) -> *mut V2Voice {
    let cal = (!row.is_null()).then(|| unsafe { std::slice::from_raw_parts(row, ROW) }).and_then(Calibration::from_row);
    if cal.is_none() {
        complain("calibration: 76 numbers wanted");
        return std::ptr::null_mut();
    }
    unsafe { create(json, sample_rate, cal) }
}

/// Runs a car silently and writes the 76 numbers of its loudness and balance.
/// `like`: null, or the row of the car as it was built, for one that was worked on:
/// then it is measured as it will be played, with that one's balance.  Takes one to
/// three seconds of work.  0, or -1 on failure.
///
/// # Safety
/// `json` must be a valid, NUL-terminated string, `row` hold 76 doubles, `like` be
/// null or 76 doubles.
#[no_mangle]
pub unsafe extern "C" fn v2_calibrate(json: *const c_char, sample_rate: c_float, like: *const f64, row: *mut f64) -> c_int {
    guard(-1, || {
        if json.is_null() || row.is_null() || !(20_000.0..=100_000.0).contains(&sample_rate) {
            complain("calibrate: a cfg, a rate and room for 76 numbers wanted");
            return -1;
        }
        let cfg = match unsafe { CStr::from_ptr(json) }.to_str().map_err(|e| e.to_string()).and_then(Cfg::parse) {
            Ok(c) => c,
            Err(e) => {
                complain(format!("cfg: {e}"));
                return -1;
            }
        };
        let like = (!like.is_null()).then(|| unsafe { std::slice::from_raw_parts(like, ROW) }).and_then(Calibration::from_row);
        let r = Calibration::run(&cfg, &v2_base::Rig::new(&cfg), sample_rate as f64, like.as_ref().map(|c| &c.own)).row();
        unsafe { std::ptr::copy_nonoverlapping(r.as_ptr(), row, ROW) };
        0
    })
}

/// The voice was made with the calibration of the car as built, and plays one
/// that was worked on: `row` is that one's own.  From now on half of every dB it
/// gained or lost is heard.  Returns by how much it is played louder (dB).  Call
/// it on the thread that renders, between two blocks.
///
/// # Safety
/// `v` must be a live voice, `row` 76 doubles.
#[no_mangle]
pub unsafe extern "C" fn v2_compare(v: *mut V2Voice, row: *const f64) -> c_float {
    let (Some(h), false) = (unsafe { v.as_ref() }, row.is_null()) else { return 0.0 };
    if h.dead.load(Relaxed) {
        return 0.0;
    }
    guard(0.0, || match Calibration::from_row(unsafe { std::slice::from_raw_parts(row, ROW) }) {
        Some(c) => {
            let voice = unsafe { &mut *h.voice.get() };
            voice.set_tone(get(&h.tone));
            voice.compare(&c) as f32
        }
        None => 0.0,
    })
}

/// Room for a caller who has no memory of his own to share (a web page).
/// Eight-byte aligned; `v2_free` wants the same size.
#[no_mangle]
pub extern "C" fn v2_alloc(bytes: usize) -> *mut u8 {
    Box::into_raw(vec![0u64; bytes.div_ceil(8).max(1)].into_boxed_slice()) as *mut u8
}

/// # Safety
/// `p` must come from `v2_alloc(bytes)` and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn v2_free(p: *mut u8, bytes: usize) {
    if !p.is_null() {
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(p as *mut u64, bytes.div_ceil(8).max(1))) });
    }
}

unsafe fn create(json: *const c_char, sample_rate: c_float, cal: Option<Calibration>) -> *mut V2Voice {
    guard(std::ptr::null_mut(), || {
        if json.is_null() {
            complain("no cfg");
            return std::ptr::null_mut();
        }
        if !(20_000.0..=100_000.0).contains(&sample_rate) {
            complain(format!("sample rate {sample_rate}: 24000 to 96000 wanted"));
            return std::ptr::null_mut();
        }
        let cfg = match unsafe { CStr::from_ptr(json) }.to_str().map_err(|e| e.to_string()).and_then(Cfg::parse) {
            Ok(c) => c,
            Err(e) => {
                complain(format!("cfg: {e}"));
                return std::ptr::null_mut();
            }
        };
        let voice = match cal {
            Some(c) => Voice::calibrated(&cfg, c, sample_rate as f64),
            None => Voice::new(&cfg, sample_rate as f64),
        };
        let n_tips = v2_base::Rig::new(&cfg).tips.len();
        let zero = || AtomicU32::new(0);
        Box::into_raw(Box::new(V2Voice {
            voice: UnsafeCell::new(voice),
            n_tips,
            drive: std::array::from_fn(|_| zero()),
            fresh: AtomicBool::new(false),
            view: zero(),
            place: AtomicU32::new(crate::place::DEFAULT as u32),
            layer: std::array::from_fn(|_| zero()),
            tone: zero(),
            volume: AtomicU32::new(1.0f32.to_bits()),
            open: AtomicBool::new(true),
            reset: AtomicBool::new(false),
            dead: AtomicBool::new(false),
            status: std::array::from_fn(|_| zero()),
        }))
    })
}

/// # Safety
/// `v` must come from `v2_create` and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn v2_destroy(v: *mut V2Voice) {
    if !v.is_null() {
        guard((), || drop(unsafe { Box::from_raw(v) }));
    }
}

/// The state of the world, as often as the caller has it (10-120 a second).
/// rpm; pedal 0..1; gear (0 neutral, negative reverse); road speed in m/s;
/// clutch 0 open .. 1 shut; ignition; a torque cut of the caller's own (1 a gear
/// change, 2 his rev limiter: cuts as this car's would); coolant in deg C.
///
/// # Safety
/// `v` must be a live voice.
#[no_mangle]
pub unsafe extern "C" fn v2_set_drive(
    v: *mut V2Voice, rpm: c_float, pedal: c_float, gear: c_int, speed: c_float, clutch: c_float,
    ignition: c_int, cut: c_int, coolant_c: c_float,
) {
    if let Some(v) = unsafe { v.as_ref() } {
        for (a, x) in v.drive.iter().zip([
            rpm, pedal, gear as f32, speed, clutch, (ignition != 0) as i32 as f32, cut.clamp(0, 2) as f32, coolant_c,
        ]) {
            put(a, x);
        }
        v.fresh.store(true, Relaxed);
    }
}

/// 0 behind the car, 1 driver's seat, 2 open engine bay.
///
/// # Safety
/// `v` must be a live voice.
#[no_mangle]
pub unsafe extern "C" fn v2_set_view(v: *mut V2Voice, view: c_int) {
    if let Some(v) = unsafe { v.as_ref() } {
        v.view.store(view.clamp(0, 2) as u32, Relaxed);
    }
}

/// What stands round the car: 0 the open road, 1 a street between houses (what a
/// new voice starts in), 2 a road tunnel, 3 an underground car park.  Any time;
/// fades over 0.15 s.
///
/// # Safety
/// `v` must be a live voice.
#[no_mangle]
pub unsafe extern "C" fn v2_set_place(v: *mut V2Voice, place: c_int) {
    if let Some(v) = unsafe { v.as_ref() } {
        v.place.store(place.clamp(0, crate::place::PLACES as c_int - 1) as u32, Relaxed);
    }
}

/// layer: 0 exhaust, 1 intake, 2 metal, 3 boost.  dB, 0 = physical balance,
/// -90 or less = off.
///
/// # Safety
/// `v` must be a live voice.
#[no_mangle]
pub unsafe extern "C" fn v2_set_layer_gain(v: *mut V2Voice, layer: c_int, db: c_float) {
    if let Some(a) = unsafe { v.as_ref() }.and_then(|v| v.layer.get(layer as usize)) {
        put(a, db);
    }
}

/// How much the sound is balanced like a record: 0 (a new voice) the pressure at
/// the ear as it is, 1 the older voice's balance.  Any time; glides.
///
/// # Safety
/// `v` must be a live voice.
#[no_mangle]
pub unsafe extern "C" fn v2_set_tone(v: *mut V2Voice, amount: c_float) {
    if let Some(v) = unsafe { v.as_ref() } {
        put(&v.tone, amount);
    }
}

/// Linear playback volume, 1 = as designed.
///
/// # Safety
/// `v` must be a live voice.
#[no_mangle]
pub unsafe extern "C" fn v2_set_volume(v: *mut V2Voice, volume: c_float) {
    if let Some(v) = unsafe { v.as_ref() } {
        put(&v.volume, volume);
    }
}

/// 1: fade in, 0: fade out, over 50 ms.
///
/// # Safety
/// `v` must be a live voice.
#[no_mangle]
pub unsafe extern "C" fn v2_set_open(v: *mut V2Voice, open: c_int) {
    if let Some(v) = unsafe { v.as_ref() } {
        v.open.store(open != 0, Relaxed);
    }
}

/// Start over with a cold, silent car at the next block.  That one block
/// allocates.
///
/// # Safety
/// `v` must be a live voice.
#[no_mangle]
pub unsafe extern "C" fn v2_reset(v: *mut V2Voice) {
    if let Some(v) = unsafe { v.as_ref() } {
        v.reset.store(true, Relaxed);
    }
}

/// # Safety
/// `out` must have room for `frames * width` floats.
unsafe fn block(v: *mut V2Voice, out: *mut c_float, frames: c_int, parts: bool) -> c_int {
    let width = if parts { 2 + 2 * LAYERS } else { 2 };
    let (Some(h), false, true) = (unsafe { v.as_ref() }, out.is_null(), frames >= 0) else {
        complain("render: null pointer or negative length");
        return -1;
    };
    let out = unsafe { std::slice::from_raw_parts_mut(out, frames as usize * width) };
    if h.dead.load(Relaxed) {
        out.fill(0.0);
        complain("this voice failed earlier; create a new one");
        return -1;
    }
    let ok = guard(-1, || {
        // only the rendering thread ever touches the voice
        let voice = unsafe { &mut *h.voice.get() };
        if h.reset.swap(false, Relaxed) {
            voice.reset();
        }
        // before the drive: opening takes that drive as it comes
        voice.set_open(h.open.load(Relaxed));
        if h.fresh.swap(false, Relaxed) {
            let d: [f32; 8] = std::array::from_fn(|i| get(&h.drive[i]));
            voice.set_drive(Drive {
                rpm: d[0], pedal: d[1], gear: d[2] as i32, speed: d[3], clutch: d[4],
                ignition: d[5] != 0.0, cut: d[6] != 0.0, limit: d[6] > 1.5, coolant_c: d[7],
            });
        }
        voice.set_view(VIEWS[h.view.load(Relaxed) as usize % 3]);
        voice.set_place(h.place.load(Relaxed) as usize);
        for (l, a) in h.layer.iter().enumerate() {
            voice.set_layer_gain(l, get(a));
        }
        voice.set_tone(get(&h.tone));
        voice.set_volume(get(&h.volume));
        if parts {
            voice.render_parts(out);
        } else {
            voice.render(out);
        }
        report(h, voice, out, width);
        frames
    });
    if ok < 0 {
        // a panic in mid-block leaves the voice in an unknown state
        h.dead.store(true, Relaxed);
        out.fill(0.0);
    }
    ok
}

fn report(h: &V2Voice, voice: &Voice, out: &[f32], width: usize) {
    let b = voice.bus();
    let e: f64 = out.chunks_exact(width).map(|f| 0.5 * (f[0] as f64 * f[0] as f64 + f[1] as f64 * f[1] as f64)).sum();
    let level = 10.0 * (e / (out.len() / width).max(1) as f64).max(1e-20).log10();
    let gain = voice.master().gain_db(voice.view());
    let rpm = |w: f32| if w.is_finite() { w * 30.0 / std::f32::consts::PI } else { 0.0 };
    let s: [f32; STATUS] = [
        rpm(b.omega),
        (b.boost.p_charge * b.boost.blower_pr - v2_base::P_ATM as f32) * 1e-5,
        b.gas.p_plenum * 1e-5,
        rpm(b.boost.shaft[0]), rpm(b.boost.shaft[1]), rpm(b.boost.shaft[2]), rpm(b.boost.shaft[3]),
        voice.afterfire() as i32 as f32,
        b.ecu.throttle,
        b.ecu.exhaust_valve,
        gain,
        voice.master().trim_db(),
        level as f32 - gain + 94.0,
        voice.faults() as f32,
        b.crank_deg as f32,
        h.n_tips as f32,
        b.ecu.high_cam,
        voice.cams_turned()[1] as f32,
        voice.cams_turned()[0] as f32,
        voice.limiting() as i32 as f32,
        voice.cranking() as i32 as f32,
    ];
    for (a, x) in h.status.iter().zip(s) {
        put(a, x);
    }
}

/// `frames` of interleaved stereo.  Returns the frames written, or -1 (and
/// silence).
///
/// # Safety
/// `v` must be a live voice and `out` hold `2 * frames` floats.
#[no_mangle]
pub unsafe extern "C" fn v2_render(v: *mut V2Voice, out: *mut c_float, frames: c_int) -> c_int {
    unsafe { block(v, out, frames, false) }
}

/// As `v2_render`, ten channels wide: the mix, then exhaust, intake, metal,
/// boost, each left and right, at the level they have in the mix.
///
/// # Safety
/// `v` must be a live voice and `out` hold `10 * frames` floats.
#[no_mangle]
pub unsafe extern "C" fn v2_render_stems(v: *mut V2Voice, out: *mut c_float, frames: c_int) -> c_int {
    unsafe { block(v, out, frames, true) }
}

/// # Safety
/// `v` must be a live voice, `out` a writable `V2Status`.
#[no_mangle]
pub unsafe extern "C" fn v2_status(v: *const V2Voice, out: *mut V2Status) -> c_int {
    let (Some(v), Some(o)) = (unsafe { v.as_ref() }, unsafe { out.as_mut() }) else { return -1 };
    let s: [f32; STATUS] = std::array::from_fn(|i| get(&v.status[i]));
    // V2Status is STATUS floats in this order
    *o = unsafe { std::mem::transmute::<[f32; STATUS], V2Status>(s) };
    0
}

/// The last two turns of the crank by the angle of cylinder 0 (row 0 = its
/// firing TDC), `n_rows` (256 at most) rows of 8 floats: see `scope`.  Call it on
/// the thread that renders, between two blocks.  Returns the rows written, -1 on
/// failure.
///
/// # Safety
/// `v` must be a live voice and `out` hold `8 * n_rows` floats.
#[no_mangle]
pub unsafe extern "C" fn v2_scope(v: *const V2Voice, out: *mut c_float, n_rows: c_int) -> c_int {
    let (Some(h), false, true) = (unsafe { v.as_ref() }, out.is_null(), n_rows >= 0) else { return -1 };
    if h.dead.load(Relaxed) {
        return -1;
    }
    let rows = unsafe { &*h.voice.get() }.scope().rows();
    let n = (n_rows as usize).min(rows.len());
    unsafe { std::ptr::copy_nonoverlapping(rows.as_ptr() as *const f32, out, n * crate::scope::COLUMNS) };
    n as c_int
}
