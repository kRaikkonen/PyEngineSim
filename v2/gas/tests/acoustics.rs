//! Ducts and nodes against closed forms.

use std::f64::consts::PI;
use v2_gas::line::{Line, LineSpec, Steepener};
use v2_gas::nodes::{Branch, Junction, Loss, Mouth, Rim, Waves};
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

/// A tube opening into a box: the mass at the rim, and what it does to a wave,
/// against |T| = 2 / |1 + S1/S2 + z| with z = jkl in parallel with its resistance.
#[test]
fn rim_of_a_box() {
    let (small, wide, t) = (0.004, 0.030, 700.0);
    let c = sound(t);
    let r = (small / PI).sqrt();
    let l = 8.0 / (3.0 * PI) * r * (1.0 - 1.25 * (small / wide as f64).sqrt());
    for f in [250.0, 1000.0, 2000.0, 4000.0] {
        let mut w = waves(2);
        (w.y, w.z) = (vec![small / c, wide / c], vec![c / small, c / wide]);
        let mut n = Loss::new(0, 1, 0.0, 0.0, 0.0, small);
        n.rim = Some(Rim::new(0, small, wide, SR));
        let g = through(f, |x| {
            (w.inc[0], w.inc[1]) = (x, 0.0);
            n.scatter(&mut w);
            w.out[1]
        });
        let (kl, q) = (2.0 * PI * f / c * l, 1.44);
        let (re, im) = (kl * kl * q / (q * q + kl * kl), kl * q * q / (q * q + kl * kl));
        // pressure in the box = Z2 m
        let theory = 2.0 * small / wide / (1.0 + small / wide + re).hypot(im);
        println!("{f} Hz: {:.2} dB re no rim, theory {:.2}", 20.0 * (g * (1.0 + small / wide) * 0.5 * wide / small).log10(), 20.0 * (theory * (1.0 + small / wide) * 0.5 * wide / small).log10());
        assert!((g / theory - 1.0).abs() < 0.03, "{f}: {g} vs {theory}");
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
/// frequency, less at higher ones.  Against Munt's exact solution
/// (tools/v2_munt.py, 700 K gas into 298 K air), in total pressure.
#[test]
fn open_end_with_flow() {
    let (r, t) = (0.03, 700.0);
    let c = sound(t);
    let area = PI * r * r;
    let rho = P_ATM / (R_GAS * t);
    let reflect = |ka: f64, mach: f64| {
        let f = ka * c / (2.0 * PI * r);
        let y = area / c;
        let mut w = waves(1);
        (w.y, w.z) = (vec![y], vec![1.0 / y]);
        let mut m = Mouth::new(0, r, SR);
        // the steady wave that drives this flow: p+ - p- = rho c u, p+ + p- = rho u^2 / 2
        let u = mach * c;
        let steady = 0.5 * (rho * c * u + 0.5 * rho * u * u);
        // the mean flow, and with it the jet's own time, settles over 5000 samples
        for i in 0..60000 {
            if i % 128 == 0 {
                m.control(rho, 128.0);
            }
            w.inc[0] = steady;
            m.scatter(&mut w);
        }
        assert!((m.m / (rho * area * u) - 1.0).abs() < 0.01 || mach == 0.0);
        // a whole number of cycles in the window
        let f = (f / 5.0).round().max(1.0) * 5.0;
        through(f, |x| {
            w.inc[0] = steady + 10.0 * x;
            m.scatter(&mut w);
            0.1 * (w.out[0] - w.inc[0] + 10.0 * x + steady)
        })
    };
    // no flow: the heavy air outside takes more than (ka)^2 / 4
    for (ka, theory) in [(0.1, 0.983), (0.3, 0.876), (0.6, 0.674)] {
        let g = reflect(ka, 0.0);
        println!("no flow, ka {ka}: |R| {g:.3}, Munt {theory:.3}");
        assert!((g - theory).abs() < 0.04, "ka {ka}: {g} vs {theory}");
    }
    for (mach, row) in [
        (0.05, [(0.1, 0.905), (0.4, 0.911), (1.0, 0.937), (2.0, 0.953), (3.0, 0.934)]),
        (0.10, [(0.1, 0.819), (0.4, 0.828), (1.0, 0.870), (2.0, 0.880), (3.0, 0.822)]),
        (0.20, [(0.1, 0.668), (0.4, 0.680), (1.0, 0.737), (2.0, 0.703), (3.0, 0.586)]),
    ] {
        for (st, theory) in row {
            let g = reflect(st * mach, mach);
            println!("M {mach} w a/U {st}: |R| {g:.3}, Munt {theory:.3}, quasi-steady {:.3}", (1.0 - mach) / (1.0 + mach));
            assert!((g - theory).abs() < 0.035, "M {mach} St {st}: {g} vs {theory}");
        }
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

/// What rides on a big wave is moved, not eaten: theory takes nothing from it
/// (a first-order scheme took 5 dB at 4 kHz here).  And the steepening never
/// gives out more than it got, whatever comes.
#[test]
fn steepening_leaves_small_waves_alone() {
    for bias in [2e4, -1e4] {
        for (f, most) in [(1000.0, 0.02), (2000.0, 0.1), (4000.0, 0.6)] {
            let mut st = Steepener::new(16);
            let g = through(f, |x| (st.step((bias + 100.0 * x) as f32, 2.5e-5, 0.0) as f64 - bias) / 100.0);
            let db = 20.0 * g.log10();
            println!("on {bias} Pa, {f} Hz: {db:.3} dB");
            assert!(db < 0.01 && db > -most, "{f} Hz on {bias} Pa: {db} dB");
        }
    }
    let mut rng = v2_base::dsp::Rng::new(3);
    for (pulse, noise) in [(0.0, 3e2), (0.0, 3e3), (0.0, 3e4), (3e4, 0.0), (3e4, 3e2), (6e4, 3e3), (-3e4, 3e3)] {
        for lam in [3e-6f32, 1e-5, 3e-5, 1e-4] {
            let mut st = Steepener::new(24);
            let (mut a, mut b, mut top, mut most) = (0.0, 0.0, 0.0f64, 0.0f64);
            for i in 0..100000 {
                let t = (i % 480) as f64 / 480.0;
                let x = if i < 99000 { pulse * (t * 80.0).min(1.0) * (-10.0 * t).exp() + noise * (rng.uniform() - 0.5) } else { 0.0 };
                let y = st.step(x as f32, lam, 0.0) as f64;
                (a, b) = (a + x * x, b + y * y);
                (top, most) = (top.max(x.abs()), most.max(y.abs()));
            }
            assert!(b <= a * (1.0 + 1e-6), "pulse {pulse} noise {noise} lam {lam}: energy x {}", b / a);
            assert!(most < 1.1 * top, "pulse {pulse} noise {noise} lam {lam}: crest {top} -> {most}");
        }
    }
}

/// Header pipes that differ by a few millimetres carry a cylinder's pulse alike, at any
/// sample rate, and as theory has it.  (Stages in steps of eight, at 48 kHz: the crest's
/// lead fell from 0.196 of the way at 580 mm to 0.143 at 575, and from 0.184 at 320 mm to
/// nothing at 315.  47 cars had cylinders on both sides of such an edge, every third one
/// of a Zonda; at 32 kHz no pipe under 480 mm steepened anything.)
#[test]
fn nearly_equal_pipes_are_treated_alike() {
    // a weak shock runs at the mean of the speeds before and behind it
    let theory = 0.5 * 0.876 * 45e3 / P_ATM;
    for sr in [32000.0, 44100.0, 48000.0, 96000.0] {
        let mut last: Option<f64> = None;
        let mut line = String::new();
        for mm in (300..=900).step_by(5) {
            let length = 1e-3 * mm as f64;
            // time of arrival of a step of this height, in samples
            let arrival = |high: f64| {
                let mut l = Line::new(&LineSpec { length, area: 1.7e-3, wall_radius: 0.0233, roughness: 1.0, t0: 1070.0, crest: 5e4 }, sr);
                let mut before = 0.0;
                for i in 0..400 {
                    let (_, b) = l.arrive();
                    l.depart(high, 0.0);
                    if b > 0.5 * high {
                        return i as f64 - (b - 0.5 * high) / (b - before);
                    }
                    before = b;
                }
                panic!("nothing came through {mm} mm");
            };
            let slow = arrival(10.0);
            let lead = (slow - arrival(45e3)) / slow;
            if let Some(l) = last {
                assert!((lead - l).abs() < 0.035, "{sr} Hz, {mm} mm: {l:.3} -> {lead:.3} of the way");
            }
            if mm % 100 == 0 {
                line += &format!(" {lead:.3}");
            }
            // (a short pipe at a low rate has room for a few stages only: a little late)
            if mm >= 400 {
                assert!((0.85..1.05).contains(&(lead / theory)), "{sr} Hz, {mm} mm: {lead:.3} of the way, theory {theory:.3}");
            }
            last = Some(lead);
        }
        println!("{sr} Hz: lead of 45 kPa over 300..900 mm, of the way:{line}; theory {theory:.3}");
    }
}

/// Kirchhoff's wall attenuation, alpha = sqrt(omega nu / 2) / (r c) x 1.45.
#[test]
fn wall_loss() {
    let (r, len, t) = (0.02, 2.0, 700.0);
    let c = sound(t);
    let nu = 1.85e-5 * (t / 298.0f64).powf(0.7) / (P_ATM / (R_GAS * t));
    for f in [60.0, 125.0, 250.0, 500.0, 1000.0, 2500.0, 6000.0] {
        let mut l = Line::new(&LineSpec { length: len, area: PI * r * r, wall_radius: r, roughness: 1.0, t0: t, crest: 0.0 }, SR);
        let g = through(f, |x| {
            let (_, b) = l.arrive();
            l.depart(x, 0.0);
            b
        });
        let theory = 8.686 * (PI * f * nu).sqrt() / (r * c) * 1.45 * len;
        let got = -20.0 * g.log10();
        println!("{f} Hz: {got:.3} dB, Kirchhoff {theory:.3}");
        assert!((got / theory - 1.0).abs() < 0.25, "{f}: {got} vs {theory}");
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
