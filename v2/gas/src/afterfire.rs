//! Fuel that left a cylinder unburnt, waiting in the exhaust.
//!
//! The headers are a hot vessel with gas passing through.  Fuel arrives when
//! a spark was cut or came so late that the burn was not over at exhaust
//! valve opening; oxygen arrives with it, or from cylinders whose fuel was
//! cut.  When enough of both is there and the pipe is hot, something lights
//! it -- at a random moment -- and the slug burns in a few milliseconds.
//! The expansion of that gas is a volume source inside the pipe: a bang,
//! which the rest of the exhaust then colours like any other pulse.

use crate::thermo::{AFR, LHV, R_GAS};
use v2_base::dsp::Rng;
use v2_base::{P_ATM, T_AMB};

/// One hot vessel: the headers of a collector, or a silencer box.
pub struct Zone {
    /// junction where the expansion is fed in
    pub junction: usize,
    volume: f64,
    /// R / (P V): share of the vessel a kilogram takes per kelvin
    pub per_kg_k: f64,
    fuel: f64,
    air: f64,
    /// pipe skin temperature: this is what still lights fuel after a lift
    pub wall: f64,
    /// a burn in progress: energy not yet released (two stages), time constant
    e1: f64,
    e2: f64,
    tau: f64,
    /// since the last control update: heat set free (J), gas gone by (kg);
    /// and their slow means
    freed: f64,
    gone: f64,
    mean: [f64; 2],
    rng: Rng,
}

impl Zone {
    pub fn new(junction: usize, volume: f64, seed: u64) -> Zone {
        Zone { junction, volume, per_kg_k: R_GAS / (P_ATM * volume), fuel: 0.0, air: 0.0, wall: T_AMB, e1: 0.0, e2: 0.0, tau: 1e-3, freed: 0.0, gone: 0.0, mean: [0.0, 1e-6], rng: Rng::new(seed) }
    }
    /// Gas entering (kg/s of each) and the total flow leaving; returns the
    /// fuel and air that leave.
    #[inline(always)]
    pub fn mix(&mut self, fuel: f64, air: f64, through: f64, t: f64, dt: f64) -> (f64, f64) {
        self.fuel += fuel * dt;
        self.air += air * dt;
        let gone = (through.max(0.0) * dt * t * self.per_kg_k).min(0.5);
        self.gone += through.max(0.0) * dt;
        let out = (self.fuel * gone, self.air * gone);
        self.fuel -= out.0;
        self.air -= out.1;
        let per_s = 1.0 / dt;
        (out.0 * per_s, out.1 * per_s)
    }
    /// Volume share of fresh air in the gas here, seen by a port that
    /// draws back.
    pub fn air_share(&self, t: f64) -> f64 {
        (self.air * R_GAS * t / (P_ATM * self.volume)).clamp(0.0, 1.0)
    }
    /// Control rate: may light.  `t_gas`: what the ports deliver now.
    pub fn control(&mut self, t_gas: f64, period: f64) {
        // what burns in here heats the gas that passes, over a second
        let k = 1.0 - (-period / 1.0).exp();
        self.mean[0] += k * (self.freed - self.mean[0]);
        self.mean[1] += k * (self.gone + 1e-7 - self.mean[1]);
        self.freed = 0.0;
        self.gone = 0.0;
        let t_gas = t_gas + (self.mean[0] / (1150.0 * self.mean[1])).min(400.0);
        // skin runs ~120 K below the gas and takes seconds to follow
        let target = T_AMB + 0.86 * (t_gas - T_AMB);
        self.wall += (target - self.wall) * (1.0 - (-period / 5.0).exp());
        if self.fuel < 1e-12 {
            self.fuel = 0.0;
        }
        if self.e1 + self.e2 < 1e-3 {
            self.e1 = 0.0;
            self.e2 = 0.0;
        }
        let burnable = self.fuel.min(self.air / AFR);
        let energy = burnable * LHV;
        // Under ~30 J the slug is below the lean limit in the pipe's volume;
        // under 700 K no surface lights petrol vapour.
        if energy < 30.0 || self.wall < 700.0 {
            return;
        }
        // Hot-surface ignition of petrol vapour: a matter of seconds at
        // 800 K, of tens of milliseconds at 1000 K.
        let rate = (8.0 * ((self.wall - 930.0) / 45.0).exp()).min(150.0) * (energy / 150.0).min(2.0);
        if self.rng.uniform() < rate * period {
            let part = 0.55 + 0.45 * self.rng.uniform();
            self.fuel -= burnable * part;
            self.air -= burnable * part * AFR;
            if self.e1 + self.e2 < 5.0 {
                // flame across a pipe at 30-100 m/s
                self.tau = 0.35e-3 + 0.9e-3 * self.rng.uniform();
            }
            self.e1 += energy * part;
        }
    }
    /// Heat release (W) this sample.
    #[inline(always)]
    pub fn burn(&mut self, dt: f64) -> f64 {
        if self.e1 + self.e2 == 0.0 {
            return 0.0;
        }
        let k = dt / self.tau;
        let q = self.e2 * k;
        let f = self.e1 * k;
        self.e1 -= f;
        self.e2 += f - q;
        self.freed += q;
        q / dt
    }
    /// fuel mass held (kg)
    pub fn waiting(&self) -> f64 {
        self.fuel
    }
}
