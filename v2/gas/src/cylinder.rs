//! One working chamber: volume, mass, energy, burn, valves.
//!
//! State is (p, m) with T = p V / (m R) and the charge split into fresh air,
//! fuel still to burn, fuel that will not burn here, and burnt gas.  Each
//! sample: volume work, heat release, wall loss, blow-by, then the exhaust
//! and the intake valve, each solved together with the duct behind it.

use crate::cams::{Event, Timing, Valvetrain};
use crate::noise::Turbulence;
use crate::thermo::{exp2_fast, gamma, log2_fast, orifice, AFR, COLD, HOT, LHV, R_GAS};
use v2_base::dsp::Rng;
use v2_base::{CycleCmd, P_ATM, T_AMB};

/// Unsteady part of a valve's discharge, rms re the mean: the jet through
/// the curtain flaps between seat and stem.  Estimate, 0.003-0.02.  Low end:
/// most of the exhaust leaves through a choked throat, which passes its flow
/// whatever the turbulence behind it does; and what is a small ripple in the
/// port is differentiated by the mouth into hiss.
const JET_UNSTEADY: f64 = 0.006;
/// The same for blow-down, where the jet is as fast as sound: the port's walls
/// and the stem feel a fluctuating force, a share a of the jet's momentum
/// m U, spread over the port; re m c, the wave the port carries for a flow m,
/// that is a U / c.  a = 0.01-0.04 for jets that strike an obstacle or a bend;
/// taken a little under that, or a row of open stubs hisses over its note.
/// So the roughness of the exhaust note sits ON the pulse, and is almost gone
/// while the piston pushes the rest out at a tenth of the pressure.
const JET_FORCE: f64 = 0.008;
/// Unsteady part of the heat release (flame wrinkling), rms re its mean;
/// combustion-noise measurements put it at 0.1-0.2.
const FLAME_UNSTEADY: f64 = 0.12;

/// Samples for which the wall's and the rings' share is held: both change
/// over a millisecond, and are a thousandth of the pressure per sample.
const HOLD: u32 = 4;

/// The duct at a valve, as the valve sees it.
#[derive(Clone, Copy, Debug)]
pub struct Side {
    /// absolute pressure with the valve shut (Pa); moves by z m as gas enters
    pub p: f64,
    /// impedance of the duct (Pa s/kg)
    pub z: f64,
    /// temperature and fresh-air fraction of what is drawn from it
    pub t: f64,
    pub air: f64,
    /// 1 / temperature the duct's flow is counted at (exhaust; see warmth.rs)
    pub it: f64,
}

/// Fixed geometry of a chamber.
#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub swept: f64,
    pub clearance: f64,
    /// crank radius / rod length; 0 for a rotary (pure sine)
    pub lambda: f64,
    pub bore: f64,
    pub stroke: f64,
    /// chamber surface re a flat disc chamber of the same bore
    pub surface: f64,
}

/// The scatter that makes this cylinder different from its neighbours for
/// the life of the engine.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub cd_ex: f64,
    pub cd_in: f64,
    pub fuel: f64,
    pub spark_deg: f64,
}

/// What passed the exhaust valve this sample (kg/s).
#[derive(Clone, Copy, Debug, Default)]
pub struct Flow {
    pub ex: f64,
    /// the same as the duct counts it: mass that would take up as much room
    /// at `T_REF`
    pub push: f64,
    pub inl: f64,
    /// temperature of the gas leaving (K), and its air and fuel fractions
    pub t: f64,
    pub air: f64,
    pub fuel: f64,
    pub heat: f64,
}

/// Rest of a burn law 1 - exp(-A u^n), as progress over one step.
#[derive(Clone, Copy, Debug)]
struct Burn {
    start: f64,
    dur: f64,
    cubic: bool,
}

impl Burn {
    /// What a flame does not reach stays as it is.  (A burn of no duration
    /// would go off whole at its start angle.)
    const NEVER: Burn = Burn { start: f64::INFINITY, dur: 1.0, cubic: true };

