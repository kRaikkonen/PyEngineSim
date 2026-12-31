//! What a blow inside the engine is at the two ears, the engine as one point
//! against the engine as five sides (voice/src/faces.rs).
//!     faces <car> ...
//! Blows: a hammer on the deck over each cylinder and on each main bearing.
//! Per view: energy in 0-1, 1-5, 5-20, 20-50 ms after the first arrival;
//! standard deviation (dB) of the response round its 1/3-octave mean, 200 Hz-5 kHz;
//! coherence of the two ears per octave 250 Hz-8 kHz; level, sides less point.
use std::f64::consts::PI;
use v2_base::{testkit, Bus, Cfg, Rig};
use v2_voice::scene::{Scene, METAL};
use v2_voice::View;

const SR: f64 = 48e3;
const N: usize = 1 << 13;

/// power and cross spectra at `BINS` frequencies, every 1/24 octave from 177 Hz
fn dft(x: &[f64], f: f64) -> (f64, f64) {
    let (s, c) = (2.0 * PI * f / SR).sin_cos();
    let (mut zr, mut zi, mut re, mut im) = (1.0, 0.0, 0.0, 0.0);
    for v in x {
        re += v * zr;
        im += v * zi;
        (zr, zi) = (zr * c + zi * s, zi * c - zr * s);
    }
    (re, im)
}

fn main() {
    let fleet = testkit::fleet();
    for key in std::env::args().skip(1) {
        let c = Cfg::from_fleet(&fleet, &key).unwrap();
        let rig = Rig::new(&c);
        for (view, name) in [(View::Chase, "chase"), (View::Bay, "bay")] {
            let mut print = Vec::new();
            for sides in [false, true] {
                let mut irs: Vec<[Vec<f64>; 2]> = Vec::new();
                for blow in 0..2 * rig.n {
                    let run = |hit: bool| {
                        let mut m = v2_metal::Metal::new(&c, &rig, SR);
                        let mut s = Scene::new(&c, &rig, view, SR);
                        let mut b = Bus { crank_deg: 60.0, ..Default::default() };
                        b.drive.coolant_c = 20.0;
                        let mut out = [vec![], vec![]];
                        for i in 0..12_000 + N {
                            if hit && i == 12_000 {
                                m.hammer(blow < rig.n, blow % rig.n, 0.01, 0.0);
                            }
                            m.step(&mut b);
                            if !sides {
                                b.metal.face = Default::default();
                            }
                            let e = s.step(&b)[METAL];
                            if i >= 12_000 {
                                out[0].push(e[0] as f64);
                                out[1].push(e[1] as f64);
                            }
                        }
                        out
                    };
                    let (a, z) = (run(true), run(false));
                    irs.push([0, 1].map(|e| a[e].iter().zip(&z[e]).map(|(x, y)| x - y).collect()));
                }
                let mut win = [0.0; 4];
                for ir in &irs {
                    let top = ir[0].iter().fold(0.0f64, |m, v| m.max(v.abs()));
                    let t0 = ir[0].iter().position(|v| v.abs() > 0.05 * top).unwrap();
                    for (i, v) in ir[0][t0..].iter().enumerate() {
                        let ms = i as f64 / SR * 1e3;
                        if let Some(w) = [1.0, 5.0, 20.0, 50.0].iter().position(|t| ms < *t) {
                            win[w] += v * v;
                        }
                    }
                }
                let all: f64 = win.iter().sum();
                let fs: Vec<f64> = (0..131).map(|i| 177.0 * 2f64.powf(i as f64 / 24.0)).collect();
                let spec: Vec<Vec<[(f64, f64); 2]>> = irs.iter().map(|ir| fs.iter().map(|f| [dft(&ir[0], *f), dft(&ir[1], *f)]).collect()).collect();
                let p2 = |z: (f64, f64)| z.0 * z.0 + z.1 * z.1;
                // fine structure, each blow for itself
                let mut dev = (0.0, 0.0);
                for s in &spec {
                    let l: Vec<f64> = s.iter().map(|z| 10.0 * p2(z[0]).max(1e-30).log10()).collect();
                    for i in 4..fs.len() - 4 {
                        if fs[i] < 5000.0 {
                            let mean = l[i - 4..=i + 4].iter().sum::<f64>() / 9.0;
                            dev.0 += (l[i] - mean).powi(2);
                            dev.1 += 1.0;
                        }
                    }
                }
                // coherence over the blows and a third of an octave of bins
                let coh: Vec<String> = [250.0, 500.0, 1000.0, 2000.0, 4000.0].iter().map(|f0| {
                    let (mut sum, mut n) = (0.0, 0.0);
                    for i in (0..fs.len()).filter(|i| fs[*i] > f0 / 1.42 && fs[*i] < f0 * 1.42) {
                        let (mut l, mut r, mut x) = (0.0, 0.0, (0.0, 0.0));
                        for s in &spec {
                            let [a, b] = s[i];
                            l += p2(a);
                            r += p2(b);
                            x.0 += a.0 * b.0 + a.1 * b.1;
                            x.1 += a.1 * b.0 - a.0 * b.1;
                        }
                        sum += p2(x) / (l * r).max(1e-60);
                        n += 1.0;
                    }
                    format!("{:.2}", sum / n)
                }).collect();
                let level: Vec<f64> = [250.0, 500.0, 1000.0, 2000.0, 4000.0].iter().map(|f0| {
                    let mut e = 0.0;
                    for i in (0..fs.len()).filter(|i| fs[*i] > f0 / 1.42 && fs[*i] < f0 * 1.42) {
                        e += spec.iter().map(|s| p2(s[i][0]) + p2(s[i][1])).sum::<f64>() * fs[i];
                    }
                    10.0 * e.log10()
                }).collect();
                println!("{key:6} {name:5} {} | 0-1/1-5/5-20/20-50 ms {:5.1} {:5.1} {:5.1} {:5.1} dB | fine {:.1} dB | ears {}",
                    if sides { "sides" } else { "point" }, 10.0 * (win[0] / all).log10(), 10.0 * (win[1] / all).log10(), 10.0 * (win[2] / all).log10(), 10.0 * (win[3] / all).log10(),
                    (dev.0 / dev.1 as f64).sqrt(), coh.join(" "));
                print.push(level);
            }
            println!("{key:6} {name:5} level, sides less point, 250..4000 Hz: {}", print[1].iter().zip(&print[0]).map(|(a, b)| format!("{:+.1}", a - b)).collect::<Vec<_>>().join(" "));
        }
    }
}
