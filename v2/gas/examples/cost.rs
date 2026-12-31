use std::time::Instant;
use v2_gas::bench::Bench;
fn main() {
    let key = std::env::args().nth(1).unwrap();
    let mut b = Bench::car(&key, 48000.0);
    b.command(0.9 * b.cfg.redline_rpm, 1.0);
    b.settle(0.5);
    let x = &mut b.gas.exhaust;
    println!("lines {} junctions {} losses {} mouths {} stages {}", x.net.lines.len(), x.net.junctions.len(), x.net.losses.len(), x.net.mouths.len(), x.net.lines.iter().map(|l| l.stages()).sum::<usize>());
    let n = 48000;
    let best = |f: &mut dyn FnMut()| (0..15).map(|_| { let t = Instant::now(); for _ in 0..n / 10 { f(); } t.elapsed().as_secs_f64() * 10.0 }).fold(f64::MAX, f64::min) * 100.0;
    let net = &mut b.gas.exhaust.net;
    let (a, s, d) = (best(&mut || net.arrive()), 0.0, 0.0);
    let all = best(&mut || { net.arrive(); net.scatter(); net.depart(); });
    let ad = best(&mut || { net.arrive(); net.depart(); });
    println!("(sse) arrive {a:.2} %, arrive+depart {ad:.2} %, all {all:.2} %, scatter {:.2} % {}", all - ad, s + d);
}
