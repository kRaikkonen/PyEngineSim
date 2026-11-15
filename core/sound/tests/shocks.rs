//! Shocks, the ground, the listener and the jet (network.rs), against their
//! closed forms.

mod common;

use common::*;
use es_sound::gas::GasModel;
use es_sound::{Network, NodeSpec};

const RATE: f64 = 48_000.0;

fn c_of(t: f64) -> f64 {
    let g = GasModel { gamma_const: 0.0 };
    (g.gamma(t) * 287.0 * t).sqrt()
}

fn step(net: &mut Network, q: f64) -> f64 {
    net.arrive();
    let v = net.port(0);
    net.scatter(&[q]);
    v.p + v.z * q
}

/// Complex Fourier component of `x` at `f` Hz, as (magnitude of a sine of
/// that amplitude).
fn amp(x: &[f64], f: f64) -> f64 {
    let w = 2.0 * core::f64::consts::PI * f / RATE;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        re += v * (w * i as f64).cos();
        im -= v * (w * i as f64).sin();
    }
    2.0 * (re * re + im * im).sqrt() / x.len() as f64
}

/// The exact (inviscid) harmonics of a sine of unit amplitude that has
/// travelled `sigma` shock distances: between the shocks, the branch of
/// theta = pi - asin(u) - sigma u through u(pi) = 0 (Blackstock 1966); at
/// theta = 0 the jump that the equal-area rule puts there.
fn blackstock(sigma: f64, n: usize) -> Vec<f64> {
    let m = 20_000;
    let mut re = vec![0.0; n + 1];
    let mut im = vec![0.0; n + 1];
    for j in 0..m {
        let th = (j as f64 + 0.5) / m as f64 * 2.0 * core::f64::consts::PI;
        // F(u) = pi - asin(u) - sigma u - th falls with u: bisect on [-1, 1]
        let (mut lo, mut hi) = (-1.0f64, 1.0f64);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if core::f64::consts::PI - mid.asin() - sigma * mid - th > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let u = 0.5 * (lo + hi);
        for k in 1..=n {
            re[k] += u * (k as f64 * th).cos();
            im[k] += u * (k as f64 * th).sin();
        }
    }
    (0..=n).map(|k| 2.0 * (re[k] * re[k] + im[k] * im[k]).sqrt() / m as f64).collect()
}

#[test]
fn a_shock_saws_and_decays() {
    // Past the shock distance a sine is a sawtooth: harmonics near 1/n,
    // and the shock eats it -- at sigma = x / x_shock the fundamental is
    // about 2 / (1 + sigma) of what was sent (exact: Blackstock's solution).
    let gas = GasModel { gamma_const: 0.0 };
    let g = gas.gamma(293.0);
    let c = c_of(293.0);
    let (f, a0) = (500.0, 2_000.0);
    let k = (g + 1.0) / (2.0 * g * P_ATM);
    let x_shock = c / (k * a0 * 2.0 * core::f64::consts::PI * f);
    for sigma in [2.0, 4.0] {
        let len = sigma * x_shock;
        let mut p = Plumber::new();
        let v = p.node(NodeSpec::Valve { cylinder: 0 });
        // (weak: the theory is first order in the pressure; and wide, so its
        // walls take next to nothing)
        let n = p.pipe(v, len, circle(2.0), 0.0, 0.0);
        let n = p.pipe(n, 48.0, circle(2.0), 0.0, 0.0);
        p.make(n, NodeSpec::Open { radius: 1.0, noise: 0.0, distance: 0.0, height: 0.0, angle_deg: 90.0 });
        let mut net = Network::new(&p.spec, 1, RATE).unwrap();
        net.set_gas(&gas, 293.0, &[1.0; 6], &[1.0; 2], true);
        let z = {
            net.arrive();
            let z = net.port(0).z;
            net.scatter(&[0.0]);
            z
        };
        let per = (RATE / f) as usize;
        let skip = (len / c * RATE) as usize + 20 * per;
        let n_fft = 40 * per;
        let mut x = Vec::with_capacity(n_fft);
        for i in 0..skip + n_fft {
            let w = 2.0 * core::f64::consts::PI * f * i as f64 / RATE;
            let ease = (i as f64 / (10 * per) as f64).min(1.0);
            step(&mut net, ease * a0 / z * w.sin());
            if i >= skip {
                x.push(net.arriving(0, true));
            }
        }
        let got: Vec<f64> = (1..=5).map(|h| amp(&x, h as f64 * f) / a0).collect();
        let want = blackstock(sigma, 5);
        println!(
            "sigma {sigma}: B1 {:.4} (exact {:.4}, 2/(1+s) {:.4}); B2/B1 {:.3} ({:.3}) B3/B1 {:.3} ({:.3}) B5/B1 {:.3} ({:.3})",
            got[0],
            want[1],
            2.0 / (1.0 + sigma),
            got[1] / got[0],
            want[2] / want[1],
            got[2] / got[0],
            want[3] / want[1],
            got[4] / got[0],
            want[5] / want[1]
        );
        assert!((got[0] / want[1] - 1.0).abs() < 0.03, "fundamental at sigma {sigma}");
        for h in [2, 3, 5] {
            let r = (got[h - 1] / got[0]) / (want[h] / want[1]);
            assert!((r - 1.0).abs() < 0.05, "harmonic {h} at sigma {sigma}: {r}");
        }
    }
}

