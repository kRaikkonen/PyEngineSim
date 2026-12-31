//! Gas temperatures along the exhaust: `warmth [car ...]`
//! at 35 / 65 / 95 % of the redline, full load and lift (fuel cut), and idle;
//! `warmth pull <car>`: what they do over seconds.
use v2_gas::bench::{spl, Bench};

/// The way the gas of port 0 takes: line by line until a mouth.
fn way(b: &Bench) -> Vec<usize> {
    let net = &b.gas.exhaust.net;
    let mut v = vec![b.gas.exhaust.port_end[0] / 2];
    while let Some(n) = net.behind(v[v.len() - 1]) {
        v.push(n);
    }
    v
}

fn show(b: &Bench, way: &[usize]) -> String {
    let net = &b.gas.exhaust.net;
    let mut x = 0.0;
    let mut s = String::new();
    for l in way {
        let k = &net.lines[*l];
        x += k.length;
        s += &format!(" {:.2}m:{:.0}/{:.0}", x, net.outlet_t(*l), k.velocity());
    }
    s
}

fn cut(b: &mut Bench) {
    for c in &mut b.bus.ecu.cyl {
        c.fuel = 0.0;
    }
}

fn main() {
    let mut keys: Vec<String> = std::env::args().skip(1).collect();
    if keys.first().is_some_and(|k| k == "pull") {
        let mut b = Bench::car(&keys[1], 48000.0);
        let w = way(&b);
        let red = b.cfg.redline_rpm;
        b.command(b.cfg.idle_rpm, 0.0);
        for (what, rpm, ped, secs) in [("idle from cold", b.cfg.idle_rpm, 0.0, 30), ("full load", 0.65 * red, 1.0, 20), ("lift", 0.65 * red, 0.0, 10)] {
            b.command(rpm, ped);
            if what == "lift" {
                cut(&mut b);
            }
            for i in 0..=secs {
                if [0, 1, 2, 5, 10, 20, 30].contains(&i) {
                    println!("{what} {i} s: port {:.0}{}", b.gas.exhaust.net.given[0], show(&b, &w));
                }
                b.settle(1.0);
            }
        }
        return;
    }
    if keys.is_empty() {
        keys = ["aven", "7", "5", "audiv8", "8", "rs3", "2jzst", "a3"].map(String::from).to_vec();
    }
    println!("way: outlet temperature (K) / mean speed (m/s) of each piece of pipe");
    for k in &keys {
        let red = Bench::car(k, 48000.0).cfg.redline_rpm;
        for (x, ped) in [(0.0, 0.0), (0.35, 1.0), (0.65, 1.0), (0.95, 1.0), (0.35, 0.0), (0.65, 0.0), (0.95, 0.0)] {
            let mut b = Bench::car(k, 48000.0);
            let w = way(&b);
            let rpm = if x == 0.0 { b.cfg.idle_rpm } else { x * red };
            if ped == 0.0 && x > 0.0 {
                // a lift: from full load, a second and a half after the cut
                b.command(rpm, 1.0);
                b.settle(3.0);
                b.command(rpm, 0.0);
                cut(&mut b);
                b.settle(1.5);
            } else {
                b.command(rpm, ped);
                b.settle(12.0);
            }
            let given = b.gas.exhaust.net.given[0];
            let r = b.read(0.5);
            println!("{k} {rpm:.0} {} valve {:.0} port {given:.0}{} | tips {:.1} dB", if x == 0.0 { "idle" } else if ped > 0.0 { "load" } else { "lift" }, r.t_port, show(&b, &w), spl(&r.tips));
        }
    }
}
