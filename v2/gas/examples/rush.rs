//! Which part of the exhaust makes the rushing noise: `rush <car> <rpm> <pedal> <which> <file>`
//! which: all, none, jet, or the number of one loss (see `passages`).  File: f32,
//! the tips' sound at 1 m (Pa), summed, 2 s at 48 kHz.  Prints the losses that shed.
use std::io::Write;
use v2_gas::bench::Bench;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut b = Bench::car(&a[1], 48000.0);
    b.command(a[2].parse().unwrap(), a[3].parse().unwrap());
    b.settle(2.0);
    let net = &mut b.gas.exhaust.net;
    let which: Option<usize> = a[4].parse().ok();
    for (i, l) in net.losses.iter_mut().enumerate() {
        if l.turb.is_some() {
            eprint!("{i} ");
        }
        if a[4] != "all" && which != Some(i) {
            l.turb = None;
        }
    }
    b.settle(0.2);
    let jets = matches!(a[4].as_str(), "all" | "jet");
    let mut out = Vec::new();
    for _ in 0..96000 {
        b.tick();
        let mut p: f64 = b.bus.gas.tip.iter().map(|x| *x as f64).sum();
        if !jets {
            p -= b.gas.exhaust.net.mouths.iter().map(|m| m.jet).sum::<f64>();
        }
        out.extend_from_slice(&(p as f32).to_le_bytes());
    }
    std::fs::File::create(&a[5]).unwrap().write_all(&out).unwrap();
}