#[test]
fn a_shocked_pulse_train_keeps_its_mass() {
    // one-sided pulses (an exhaust's), strong enough to shock in the pipe:
    // what comes out over whole cycles is what went in.  To the last digit
    // only in the linear pipe; with shocks, to where each one is placed --
    // a fraction of a sample, which is a fraction of a per cent of the
    // mean flow of pulses that strong.
    let gas = GasModel { gamma_const: 0.0 };
    for (q_peak, tol) in [(0.08, 3.0e-4), (0.25, 1.0e-2), (0.5, 1.0e-2)] {
        let mut p = Plumber::new();
        let v = p.node(NodeSpec::Valve { cylinder: 0 });
        let n = p.pipe(v, 2.0, circle(0.05), 1.0, 0.0);
        let n = p.pipe(n, 1.0, circle(0.05), 0.8, 0.0);
        p.make(n, NodeSpec::Open { radius: 0.025, noise: 0.0, distance: 0.0, height: 0.0, angle_deg: 90.0 });
        let mut net = Network::new(&p.spec, 1, RATE).unwrap();
        net.set_gas(&gas, 1000.0, &[1.0; 6], &[1.0; 2], true);
        let per = 480; // 100 pulses a second
        let (mut m_in, mut m_out) = (0.0, 0.0);
        let mut peak: f64 = 0.0;
        for i in 0..(4 * 48_000) {
            let ph = (i % per) as f64 / per as f64;
            let q = if ph < 0.3 { q_peak * (core::f64::consts::PI * ph / 0.3).sin() } else { 0.0 };
            let pv = step(&mut net, q);
            peak = peak.max(pv);
            if i >= 2 * 48_000 {
                m_in += q / RATE;
                m_out += net.q_out / RATE;
            }
        }
        println!("peak at the valve {:.0} kPa; over 2 s in {m_in:.6} kg, out {m_out:.6} kg ({:+.3} %)",
                 1e-3 * peak, 100.0 * (m_out / m_in - 1.0));
        assert!((m_out / m_in - 1.0).abs() < tol);
    }
}

#[test]
fn a_large_rarefaction_lags_as_riemann_says() {
    // a deep, slow drop of pressure never shocks; its every level arrives
    // when its own characteristic does: delay x c0 / (u + c), with
    // c = c0 (p / p0)^((g - 1) / 2g) and u = 2 (c - c0) / (g - 1)
    let gas = GasModel { gamma_const: 0.0 };
    let g = gas.gamma(293.0);
    let c0 = c_of(293.0);
    let len = 1.5;
    let mut p = Plumber::new();
    let v = p.node(NodeSpec::Valve { cylinder: 0 });
    let n = p.pipe(v, len, circle(1.0), 0.0, 0.0);
    let n = p.pipe(n, 20.0, circle(1.0), 0.0, 0.0);
    p.make(n, NodeSpec::Open { radius: 0.5, noise: 0.0, distance: 0.0, height: 0.0, angle_deg: 90.0 });
    let mut net = Network::new(&p.spec, 1, RATE).unwrap();
    net.set_gas(&gas, 293.0, &[1.0; 6], &[1.0; 2], true);
    let z = {
        net.arrive();
        let z = net.port(0).z;
        net.scatter(&[0.0]);
        z
    };
    let deep = -25_000.0;
    let (mut sent, mut got) = (Vec::new(), Vec::new());
    for i in 0..2000 {
        // down to `deep` over 600 samples, smoothly
        let x = (i as f64 / 600.0).min(1.0);
        let w = deep * 0.5 * (1.0 - (core::f64::consts::PI * x).cos());
        step(&mut net, w / z);
        sent.push(w);
        got.push(net.arriving(0, true));
    }
    let cross = |x: &[f64], level: f64| {
        let i = x.iter().position(|v| *v <= level).unwrap();
        (i - 1) as f64 + (x[i - 1] - level) / (x[i - 1] - x[i])
    };
    let d = len / c0 * RATE;
    for level in [-5_000.0, -15_000.0, -22_000.0] {
        let lag = cross(&got, level) - cross(&sent, level);
        let c = c0 * ((P_ATM + level) / P_ATM).powf((g - 1.0) / (2.0 * g));
        let u = 2.0 * (c - c0) / (g - 1.0);
        let want = d * c0 / (u + c);
        let earnshaw = d * (1.0 - (g + 1.0) / (2.0 * g) * level / P_ATM);
        println!("{:6.0} Pa: {lag:.2} samples (Riemann {want:.2}, first order {earnshaw:.2}, small {d:.2})", level);
        assert!((lag - want).abs() < 0.3, "{level} Pa: {lag} against {want}");
    }
}

