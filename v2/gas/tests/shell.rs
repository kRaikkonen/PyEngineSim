//! Cross modes of a silencer's chambers (shell.rs): pitch, decay, transmission
//! against closed formulas; energy and mass against the books.
//! tools/v2_box.py holds the same chambers against a finite-difference solution.
use std::f64::consts::PI;
use v2_base::dsp::Rng;
use v2_base::P_ATM;
use v2_gas::net::c2;
use v2_gas::nodes::{Loss, Rim, Waves};
use v2_gas::shell::{disc, Cross, Hole, Shape};
use v2_gas::thermo::R_GAS;
use v2_gas::warmth::{c2_ref, T_REF};

type Z = (f64, f64);
fn mul(a: Z, b: Z) -> Z {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn add(a: Z, b: Z) -> Z {
    (a.0 + b.0, a.1 + b.1)
}
fn div(a: Z, b: Z) -> Z {
    let n = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / n, (a.1 * b.0 - a.0 * b.1) / n)
}

fn shape(section: f64, length: f64, r: [f64; 2]) -> (Shape, [Hole; 2]) {
    let s = Shape::oval(section, length);
    (s, [s.hole(PI * r[0] * r[0], [-0.75, 0.3]), s.hole(PI * r[1] * r[1], [0.75, -0.3])])
}

/// Answer of a chamber to unit pulses at sample 0, tubes without end on both
/// sides.  Only the cross modes: the box line's place is taken by a closed end
/// of no compliance (its two ends held at the pressure of nothing arriving).
struct Stand {
    k: Cross,
    n: Vec<Loss>,
    w: Waves,
}

impl Stand {
    fn new(s: Shape, holes: [Hole; 2], t: f64, sr: f64) -> Stand {
        let (mut k, left) = Cross::new(s, holes, 0.0, [0, 1], 0, sr);
        let rho = P_ATM / (R_GAS * t);
        k.control(t, rho, 1.0);
        k.control(t, rho, 1.0);
        let z = c2(t).sqrt() * T_REF / t;
        let wide = s.0[0] * s.0[1];
        let y = vec![holes[0].area / z, wide / z, wide / z, holes[1].area / z];
        let w = Waves { inc: vec![0.0; 4], out: vec![0.0; 4], z: y.iter().map(|y| 1.0 / y).collect(), y };
        let mut n = vec![Loss::new(0, 1, 0.0, 0.0, 0.0, holes[0].area), Loss::new(2, 3, 0.0, 0.0, 0.0, holes[1].area)];
        for i in 0..2 {
            n[i].rim = Some(Rim::of([0, 3][i], holes[i].area, left[i], sr));
            n[i].heavy = T_REF / t;
            n[i].control(rho * t / T_REF, sr, 1.0);
            n[i].control(rho * t / T_REF, sr, 1.0);
        }
        Stand { k, n, w }
    }
}

