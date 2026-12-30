//! Cost: `cargo run --release -p v2-gas --example speed [-- car ...]`
//! Percent of real time at 48 kHz on one core, near redline at full load.
use std::time::Instant;
use v2_gas::bench::Bench;

fn main() {
    let mut keys: Vec<String> = std::env::args().skip(1).collect();
    if keys.is_empty() {
        keys = v2_base::testkit::CHECK.iter().map(|s| s.to_string()).collect();
    }
    for k in &keys {
        let mut b = Bench::car(k, 48000.0);
        b.command(0.9 * b.cfg.redline_rpm, 1.0);
        b.settle(0.5);
        // the best of a few runs: what the code costs, not what else ran
        let best = (0..25)
            .map(|_| {
                let t = Instant::now();
                b.settle(0.1);
                t.elapsed().as_secs_f64() / 0.1
            })
            .fold(f64::MAX, f64::min);
        println!("{k:8} {:2} chambers {:3} lines  {:5.1} %", b.gas.chambers(), b.gas.exhaust.net.lines.len() + b.gas.intake.net.lines.len(), 100.0 * best);
    }
}
