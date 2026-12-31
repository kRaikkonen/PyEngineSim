//! How far cycles and cylinders differ, as an engine test bed states it:
//! coefficients of variation of peak pressure and net work, by cycle and by
//! cylinder, and the angle of peak pressure.
//!   spread <car> <rpm,rpm> [pedal] [cycles]
use v2_base::{testkit, Cfg, Drive};
use v2_voice::Voice;

fn stat(x: &[f64]) -> (f64, f64) {
    let m = x.iter().sum::<f64>() / x.len() as f64;
    (m, (x.iter().map(|y| (y - m).powi(2)).sum::<f64>() / x.len() as f64).sqrt())
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let c = Cfg::from_fleet(&testkit::fleet(), &a[1]).unwrap();
    let pedal: f32 = a.get(3).map_or(1.0, |s| s.parse().unwrap());
    let cycles: usize = a.get(4).map_or(80, |s| s.parse().unwrap());
    for rpm in a[2].split(',').map(|s| s.parse::<f64>().unwrap()) {
        let mut v = Voice::in_pascal(&c, 48_000.0);
        let gear = if pedal > 0.0 { 3 } else { 0 };
        v.set_drive(Drive { rpm: rpm as f32, pedal, gear, speed: 30.0 * pedal, ..Drive::default() });
        for _ in 0..120_000 {
            v.step();
        }
        let n = c.n();
        let (mut top, mut at, mut work) = (vec![0f64; n], vec![0f64; n], vec![0f64; n]);
        let mut last: Vec<(f64, f64, f64)> = (0..n).map(|k| { let y = &v.bus().gas.cyl[k]; ((y.phase_deg as f64 + 180.0).rem_euclid(720.0), y.p as f64, y.volume as f64) }).collect();
        let mut log: Vec<Vec<[f64; 3]>> = vec![Vec::new(); n];
        while log.iter().any(|l| l.len() < cycles + 1) {
            v.step();
            for k in 0..n {
                let y = &v.bus().gas.cyl[k];
                // cycles are cut half a turn before firing top dead centre
                let (d, p, vol) = ((y.phase_deg as f64 + 180.0).rem_euclid(720.0), y.p as f64, y.volume as f64);
                if d < last[k].0 - 360.0 {
                    log[k].push([top[k], at[k], work[k]]);
                    (top[k], work[k]) = (0.0, 0.0);
                }
                if p > top[k] {
                    (top[k], at[k]) = (p, d);
                }
                work[k] += 0.5 * (p + last[k].1) * (vol - last[k].2);
                last[k] = (d, p, vol);
            }
        }
        let swept: f64 = std::f64::consts::FRAC_PI_4 * c.cylinders[0].bore.powi(2) * c.cylinders[0].stroke;
        let per: Vec<[(f64, f64); 3]> = log.iter().map(|l| [0, 1, 2].map(|i| stat(&l[1..cycles + 1].iter().map(|r| r[i]).collect::<Vec<_>>()))).collect();
        let mean = |i: usize| per.iter().map(|p| p[i].0).sum::<f64>() / n as f64;
        let cov = |i: usize| 100.0 * per.iter().map(|p| p[i].1 / p[i].0.abs()).sum::<f64>() / n as f64;
        let among = |i: usize| 100.0 * stat(&per.iter().map(|p| p[i].0).collect::<Vec<_>>()).1 / mean(i).abs();
        println!("{:6} {rpm:5.0} pedal {pedal:.2} | nIMEP {:5.2} bar pmax {:5.1} bar at {:5.1} | cycles: COV pmax {:4.1} % IMEP {:4.2} % angle sd {:3.1} deg | cylinders: pmax {:4.1} % IMEP {:4.2} %",
            a[1], mean(2) / swept / 1e5, mean(0) / 1e5, mean(1) - 180.0, cov(0), cov(2), per.iter().map(|p| p[1].1).sum::<f64>() / n as f64, among(0), among(2));
    }
}