/// A valve, a pipe, one open end `distance` m off, `height` m up, its axis
/// `angle` degrees from the listener; the listener's sum for a click.
fn click(distance: f64, height: f64, angle: f64, rebase: Option<f64>) -> Vec<f64> {
    let mut p = Plumber::new();
    let v = p.node(NodeSpec::Valve { cylinder: 0 });
    let n = p.pipe(v, 0.5, circle(0.04), 0.0, 0.0);
    p.make(n, NodeSpec::Open { radius: 0.02, noise: 0.0, distance, height, angle_deg: angle });
    let mut net = Network::new(&p.spec, 1, RATE).unwrap();
    net.set_steepening(false);
    if let Some(r) = rebase {
        net.rebase(r);
    }
    (0..4096).map(|i| {
        step(&mut net, if i == 0 { 1.0e-3 } else { 0.0 });
        net.dq_out
    })
    .collect()
}

#[test]
fn each_end_is_heard_off_the_ground_from_its_own_height() {
    // the image in the road: the same horizontal distance, the heights
    // added; it arrives (r_g - d) / c later, 0.95 d / r_g as loud
    let (d, h, ear) = (2.0, 0.5, 1.2);
    let plain = click(d, 0.0, 90.0, None);
    let echoed = click(d, h, 90.0, None);
    let dh2 = d * d - (ear - h) * (ear - h);
    let r_g = (dh2 + (ear + h) * (ear + h)).sqrt();
    let lag = ((r_g - d) / c_of(293.0) * RATE).round() as usize;
    let gain = 0.95 * d / r_g;
    println!("image {r_g:.3} m: {lag} samples later, x {gain:.3}");
    let mut worst: f64 = 0.0;
    let scale = plain.iter().fold(0.0f64, |a, v| a.max(v.abs()));
    for i in 0..plain.len() {
        let want = plain[i] + if i >= lag { gain * plain[i - lag] } else { 0.0 };
        worst = worst.max((echoed[i] - want).abs() / scale);
    }
    assert!(worst < 1.0e-12, "off by {worst}");
}

#[test]
fn an_open_end_beams_toward_its_axis() {
    // the one pole of the radiation sits where k a sin(angle) = 1: undo the
    // side-on pole of one response, put the 25 degree one on, and the
    // other response is what comes out
    let side = click(1.0, 0.0, 90.0, None);
    let near_axis = click(1.0, 0.0, 25.0, None);
    let c_air = c_of(293.0);
    let pole = |angle: f64| 1.0 - (-c_air / (0.02 * angle.to_radians().sin() * RATE)).exp();
    let (k90, k25) = (pole(90.0), pole(25.0));
    let (mut prev_in, mut out) = (0.0, 0.0);
    let scale = near_axis.iter().fold(0.0f64, |a, v| a.max(v.abs()));
    let mut worst: f64 = 0.0;
    for i in 0..side.len() {
        // y = y1 + k (x - y1): x = y1 + (y - y1) / k
        let x = prev_in + (side[i] - prev_in) / k90;
        prev_in = side[i];
        out += k25 * (x - out);
        worst = worst.max((out - near_axis[i]).abs() / scale);
    }
    let gain = |k: f64, f: f64| {
        let w = 2.0 * core::f64::consts::PI * f / RATE;
        let (re, im) = (1.0 - (1.0 - k) * w.cos(), (1.0 - k) * w.sin());
        k / (re * re + im * im).sqrt()
    };
    for f in [1000.0, 4000.0, 8000.0] {
        println!("{f:5.0} Hz: 25 degrees off the axis {:+.2} dB against side-on",
                 20.0 * (gain(k25, f) / gain(k90, f)).log10());
    }
    assert!(worst < 1.0e-9, "off by {worst}");
}