    /// Share of the fuel still there that burns between angles a and b.
    #[inline(always)]
    fn share(&self, a: f64, b: f64) -> f64 {
        // over at 1.3 durations: 0.02 % left
        if b <= self.start || a > self.start + 1.3 * self.dur {
            return 0.0;
        }
        let u0 = ((a - self.start) / self.dur).max(0.0);
        let u1 = (b - self.start) / self.dur;
        // Wiebe: exponent 2 (S-curve) for a flame, 1 for mixing-controlled
        let e = if self.cubic { 5.0 * (u1 * u1 * u1 - u0 * u0 * u0) } else { 5.0 * (u1 * u1 - u0 * u0) };
        let e = e.clamp(0.0, 8.0);
        (e / (1.0 + 0.5 * e + e * e / 12.0)).min(1.0)
    }
}

pub struct Chamber {
    pub geo: Geometry,
    pub build: Build,
    /// constants of the wall loss and the blow-by
    wall: f32,
    leak: f64,
    /// what those two take per sample: energy as p V, mass
    loss_pv: f64,
    loss_m: f64,
    turn: u32,
    /// fixed wall area, and wall area per volume swept
    disc: f64,
    side: f64,
    pub phase: f64,
    pub p: f64,
    pub m: f64,
    pub v: f64,
    pub t: f64,
    /// kg of fresh air, of fuel in lot 0 and lot 1
    air: f64,
    fuel: [f64; 2],
    burns: [Burn; 2],
    timing: Timing,
    /// charge pushed back into the intake port, waiting to return
    slug: f64,
    slug_air: f64,
    slug_t: f64,
    rng: Rng,
    turb: Turbulence,
    pub lift_ex: f64,
    pub lift_in: f64,
    /// residual fraction and air mass at the last intake valve closing
    pub residual: f64,
    pub trapped_air: f64,
}

/// What all chambers share this sample.
pub struct Common<'a> {
    pub train: &'a Valvetrain,
    pub vvt: f64,
    pub high: f64,
    pub dt: f64,
    /// mean piston speed (m/s)
    pub piston_speed: f64,
    pub t_wall: f64,
    pub burn_deg: f64,
    pub diesel: bool,
    /// false: ignition off, whatever the ecu says
    pub ignition: bool,
}

impl Chamber {
    pub fn new(geo: Geometry, build: Build, train: &Valvetrain, seed: u64, sr: f64) -> Chamber {
        let v = geo.clearance + 0.5 * geo.swept;
        let m = P_ATM * v / (R_GAS * T_AMB);
        Chamber {
            geo,
            build,
            // Woschni's 3.26 B^-0.2 (kPa, m/s, K)
            wall: 3.26 * (geo.bore as f32).powf(-0.2),
            // 0.35 mm^2 of ring gap on an 86 mm bore
            leak: 47e-6 * geo.bore * geo.bore * HOT.psi,
            loss_pv: 0.0,
            loss_m: 0.0,
            // not all chambers in the same sample
            turn: seed as u32 % HOLD,
            disc: geo.surface * 2.3 * std::f64::consts::FRAC_PI_4 * geo.bore * geo.bore,
            side: geo.surface * 4.0 / geo.bore,
            phase: 0.0,
            p: P_ATM,
            m,
            v,
            t: T_AMB,
            air: m,
            fuel: [0.0; 2],
            burns: [Burn::NEVER; 2],
            timing: train.timing(0.0, 0.0),
            slug: 0.0,
            slug_air: 0.0,
            slug_t: T_AMB,
            rng: Rng::new(seed),
            turb: Turbulence::new(seed ^ 0xA5A5, sr),
            lift_ex: 0.0,
            lift_in: 0.0,
            residual: 0.0,
            trapped_air: 0.0,
        }
    }

    /// Volume at a cycle angle given its sine and cosine.
    #[inline(always)]
    pub fn volume(geo: &Geometry, sin: f64, cos: f64) -> f64 {
        let l = geo.lambda;
        let mut x = 1.0 - cos;
        if l > 0.0 {
            // (1 - sqrt(1 - l^2 sin^2)) / l as a series, good to 1e-5
            let q = l * l * sin * sin;
            x += 0.5 * l * sin * sin * (1.0 + q * (0.25 + q * 0.125));
        }
        geo.clearance + geo.swept * 0.5 * x
    }

