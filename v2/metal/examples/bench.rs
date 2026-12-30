//! % of real time per car, single core, 48 kHz.
#[path = "../tests/common/mod.rs"]
mod common;
use common::*;
use std::time::Instant;
use v2_base::testkit;

fn main() {
    let sr = 48000.0;
    let mut total = 0.0;
    for key in testkit::CHECK {
        let cfg = car(key);
        let rpm = 0.8 * cfg.redline_rpm;
        let mut b = Bench::new(cfg, sr);
        b.drive(3, rpm);
        // record the gas first, so that only the metal is on the clock
        let tape: Vec<v2_base::Bus> = (0..24_000)
            .map(|_| {
                b.gas(rpm, 1.0);
                b.bus
            })
            .collect();
        // Best of many passes over each 20 ms piece: the machine may be busy
        // with other work, and that is not what is being measured.
        let mut sum = 0.0;
        let mut best = 0.0;
        for piece in tape.chunks(960) {
            let mut fastest = f64::MAX;
            for _ in 0..12 {
                let t = Instant::now();
                for s in piece {
                    let mut bus = *s;
                    b.metal.step(&mut bus);
                    sum += bus.metal.block;
                }
                let took = t.elapsed().as_secs_f64();
                let t = Instant::now();
                for s in piece {
                    sum += std::hint::black_box(*s).metal.block;
                }
                fastest = fastest.min(took - t.elapsed().as_secs_f64());
            }
            best += fastest;
        }
        let pc = best / (tape.len() as f64 / sr) * 100.0;
        total += pc;
        let a = b.metal.anatomy();
        println!("{key:8} {:2} cyl {pc:5.2} %   modes: casting {} covers {} exhaust {} gearcase {}   ({:.0})", b.rig.n, a.casting_modes, a.cover_modes, a.exhaust_modes, a.gearcase_modes, sum % 10.0);
    }
    println!("mean {:.2} %", total / testkit::CHECK.len() as f64);
}
