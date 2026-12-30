//! What a stopped engine costs, second by second: rest <car>
use v2_gas::bench::Bench;
fn main() {
    let key = std::env::args().nth(1).unwrap();
    let mut b = Bench::car(&key, 48000.0);
    let idle = b.cfg.idle_rpm;
    b.command(idle, 0.05);
    b.settle(2.0);
    b.bus.drive.ignition = false;
    for i in 0..600 {
        b.command(idle * (1.0 - i as f64 / 600.0), 0.0);
        for _ in 0..64 {
            b.tick();
        }
    }
    b.command(0.0, 0.0);
    for s in 0..14 {
        let t = std::time::Instant::now();
        for _ in 0..48000 {
            b.tick();
        }
        print!("{s}s {:.0}%  ", 100.0 * t.elapsed().as_secs_f64());
    }
    println!();
}
