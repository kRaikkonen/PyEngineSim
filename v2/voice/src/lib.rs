//! The whole voice: glue, listener, output stage, C ABI.
//!
//! ```text
//! Voice = drive tracking -> Core (crank, ecu, boost, gas, metal)
//!         -> Listener (chase / cabin / bay) -> Master (playback)
//! ```

pub mod abi;
pub mod bay;
pub mod cabin;
pub mod crank;
pub mod faces;
pub mod listener;
pub mod master;
pub mod place;
pub mod scope;
pub mod ride;
pub mod scene;
pub mod shape;
pub mod shell;
pub mod tail;
pub mod tone;
pub mod track;
pub mod wav;

use crank::Crank;
use listener::Listener;
use master::{Calibration, Master};
use scene::{Ears, LAYERS};
use track::Track;
use v2_base::{Bus, Cfg, Drive, Rig};
use v2_boost::{Boost, Ecu};
use v2_gas::Gas;
use scope::Scope;
use v2_metal::Metal;

/// Where the ear is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// behind the car, following it
    Chase,
    /// the driver's seat (single-seater: roll-hoop camera)
    Cabin,
    /// beside the open engine bay
    Bay,
}

pub const VIEWS: [View; 3] = [View::Chase, View::Cabin, View::Bay];

/// The car itself, without an ear.
pub struct Core {
    pub bus: Bus,
    crank: Crank,
    ecu: Ecu,
    boost: Boost,
    gas: Gas,
    metal: Metal,
}

impl Core {
    pub fn new(cfg: &Cfg, rig: &Rig, sr: f64) -> Core {
        Core {
            bus: Bus::default(),
            crank: Crank::new(cfg.flywheel_inertia, sr),
            ecu: Ecu::new(cfg, rig, sr),
            boost: Boost::new(cfg, rig, sr),
            gas: Gas::new(cfg, rig, sr),
            metal: Metal::new(cfg, rig, sr),
        }
    }
    /// One sample, at a drive that is already smooth.
    #[inline]
    pub fn step(&mut self, d: Drive) {
        let b = &mut self.bus;
        b.drive = d;
        self.crank.step(b, d.rpm as f64);
        self.ecu.step(b);
        self.boost.step(b);
        self.gas.step(b);
        self.metal.step(b);
    }
}

/// A car and an ear for it.  The ear takes the mouths as wide as the gas has them:
/// the cfg's radius, which is all `Rig` knows, is a header's.
pub fn together(cfg: &Cfg, rig: &Rig, sr: f64) -> (Core, Listener) {
    let core = Core::new(cfg, rig, sr);
    let mut rig = rig.clone();
    rig.tips.iter_mut().zip(core.gas.mouths()).for_each(|(t, r)| t.radius = r);
    let ear = Listener::new(cfg, &rig, sr);
    (core, ear)
}

pub struct Voice {
    core: Core,
    drive: Drive,
    rpm: Track,
    pedal: Track,
    speed: Track,
    listener: Listener,
    master: Master,
    cfg: Cfg,
    rig: Rig,
    calibration: Option<Calibration>,
    sr: f64,
    parts: Ears,
    /// times a non-finite sample forced a rebuild
    faults: u32,
    /// samples since a charge went into the exhaust unlit
    unlit: u32,
    clock: usize,
    scope: Scope,
}

impl Voice {
    pub fn new(cfg: &Cfg, sr: f64) -> Voice {
        let rig = Rig::new(cfg);
        // levels are the car's as it was built: a louder exhaust is a louder one
        let mut stock = cfg.clone();
        stock.exhaust_design = None;
        let cal = Calibration::run(&stock, &Rig::new(&stock), sr);
        let now = cfg.exhaust_design.is_some().then(|| Calibration::run(cfg, &rig, sr));
        let mut v = Voice::with(cfg, rig, Some(cal), sr);
        if let Some(now) = now {
            v.compare(&now);
        }
        v
    }
    /// This car is not as it was built, and `now` is its own silent run: see
    /// `master`.  Returns how much louder it is played from where one listens, dB.
    pub fn compare(&mut self, now: &Calibration) -> f64 {
        let Some(was) = &self.calibration else { return 0.0 };
        self.master.compare(was, now);
        was.louder(now, (self.master.amount >= 0.5) as usize, self.listener.view() as usize)
    }
    /// How much of what a quiet room takes from the sound is given back: 0 none of
    /// it .. 1 (see `tone`).
    pub fn set_tone(&mut self, amount: f32) {
        if amount.is_finite() {
            self.master.amount = amount.clamp(0.0, 1.5);
        }
    }
    /// With the result of an earlier silent run (it hardly depends on the rate).
    pub fn calibrated(cfg: &Cfg, cal: Calibration, sr: f64) -> Voice {
        Voice::with(cfg, Rig::new(cfg), Some(cal), sr)
    }
    /// Without the silent calibration run: playback at a fixed 1 Pa = -26 dBFS.
    pub fn uncalibrated(cfg: &Cfg, sr: f64) -> Voice {
        Voice::with(cfg, Rig::new(cfg), None, sr)
    }
    /// For measuring: the samples are the pressure at the ear in pascal, with
    /// no playback curve, trim or ceiling.
    pub fn in_pascal(cfg: &Cfg, sr: f64) -> Voice {
        let mut v = Voice::uncalibrated(cfg, sr);
        v.master = Master::flat(cfg, sr);
        v.listener.start_in(0);
        v
    }
    fn with(cfg: &Cfg, rig: Rig, calibration: Option<Calibration>, sr: f64) -> Voice {
        let (core, mut listener) = together(cfg, &rig, sr);
        listener.start_in(place::DEFAULT);
        Voice {
            core,
            drive: Drive::default(),
            rpm: Track::new(true, 0.003, sr),
            pedal: Track::new(false, 0.002, sr),
            speed: Track::new(true, 0.020, sr),
            listener,
            master: Master::new(cfg, calibration.as_ref(), sr),
            cfg: cfg.clone(),
            rig,
            calibration,
            sr,
            parts: [[0.0; 2]; LAYERS],
            faults: 0,
            unlit: u32::MAX,
            clock: 0,
            scope: Scope::default(),
        }
    }

