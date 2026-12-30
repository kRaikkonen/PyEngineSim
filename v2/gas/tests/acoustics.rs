//! Ducts and nodes against closed forms.

use std::f64::consts::PI;
use v2_gas::line::{Line, LineSpec, Steepener};
use v2_gas::nodes::{Branch, Junction, Loss, Mouth, Waves};
use v2_gas::thermo::{gamma, R_GAS};
use v2_base::P_ATM;

const SR: f64 = 48000.0;

fn line(length: f64, area: f64, t0: f64) -> Line {
    Line::new(&LineSpec { length, area, wall_radius: 1.0, roughness: 1.0, t0, crest: 0.0 }, SR)
}
fn sound(t: f64) -> f64 {
    (gamma(t) * R_GAS * t).sqrt()
}
fn waves(ends: usize) -> Waves {
    Waves { inc: vec![0.0; ends], out: vec![0.0; ends], y: vec![1.0; ends], z: vec![1.0; ends] }
}
fn arrive(l: &mut [Line], w: &mut Waves, from: usize) {
    for (i, l) in l.iter_mut().enumerate() {
        let e = from + 2 * i;
        (w.inc[e], w.inc[e + 1]) = l.arrive();
        for k in 0..2 {
            w.y[e + k] = l.y.v;
            w.z[e + k] = 1.0 / l.y.v;
        }
    }
}
/// amplitude (complex) of `x` at `f`
fn tone(x: &[f64], f: f64) -> (f64, f64) {
    let k = 2.0 / x.len() as f64;
    x.iter().enumerate().fold((0.0, 0.0), |s, (i, v)| {
        let a = 2.0 * PI * f * i as f64 / SR;
        (s.0 + k * v * a.cos(), s.1 + k * v * a.sin())
    })
}
fn abs(z: (f64, f64)) -> f64 {
    z.0.hypot(z.1)
}

/// Closed at one end, open at the other: resonances at odd quarter waves of
/// the length plus the unflanged end correction 0.613 r.
#[test]
fn quarter_wave_pipe() {
    let (len, r) = (0.60, 0.025);
    let t = 900.0;
    let mut l = [line(len, PI * r * r, t)];
    let mut w = waves(2);
    let mut shut = Junction::new(vec![0], 0.0, SR);
    let mut mouth = Mouth::new(1, r, SR);
    mouth.k = [0.0; 2];
    let mut x = Vec::new();
    for i in 0..48000 {
        arrive(&mut l, &mut w, 0);
        // a pulse at the closed end
        shut.source = if i < 2 { 1e-5 } else { 0.0 };
        shut.scatter(&mut w);
        mouth.scatter(&mut w);
        l[0].depart(w.out[0], w.out[1]);
        x.push(shut.p);
    }
    for n in 0..4 {
        let f0 = (2 * n + 1) as f64 * sound(t) / (4.0 * (len + 0.6133 * r));
        let best = (0..400).map(|i| f0 * (0.94 + 0.0003 * i as f64)).max_by(|a, b| abs(tone(&x, *a)).total_cmp(&abs(tone(&x, *b)))).unwrap();
        println!("mode {n}: {best:.1} Hz, theory {f0:.1}");
        assert!((best / f0 - 1.0).abs() < 0.012, "mode {n}: {best} vs {f0}");
    }
}

/// Transmission of a tone through what `scatter` puts between end 0 (wave
/// coming in) and end 1 (nothing coming back): out / in.
fn through(f: f64, mut stage: impl FnMut(f64) -> f64) -> f64 {
    let n = 9600;
    let mut y = Vec::new();
    for i in 0..3 * n {
        let v = stage((2.0 * PI * f * i as f64 / SR).sin());
        if i >= 2 * n {
            y.push(v);
        }
    }
    abs(tone(&y, f))
}