/// The two-port of the cross modes as the plain sum over 128 000 of them, at single
/// frequencies: pitch, decay, strength and the mass left to the rim, all at once.
#[test]
fn the_closed_formula() {
    let (sr, t) = (48000.0, 700.0);
    let (s, holes) = shape(0.0147, 0.113, [0.030, 0.025]);
    let mut x = Stand::new(s, holes, t, sr);
    let n = 1 << 15;
    let mut h = Vec::with_capacity(n);
    for i in 0..n {
        x.w.inc = vec![if i == 0 { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0];
        x.k.scatter(&mut x.n, &mut x.w);
        h.push(x.w.out[3]);
    }
    let c = c2(t).sqrt();
    let [a, b, len] = s.0;
    let (mut worst, mut mean, mut count) = (0.0f64, 0.0, 0.0);
    for i in 0..117 {
        let f = 200.0 + 50.0 * i as f64;
        let w = 2.0 * PI * f;
        let got = h.iter().enumerate().fold((0.0, 0.0), |s, (i, v)| (s.0 + v * (w * i as f64 / sr).cos(), s.1 - v * (w * i as f64 / sr).sin()));
        // impedances in units of flow at T_REF
        let mut zz = [(0.0, 0.0); 3];
        for m in 0..40 {
            for n in 0..40 {
                if m + n == 0 {
                    continue;
                }
                let (km, kn) = (m as f64 * PI / a, n as f64 * PI / b);
                let k = km.hypot(kn);
                let psi = [0, 1].map(|i| {
                    let g = |q: usize, k: f64, x: f64, w: f64| if q == 0 { 1.0 } else { 2f64.sqrt() * (k * (x + 0.5 * w)).cos() };
                    g(m, km, holes[i].at[0], a) * g(n, kn, holes[i].at[1], b) * disc(k * (holes[i].area / PI).sqrt())
                });
                for l in 0..80 {
                    let kl = l as f64 * PI / len;
                    let k2 = k * k + kl * kl;
                    // w0^2 - w^2 + j w w0 / Q, the layers' Q worked out here again
                    let w0 = c * k2.sqrt();
                    let side = |kw: f64, w: f64| if kw > 0.0 { 2.0 } else { 1.0 } / w * (1.0 - kw * kw / k2 + 0.4048);
                    let layer = (2.0 * 1.85e-5 * (t / 298.0).powf(0.7) * R_GAS * t / P_ATM / w0).sqrt();
                    let iq = 1.6 * layer * (side(km, a) + side(kn, b) + side(kl, len));
                    let eps = if l == 0 { 1.0 } else { 2.0 };
                    let one = div((0.0, w * c2_ref(t) * eps / (a * b * len)), (w0 * w0 - w * w, w * w0 * iq));
                    let odd = if l % 2 == 1 { -1.0 } else { 1.0 };
                    zz[0] = add(zz[0], mul((psi[0] * psi[0], 0.0), one));
                    zz[1] = add(zz[1], mul((psi[0] * psi[1] * odd, 0.0), one));
                    zz[2] = add(zz[2], mul((psi[1] * psi[1], 0.0), one));
                }
            }
        }
        // out[3] = m1 / y3 with (za + zb + jZ) m = drive
        let z: Vec<f64> = x.w.z.clone();
        let (d0, d1, r) = (add((z[0] + z[1], 0.0), zz[0]), add((z[2] + z[3], 0.0), zz[2]), zz[1]);
        let det = add(mul(d0, d1), mul(mul(r, r), (-1.0, 0.0)));
        let m1 = div(mul((2.0, 0.0), r), det);
        let want = m1.0.hypot(m1.1) * z[3];
        let e = 20.0 * (got.0.hypot(got.1) / want).log10();
        // where the theory lets nothing through, dB mean nothing
        if want > 0.03 {
            if e.abs() > 1.0 {
                println!("{f} Hz: {:.1} dB for {:.1}", 20.0 * want.log10() + e, 20.0 * want.log10());
            }
            worst = worst.max(e.abs());
            mean += e.abs();
            count += 1.0;
        }
    }
    println!("error {:.2} dB mean, {worst:.2} at worst, 200-6000 Hz, {} modes", mean / count, x.k.modes.len());
    assert!(mean / count < 0.5 && worst < 2.5, "{worst}");
}

/// Struck and left alone (tubes nearly shut), each mode rings at its pitch and
/// dies at its rate: a box so small that it has one.
#[test]
fn pitch_and_decay() {
    for (sr, t) in [(24000.0, 700.0), (48000.0, 400.0), (48000.0, 900.0), (96000.0, 700.0)] {
        let s = Shape([0.055, 0.020, 0.030]);
        let hole = Hole { area: 1e-10, at: [-0.02, 0.0] };
        let (mut k, _) = Cross::new(s, [hole; 2], 0.0, [0, 1], 0, sr);
        assert_eq!(k.modes.len(), 1, "{:?}", k.modes);
        let rho = P_ATM / (R_GAS * t);
        k.control(t, rho, 1.0);
        k.control(t, rho, 1.0);
        let y = vec![1e-13; 4];
        let mut w = Waves { inc: vec![1e3, 0.0, 0.0, 0.0], out: vec![0.0; 4], z: vec![1e13; 4], y };
        let mut n = vec![Loss::new(0, 1, 0.0, 0.0, 0.0, 1e-3), Loss::new(2, 3, 0.0, 0.0, 0.0, 1e-3)];
        k.scatter(&mut n, &mut w);
        w.inc[0] = 0.0;
        let e0 = k.energy();
        let (mut turns, mut last) = (0, 0.0);
        let count = (0.05 * sr) as usize;
        for _ in 0..count {
            k.scatter(&mut n, &mut w);
            let p = k.first();
            if last < 0.0 && p >= 0.0 {
                turns += 1;
            }
            last = p;
        }
        let secs = count as f64 / sr;
        let (f, rate) = (turns as f64 / secs, 0.5 * (e0 / k.energy()).ln() / secs);
        // by hand: half a wave across 55 mm, and the layers' share of it
        let c = (v2_gas::thermo::gamma(t) * R_GAS * t).sqrt();
        let f0 = c / 0.11;
        let nu = 1.85e-5 * (t / 298.0f64).powf(0.7) / rho;
        let delta = (nu / (PI * f0)).sqrt();
        let wall = 2.0 * 0.405 / 0.055 + 1.405 / 0.020 + 1.405 / 0.030;
        let rate0 = 0.5 * 2.0 * PI * f0 * delta * wall * 1.6;
        println!("{sr} Hz, {t} K: {f:.0} Hz (theory {f0:.0}), decay {rate:.1} /s ({rate0:.1}), T60 {:.0} ms", 6908.0 / rate);
        assert!((f / f0 - 1.0).abs() < 0.005 && (rate / rate0 - 1.0).abs() < 0.02);
    }
}

/// Whatever arrives, with jets, friction and a temperature that runs up and
/// down: never more given back than taken, and no mass made.
#[test]
fn a_chamber_is_passive() {
    let mut rng = Rng::new(11);
    for case in 0..40 {
        let sr = [24000.0, 48000.0, 96000.0][case % 3];
        let (s, holes) = shape(0.012 + 0.03 * rng.uniform(), 0.06 + 0.2 * rng.uniform(), [0.02 + 0.015 * rng.uniform(), 0.02 + 0.015 * rng.uniform()]);
        let mut x = Stand::new(s, holes, 700.0, sr);
        let k = 1.5 * rng.uniform();
        for n in &mut x.n {
            (n.k, n.ks) = ([k, 0.5 * k], rng.uniform());
        }
        let smooth = 10f64.powf(-3.0 * rng.uniform());
        let mean = if case % 2 == 0 { 0.0 } else { 8e3 * rng.uniform() };
        let mut v = [0.0; 4];
        let (mut energy, mut scale) = (0.0, 0.0);
        for i in 0..60000 {
            if i % 128 == 0 {
                let t = 700.0 + 300.0 * (i as f64 * 3e-4).sin();
                x.k.control(t, 0.45, 128.0);
                for n in &mut x.n {
                    n.control(0.45, sr, 128.0);
                }
            }
            for e in 0..4 {
                v[e] += smooth * (6e4 * (rng.uniform() - 0.5) / smooth.sqrt() - v[e]);
                x.w.inc[e] = if i < 40000 { v[e] + if e == 0 { mean } else { 0.0 } } else { 0.0 };
            }
            x.k.scatter(&mut x.n, &mut x.w);
            let w = &x.w;
            let flow: f64 = (0..4).map(|e| w.y[e] * (w.inc[e] - w.out[e])).sum();
            let size: f64 = (0..4).map(|e| w.y[e] * (w.inc[e].abs() + w.out[e].abs())).sum();
            assert!(flow.abs() < 1e-9 * size + 1e-15, "case {case}: mass {flow} of {size}");
            energy += (0..4).map(|e| w.y[e] * (w.inc[e].powi(2) - w.out[e].powi(2))).sum::<f64>();
            scale += (0..4).map(|e| w.y[e] * w.inc[e].powi(2)).sum::<f64>();
            assert!(energy > -1e-6 * scale, "case {case} at {i}: {energy} of {scale}");
        }
        assert!(x.w.out.iter().all(|o| o.abs() < 1.0), "case {case}: still sounds {:?}", x.w.out);
    }
}

/// Every chamber gets its modes, whatever box comes behind it, and a flap works
/// on two tails behind one box as on one.
#[test]
fn in_a_whole_exhaust() {
    let fleet = v2_base::testkit::fleet();
    let car = |layout: &str| {
        let mut c = v2_base::Cfg::from_fleet(&fleet, "r35").unwrap();
        c.silencer_layout = layout.into();
        v2_gas::bench::Bench::new(&c, 48000.0)
    };
    for (layout, count) in [("packed+chambered", 2), ("chambered+packed", 2), ("chambered+chambered", 4), ("none+packed", 0)] {
        let b = car(layout);
        let net = &b.gas.exhaust.net;
        assert_eq!(net.chambers.len(), count, "{layout}");
        for k in &net.chambers {
            // in through a pipe and out through one, on the chamber's own two sides
            let (i, o) = (&net.losses[k.ends[0]], &net.losses[k.ends[1]]);
            assert!(net.lines[i.b / 2].area > 2.5 * net.lines[i.a / 2].area, "{layout}");
            assert!(net.lines[o.a / 2].area > 2.5 * net.lines[o.b / 2].area, "{layout}");
        }
    }
    let loud = |flap: f32| {
        let mut b = car("");
        b.command(2450.0, 0.2);
        b.bus.ecu.exhaust_valve = flap;
        b.settle(1.0);
        v2_gas::bench::spl(&b.read(0.5).tips)
    };
    let (shut, open) = (loud(0.0), loud(1.0));
    assert!(shut < open - 2.0, "flap: {shut} dB shut, {open} open");
}