    /// The caller's latest word, as often as he likes (10-120 a second).
    pub fn set_drive(&mut self, d: Drive) {
        let ok = |x: f32, lo: f32, hi: f32, old: f32| if x.is_finite() { x.clamp(lo, hi) } else { old };
        let old = self.drive;
        self.drive = Drive {
            rpm: ok(d.rpm, 0.0, 30_000.0, old.rpm),
            pedal: ok(d.pedal, 0.0, 1.0, old.pedal),
            speed: ok(d.speed, 0.0, 200.0, old.speed),
            clutch: ok(d.clutch, 0.0, 1.0, old.clutch),
            coolant_c: ok(d.coolant_c, -40.0, 150.0, old.coolant_c),
            ..d
        };
        self.rpm.set(self.drive.rpm as f64);
        self.pedal.set(self.drive.pedal as f64);
        self.speed.set(self.drive.speed as f64);
    }
    pub fn set_view(&mut self, v: View) {
        self.listener.set_view(v);
    }
    /// What stands round the car: 0 the open road, 1 a street between houses (a
    /// new voice's), 2 a road tunnel, 3 an underground car park.  Fades over
    /// 0.15 s; the direct sound is the same in all of them.
    pub fn set_place(&mut self, place: usize) {
        // nothing has been heard yet: no need to fade
        if self.clock == 0 {
            self.listener.start_in(place);
        }
        self.listener.set_place(place);
    }
    pub fn place(&self) -> usize {
        self.listener.place()
    }
    /// Playback gain of one part (scene::EXHAUST ..), dB.  0 = as physics has it.
    pub fn set_layer_gain(&mut self, layer: usize, db: f32) {
        if layer < LAYERS && db.is_finite() {
            self.master.layer[layer] = if db <= -90.0 { 0.0 } else { 10f32.powf(db.min(24.0) / 20.0) };
        }
    }
    pub fn set_volume(&mut self, v: f32) {
        if v.is_finite() {
            self.master.volume = v.clamp(0.0, 8.0);
        }
    }
    /// Fade in (true) or out (false) over 50 ms.  Opening after a rest takes
    /// the next drive as it comes: what was last heard is old.
    pub fn set_open(&mut self, open: bool) {
        if open && !self.master.open {
            self.rpm.snap_next();
            self.pedal.snap_next();
            self.speed.snap_next();
        }
        self.master.open = open;
    }
    /// True once a fade-out has finished.
    pub fn silent(&self) -> bool {
        !self.master.open && self.master.level() <= 0.0
    }

    /// Back to a cold start: fades in anew, and takes the next drive as it
    /// comes.  Allocates; not for the audio thread.
    pub fn reset(&mut self) {
        self.core = Core::new(&self.cfg, &self.rig, self.sr);
        self.listener.clear_all();
        self.master.rest();
        self.rpm.snap_next();
        self.pedal.snap_next();
        self.speed.snap_next();
    }