    /// Put the chamber at an angle without any work done (first sample).
    pub fn place(&mut self, phase: f64) {
        let (s, c) = phase.to_radians().sin_cos();
        self.phase = phase;
        self.v = Chamber::volume(&self.geo, s, c);
        self.m = self.p * self.v / (R_GAS * self.t);
        self.air = self.m;
    }

    /// Control rate: hump of the jet noise (Strouhal 0.2 of ~300 m/s on the
    /// port's own size) follows the port, not the thin curtain.
    pub fn control(&mut self, n: f64) {
        let [f0, f1] = &mut self.fuel;
        for x in [f0, f1, &mut self.slug, &mut self.slug_air] {
            if *x < 1e-15 {
                *x = 0.0;
            }
        }
        self.turb.control(60.0 / (0.4 * self.geo.bore), n);
    }

    #[inline(always)]
    fn crossed(from: f64, to: f64, at: f64) -> bool {
        // from..to moves forward by a fraction of a turn, wrapping at 720
        if to >= from {
            from < at && at <= to
        } else {
            from < at || at <= to
        }
    }

    #[inline(always)]
    fn lift(e: &Event, train: &Valvetrain, phase: f64) -> f64 {
        let x = phase - e.centre;
        if x.abs() < e.half {
            train.shape.at(x / e.half) * e.lift
        } else {
            0.0
        }
    }

