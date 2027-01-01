//! The engine control unit (or, on an old car, the carburettor, distributor
//! and driver's foot that do its work).

pub mod character;
mod cuts;
mod overrun;

use crate::maths::*;
use character::{Character, FuelSystem};
use cuts::{RevLimiter, ShiftCut, ShiftDemand, ShiftStyle};
use overrun::{Overrun, Stray};
use v2_base::dsp::Rng;
use v2_base::{Bus, Cfg, CycleCmd, Kind, Rig, MAX_CYL, P_ATM};

/// Crank angle after its firing TDC at which a cylinder's next cycle is
/// decided: intake valve open, and before even an early (Miller) closing.
const DECIDE_DEG: f64 = 460.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Stopped,
    /// starter turning; fuel and spark wait until the ecu knows the phase
    Cranking,
    Running,
}

const NO_FIRE: CycleCmd = CycleCmd { fuel: 0.0, spark: false, spark_adv_deg: 10.0, lambda: 1.0 };

pub struct Ecu {
    ch: Character,
    awake: bool,
    n: usize,
    /// (deciding angle, cylinder), sorted; the next one due
    events: Vec<(f64, usize)>,
    next: usize,
    last_deg: f64,
    /// place of each cylinder in the order in which cylinders are dropped
    rank: [f64; MAX_CYL],
    phase: Phase,
    turned: f64,
    running_for: f64,
    run_above: f64,

    idle: f64,
    redline: f64,
    spark: f64,
    fast_burn: f64,
    knock: f64,
    p_rated: f64,
    switch_rpm: f64,
    /// plenum pressure re ambient that asks for the big lobes
    switch_load: f64,
    by_load: bool,
    one_cam: bool,
    flap_rpm: f64,

    /// air an idling cycle is to get, per rpm (kg/s)
    idle_flow: f64,
    p_slow: Glide,
    air_slow: Glide,
    load: Glide,
    idle_air: f64,
    /// lift demand that gives the idle charge, where the lift is the throttle
    idle_lift: f64,
    /// what the overrun needs on top of the idle air x rpm
    roll: f64,
    plate: Glide,
    vvt: Glide,
    cam: Glide,
    on_high_cam: bool,
    flap: Glide,
    flap_hold: f64,
    overrun: Overrun,
    limiter: RevLimiter,
    limit_share: f64,
    shift: ShiftCut,
    demand: ShiftDemand,
    /// this cylinder-to-cylinder scatter is built in: injectors, runners
    trim: [f64; MAX_CYL],
    rng: Rng,
    dt: f64,
}

