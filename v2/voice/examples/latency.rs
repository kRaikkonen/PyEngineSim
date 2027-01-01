//! How long after a step of the pedal, or of the speed, the sound changes:
//!   latency [car ..]
//! Two voices, alike but for the step; the difference of what they play against
//! its settled size, and how far the step has come inside.
use v2_base::{testkit, Cfg, Drive};
use v2_voice::{View, Voice, VIEWS};

const SR: f64 = 48_000.0;

fn main() {
    let keys: Vec<String> = std::env::args().skip(1).collect();
    let keys = if keys.is_empty() { ["ek9", "aven", "2jzst"].map(String::from).to_vec() } else { keys };
    let fleet = testkit::fleet();
    println!("ms from the step to ..      10 % and 50 % of the change at the ear | input 50 %, throttle 50 %, cylinder 1st, tail pipe 1st");
    for key in &keys {
        let c = Cfg::from_fleet(&fleet, key).unwrap();
        let low = 0.45 * c.redline_rpm;
        for (name, rpm, pedal) in [("pedal 0>1", low, 1.0), ("rpm +30 %", 1.3 * low, 0.6)] {
            let from = if pedal == 1.0 { 0.0 } else { pedal };
            for view in [View::Chase, View::Cabin] {
                // several moments in the cycle
                let mut got: Vec<[f64; 6]> = Vec::new();
                for shift in 0..6 {
                    let make = || {
                        let mut v = Voice::uncalibrated(&c, SR);
                        v.set_view(VIEWS[view as usize]);
                        v.set_place(0);
                        v.set_drive(Drive { rpm: low as f32, pedal: from as f32, gear: 3, speed: 25.0, ..Drive::default() });
                        for _ in 0..48_000 + 217 * shift {
                            v.step();
                        }
                        v
                    };
                    let (mut a, mut b) = (make(), make());
                    b.set_drive(Drive { rpm: rpm as f32, pedal: pedal as f32, gear: 3, speed: 25.0, ..Drive::default() });
                    let n = 24_000;
                    let (mut d, mut r) = (vec![0.0f64; n], [f64::NAN; 6]);
                    for (i, d) in d.iter_mut().enumerate() {
                        let (x, y) = (a.step(), b.step());
                        *d = ((x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2)) as f64;
                        let t = i as f64 / SR * 1e3;
                        let (p, q) = (a.bus(), b.bus());
                        let mut at = |k: usize, yes: bool| if r[k].is_nan() && yes { r[k] = t };
                        let w = |v: &Voice| v.bus().omega as f64 * 30.0 / std::f64::consts::PI;
                        at(2, if rpm != low { w(&b) > 0.5 * (rpm + low) } else { q.ecu.throttle - p.ecu.throttle > 0.02 });
                        at(3, q.ecu.throttle > 0.5 * p.ecu.throttle + 0.4);
                        at(4, (0..c.n()).any(|k| (p.gas.cyl[k].p / q.gas.cyl[k].p - 1.0).abs() > 0.1));
                        at(5, p.gas.tip.iter().zip(&q.gas.tip).any(|(x, y)| (x - y).abs() > 0.1 * 20.0));
                    }
                    let end = (d[12_000..].iter().sum::<f64>() / 12_000.0).sqrt();
                    let w = 96;
                    let mut s: f64 = d[..w].iter().sum();
                    for i in w..n {
                        s += d[i] - d[i - w];
                        let e = (s / w as f64).sqrt();
                        let t = (i - w / 2) as f64 / SR * 1e3;
                        if r[0].is_nan() && e > 0.1 * end { r[0] = t }
                        if r[1].is_nan() && e > 0.5 * end { r[1] = t }
                    }
                    got.push(r);
                }
                let mid = |k: usize| got.iter().map(|g| g[k]).sum::<f64>() / got.len() as f64;
                println!("{key:6} {name} {:5}  {:6.1} {:6.1}            | {:6.1} {:6.1} {:6.1} {:6.1}", format!("{view:?}"), mid(0), mid(1), mid(2), mid(3), mid(4), mid(5));
            }
        }
    }
}
