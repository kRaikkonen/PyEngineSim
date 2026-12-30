//! Cost of Ecu + Boost alone, per cent of real time on one core at 48 kHz.
//!   cargo run --release -p v2-boost --example bench
use std::time::Instant;
use v2_base::{testkit, Bus, Cfg, Rig};
use v2_boost::{Boost, Ecu};

fn main() {
    let sr = 48e3;
    let fleet = testkit::fleet();
    for key in testkit::CHECK {
        let cfg = Cfg::from_fleet(&fleet, key).unwrap();
        let rig = Rig::new(&cfg);
        let (mut ecu, mut boost) = (Ecu::new(&cfg, &rig, sr), Boost::new(&cfg, &rig, sr));
        let mut bus = Bus::default();
        let rpm = 0.8 * cfg.redline_rpm;
        bus.drive.rpm = rpm as f32;
        bus.drive.pedal = 1.0;
        bus.drive.gear = 3;
        bus.omega = (rpm * std::f64::consts::PI / 30.0) as f32;
        bus.gas.air = (cfg.displacement() * 1.18 * rpm / 120.0 * (1.0 + cfg.boost_bar)) as f32;
        for c in 0..4 {
            bus.gas.p_coll[c] = 2.0e5;
            bus.gas.t_coll[c] = 1150.0;
            bus.gas.mdot_coll[c] = bus.gas.air / rig.collectors.len() as f32;
        }
        let seconds = 10.0;
        let n = (seconds * sr) as usize;
        let mut sum = 0.0f32;
        let t = Instant::now();
        for i in 0..n {
            bus.crank_deg += rpm * 6.0 / sr;
            if bus.crank_deg >= 720.0 {
                bus.crank_deg -= 720.0;
            }
            // a pulsating turbine inlet, so that nothing settles into constants
            let ripple = ((i % 97) as f32 / 97.0 - 0.5) * 0.4e5;
            bus.gas.p_coll[0] = 2.0e5 + ripple;
            bus.gas.p_plenum = bus.boost.p_charge * bus.boost.blower_pr * 0.98;
            ecu.step(&mut bus);
            boost.step(&mut bus);
            sum += bus.boost.at_intake + bus.boost.casing;
        }
        let used = t.elapsed().as_secs_f64();
        println!("{key:8} {:5.2} %  ({:.0} ns per sample) {}", 100.0 * used / seconds, used / n as f64 * 1e9, if sum.is_finite() { "" } else { "not finite" });
    }
}