impl Ecu {
    pub fn new(c: &Cfg, rig: &Rig, sr: f64) -> Ecu {
        let ch = Character::new(c, rig);
        let n = rig.n.min(MAX_CYL);
        let mut events: Vec<(f64, usize)> = (0..n).map(|k| ((rig.fire_deg[k] + DECIDE_DEG).rem_euclid(720.0), k)).collect();
        events.sort_by(|a, b| a.0.total_cmp(&b.0));
        // drop cylinders spread over the cycle: step through the firing order
        // by about 0.62 n
        let step = (1..=n).filter(|s| gcd(*s, n) == 1).min_by_key(|s| ((*s as f64 - 0.62 * n as f64).abs() * 100.0) as i64).unwrap_or(1);
        let mut rank = [0.0; MAX_CYL];
        for i in 0..n {
            rank[events[(i * step) % n].1] = (i as f64 + 0.5) / n as f64;
        }
        let mut rng = Rng::new(0xec0 + n as u64);
        let trim = std::array::from_fn(|_| rng.gauss().clamp(-2.0, 2.0));
        let idle = c.idle_rpm.clamp(200.0, 0.6 * c.redline_rpm);
        let cr = c.cylinders[0].compression_ratio;
        Ecu {
            n,
            events,
            next: 0,
            last_deg: 0.0,
            rank,
            phase: Phase::Stopped,
            turned: 0.0,
            running_for: 0.0,
            run_above: (0.55 * idle).max(1.35 * c.starter_speed_rpm).min(0.8 * idle),
            idle,
            redline: c.redline_rpm,
            spark: c.spark_advance_deg,
            // the burn takes a nearly constant angle only while turbulence
            // keeps up; above ~9000 rpm the spark must run ahead of it
            fast_burn: 1.0 + 0.35 * (c.redline_rpm / 9000.0 - 1.0).clamp(0.0, 1.5),
            // retard per unit of charge above ambient; pre-chamber jets burn
            // the end gas before it can knock; high compression knocks sooner
            knock: if c.prechamber_ignition { 0.0 } else { 7.0 + 0.8 * (cr - 9.5).clamp(-2.0, 4.0) },
            p_rated: P_ATM + c.boost_bar.max(0.0) * 1e5,
            switch_rpm: c.switch_rpm(),
            // Honda: not at a small throttle, where the big lobes only burn
            // fuel.  Without a figure 0.55 (estimate, 0.4-0.8)
            switch_load: if c.cam_switch_load > 0.0 { c.cam_switch_load } else { 0.55 },
            by_load: c.switched_by_load(),
            one_cam: c.one_cam(),
            flap_rpm: c.muffler_valve_rpm,
            idle_flow: ch.idle_fill * 1.185 * rig.swept_total() / 120.0,
            p_slow: Glide::new(P_ATM, 0.12, sr),
            air_slow: Glide::new(0.0, 0.08, sr),
            load: Glide::new(1.0, 0.04, sr),
            // what the last drive had taught it: a plate is chosen for ~75 m/s
            // at the redline, and at idle its slit is choked
            idle_air: 0.63 * ch.idle_fill * idle / c.redline_rpm,
            idle_lift: 0.002,
            roll: 1.0,
            plate: Glide::new(0.63 * ch.idle_fill * idle / c.redline_rpm, if ch.by_wire { 0.030 } else { 0.012 }, sr),
            vvt: Glide::new(0.0, 0.10, sr),
            // Two lobes: the oil pressure behind the lock pins (or the current
            // in a cam piece's actuator), which passes the pins' springs 12 ms
            // after the valve opens; each cylinder's pin then goes in or out
            // whole when its valves are next shut (gas, cams.rs): one to two
            // turns of the cams in all.  An eccentric shaft goes from least to
            // full lift in ~0.3 s.
            cam: Glide::new(0.0, if ch.two_lobes { 0.018 } else { 0.10 }, sr),
            on_high_cam: false,
            flap: Glide::new(if ch.flap { 0.0 } else { 1.0 }, 0.12, sr),
            flap_hold: 0.0,
            overrun: Overrun::new(&ch, idle, c.redline_rpm, sr),
            limiter: RevLimiter::new(&ch, c, if rig.kind == Kind::Rotary { rig.swept_total() } else { c.displacement() }, sr),
            limit_share: 0.0,
            shift: ShiftCut::new(&ch, c, sr),
            demand: ShiftDemand::default(),
            trim,
            rng,
            dt: 1.0 / sr,
            ch,
            awake: false,
        }
    }

    /// The rev limiter (this one or the caller's) is holding cylinders back.
    pub fn limiting(&self) -> bool {
        self.limit_share > 0.0
    }
    pub fn cranking(&self) -> bool {
        self.phase == Phase::Cranking
    }
    pub fn character(&self) -> &Character {
        &self.ch
    }