/// TL = 10 log(1 + (m - 1/m)^2 sin^2(kL) / 4).
#[test]
fn expansion_chamber() {
    let (s, big, len, t) = (0.002, 0.018, 0.30, 700.0);
    let m = big / s;
    for f in [120.0, 260.0, 440.0, 700.0, 865.0, 1200.0] {
        let mut l = [line(len, big, t)];
        // ends 0, 3: the pipes outside; 1, 2: the chamber
        let mut w = waves(4);
        let y = s / sound(t);
        for e in [0, 3] {
            w.y[e] = y;
            w.z[e] = 1.0 / y;
        }
        let mut a = Loss::new(0, 1, 0.0, 0.0, 0.0, s);
        let mut b = Loss::new(2, 3, 0.0, 0.0, 0.0, s);
        let g = through(f, |x| {
            arrive(&mut l, &mut w, 1);
            w.inc[0] = x;
            w.inc[3] = 0.0;
            a.scatter(&mut w);
            b.scatter(&mut w);
            l[0].depart(w.out[1], w.out[2]);
            w.out[3]
        });
        let kl = 2.0 * PI * f / sound(t) * len;
        let theory = 10.0 * (1.0 + 0.25 * (m - 1.0 / m).powi(2) * kl.sin().powi(2)).log10();
        let tl = -20.0 * g.log10();
        println!("{f} Hz: TL {tl:.2} dB, theory {theory:.2}");
        assert!((tl - theory).abs() < 0.35, "{f} Hz: {tl} vs {theory}");
    }
}

/// A side-branch resonator: TL = 20 log |1 + Zc / (2 Zb)|.
#[test]
fn helmholtz_branch() {
    let (s, t) = (0.002, 700.0);
    let c = sound(t);
    let (l, v, r) = (0.10 / 0.002, 0.004, 3e3);
    let comp = v / (c * c);
    let f0 = 1.0 / (2.0 * PI * (l * comp).sqrt());
    for k in [0.5, 0.8, 1.0, 1.25, 2.0] {
        let f = f0 * k;
        let mut w = waves(2);
        let y = s / c;
        (w.y, w.z) = (vec![y; 2], vec![1.0 / y; 2]);
        let mut j = Junction::new(vec![0, 1], 0.0, SR).with_branch(Branch::new(l, r, comp, SR));
        let g = through(f, |x| {
            (w.inc[0], w.inc[1]) = (x, 0.0);
            j.scatter(&mut w);
            w.out[1]
        });
        let om = 2.0 * PI * f;
        let x = om * l - 1.0 / (om * comp);
        let zb2 = r * r + x * x;
        let half = 0.5 / y;
        let theory = 10.0 * ((1.0 + half * r / zb2).powi(2) + (half * x / zb2).powi(2)).log10();
        let tl = -20.0 * g.log10();
        println!("{f:.0} Hz: TL {tl:.2} dB, theory {theory:.2}");
        assert!((tl - theory).abs() < 0.3, "{f} Hz: {tl} vs {theory}");
    }
}

/// Unflanged open end: Levine & Schwinger's |R| (to 5 %), and what comes out.
#[test]
fn open_end() {
    let r = 0.03;
    let t = 300.0;
    let c = sound(t);
    // |R| read off their figure / the usual fit 1 - 0.5 ka^2 ... e^(-ka) sqrt(pi ka)(1 + 3/32/ka^2)
    for (ka, theory) in [(0.2, 0.980), (0.4, 0.925), (0.6, 0.845), (1.0, 0.68), (1.5, 0.48)] {
        let f = ka * c / (2.0 * PI * r);
        let mut w = waves(1);
        let y = PI * r * r / c;
        (w.y, w.z) = (vec![y], vec![1.0 / y]);
        let mut m = Mouth::new(0, r, SR);
        m.k = [0.0; 2];
        let g = through(f, |x| {
            w.inc[0] = x;
            m.scatter(&mut w);
            w.out[0]
        });
        println!("ka {ka}: |R| {g:.3}, theory {theory}");
        // the lumped mass and resistance are a low-frequency form
        assert!((g - theory).abs() < 0.04 * (1.0 + ka), "ka {ka}: {g} vs {theory}");
    }
}

/// With outflow a mouth swallows sound: |R| = (1 - M) / (1 + M) at low
/// frequency (Munt), which is what the lost dynamic pressure amounts to.
#[test]
fn open_end_with_flow() {
    let (r, t) = (0.03, 700.0);
    let c = sound(t);
    let area = PI * r * r;
    let rho = P_ATM / (R_GAS * t);
    for mach in [0.05, 0.1, 0.2] {
        let y = area / c;
        let mut w = waves(1);
        (w.y, w.z) = (vec![y], vec![1.0 / y]);
        let mut m = Mouth::new(0, r, SR);
        for _ in 0..2 {
            m.control(rho, 1.0);
            m.q.step();
        }
        // the steady wave that drives this flow: p+ - p- = rho c u, p+ + p- = rho u^2 / 2
        let u = mach * c;
        let steady = 0.5 * (rho * c * u + 0.5 * rho * u * u);
        let g = through(60.0, |x| {
            w.inc[0] = steady + x;
            m.scatter(&mut w);
            w.out[0]
        });
        let theory = (1.0 - mach) / (1.0 + mach);
        println!("M {mach}: |R| {g:.3}, theory {theory:.3}, M got {:.3}", m.m / (rho * area * c));
        assert!((g - theory).abs() < 0.01);
    }
}

