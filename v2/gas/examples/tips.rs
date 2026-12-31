//! Raw f32: tips <car> <share of redline> <pedal> <seconds> <sample rate> <file>
//! columns: sum of the tips (Pa at 1 m), header, pipe
use std::io::Write;
use v2_gas::bench::Bench;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let x = |i: usize| a[i].parse::<f64>().unwrap();
    let mut b = Bench::car(&a[1], x(5));
    let rpm = if x(2) > 0.0 { x(2) * b.cfg.redline_rpm } else { b.cfg.idle_rpm };
    b.command(rpm, x(3));
    b.settle(2.0);
    let mut out = Vec::new();
    for _ in 0..(x(4) * x(5)) as usize {
        b.tick();
        let g = &b.bus.gas;
        for v in [g.tip.iter().sum::<f32>(), g.ac_header[0], g.ac_pipe[0]] {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    std::fs::File::create(&a[6]).unwrap().write_all(&out).unwrap();
}
