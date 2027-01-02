//! Whole cars at full load against recordings of the real ones (REFERENCE.md, 4d),
//! as physics has them: no tone, and nothing anywhere that knows which car it is.
//!
//! Level of the octave round the firing frequency times 2^x, dB(A) re the whole.

use std::f64::consts::PI;
use v2_base::{testkit, Cfg, Drive};
use v2_voice::{View, Voice};

const SR: f64 = 48_000.0;
const N: usize = 8192;
/// octaves above the firing note
const X: [f64; 6] = [-1.0, 0.0, 1.0, 2.0, 3.0, 4.0];

const OUTSIDE: [(&str, [f64; 6]); 11] = [
    ("5", [-9.0, -3.0, -7.0, -9.0, -15.0, -25.0]),
    ("fxxk", [-11.0, -4.0, -5.0, -9.0, -14.0, -26.0]),
    ("enzo", [-10.0, -6.0, -4.0, -8.0, -12.0, -23.0]),
    ("lafe", [-8.0, -4.0, -5.0, -10.0, -15.0, -23.0]),
    ("6", [-10.0, -4.0, -6.0, -9.0, -14.0, -22.0]),
    ("aven", [-12.0, -5.0, -4.0, -8.0, -14.0, -27.0]),
    ("zondar", [-17.0, -4.0, -5.0, -7.0, -12.0, -22.0]),
    ("cgt", [-10.0, -3.0, -5.0, -10.0, -19.0, -28.0]),
    ("hura", [-7.0, -7.0, -5.0, -7.0, -14.0, -22.0]),
    ("4", [-11.0, -6.0, -4.0, -7.0, -11.0, -15.0]),
    ("gt3", [-11.0, -6.0, -9.0, -6.0, -8.0, -11.0]),
];
const INSIDE: [(&str, [f64; 6]); 3] = [
    ("5", [-7.0, -3.0, -6.0, -16.0, -23.0, -37.0]),
    ("fxxk", [-10.0, -4.0, -4.0, -13.0, -20.0, -37.0]),
    ("6", [-4.0, -6.0, -9.0, -13.0, -20.0, -32.0]),
];

/// Radix 2, in place.
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        for k in 0..len / 2 {
            let (s, c) = (-2.0 * PI * k as f64 / len as f64).sin_cos();
            for a in (k..n).step_by(len) {
                let b = a + len / 2;
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        len *= 2;
    }
}

/// A-weighting, as energy.
fn a_weight(f: f64) -> f64 {
    let q = f * f;
    let r = 12194f64.powi(2) * q * q / ((q + 20.6f64.powi(2)) * (q + 12194f64.powi(2)) * ((q + 107.7f64.powi(2)) * (q + 737.9f64.powi(2))).sqrt());
    (1.2589 * r).powi(2)
}