/// Fubini: a sine of finite amplitude grows harmonics B_n = 2 J_n(n s) / (n s)
/// with s the distance re shock formation.
#[test]
fn steepening_follows_fubini() {
    let bessel = |n: i32, x: f64| {
        (0..2000).map(|i| { let a = (i as f64 + 0.5) * PI / 2000.0; (n as f64 * a - x * a.sin()).cos() }).sum::<f64>() / 2000.0
    };
    let f = 200.0;
    let om = 2.0 * PI * f / SR;
    for sigma in [0.3, 0.6, 0.9] {
        let stages = 32;
        // crest advance per stage lam p; s = omega x total advance
        let p = 3e4;
        let lam = sigma / (om * p * stages as f64);
        let mut st = Steepener::new(stages);
        let mut y = Vec::new();
        for i in 0..14400 {
            let v = st.step((p * (om * i as f64).sin()) as f32, lam as f32, 0.0) as f64;
            if i >= 4800 {
                y.push(v / p);
            }
        }
        for n in 1..=3 {
            let got = abs(tone(&y, n as f64 * f));
            let th = 2.0 * bessel(n, n as f64 * sigma) / (n as f64 * sigma);
            println!("sigma {sigma} harmonic {n}: {got:.3}, Fubini {th:.3}");
            assert!((got - th).abs() < 0.03 + 0.12 * th, "sigma {sigma} n {n}: {got} vs {th}");
        }
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        assert!(mean.abs() < 1e-3, "steepening made a mean of {mean}");
    }
}

/// Kirchhoff's wall attenuation, alpha = sqrt(omega nu / 2) / (r c) x 1.45.
#[test]
fn wall_loss() {
    let (r, len, t) = (0.02, 2.0, 700.0);
    let c = sound(t);
    let nu = 1.85e-5 * (t / 298.0f64).powf(0.7) / (P_ATM / (R_GAS * t));
    for f in [1000.0, 2500.0, 6000.0] {
        let mut l = Line::new(&LineSpec { length: len, area: PI * r * r, wall_radius: r, roughness: 1.0, t0: t, crest: 0.0 }, SR);
        let g = through(f, |x| {
            let (_, b) = l.arrive();
            l.depart(x, 0.0);
            b
        });
        let theory = 8.686 * (PI * f * nu).sqrt() / (r * c) * 1.45 * len;
        let got = -20.0 * g.log10();
        println!("{f} Hz: {got:.3} dB, Kirchhoff {theory:.3}");
        assert!((got / theory - 1.0).abs() < 0.35, "{f}: {got} vs {theory}");
    }
}

/// Fractional delay: the time a wave takes is L / c, whatever the frequency.
#[test]
fn delay_is_exact() {
    for len in [0.2137, 0.5, 1.0321] {
        let t = 900.0;
        let mut l = line(len, 0.002, t);
        l.control(1.0);
        for f in [200.0, 2000.0, 5000.0] {
            let n = 4800;
            let (mut x, mut y) = (Vec::new(), Vec::new());
            for i in 0..3 * n {
                let v = (2.0 * PI * f * i as f64 / SR).sin();
                let (_, b) = l.arrive();
                l.depart(v, 0.0);
                if i >= 2 * n {
                    x.push(v);
                    y.push(b);
                }
            }
            let (a, b) = (tone(&x, f), tone(&y, f));
            let phase = a.1.atan2(a.0) - b.1.atan2(b.0);
            let want = -2.0 * PI * f * len / sound(t);
            let e = (phase - want + PI).rem_euclid(2.0 * PI) - PI;
            let samples = e / (2.0 * PI * f) * SR;
            println!("{len} m {f} Hz: off by {samples:.4} samples, gain {:.4}", abs(b) / abs(a));
            assert!(samples.abs() < 0.12, "{len} m at {f} Hz: {samples} samples");
        }
    }
}