    /// One sample.  Reads drive, crank and last sample's gas; writes bus.ecu.
    pub fn step(&mut self, bus: &mut Bus) {
        let dt = self.dt;
        let rpm = sane(bus.drive.rpm, 0.0, 30e3, 0.0);
        let pedal = sane(bus.drive.pedal, 0.0, 1.0, 0.0);
        let x = rpm / self.redline;
        let cold = smooth(70.0, 5.0, sane(bus.drive.coolant_c, -40.0, 130.0, 90.0));
        let p = self.p_slow.to(sane(bus.gas.p_plenum, 2e3, 1e6, P_ATM));
        let air = self.air_slow.to(sane(bus.gas.air, 0.0, 5.0, 0.0));
        let load = self.load.to(sane(bus.gas.p_plenum, 2e3, 1e6, P_ATM) / P_ATM);
        let on = bus.drive.ignition;

        // --- is it running? ---------------------------------------------------
        let deg = if (0.0..720.0).contains(&bus.crank_deg) {
            bus.crank_deg
        } else if bus.crank_deg.is_finite() {
            bus.crank_deg.rem_euclid(720.0)
        } else {
            self.last_deg
        };
        let mut moved = deg - self.last_deg;
        if moved < -360.0 {
            moved += 720.0;
        }
        self.phase = match self.phase {
            _ if rpm < 40.0 => {
                self.turned = 0.0;
                Phase::Stopped
            }
            // met already turning (a render that starts at speed)
            Phase::Stopped if rpm > self.run_above => Phase::Running,
            Phase::Stopped => Phase::Cranking,
            Phase::Cranking if rpm > self.run_above => Phase::Running,
            s => s,
        };
        if self.phase == Phase::Cranking && (0.0..180.0).contains(&moved) {
            self.turned += moved;
        }
        if !self.awake || self.phase == Phase::Stopped {
            // nothing left over from another life of the bus; and an engine
            // met at speed is already firing
            let was = self.phase;
            for k in 0..self.n {
                bus.ecu.cyl[k] = if was == Phase::Running { self.decide(k, rpm, pedal, x, load, cold, on) } else { NO_FIRE };
            }
            self.awake = true;
        }
        self.running_for = if self.phase == Phase::Running && on { self.running_for + dt } else { 0.0 };

        // --- modes ------------------------------------------------------------
        self.overrun.step(rpm, pedal, x, load);
        self.limit_share = self.limiter.step(rpm, pedal, bus.drive.gear, sane(bus.drive.clutch, 0.0, 1.0, 1.0));
        // the caller's own limiter works as this car's would; never twice
        let cut = bus.drive.cut && pedal > 0.05;
        let theirs = bus.drive.limit && pedal > 0.05 || self.shift.limits(cut, rpm, self.redline);
        self.demand = self.shift.step(cut && !bus.drive.limit, rpm);
        if theirs {
            self.limit_share = 1.0;
        }

        // --- plate --------------------------------------------------------------
        let plate = self.plate_for(rpm, pedal, x, p, air, cold, on);
        bus.ecu.throttle = self.plate.to(plate) as f32;

        // --- cams and flap --------------------------------------------------------
        if self.ch.phaser {
            // As carmakers describe their maps (Toyota on VVT-i): parked at
            // idle; next to no overlap at light load, where it would only
            // smother the fire; more at medium load, for the burnt gas and the
            // smaller pumping loss; at full load the intake shuts early at low
            // and medium speed and late at high speed (cfg.rs has the line).
            // One cam in the block turns late at medium load for the same
            // reasons (estimate, 10-30 deg), and is home for the rest.
            let full = Cfg::phaser_at_full_load(self.one_cam, x);
            let some = 0.10 + 0.40 * smooth(0.35, 0.70, load);
            let part = if self.one_cam { some } else { some * full / 0.80 };
            let want = smooth(1.3 * self.idle, 2.2 * self.idle, rpm) * (part + (full - part) * smooth(0.70, 0.95, load));
            bus.ecu.vvt = self.vvt.to(want) as f32;
        }
        if self.ch.two_lobes {
            // 3 % hysteresis in speed (200 rpm at 6000), a third in load
            let (speed, less) = if self.on_high_cam { (0.97, 0.64) } else { (1.0, 1.0) };
            let loaded = load > less * self.switch_load;
            self.on_high_cam = if self.by_load {
                // economy lobes: for part load only, and only while there is
                // time to breathe through them (estimate, 0.5-0.7)
                loaded || (x > 0.6 * speed && load > less * 0.5)
            } else {
                rpm > speed * self.switch_rpm && loaded
            };
            bus.ecu.high_cam = self.cam.to(self.on_high_cam as u8 as f64) as f32;
        } else if self.ch.lift_throttled {
            // full lift is only worth its friction near full load
            let foot = pow(pedal.max(1e-9), 0.8).max(smooth(0.5, 1.2, x) * pedal);
            bus.ecu.high_cam = self.cam.to(self.idle_lift + (1.0 - self.idle_lift) * foot) as f32;
        }
        bus.ecu.exhaust_valve = self.flap_for(rpm, pedal, x) as f32;

        // --- cylinders whose next cycle is decided in this sample -------------------
        if (0.0..180.0).contains(&moved) {
            for _ in 0..self.n {
                let (at, k) = self.events[self.next];
                let mut ahead = at - self.last_deg;
                if ahead <= 0.0 {
                    ahead += 720.0;
                }
                if ahead > moved {
                    break;
                }
                bus.ecu.cyl[k] = self.decide(k, rpm, pedal, x, load, cold, on);
                self.next = (self.next + 1) % self.n;
            }
        } else {
            // the crank was set to another place: find our own again
            self.next = self.events.iter().position(|e| e.0 > deg).unwrap_or(0);
        }
        self.last_deg = deg;
    }

