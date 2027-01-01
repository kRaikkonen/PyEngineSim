//! What a sample costs, part by part: parts_cost <car,car> [rate] [rpm share].
//! Percent of real time on one core of this machine, best of five tries.
use std::time::Instant;
use v2_base::{Bus, Cfg, Drive, Rig};
use v2_boost::{Boost, Ecu};
use v2_gas::Gas;
use v2_metal::Metal;
use v2_voice::crank::Crank;
use v2_voice::listener::Listener;
use v2_voice::{NoDenormals, VIEWS};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let sr: f64 = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(48_000.0);
    let share: f64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(0.8);
    let fleet = v2_base::Json::parse(&std::fs::read_to_string("docs/presets.json").or_else(|_| std::fs::read_to_string("../docs/presets.json")).unwrap()).unwrap();
    let _quiet = NoDenormals::new();
    println!("{:8} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6}", "car", "crank", "ecu", "boost", "gas", "metal", "chase", "cabin", "bay", "all+ch");
    for k in a[0].split(',') {
        let c = Cfg::from_fleet(&fleet, k).unwrap();
        let rig = Rig::new(&c);
        let (mut crank, mut ecu, mut boost, mut gas, mut metal) =
            (Crank::new(c.flywheel_inertia, sr), Ecu::new(&c, &rig, sr), Boost::new(&c, &rig, sr), Gas::new(&c, &rig, sr), Metal::new(&c, &rig, sr));
        let mut b = Bus::default();
        let rpm = share * c.redline_rpm;
        b.drive = Drive { rpm: rpm as f32, pedal: 1.0, gear: 3, speed: 40.0, ..Drive::default() };
        let n = 512usize;
        // the modules work on one bus sample by sample, so each is timed with the
        // bus the others left: 512 samples in a row of the same module
        let mut best = [f64::MAX; 8];
        for _ in 0..(0.6 * sr) as usize {
            crank.step(&mut b, rpm);
            ecu.step(&mut b);
            boost.step(&mut b);
            gas.step(&mut b);
            metal.step(&mut b);
        }
        for _ in 0..5 {
            let mut t = [0.0f64; 5];
            // real sequence, clocked module by module over short runs
            for _ in 0..40 {
                macro_rules! clock { ($i:expr, $e:expr) => {{ let s = Instant::now(); for _ in 0..n { $e } t[$i] += s.elapsed().as_secs_f64(); }}; }
                clock!(0, crank.step(&mut b, rpm));
                clock!(1, ecu.step(&mut b));
                clock!(2, boost.step(&mut b));
                clock!(3, gas.step(&mut b));
                clock!(4, metal.step(&mut b));
            }
            let real = 40.0 * n as f64 / sr;
            for i in 0..5 { best[i] = best[i].min(t[i] / real); }
        }
        for (i, v) in VIEWS.iter().enumerate() {
            let mut l = Listener::new(&c, &rig, sr);
            l.start_in(1);
            l.set_view(*v);
            for _ in 0..5 {
                let s = Instant::now();
                let mut sum = 0.0;
                for _ in 0..40 * n { sum += l.step_scaled(&b, 1.0, 1.0)[0][0]; }
                std::hint::black_box(sum);
                best[5 + i] = best[5 + i].min(s.elapsed().as_secs_f64() / (40.0 * n as f64 / sr));
            }
        }
        let p = |x: f64| format!("{:6.1}", 100.0 * x);
        println!("{k:8} {} {}", best.iter().map(|x| p(*x)).collect::<Vec<_>>().join(" "), p(best[..6].iter().sum()));
    }
}