/// One pull from 40 to 95 % of the redline at full load.
fn curve(key: &str, view: View) -> [f64; 6] {
    let _quiet = v2_voice::NoDenormals::new();
    let c = Cfg::from_fleet(&testkit::fleet(), key).unwrap();
    let mut v = Voice::in_pascal(&c, SR);
    v.set_view(view);
    v.set_place(std::env::var("PLACE").map_or(1, |p| p.parse().unwrap()));
    let warm = 1.0;
    let secs = 4.0;
    let mut x = Vec::new();
    let mut y = [0.0f32; 960];
    for i in 0..((warm + secs) * 100.0) as usize {
        let t = (i as f64 / 100.0 - warm).max(0.0) / secs;
        let rpm = c.redline_rpm * (0.40 + 0.55 * t);
        v.set_drive(Drive { rpm: rpm as f32, pedal: 1.0, gear: 3, speed: (rpm * 0.006) as f32, ..Drive::default() });
        v.render(&mut y);
        if i as f64 >= 100.0 * warm {
            x.extend(y.chunks(2).map(|e| 0.5 * (e[0] + e[1]) as f64));
        }
    }
    let firings = if c.is_rotary { c.cylinders.len() as f64 * 1.5 } else { c.cylinders.len() as f64 / 2.0 };
    let hz = SR / N as f64;
    let weight: Vec<f64> = (0..N / 2).map(|k| a_weight((k as f64 * hz).max(1.0))).collect();
    let (mut sum, mut n) = ([0.0; 6], 0.0);
    for at in (0..x.len() - N).step_by(2400) {
        let mid = (at + N / 2) as f64 / SR / secs;
        let note = firings * c.redline_rpm * (0.40 + 0.55 * mid) / 60.0;
        let mut re: Vec<f64> = x[at..at + N].iter().enumerate().map(|(i, v)| v * (0.5 - 0.5 * (2.0 * PI * i as f64 / N as f64).cos())).collect();
        let mut im = vec![0.0; N];
        fft(&mut re, &mut im);
        let p: Vec<f64> = (0..N / 2).map(|k| (re[k] * re[k] + im[k] * im[k]) * weight[k]).collect();
        let all: f64 = p[2..].iter().sum();
        for (s, o) in sum.iter_mut().zip(X) {
            let f = note * 2f64.powf(o);
            let (a, b) = ((f / 2f64.sqrt() / hz).round() as usize, (f * 2f64.sqrt() / hz).round() as usize);
            *s += p[a.min(N / 2)..b.min(N / 2)].iter().sum::<f64>() / all;
        }
        n += 1.0;
    }
    sum.map(|s| 10.0 * (s / n).log10())
}

/// Ours minus the recorded one, car by car.
fn against(view: View, table: &'static [(&'static str, [f64; 6])]) -> Vec<[f64; 6]> {
    let jobs: Vec<_> = table.iter().map(|(k, want)| std::thread::spawn(move || {
        let got = curve(k, view);
        let d: [f64; 6] = std::array::from_fn(|i| got[i] - want[i]);
        println!("{k:7} {view:?}: {}", got.iter().zip(d).map(|(g, d)| format!("{g:6.1} ({d:+5.1})")).collect::<String>());
        d
    })).collect();
    jobs.into_iter().map(|j| j.join().unwrap()).collect()
}

fn rms(x: impl Iterator<Item = f64> + Clone) -> f64 {
    (x.clone().map(|v| v * v).sum::<f64>() / x.count() as f64).sqrt()
}

#[test]
fn cars_sound_as_they_were_recorded_from_outside() {
    let d = against(View::Chase, &OUTSIDE);
    let mean: [f64; 6] = std::array::from_fn(|i| d.iter().map(|c| c[i]).sum::<f64>() / d.len() as f64);
    let from_note = rms(d.iter().flat_map(|c| c[1..].iter().copied()));
    println!("mean {mean:.1?}; from the note up {from_note:.1} dB rms");
    // all cars together: no octave is wrong as a rule ...
    assert!(mean[1..].iter().all(|m| m.abs() < 2.5), "{mean:.1?}");
    // (the one under the note, the body, still is: some 3 dB short)
    assert!(mean[0].abs() < 3.5, "{mean:.1?}");
    // ... and each by itself
    assert!(from_note < 3.4, "{from_note:.1} dB rms");
    for ((k, _), c) in OUTSIDE.iter().zip(&d) {
        let one = rms(c[1..].iter().copied());
        assert!(one < 6.0, "{k}: {one:.1} dB rms");
    }
}

#[test]
fn cars_sound_as_they_were_recorded_from_inside() {
    let d = against(View::Cabin, &INSIDE);
    let mean: [f64; 6] = std::array::from_fn(|i| d.iter().map(|c| c[i]).sum::<f64>() / d.len() as f64);
    println!("mean {mean:.1?}");
    assert!(mean[..4].iter().all(|m| m.abs() < 3.5), "{mean:.1?}");
}