    /// Plate opening wanted (share of its bore's area).
    #[inline]
    fn plate_for(&mut self, rpm: f64, pedal: f64, x: f64, p: f64, air: f64, cold: f64, on: bool) -> f64 {
        if self.ch.fuel == FuelSystem::Diesel {
            return 1.0;
        }
        let (mut e, mut settled) = (0.0, 1.0);
        if self.phase == Phase::Running && on {
            // The speed is given here, so what a real idle control ends up
            // with is a charge: it holds the air flow, working on the
            // logarithm of the opening, so that it does not matter how large
            // the plate is.
            let want = self.idle_flow * rpm * (1.0 + 0.30 * cold);
            e = ((want - air) / want.max(1e-6)).clamp(-1.0, 1.0);
            settled = smooth(0.2, 0.8, self.running_for);
            if self.ch.lift_throttled {
                // The valves throttle; the plate only keeps ~5 kPa of vacuum
                // for the crankcase and the tank -- unless the least lift
                // still lets too much in: then it is an ordinary idle.
                let open = (95e3 - p) / 95e3 * 4.0;
                if pedal < 0.02 && rpm < 1.25 * self.idle && (e < 0.0 || p > 90e3) {
                    self.idle_lift = (self.idle_lift * (1.0 + 3.0 * settled * e * self.dt)).clamp(0.001, 0.25);
                }
                e = if self.idle_lift < 0.00101 { e.min(open) } else { open }.clamp(-1.0, 1.0);
            }
            if pedal < 0.02 && rpm < 1.25 * self.idle && settled > 0.0 {
                self.idle_air = (self.idle_air * (1.0 + 3.0 * settled * e * self.dt)).clamp(0.0006, 0.30);
                self.roll = 1.0;
            } else if pedal < 0.02 {
                // Rolling on a shut plate the plenum is kept off the bottom:
                // below 20-25 kPa an engine draws oil past its rings, so a
                // by-wire plate holds ~30 kPa and older cars carry a
                // deceleration valve or a dashpot that opens at ~24.
                let floor = if self.ch.by_wire { 30e3 } else { 24e3 };
                // (while the plenum is still emptying there is nothing to learn)
                let short = if p > 1.5 * floor && self.overrun.closed_for < 0.4 { 0.0 } else { ((floor - p) / floor).clamp(-1.0, 1.0) };
                self.roll = (self.roll * (1.0 + 10.0 * short * self.dt)).clamp(0.3, 12.0);
            }
        } else if self.phase != Phase::Running {
            // cranking air: whatever the controller had, and a little more
            return (1.6 * self.idle_air).clamp(0.02, 0.3);
        }
        // idle air per turn fills the plenum to 25-28 kPa; the overrun's floor
        // needs so much more or less of it
        let roll = if self.ch.by_wire { 0.8 } else { 0.65 };
        let near_idle = smooth(1.6 * self.idle, 1.2 * self.idle, rpm) * settled;
        let base = self.idle_air * (1.0 + 0.3 * e * near_idle) * (1.3 - 0.3 * settled) * (roll * rpm / self.idle * self.roll).clamp(1.0, 40.0) * (1.0 + 0.5 * self.overrun.easing());
        // an electric plate gives the torque asked for: at low revs a small
        // opening already fills the engine.  A cable opens what it opens.
        let foot = pedal.max(1e-9);
        let ask = if self.ch.lift_throttled {
            pow(foot, 0.45)
        } else if self.ch.by_wire {
            pow(foot, (1.9 - 0.8 * x).max(1.0))
        } else {
            pow(foot, 1.3)
        };
        let mut plate = ask * self.demand.plate;
        if self.limit_share > 0.0 && self.ch.by_wire && !self.ch.race {
            plate *= 1.0 - 0.6 * self.limit_share;
        }
        let base = (base + self.overrun.extra_air(x)).min(0.35);
        (base + (1.0 - base) * plate).clamp(0.0, 1.0)
    }

