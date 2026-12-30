//! Two-thirds-octave bands (dB re 20 uPa at 1 m) of each part.
//!     bands <car> <rpm, or fraction of redline up to 2> <load 0..1> [motored]
#[path = "../tests/common/mod.rs"]
mod common;
use common::*;
use v2_base::MetalOut;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize| a[i].parse::<f64>().expect("a number");
    let sr = 48000.0;
    let cfg = car(&a[1]);
    let rpm = if num(2) <= 2.0 { num(2) * cfg.redline_rpm } else { num(2) };
    let mut b = Bench::new(cfg, sr);
    b.drive(3, rpm);
    if a.len() > 4 {
        b.fired = 0.0;
    }
    let x = b.hold(rpm, num(3), 0.5, 1 << 15);
    let parts: [(&str, fn(&MetalOut) -> f32); 6] = [
        ("all", airborne),
        ("block", |m| m.block),
        ("header", |m| m.header_shell),
        ("pipe", |m| m.pipe_shell),
        ("intake", |m| m.intake_shell),
        ("gear", |m| m.gearbox),
    ];
    let step = 2f64.powf(1.0 / 3.0);
    let centres: Vec<f64> = (0..15).map(|i| 25.0 * step.powi(2 * i)).collect();
    print!("{:7}", "Hz");
    centres.iter().for_each(|f| print!("{f:6.0}"));
    println!("   dBA");
    for (name, part) in parts {
        let y: Vec<f32> = x.iter().map(part).collect();
        let s = spectrum(&y);
        print!("{name:7}");
        centres.iter().for_each(|f| print!("{:6.1}", db(band(&s, sr / y.len() as f64, f / step, f * step))));
        println!("  {:.1}", dba(&y, sr));
    }
}
