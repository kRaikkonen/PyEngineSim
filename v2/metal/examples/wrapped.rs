//! Does what happens inside the engine pass through a structure?
//!     wrapped <car> ...
//!  1. modes per octave of every part;
//!  2. structure attenuation: a push of the gas on each piston in turn, crank
//!     standing 25 deg after firing, level of the pressure less level at 1 m;
//!  3. one tap on the deck: how many modes answer (participation, 1/sum p^2 of
//!     the energies in an octave), how long, and when it reaches cover, sump and front.
#[path = "../tests/common/mod.rs"]
mod common;
use common::*;
use v2_base::*;

const SR: f64 = 48e3;
const N: usize = 1 << 14;
const OCT: [f64; 7] = [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];

fn answer(key: &str, crank: f64, push: impl Fn(&mut Bus, &mut v2_metal::Metal, usize)) -> (Vec<f32>, Vec<Vec<f32>>) {
    let c = car(key);
    let rig = Rig::new(&c);
    let run = |on: bool| {
        let mut m = v2_metal::Metal::new(&c, &rig, SR);
        let mut bus = Bus { crank_deg: crank, ..Default::default() };
        bus.drive.coolant_c = 20.0;
        for _ in 0..24_000 {
            m.step(&mut bus);
        }
        (0..N).map(|i| {
            if on { push(&mut bus, &mut m, i) }
            m.step(&mut bus);
            (airborne(&bus.metal), m.stations().to_vec())
        }).collect::<Vec<_>>()
    };
    let (a, b) = (run(true), run(false));
    let air = a.iter().zip(&b).map(|(x, y)| x.0 - y.0).collect();
    let st = (0..a[0].1.len()).map(|s| a.iter().zip(&b).map(|(x, y)| x.1[s] - y.1[s]).collect()).collect();
    (air, st)
}

fn power(x: &[f32]) -> Vec<f64> {
    let mut re: Vec<f64> = x.iter().map(|v| *v as f64).collect();
    let mut im = vec![0.0; re.len()];
    fft(&mut re, &mut im);
    (0..re.len() / 2).map(|i| re[i] * re[i] + im[i] * im[i]).collect()
}

/// energy decay in one octave (ms to -20 dB) and number of independent pieces
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for key in &args {
        let c = car(key);
        let rig = Rig::new(&c);
        let m = v2_metal::Metal::new(&c, &rig, SR);
        println!("== {key}");
        for (name, list) in m.census() {
            let row: Vec<String> = OCT.iter().map(|f| {
                let v: Vec<_> = list.iter().filter(|l| l.0 >= f / 2f64.sqrt() && l.0 < f * 2f64.sqrt()).collect();
                let overlap: f64 = v.iter().map(|l| l.0 * l.1 * 1.57).sum::<f64>() / (f * 0.7071);
                format!("{:3}({overlap:3.1})", v.len())
            }).collect();
            println!("modes {name:9} {}", row.join(" "));
        }
        let df = SR / N as f64;
        let mut sum = vec![0.0; N / 2];
        for k in 0..rig.n {
            let (air, _) = answer(key, (rig.fire_deg[k] + 25.0).rem_euclid(720.0), |b, _, i| {
                b.gas.cyl[k].p = P_ATM as f32 + if i == 0 { 1e5 } else { 0.0 };
            });
            // a click of 1e5 Pa has the same power in every bin
            for (s, p) in sum.iter_mut().zip(power(&air)) { *s += p / 1e10 }
        }
        let bands = [100.0, 200.0, 400.0, 630.0, 800.0, 1000.0, 1250.0, 1600.0, 2000.0, 2500.0, 3150.0, 4000.0, 5000.0, 6300.0, 8000.0, 10000.0];
        let row: Vec<String> = bands.iter().map(|f| {
            let v: Vec<f64> = (0..N / 2).filter(|i| { let g = *i as f64 * df; g > f / 1.122 && g < f * 1.122 }).map(|i| sum[i]).collect();
            // a car's engine fires one cylinder at a time: mean of them
            format!("{:4.0}", -10.0 * (v.iter().sum::<f64>() / v.len() as f64 / rig.n as f64).log10())
        }).collect();
        println!("atten Hz  {}", bands.iter().map(|f| format!("{f:4.0}")).collect::<Vec<_>>().join(" "));
        println!("atten dB  {}", row.join(" "));
        let (air, st) = answer(key, 60.0, |_, m, i| if i == 0 { m.hammer(true, 1, 0.01, 0.0) });
        let (low, _) = answer(key, 60.0, |_, m, i| if i == 0 { m.hammer(false, 1, 0.01, 0.0) });
        for (what, x) in [("deck tap", &air), ("main tap", &low)] {
            let p = power(x);
            let row: Vec<String> = OCT[2..].iter().map(|f| {
                let bin = |g: f64| (g / df) as usize;
                let (lo, hi) = (bin(f / 1.414), bin(f * 1.414).min(N / 2));
                // fluctuation of the narrow-band spectrum round the band's mean:
                // N_eff = (sum p)^2 / sum p^2, in Hz of occupied band
                let (s, q): (f64, f64) = p[lo..hi].iter().fold((0.0, 0.0), |a, v| (a.0 + v, a.1 + v * v));
                let occupied = s * s / q * df / (0.7071 * f);
                let mut b1 = dsp::Biquad::bandpass(*f, 1.4, SR);
                let mut b2 = b1;
                let e: Vec<f64> = x.iter().map(|v| (b2.run(b1.run(*v)) as f64).powi(2)).collect();
                let all: f64 = e.iter().sum();
                let mut run = 0.0;
                let t = e.iter().position(|v| { run += v; run > 0.99 * all }).unwrap();
                let lev = 10.0 * (s * 2.0 / N as f64 / SR / 4e-10).log10();
                format!("{lev:3.0} dB {:3.0}% {:4.1} ms", 100.0 * occupied, t as f64 / SR * 1e3)
            }).collect();
            println!("{what}  {}", row.join(" | "));
        }
        // how strongly a tap on the deck and its arrival elsewhere, re the nearest cover rail
        for (lo, hi) in [(500.0, 2000.0), (2000.0, 8000.0)] {
            let get = |x: &Vec<f32>| {
                let mut f = [dsp::Biquad::highpass(lo, 0.7, SR), dsp::Biquad::highpass(lo, 0.7, SR), dsp::Biquad::lowpass(hi, 0.7, SR)];
                let e: Vec<f64> = x.iter().map(|v| f.iter_mut().fold(*v, |a, b| b.run(a)) as f64).map(|v| v * v).collect();
                let all: f64 = e.iter().sum();
                let mut run = 0.0;
                let t = e.iter().position(|v| { run += v; run > 0.1 * all }).unwrap();
                (10.0 * all.max(1e-30).log10(), t as f64 / SR * 1e3)
            };
            let z = get(&st[0]);
            let row: Vec<String> = ["headF", "headR", "", "", "sumpF", "sumpR", "front", "rear"].iter().enumerate().filter(|n| !n.1.is_empty()).map(|(i, n)| {
                let v = get(&st[i]);
                format!("{n} {:+.0} dB {:.2} ms", v.0 - z.0, v.1)
            }).collect();
            println!("spread {lo:.0}-{hi:.0} Hz  {}", row.join(", "));
        }
    }
}