    /// One stereo sample, as played.
    pub fn step(&mut self) -> [f32; 2] {
        let rpm = self.rpm.step();
        let d = Drive {
            rpm: rpm.max(0.0) as f32,
            pedal: self.pedal.step().clamp(0.0, 1.0) as f32,
            speed: self.speed.step().max(0.0) as f32,
            ..self.drive
        };
        self.core.step(d);
        let b = &self.core.bus;
        self.scope.step(b, &self.core.gas);
        // one cylinder is looked at per sample; a command lasts a whole cycle
        self.unlit = self.unlit.saturating_add(1);
        self.clock = self.clock.wrapping_add(1);
        let c = &b.ecu.cyl[self.clock % self.rig.n];
        if !c.spark && c.fuel > 0.0 && rpm > 100.0 && !self.rig.diesel {
            self.unlit = 0;
        }
        let (view, from) = (self.listener.view(), self.listener.came_from());
        let (g, h) = self.master.gains(rpm, view, from);
        let ears = self.listener.step_scaled(b, g, h);
        let (out, parts) = self.master.play(ears);
        if !(out[0] + out[1]).is_finite() {
            return self.recover();
        }
        self.parts = parts;
        out
    }

    /// A number went bad somewhere.  Silence and a fresh car beat noise.
    #[cold]
    fn recover(&mut self) -> [f32; 2] {
        self.faults += 1;
        self.reset();
        self.rpm.set(self.drive.rpm as f64);
        self.pedal.set(self.drive.pedal as f64);
        self.speed.set(self.drive.speed as f64);
        self.parts = [[0.0; 2]; LAYERS];
        [0.0; 2]
    }

    /// The four parts of the last sample as played (before the ceiling): they
    /// add up to it.
    pub fn parts(&self) -> &Ears {
        &self.parts
    }
    pub fn bus(&self) -> &Bus {
        &self.core.bus
    }
    /// The last two turns of the crank, by the angle of cylinder 0.
    pub fn scope(&self) -> &Scope {
        &self.scope
    }
    /// Exhaust cam later, intake cam earlier than parked (crank deg).
    pub fn cams_turned(&self) -> [f64; 2] {
        self.core.gas.cams_turned(self.core.bus.ecu.vvt as f64)
    }
    pub fn limiting(&self) -> bool {
        self.core.ecu.limiting()
    }
    pub fn cranking(&self) -> bool {
        self.core.ecu.cranking()
    }
    pub fn faults(&self) -> u32 {
        self.faults
    }
    /// A charge went into the exhaust unlit within the last 0.15 s (that is
    /// what cracks and bangs come from).
    pub fn afterfire(&self) -> bool {
        (self.unlit as f64) < 0.15 * self.sr
    }
    pub fn calibration(&self) -> Option<&Calibration> {
        self.calibration.as_ref()
    }
    pub fn master(&self) -> &Master {
        &self.master
    }
    pub fn view(&self) -> View {
        self.listener.view()
    }

    /// A block of interleaved stereo.
    pub fn render(&mut self, out: &mut [f32]) {
        let _quiet = NoDenormals::new();
        for f in out.chunks_exact_mut(2) {
            f.copy_from_slice(&self.step());
        }
    }
    /// A block of 10 channels: the mix, then exhaust, intake, metal, boost.
    pub fn render_parts(&mut self, out: &mut [f32]) {
        let _quiet = NoDenormals::new();
        for f in out.chunks_exact_mut(2 + 2 * LAYERS) {
            f[..2].copy_from_slice(&self.step());
            for (l, p) in self.parts.iter().enumerate() {
                f[2 + 2 * l..4 + 2 * l].copy_from_slice(p);
            }
        }
    }
}

/// Flush denormals to zero while a block is rendered, and put the caller's
/// setting back afterwards.  Per thread; hold it while calling `Voice::step`.
pub struct NoDenormals(#[allow(dead_code)] u64);

#[allow(clippy::new_without_default)]
impl NoDenormals {
    #[cfg(target_arch = "x86_64")]
    pub fn new() -> NoDenormals {
        let mut old: u32 = 0;
        unsafe {
            std::arch::asm!("stmxcsr [{}]", in(reg) &mut old, options(nostack, preserves_flags));
            let new = old | 0x8040;
            std::arch::asm!("ldmxcsr [{}]", in(reg) &new, options(nostack, preserves_flags));
        }
        NoDenormals(old as u64)
    }
    #[cfg(target_arch = "aarch64")]
    pub fn new() -> NoDenormals {
        let old: u64;
        unsafe {
            std::arch::asm!("mrs {}, fpcr", out(reg) old);
            std::arch::asm!("msr fpcr, {}", in(reg) old | (1 << 24));
        }
        NoDenormals(old)
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    pub fn new() -> NoDenormals {
        NoDenormals(0)
    }
}

impl Drop for NoDenormals {
    fn drop(&mut self) {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let old = self.0 as u32;
            std::arch::asm!("ldmxcsr [{}]", in(reg) &old, options(nostack, preserves_flags));
        }
        #[cfg(target_arch = "aarch64")]
        unsafe {
            std::arch::asm!("msr fpcr, {}", in(reg) self.0);
        }
    }
}
