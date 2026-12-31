//! One silencer chamber on the bench, read by tools/v2_box.py.
//!   box tl <a> <b> <L> <r1> <r2> <y1> <z1> <y2> <z2> <T> <reach> <modes|rims> <file>
//! lengths in m, places from the middle of the section.  File: f32, the wave that
//! leaves through tube 2 after a unit impulse into tube 1 (equal pipes behind
//! both ends that send nothing back).
//!   box car <key>     what a car's boxes hold: shape, modes, pitch, Q, decay
//!   box wall <key> <share of redline> <pedal>   cross against plane pressure
use std::f64::consts::PI;
use std::io::Write;
use v2_gas::bench::Bench;
use v2_gas::line::{Line, LineSpec};
use v2_gas::net::{a, c2};
use v2_gas::nodes::{Loss, Rim, Waves};
use v2_gas::shell::{Cross, Hole, Shape};
use v2_gas::warmth::T_REF;

const SR: f64 = 48000.0;

fn tl(x: &[String]) {
    let v: Vec<f64> = x[..11].iter().map(|s| s.parse().unwrap()).collect();
    let (shape, t) = (Shape([v[0], v[1], v[2]]), v[9]);
    let area = [PI * v[3] * v[3], PI * v[4] * v[4]];
    let (wide, c) = (v[0] * v[1], c2(t).sqrt());
    let mut l = Line::new(&LineSpec { length: v[2], area: wide, wall_radius: (wide / PI).sqrt(), roughness: 1.0, t0: t, crest: 0.0 }, SR);
    // flow counted at T_REF, as in the exhaust
    let heavy = T_REF / t;
    let y = vec![area[0] / c, l.y.v, l.y.v, area[1] / c].into_iter().map(|y| y / heavy).collect::<Vec<_>>();
    let mut w = Waves { inc: vec![0.0; 4], out: vec![0.0; 4], z: y.iter().map(|y| 1.0 / y).collect(), y };
    let mut n = vec![Loss::new(0, 1, 0.0, 0.0, 0.0, area[0]), Loss::new(2, 3, 0.0, 0.0, 0.0, area[1])];
    let holes = [Hole { area: area[0], at: [v[5], v[6]] }, Hole { area: area[1], at: [v[7], v[8]] }];
    let (mut k, left) = Cross::new(shape, holes, v[10], [0, 1], 0, SR);
    k.control(t, l.rho(), 1.0);
    k.control(t, l.rho(), 1.0);
    let modes = x[11] == "modes";
    for i in 0..2 {
        n[i].rim = Some(if modes { Rim::of([0, 3][i], area[i], left[i], SR) } else { Rim::new([0, 3][i], area[i], wide, SR) });
        n[i].heavy = heavy;
        n[i].control(l.rho(), SR, 1.0);
        n[i].control(l.rho(), SR, 1.0);
    }
    eprintln!("{} modes; rims left {:.1} {:.1} mm", k.modes.len(), 1e3 * left[0], 1e3 * left[1]);
    let mut out = Vec::new();
    for i in 0..32768 {
        (w.inc[2], w.inc[1]) = { let (at_a, at_b) = l.arrive(); (at_b, at_a) };
        w.inc[0] = if i == 0 { 1.0 } else { 0.0 };
        if modes {
            k.scatter(&mut n, &mut w);
        } else {
            n[0].scatter(&mut w);
            n[1].scatter(&mut w);
        }
        l.depart(w.out[1], w.out[2]);
        out.extend_from_slice(&(w.out[3] as f32).to_le_bytes());
    }
    std::fs::File::create(&x[12]).unwrap().write_all(&out).unwrap();
}

fn main() {
    let x: Vec<String> = std::env::args().skip(1).collect();
    if x[0] == "tl" {
        return tl(&x[1..]);
    }
    let mut b = Bench::car(&x[1], SR);
    let (share, pedal) = if x[0] == "car" { (0.65, 1.0) } else { (x[2].parse().unwrap(), x[3].parse().unwrap()) };
    b.command(share * b.cfg.redline_rpm, pedal);
    b.settle(1.0);
    if x[0] == "car" {
        let net = &b.gas.exhaust.net;
        for k in &net.chambers {
            let l = &net.lines[k.line];
            let (rho, c) = (l.rho(), c2(l.t).sqrt());
            println!("chamber: section {:.4} m^2, {:.0} K, {} modes", l.area, l.t, k.modes.len());
            println!("  m n l     Hz   Q walls  T60 walls   T60 with both tubes open (ms)   coupling in, out");
            let v: f64 = net.lines[k.line].area;
            for m in &k.modes {
                let (w, s) = Cross::pitch(m, l.t, rho);
                // the tubes as pipes without end: 2 s = c sum(A e^2) / V
                let areas = k.ends.map(|e| net.losses[e].area);
                let vol = v * k.length();
                let s2 = s + 0.5 * c * (areas[0] * m.e[0] * m.e[0] + areas[1] * m.e[1] * m.e[1]) / vol;
                println!("  {:?} {:6.0} {:8.0} {:9.0} {:12.1}   {:6.2} {:6.2}", m.m, w / 2.0 / PI, 0.5 * w / s, 6908.0 / s, 6908.0 / s2, m.e[0], m.e[1]);
            }
        }
        return;
    }
    // mean square over a second: the plane wave at the chamber's end, against
    // the cross modes over all of it
    let (mut plane, mut cross) = (0.0, 0.0);
    // four high-passes in a row, 1.5 kHz each
    let steep = |x: f64, s: &mut [f64; 4]| {
        s.iter_mut().fold(x, |x, s| {
            *s += 0.178 * (x - *s);
            x - *s
        })
    };
    let mut slow = [[0.0; 4]; 400];
    for _ in 0..48000 {
        b.tick();
        let net = &b.gas.exhaust.net;
        let Some(k) = net.chambers.first() else { return println!("no chamber") };
        plane += steep(net.p(a(k.line)), &mut slow[0]).powi(2);
        cross += k.pressures().zip(&mut slow[1..]).map(|(p, s)| steep(p, s).powi(2)).sum::<f64>();
    }
    let db = |x: f64| 10.0 * (x / 48000.0 / 4e-10).log10();
    println!("{} above 2-3 kHz: plane {:.1} dB, cross {:.1} dB", x[1], db(plane), db(cross));
}
