//! What the gas does in every passage of the exhaust: `passages <car> <rpm> <pedal> [flap]`
use v2_gas::bench::Bench;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut b = Bench::car(&a[1], 48000.0);
    b.command(a[2].parse().unwrap(), a[3].parse().unwrap());
    if let Some(f) = a.get(4) {
        b.bus.ecu.exhaust_valve = f.parse().unwrap();
    }
    b.settle(3.0);
    let n = b.gas.exhaust.net.losses.len();
    let mut s = vec![[0f64; 3]; n];
    let count = 48000;
    for _ in 0..count {
        b.tick();
        for (s, l) in s.iter_mut().zip(&b.gas.exhaust.net.losses) {
            *s = [s[0] + l.m / count as f64, s[1] + l.m.abs() / count as f64, s[2] + (l.q.v * l.m * l.m).powi(2) / count as f64];
        }
    }
    let net = &b.gas.exhaust.net;
    println!("run {:.2} m, main {:.1} cm2, boxes {:?}", b.gas.sizes.run, b.gas.sizes.main_area * 1e4, b.gas.sizes.boxes);
    for (s, l) in s.iter().zip(&net.losses) {
        let li = &net.lines[l.a / 2];
        let u = |m: f64| m * li.heavy() / (li.rho() * l.area);
        println!("{:3} -> {:3}  {:5.1} cm2 -> line {:4.2} m {:6.1} cm2  T {:4.0}  K {:4.2} rough {:4.2}  U mean {:6.1}  |U| {:6.1} m/s  head rms {:7.1} Pa{}", l.a / 2, l.b / 2, l.area * 1e4, net.lines[l.b / 2].length, net.lines[l.b / 2].area * 1e4, li.t, l.k[0], l.rough, u(s[0]), u(s[1]), s[2].sqrt(), if l.turb.is_some() { "" } else { "  (silent)" });
    }
    for (i, m) in net.mouths.iter().enumerate() {
        println!("mouth {i}: r {:.1} mm  T {:.0}", m.radius * 1e3, net.lines[m.end / 2].t);
    }
}
