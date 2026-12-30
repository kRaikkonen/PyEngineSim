//! One line per car: what the cfg became, and where it settles.
//!   cargo run --release -p v2-boost --example survey [key ...]
#[path = "../tests/common/mod.rs"]
mod common;

use v2_base::{testkit, Cfg, P_ATM};

fn main() {
    let fleet = testkit::fleet();
    let asked: Vec<String> = std::env::args().skip(1).collect();
    let keys: Vec<&str> = fleet.keys().into_iter().filter(|k| asked.is_empty() || asked.iter().any(|a| a == k)).collect();
    let rows: Vec<String> = std::thread::scope(|s| {
        let jobs: Vec<_> = keys.iter().map(|k| { let f = &fleet; s.spawn(move || row(k, &Cfg::from_fleet(f, k).unwrap())) }).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    for r in rows {
        println!("{r}");
    }
}

fn row(key: &str, cfg: &Cfg) -> String {
    let sr = 48e3;
    let mut c = common::Car::new(cfg, sr);
    let h = *c.ecu.character();
    let mut line = format!(
        "{key:10} {:?} wire{} {:?} {:?}:{:.2} flap{} als{} fill{:.2}",
        h.fuel, h.by_wire as u8, h.limiter, h.crackle, h.crackle_strength, h.flap as u8, h.anti_lag as u8, h.idle_fill
    );
    c.hold(cfg.idle_rpm, 0.0, 3.0);
    let pm = c.mean(cfg.idle_rpm, 0.0, 0.3, |b| b.gas.p_plenum as f64);
    line += &format!(" | idle p {:.0}k plate {:.4}", pm / 1e3, c.bus.ecu.throttle);
    if cfg.boost_bar > 0.0 {
        let red = cfg.redline_rpm;
        if let Some((d, at, aw)) = c.boost.sizes() {
            line += &format!(" | D2 {d:.0}mm At {at:.1} Aw {aw:.1} cm2");
        }
        // steady full load at a ladder of speeds: boost got / asked
        line += &format!(" | want {:.2}:", cfg.boost_bar);
        for x in [0.25, 0.4, 0.55, 0.62, 0.8, 1.0] {
            c.hold(x * red, 1.0, 2.0);
            let b = c.mean(x * red, 1.0, 0.3, |b| (b.boost.p_charge * b.boost.blower_pr) as f64 / 1e5) - P_ATM / 1e5;
            line += &format!(" {b:.2}/{:.2}", c.boost.target(x * red) / 1e5 - P_ATM / 1e5);
        }
        let k = c.bus.boost.shaft[0] as f64 * 9.549e-3;
        line += &format!(" | {k:.0} krpm Tr {:.2} p3 {:.2}", c.bus.boost.turbine_t_ratio, c.bus.gas.p_coll[0] / 1e5);
    }
    line
}
