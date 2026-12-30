//! Raw f32 traces for looking at: dump <car> <rpm> <pedal> <seconds> <file> [cut]
//! columns: tips sum, first tip, intake, header, pipe, silencer, plenum,
//! port 0, collector 0, down 0, cylinder 0, crank angle, screamer
use std::io::Write;
use v2_gas::bench::Bench;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut b = Bench::car(&a[1], 48000.0);
    b.command(a[2].parse().unwrap(), a[3].parse().unwrap());
    if a.len() > 6 {
        // fuel cut
        for c in &mut b.bus.ecu.cyl {
            c.fuel = 0.0;
        }
    }
    b.settle(1.5);
    let n = (a[4].parse::<f64>().unwrap() * b.sr) as usize;
    let mut out = Vec::with_capacity(n * 52);
    for _ in 0..n {
        b.tick();
        let g = &b.bus.gas;
        let row = [
            g.tip.iter().sum::<f32>(), g.tip[0], g.intake, g.ac_header[0], g.ac_pipe[0], g.ac_silencer, g.ac_plenum,
            g.cyl[0].p_port_ex, g.p_coll[0], g.p_down[0], g.cyl[0].p, b.bus.crank_deg as f32, g.screamer,
        ];
        for v in row {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    std::fs::File::create(&a[5]).unwrap().write_all(&out).unwrap();
}