    #[inline]
    fn flap_for(&mut self, rpm: f64, pedal: f64, x: f64) -> f64 {
        if !self.ch.flap {
            return 1.0;
        }
        if self.flap_rpm > 0.0 {
            return self.flap.to(smooth(self.flap_rpm - 150.0, self.flap_rpm + 150.0, rpm));
        }
        // Without a number in the cfg: shut while the engine is quiet, for the
        // town and the noise test; open once the flow would otherwise choke in
        // the silencer, i.e. for load, and for revs only under some load.
        let wide = smooth(0.40, 0.65, pedal).max(smooth(0.50, 0.68, x) * smooth(0.10, 0.25, pedal));
        // a gear change does not make it slam; its motor needs ~0.3 s
        self.flap_hold = if wide > 0.5 { 0.6 } else { (self.flap_hold - self.dt).max(0.0) };
        self.flap.to(if self.flap_hold > 0.0 { wide.max(0.8) } else { wide })
    }

    /// Everything one cylinder is told about its next cycle.
    fn decide(&mut self, k: usize, rpm: f64, pedal: f64, x: f64, load: f64, cold: f64, on: bool) -> CycleCmd {
        let fed = match self.phase {
            Phase::Stopped => false,
            // a turn and a bit until the cam signal has been seen
            Phase::Cranking => self.turned > 450.0,
            Phase::Running => true,
        };
        if !on || !fed {
            return NO_FIRE;
        }
        let since = 120.0 / (rpm.max(40.0) * self.n as f64);
        let cut = self.rank[k] < self.overrun.cut;
        if self.ch.fuel == FuelSystem::Diesel {
            return self.decide_diesel(k, pedal, x, load, cold, cut);
        }
        let cranking = self.phase == Phase::Cranking;
        let idling = if pedal < 0.02 { smooth(1.5 * self.idle, 1.15 * self.idle, rpm) } else { 0.0 };

        // --- spark: best torque, less what knock forbids ----------------------------
        let mut adv = self.spark * self.fast_burn * (0.52 + 0.53 * x.max(0.0).sqrt());
        // a thin charge burns slowly
        adv += 17.0 * (1.0 - load).clamp(0.0, 0.8);
        adv -= self.knock * (load - 1.0).max(0.0);
        // idle runs with torque in hand; big overlap needs more advance to burn
        let idle_adv = 9.0 + 2.2 * self.ch.idle_scatter;
        adv += (idle_adv - adv) * idling;
        if !matches!(self.ch.fuel, FuelSystem::Carburettor) && !self.ch.race {
            // cold catalyst: heat goes down the pipe instead of onto the piston
            adv -= 14.0 * cold * idling * smooth(40.0, 20.0, self.running_for);
        }
        adv -= 12.0 * self.overrun.easing();
        adv -= self.demand.retard;
        // cycle-to-cycle scatter is worst where the charge holds most residuals
        let ragged = self.ch.idle_scatter * (0.25 + 0.75 * idling) * (1.0 + 0.8 * cold);
        adv += ragged * self.rng.gauss().clamp(-2.5, 2.5);

        // --- mixture ------------------------------------------------------------
        let rich = match self.ch.fuel {
            _ if self.ch.race => 0.87,
            FuelSystem::Carburettor => 0.86,
            FuelSystem::Mechanical => 0.87,
            _ => 0.89,
        };
        let part = if self.ch.fuel == FuelSystem::Carburettor { 0.96 } else { 1.0 };
        let mut lambda = part + (rich - part) * smooth(0.72, 0.95, load);
        // boost is cooled with fuel
        lambda -= 0.07 * smooth(1.2, 2.0, load);
        if self.ch.idle_scatter > 2.0 {
            lambda -= 0.08 * idling;
        }
        lambda -= 0.12 * cold;
        lambda *= 1.0 + 0.012 * self.trim[k];
        let mut fuel = 1.0;
        let mut spark = true;

        if cranking || self.running_for < 0.8 {
            // start: a rich dose, little advance, and some cycles that miss
            // while the walls are still dry
            let early = if cranking { 1.0 } else { 1.0 - self.running_for / 0.8 };
            lambda -= 0.12 * early;
            adv += (6.0 - adv) * early;
            if cranking && self.rng.uniform() < 0.25 {
                spark = false;
            }
        }

        // --- things that take the cycle away ------------------------------------------
        if idling > 0.5 && self.rng.uniform() < self.ch.idle_misfire * (1.0 + 2.0 * cold) {
            // mostly a burn that dies half way, sometimes nothing at all
            if self.rng.uniform() < 0.3 {
                spark = false;
            } else {
                fuel = 0.55;
            }
        }
        if cut {
            fuel = 0.0;
        }
        if pedal < 0.02 {
            match self.overrun.stray(since, x, &mut self.rng) {
                Some(Stray::Late { adv: a, fuel: f }) => {
                    (spark, adv, fuel) = (true, a, f);
                    lambda = lambda.min(0.92);
                }
                Some(Stray::Unlit { fuel: f }) => {
                    (spark, fuel) = (false, f);
                    lambda = lambda.min(0.90);
                }
                None => {}
            }
        }
        // the limiter's dropped cylinders move round, so that none runs cold
        if self.limit_share > 0.0 {
            let turn = (self.rank[k] + 0.37 * (self.running_for * rpm / 120.0).floor()).fract();
            if turn < self.limit_share {
                match self.ch.limiter {
                    character::Limiter::Hard => spark = false,
                    character::Limiter::Soft => fuel = 0.0,
                }
            }
        }
        if self.rank[k] < self.demand.drop_share {
            if self.demand.keep_fuel {
                spark = false;
                // a road ecu lets a little through, a race box all of it
                if self.shift.style == ShiftStyle::Overlap {
                    // One full charge of a boosted 0.5 l cylinder is 4 kJ, which
                    // lit at once in the headers would be 4 bar.  The note
                    // of a quick change takes a few hundred joules.
                    fuel *= 0.12 * self.ch.crackle_strength;
                }
            } else {
                fuel = 0.0;
            }
        }
        CycleCmd {
            fuel: fuel as f32,
            spark,
            spark_adv_deg: adv.clamp(-45.0, 60.0) as f32,
            lambda: lambda.clamp(0.65, 1.1) as f32,
        }
    }

