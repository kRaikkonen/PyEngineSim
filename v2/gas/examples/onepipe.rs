//! One header pipe and the pipe behind it, driven by a recorded valve flow
//! (examples/valve.rs), for comparison with the fine grid of tools/v2_euler.py:
//! `onepipe <trace> <out> <volume|mass>`
//! out, f64: wall temperatures of the two pipes (K), then the volume flow (m^3/s)
//! that leaves, sample by sample, over the last two of twelve cycles.
use std::io::{Read, Write};
use v2_gas::line::LineSpec;
use v2_gas::net::{a, b, Feed, Net};
use v2_gas::nodes::Loss;
use v2_gas::warmth::T_REF;
use v2_base::P_ATM;

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let mut raw = Vec::new();
    std::fs::File::open(&arg[1]).unwrap().read_to_end(&mut raw).unwrap();
    let v: Vec<f64> = raw.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
    let (l1, a1, l2, a2, sr, rpm) = (v[0], v[1], v[2], v[3], v[4], v[5]);
    let n = (sr * 120.0 / rpm).round() as usize;
    let flow: Vec<(f64, f64)> = v[6..6 + 2 * n].chunks_exact(2).map(|c| (c[0].max(0.0), c[1])).collect();
    let m: f64 = flow.iter().map(|x| x.0).sum();
    let t = flow.iter().map(|x| x.0 * x.1).sum::<f64>() / m;
    let rated = m / n as f64;
    let volume = arg[3] == "volume";
    let mut net = Net::new(1, t, 0.02, sr);
    if volume {
        net = net.by_volume();
    }
    let spec = |length: f64, area: f64| LineSpec { length, area, wall_radius: (area / std::f64::consts::PI).sqrt(), roughness: 0.0, t0: t, crest: 5e4 };
    let p1 = net.line(&spec(l1, a1), Feed::Given(0), rated);
    // the second as three pieces, as a car's pipe would be
    let mut from = p1;
    for _ in 0..3 {
        let p = net.line(&spec(l2 / 3.0, a2), Feed::Lines(vec![from]), rated);
        net.losses.push(Loss::new(b(from), a(p), 0.0, 0.0, 0.0, a1));
        from = p;
    }
    // into the open: what the jet has is lost
    let end = b(from);
    net.waves.inc.extend([0.0; 2]);
    net.waves.out.extend([0.0; 2]);
    net.waves.y.extend([1e6; 2]);
    net.waves.z.extend([1e-6; 2]);
    let mut jet = Loss::new(end, end + 1, 0.0, 1.0, 0.5, a2);
    net.given[0] = t;
    net.source_t[0] = t;
    let mut out = Vec::new();
    let cycles = (3.0 * sr / n as f64) as usize + 12;
    for i in 0..cycles * n {
        if i % 128 == 0 {
            net.control(128.0);
            jet.heavy = net.lines[from].heavy();
            jet.control(net.lines[from].rho() / jet.heavy, sr, 128.0);
        }
        net.arrive();
        let (f, tc) = flow[i % n];
        let e = a(p1);
        net.waves.out[e] = net.waves.inc[e] + f * tc / if volume { T_REF } else { t } * net.waves.z[e];
        net.scatter();
        jet.scatter(&mut net.waves);
        net.depart();
        if i >= (cycles - 2) * n {
            let g = jet.m;
            let tl = if volume { T_REF } else { net.outlet_t(from) };
            out.push(g * 287.0 * tl / P_ATM);
        }
    }
    let mut all = vec![net.wall(p1), net.wall(from)];
    println!("gas {t:.0} K, out of the pipes {:.0} / {:.0} K, walls {:.0} / {:.0} K", net.outlet_t(p1), net.outlet_t(from), all[0], all[1]);
    all.extend(out);
    let bytes: Vec<u8> = all.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::File::create(&arg[2]).unwrap().write_all(&bytes).unwrap();
}
