//! What the listener costs in each place, % of one core at 48 kHz: the quickest
//! of many short runs, which a busy machine does not disturb.
//!   cargo run --release -p v2-voice --example ears [car,car]

use std::time::Instant;
use v2_base::{testkit, Bus, Cfg, Rig};
use v2_voice::listener::Listener;
use v2_voice::{NoDenormals, VIEWS};

fn main() {
    let fleet = testkit::fleet();
    let pick = std::env::args().nth(1).unwrap_or(testkit::CHECK.join(","));
    let _quiet = NoDenormals::new();
    for key in pick.split(',') {
        let c = Cfg::from_fleet(&fleet, key).unwrap();
        let rig = Rig::new(&c);
        let mut r = v2_base::dsp::Rng::new(5);
        let tape: Vec<Bus> = (0..512)
            .map(|_| {
                let mut b = Bus::default();
                (b.gas.tip[0], b.gas.intake, b.boost.casing) = (r.white(), r.white(), r.white());
                (b.metal.block, b.metal.header_shell, b.metal.mount[0]) = (r.white(), r.white(), r.white());
                b
            })
            .collect();
        print!("{key:<8}");
        for v in VIEWS {
            let mut l = Listener::new(&c, &rig, 48_000.0);
            l.set_view(v);
            let mut best = f64::INFINITY;
            let mut s = 0.0;
            for run in 0..600 {
                let t = Instant::now();
                for b in &tape {
                    s += l.step(b)[0];
                }
                if run > 20 {
                    best = best.min(t.elapsed().as_secs_f64());
                }
            }
            assert!(s.is_finite());
            print!("  {v:?} {:5.2} %", 100.0 * best / (512.0 / 48_000.0));
        }
        println!();
    }
}