    /// Advance to `phase` (deg, 0..720; `sin`, `cos` of it given); `fwd` =
    /// degrees turned (>= 0 when the crank runs forward).
    #[inline(always)]
    pub fn step(&mut self, phase: f64, (sin, cos): (f64, f64), fwd: f64, k: &Common, cmd: &CycleCmd, ex: &mut Side, inl: &mut Side) -> Flow {
        let before = self.phase;
        self.phase = phase;
        let mut out = Flow { t: self.t, ..Flow::default() };
        if fwd > 0.0 {
            if Chamber::crossed(before, phase, self.timing.inl.closes()) {
                self.latch(k, cmd);
            }
            // all valves shut on the way down: next cycle's cam settings
            if Chamber::crossed(before, phase, 60.0) {
                self.timing = k.train.timing(k.vvt, k.high);
            }
        }

        // Work, burn, wall and rings each see the state the last sample left:
        // over 20 us they do not notice each other.
        let v = Chamber::volume(&self.geo, sin, cos);
        let iv = 1.0 / v;
        let (p0, t0) = (self.p, self.t);
        let g = gamma(t0);

        // volume work: p V^g, (V0/V1)^g by a Pade form exact to third order
        let (mean, half) = (self.v + v, g * (self.v - v));
        let mut p = p0 * (mean + half) / (mean - half);
        self.v = v;

        // combustion: angle re firing TDC, -360..360
        if fwd > 0.0 && self.fuel[0] + self.fuel[1] > 0.0 {
            let b = if phase > 360.0 { phase - 720.0 } else { phase };
            let a = b - fwd;
            let mut dm = 0.0;
            for i in 0..2 {
                let share = self.burns[i].share(a, b);
                if share > 0.0 {
                    let burnable = self.fuel[i].min(self.air * (1.0 / AFR));
                    // wrinkling changes the RATE; the fuel is still there to
                    // burn later
                    let uneven = (1.0 + FLAME_UNSTEADY * self.turb.step()).max(0.0);
                    let x = (burnable * share * uneven).min(burnable);
                    self.fuel[i] -= x;
                    self.air -= x * AFR;
                    dm += x;
                }
            }
            if dm > 0.0 {
                let q = dm * LHV;
                p += (g - 1.0) * q * iv;
                out.heat = q / k.dt;
            }
        }

        self.turn = (self.turn + 1) % HOLD;
        if self.turn == 0 {
            self.slow_losses(g, v, k);
        }
        p += self.loss_pv * iv;
        self.m += self.loss_m;
        self.p = p;
        self.t = p * v / (self.m * R_GAS);

        self.lift_ex = Chamber::lift(&self.timing.ex, k.train, phase);
        self.lift_in = Chamber::lift(&self.timing.inl, k.train, phase);
        if self.lift_ex > 0.0 {
            // jet speed re sound, 1 at the choking pressure ratio
            let drop = 1.0 - ex.p / self.p;
            let rough = if drop > 0.0 { JET_FORCE * (2.17 * drop).sqrt() } else { JET_UNSTEADY };
            let cda = k.train.ex.cda(self.lift_ex) * self.build.cd_ex * (1.0 + rough * self.turb.step());
            let rt = R_GAS * self.t;
            if self.p >= ex.p {
                // Blow-down gas is hotter than what fills the duct, the last of
                // the exhaust stroke colder: the duct gives way to VOLUME.
                let swell = self.t * ex.it;
                let f = orifice(HOT, cda, rt, self.p, g * rt * k.dt * iv, ex.p, ex.z * swell);
                out.push = f * swell;
                out.ex = f;
                out.t = self.t;
                let im = 1.0 / self.m;
                out.air = (self.air * im).max(0.0);
                out.fuel = (self.fuel[0] + self.fuel[1]) * im;
                self.lose(f * k.dt, g, rt, iv, im);
            } else {
                let rs = R_GAS * ex.t;
                let z = g * rs * k.dt * iv;
                let swell = ex.t * ex.it;
                let f = orifice(HOT, cda, rs, ex.p, ex.z * swell, self.p, z);
                out.ex = -f;
                out.push = -f * swell;
                self.p += z * f;
                self.m += f * k.dt;
                self.air += f * k.dt * ex.air;
            }
            ex.p += ex.z * out.push;
        }
        if self.lift_in > 0.0 {
            let cda = k.train.inl.cda(self.lift_in) * self.build.cd_in * (1.0 + JET_UNSTEADY * self.turb.step());
            if self.lift_ex > 0.0 {
                self.t = self.p * v / (self.m * R_GAS);
            }
            if inl.p >= self.p {
                // what was pushed out comes back first
                let ti = if self.slug > 0.0 { self.slug_t } else { inl.t };
                let ri = R_GAS * ti;
                let z = g * ri * k.dt * iv;
                let f = orifice(COLD, cda, ri, inl.p, inl.z, self.p, z);
                let dm = f * k.dt;
                out.inl = f;
                self.p += z * f;
                self.m += dm;
                let back = dm.min(self.slug);
                if self.slug > 0.0 {
                    let a = self.slug_air * back / self.slug;
                    self.slug -= back;
                    self.slug_air -= a;
                    self.air += a;
                }
                self.air += dm - back;
            } else {
                let rt = R_GAS * self.t;
                let f = orifice(HOT, cda, rt, self.p, g * rt * k.dt * iv, inl.p, inl.z);
                let dm = f * k.dt;
                out.inl = -f;
                // it meets the port's cold walls on the way out
                let t = 0.5 * (self.t + inl.t);
                self.slug_t = (self.slug_t * self.slug + t * dm) / (self.slug + dm).max(1e-12);
                self.slug += dm;
                let im = 1.0 / self.m;
                self.slug_air += dm * (self.air * im).max(0.0);
                self.lose(dm, g, rt, iv, im);
            }
            inl.p -= inl.z * out.inl;
        }
        if self.lift_ex + self.lift_in > 0.0 {
            self.t = self.p * v / (self.m * R_GAS);
        }
        self.t = self.t.clamp(120.0, 4000.0);
        out
    }

    /// Heat into the wall and gas past the rings, per sample, for the next
    /// `HOLD` samples.
    #[inline(always)]
    fn slow_losses(&mut self, g: f64, v: f64, k: &Common) {
        // Woschni, gas velocity 2.28 Sp doubled while burnt gas churns
        let im = 1.0 / self.m;
        let burnt = 1.0 - (self.air * im).min(1.0);
        let open = self.lift_ex + self.lift_in > 0.0;
        let w = k.piston_speed * if open { 6.18 } else { 2.28 * (1.0 + 1.2 * burnt) } + 3.0 * (k.piston_speed / (k.piston_speed + 0.2)) + 1e-3;
        let h = self.wall * exp2_fast(0.8 * log2_fast((self.p * 1e-3 * w) as f32) - 0.55 * log2_fast(self.t as f32));
        let area = self.disc + self.side * (v - self.geo.clearance);
        self.loss_pv = -(g - 1.0) * h as f64 * area * (self.t - k.t_wall) * k.dt;

        // Stodola's ellipse again (the opening is far too small for the
        // chamber to give way within a sample)
        let r = P_ATM / self.p;
        let out = r < 1.0;
        let x = ((if out { r } else { 1.0 / r } - HOT.rc) * (1.0 / (1.0 - HOT.rc))).max(0.0);
        let (from, t) = if out { (self.p, self.t) } else { (-P_ATM, T_AMB) };
        let rt = R_GAS * t;
        let dm = -self.leak * from * ((1.0 - x * x) / rt).sqrt() * k.dt;
        self.loss_m = dm;
        self.loss_pv += g * rt * dm;
        if out {
            let keep = 1.0 + HOLD as f64 * dm * im;
            self.air *= keep;
            self.fuel[0] *= keep;
            self.fuel[1] *= keep;
        } else {
            self.air += HOLD as f64 * dm;
        }
    }

