//! What leaves cylinder 0 (flow, temperature) over a stretch, for the
//! fine-grid pipe of tools/v2_euler.py:
//! `valve <car> <rpm> <pedal> <file> [cut]`
//! f64: primary length and area, length and area behind it, sample rate, rpm;
//! then flow and temperature, sample by sample from a firing TDC on.
use std::io::Write;
use v2_gas::bench::Bench;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut b = Bench::car(&a[1], 48000.0);
    let rpm: f64 = a[2].parse().unwrap();
    b.command(rpm, a[3].parse().unwrap());
    b.settle(1.5);
    if a.len() > 5 {
        for c in &mut b.bus.ecu.cyl {
            c.fuel = 0.0;
        }
        b.settle(0.5);
    }
    let mut last = 0.0;
    loop {
        b.tick();
        let ph = b.bus.gas.cyl[0].phase_deg;
        if ph < last - 100.0 {
            break;
        }
        last = ph;
    }
    let s = &b.gas.sizes;
    let mut out: Vec<f64> = vec![s.primary[0], s.primary_area, 1.2, s.branch_area, b.sr, rpm];
    for _ in 0..(2.0 * b.sr * 120.0 / rpm) as usize {
        b.tick();
        let c = &b.bus.gas.cyl[0];
        out.extend([c.mdot_ex as f64, c.t as f64]);
    }
    let bytes: Vec<u8> = out.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::File::create(&a[4]).unwrap().write_all(&bytes).unwrap();
}
