//! What each place of listening does to each source: 1/3-octave gains, dB
//! (sources: Pa at the ear per Pa at 1 m; forces: dB re 20 uPa per N).
//!   cargo run --release -p v2-voice --example responses -- aven

use v2_base::{testkit, Bus, Cfg, Rig};
use v2_voice::listener::Listener;
use v2_voice::VIEWS;

fn main() {
    let key = std::env::args().nth(1).unwrap_or("aven".into());
    let sr = 48_000.0;
    let c = Cfg::from_fleet(&testkit::fleet(), &key).expect("car");
    let rig = Rig::new(&c);
    let n = 32_768;
    let put: [(&str, bool, fn(&mut Bus, f32)); 11] = [
        ("tip 0", false, |b, x| b.gas.tip[0] = x),
        ("intake", false, |b, x| b.gas.intake = x),
        ("block", false, |b, x| b.metal.block = x),
        ("header shell", false, |b, x| b.metal.header_shell = x),
        ("pipe shell", false, |b, x| b.metal.pipe_shell = x),
        ("gearbox", false, |b, x| b.metal.gearbox = x),
        ("casing", false, |b, x| b.boost.casing = x),
        ("bov", false, |b, x| b.boost.bov = x),
        ("mount L", true, |b, x| b.metal.mount[0] = x),
        ("strut", true, |b, x| b.metal.strut = x),
        ("hanger", true, |b, x| b.metal.hanger = x),
    ];
    let centres: Vec<f64> = (0..30).map(|i| 25.0 * 10f64.powf(i as f64 / 10.0)).collect();
    print!("{:<22}", "Hz");
    centres.iter().step_by(2).for_each(|f| print!("{:>6.0}", f));
    println!("   (left ear)");
    for v in VIEWS {
        for (name, force, f) in &put {
            let mut l = Listener::new(&c, &rig, sr);
            l.set_view(v);
            let mut b = Bus::default();
            for _ in 0..4000 {
                l.step(&b);
            }
            let h: Vec<f64> = (0..n)
                .map(|i| {
                    f(&mut b, if i == 0 { 1.0 } else { 0.0 });
                    l.step(&b)[0] as f64
                })
                .collect();
            print!("{:<22}", format!("{v:?} {name}"));
            for fc in centres.iter().step_by(2) {
                // mean power over the band
                let m = 12;
                let p: f64 = (0..m)
                    .map(|k| {
                        let w = 2.0 * std::f64::consts::PI * fc * 10f64.powf((k as f64 / m as f64 - 0.5) / 10.0) / sr;
                        let (mut re, mut im) = (0.0, 0.0);
                        for (i, x) in h.iter().enumerate() {
                            re += x * (w * i as f64).cos();
                            im += x * (w * i as f64).sin();
                        }
                        re * re + im * im
                    })
                    .sum::<f64>()
                    / m as f64;
                let db = 10.0 * p.max(1e-20).log10() + if *force { 94.0 } else { 0.0 };
                print!("{:>6.0}", db);
            }
            println!();
        }
    }
}