    /// Take `dm` of the mixed charge out at its own temperature.
    #[inline(always)]
    fn lose(&mut self, dm: f64, g: f64, rt: f64, iv: f64, im: f64) {
        let dm = dm.min(0.5 * self.m);
        let keep = 1.0 - dm * im;
        self.p -= g * rt * dm * iv;
        self.p = self.p.max(2e3);
        self.m *= keep;
        self.air *= keep;
        self.fuel[0] *= keep;
        self.fuel[1] *= keep;
    }

    /// Intake valve shut: this charge is now a cycle of its own.
    fn latch(&mut self, k: &Common, cmd: &CycleCmd) {
        self.air = self.air.min(self.m);
        self.trapped_air = self.air;
        let xr = (1.0 - self.air / self.m).clamp(0.0, 1.0);
        self.residual = xr;
        let (g1, g2, g3, g4) = (self.rng.gauss(), self.rng.gauss(), self.rng.gauss(), self.rng.gauss());
        let lambda = (cmd.lambda as f64).max(0.3);
        let left = self.fuel[0] + self.fuel[1];
        let fuel = if k.ignition { cmd.fuel.max(0.0) as f64 } else { 0.0 } * self.air / (AFR * lambda)
            * (self.build.fuel + 0.012 * g3);
        self.m += fuel;
        let adv = cmd.spark_adv_deg as f64 + self.build.spark_deg;
        if k.diesel {
            // burns whenever it is injected; the part mixed during ignition
            // delay (more of a small injection) goes off at once: the knock
            let pre = (0.08 + 0.25 * (lambda - 1.3).clamp(0.0, 2.0) / 2.0) * (1.0 + 0.15 * g2);
            self.fuel = [left + fuel * pre, fuel * (1.0 - pre)];
            let start = -adv + 0.4 * g1;
            self.burns[0] = Burn { start, dur: 9.0, cubic: true };
            self.burns[1] = Burn { start: start + 2.0, dur: k.burn_deg * 1.2, cubic: false };
            return;
        }
        // Residual gas slows the flame: laminar speed ~ 1 - 2.06 x^0.77
        // (Rhodes & Keck); turbulence takes over part of the job (^0.7).
        // Measured against a full-load residual of 5 %.
        let speed = (1.0 - 2.06 * xr.powf(0.77)).max(0.10) / 0.795;
        let lean = (1.0 + 1.5 * (lambda - 1.0).max(0.0)) * (1.0 + 1.2 * (0.75 - lambda).max(0.0));
        // ... and makes it erratic: that is where idle's unevenness is from
        let sigma = 0.075 + 0.45 * xr;
        let dur = k.burn_deg * speed.powf(-0.7) * lean * (sigma * g1).exp();
        let start = -adv + (1.0 + 7.0 * xr) * g2;
        // crevices and quench layers; a flame that is too slow leaves more
        let mut lost = 0.02 + 0.015 * g4.abs() + ((dur - 140.0) / 220.0).clamp(0.0, 0.8);
        // beyond the flammability limits nothing happens
        let lit = cmd.spark && k.ignition && xr < 0.55 && (0.5..1.8).contains(&lambda);
        if !lit {
            lost = 1.0;
        }
        let all = left + fuel;
        self.fuel = [all * (1.0 - lost), all * lost];
        self.burns[0] = Burn { start, dur, cubic: true };
        self.burns[1] = Burn::NEVER;
    }
}