#[test]
fn every_source_is_timed_from_the_nearest_of_all() {
    // an end 2 m off, timed from a source 1 m off, is heard 1 m / c later
    let own = click(2.0, 0.0, 90.0, None);
    let shared = click(2.0, 0.0, 90.0, Some(1.0));
    let lag = (1.0 / c_of(293.0) * RATE).round() as usize;
    for i in 0..own.len() {
        let want = if i >= lag { own[i - lag] } else { 0.0 };
        assert!((shared[i] - want).abs() <= 1.0e-15 * own.iter().fold(0.0f64, |a, v| a.max(v.abs())));
    }
}

#[test]
fn a_runner_on_a_length_channel_moves_its_resonance() {
    // closed-open, its length x 1.25: f = c / (4 (1.25 L + 0.6133 a))
    let (length, d) = (0.6, 0.05);
    let mut p = Plumber::new();
    let v = p.node(NodeSpec::Valve { cylinder: 0 });
    let n = p.pipe(v, length, circle(d), 0.0, 0.0);
    p.spec.pipes[0].channel = 1;
    p.make(n, NodeSpec::Open { radius: 0.5 * d, noise: 0.0, distance: 0.0, height: 0.0, angle_deg: 90.0 });
    let gas = GasModel { gamma_const: 0.0 };
    let mut net = Network::new(&p.spec, 1, RATE).unwrap();
    net.set_steepening(false);
    net.set_gas(&gas, 293.0, &[1.0; 6], &[1.0, 1.25], true);
    let h: Vec<f64> = (0..1 << 15).map(|i| step(&mut net, if i == 0 { 1.0 } else { 0.0 })).collect();
    let want = c_of(293.0) / (4.0 * (1.25 * length + 0.6133 * 0.5 * d));
    let mut best = (0.0, 0.0);
    let mut f = 0.9 * want;
    while f < 1.1 * want {
        let m = amp(&h, f);
        if m > best.1 {
            best = (f, m);
        }
        f += 0.1;
    }
    println!("stretched 1.25: {:.1} Hz, formula {want:.1} Hz", best.0);
    assert!((best.0 / want - 1.0).abs() < 0.01);
}

/// Steady flow `q` out of a cold open end of diameter 0.04 m with jet
/// noise on: the rms sound pressure 1 m off, Pa.
fn jet_rms(q: f64) -> f64 {
    let mut p = Plumber::new();
    p.spec.jet = true;
    let v = p.node(NodeSpec::Valve { cylinder: 0 });
    let n = p.pipe(v, 0.5, circle(0.04), 0.0, 0.0);
    p.make(n, NodeSpec::Open { radius: 0.02, noise: 0.0, distance: 1.0, height: 0.0, angle_deg: 90.0 });
    let gas = GasModel { gamma_const: 0.0 };
    let mut net = Network::new(&p.spec, 1, RATE).unwrap();
    net.set_steepening(false);
    let mut s2 = 0.0;
    let n_avg = 96_000;
    for i in 0..(48_000 + n_avg) {
        if i % 32 == 0 {
            net.set_gas(&gas, 293.0, &[1.0; 6], &[1.0; 2], false);
        }
        step(&mut net, q);
        if i >= 48_000 {
            let pr = net.dq_out / (4.0 * core::f64::consts::PI);
            s2 += pr * pr;
        }
    }
    (s2 / n_avg as f64).sqrt()
}

#[test]
fn a_jet_roars_by_the_eighth_power() {
    // cold, so no density factor: p_rms = sqrt(K / 4 pi) rho D U^4 / (c^2 r)
    let rho = P_ATM / (287.0 * 293.0);
    let c = c_of(293.0);
    let a = circle(0.04);
    for q in [0.15, 0.30] {
        let u = q / (rho * a);
        let want = (3.0e-5 / (4.0 * core::f64::consts::PI)).sqrt() * rho * 0.04 * u.powi(4) / (c * c);
        let got = jet_rms(q);
        println!("{q} kg/s, {u:.0} m/s: {:.1} dB SPL at 1 m, Lighthill {:.1} dB",
                 20.0 * (got / 2e-5).log10(), 20.0 * (want / 2e-5).log10());
        assert!((20.0 * (got / want).log10()).abs() < 1.5);
    }
}