    /// No plate and no spark: the rack sets the torque, the air is whatever
    /// the turbo gives, and smoke limits the dose.
    fn decide_diesel(&mut self, k: usize, pedal: f64, x: f64, load: f64, cold: f64, cut: bool) -> CycleCmd {
        // idling takes ~1.5 bar indicated whatever the boost at the other end:
        // 0.15 of what the engine burns without any
        let least = 0.155 * P_ATM / self.p_rated + 0.02 * cold;
        let q = least + (1.0 - least) * pedal.powf(1.2);
        let air = load * P_ATM / self.p_rated;
        // 1.35 at rated load (range 1.25-1.5)
        let mut lambda = (1.35 * air / q).clamp(1.28, 9.0) * (1.0 + 0.02 * self.trim[k]);
        let mut fuel = if cut { 0.0 } else { 1.0 };
        if self.limit_share > 0.0 {
            // a governor runs the dose down, it does not chop
            lambda *= 1.0 + 6.0 * self.limit_share;
        }
        if self.rank[k] < self.demand.drop_share {
            fuel = 0.0;
        }
        lambda *= 1.0 + 0.10 * self.demand.retard;
        // start of the main injection.  Late at idle, where a pilot has made
        // the chamber hot and the burn soft; earlier with speed
        let adv = 3.0 + 10.0 * x + 2.0 * q + 3.0 * cold - 0.25 * self.demand.retard;
        CycleCmd {
            fuel: fuel as f32,
            spark: true,
            spark_adv_deg: (adv + 0.3 * self.rng.gauss()) as f32,
            lambda: lambda.min(12.0) as f32,
        }
    }
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}
