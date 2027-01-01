//! Above the redline, and a limiter the caller runs himself.
//!   rev [car ..]
use v2_base::{testkit, Cfg, Drive};
use v2_voice::{View, Voice};

fn main() {
    let keys: Vec<String> = std::env::args().skip(1).collect();
    let fleet = testkit::fleet();
    let keys: Vec<String> = if keys.is_empty() { fleet.keys().iter().map(|k| k.to_string()).collect() } else { keys };
    let sr = 48_000.0;
    let few = keys.len() < 20;
    for key in &keys {
        let c = Cfg::from_fleet(&fleet, key).unwrap();
        let top = c.redline_rpm;
        // engine braking after a wrong gear, then on the pedal up there
        let mut v = Voice::uncalibrated(&c, sr);
        v.set_view(View::Chase);
        v.set_place(0);
        let mut db = Vec::new();
        for (rpm, pedal) in [(0.98, 1.0), (1.3, 0.0), (1.3, 1.0), (0.98, 1.0)] {
            v.set_drive(Drive { rpm: (rpm * top) as f32, pedal, gear: 2, speed: 30.0, ..Drive::default() });
            let (mut e, mut p): (f64, f32) = (0.0, 0.0);
            for i in 0..48_000 {
                let x = v.step()[0];
                p = p.max(x.abs());
                if i > 12_000 { e += (x * x) as f64 }
            }
            db.push((10.0 * (e / 36_000.0).log10(), 20.0 * p.log10()));
        }
        let bad = v.faults() > 0 || db.iter().any(|d| !d.0.is_finite() || d.0 > db[0].0 + 12.0);
        if few || bad {
            println!("{key:10} level / peak dBFS: 0.98 full {:.1}/{:.1}, 1.3 shut {:.1}/{:.1}, 1.3 full {:.1}/{:.1}, back {:.1}/{:.1}  faults {}", db[0].0, db[0].1, db[1].0, db[1].1, db[2].0, db[2].1, db[3].0, db[3].1, v.faults());
        }
        if !few { continue }
        for (name, kind, ms) in [("none", 0, 0.0), ("cut 1", 1, 60.0), ("limit", 2, 30.0), ("limit", 2, 60.0), ("limit", 2, 120.0)] {
            let mut v = Voice::uncalibrated(&c, sr);
            v.set_view(View::Chase);
            v.set_place(0);
            // on for as long as off; revs fall 2 % and rise again
            let period = (2.0 * ms * 48.0) as usize;
            let (mut lit, mut all, mut own) = (0usize, 0usize, 0usize);
            let mut level = Vec::new();
            let mut e = 0.0;
            for i in 0..96_000usize {
                let u = if period > 0 { (i % period) as f64 / period as f64 } else { 1.0 };
                let off = u < 0.5;
                if i % 480 == 0 {
                    let dip = if off { u } else { 1.0 - u } * 0.02;
                    v.set_drive(Drive { rpm: ((0.995 - dip) * top) as f32, pedal: 1.0, gear: 2, speed: 30.0, cut: off && kind > 0, limit: off && kind > 1, ..Drive::default() });
                }
                let x = v.step()[0] as f64;
                e += x * x;
                if i % 240 == 239 { level.push(10.0 * (e / 240.0).log10()); e = 0.0; }
                let b = v.bus();
                all += 1;
                own += v.limiting() as usize;
                lit += (b.gas.cyl[..c.n()].iter().map(|c| c.heat).sum::<f32>() > 1e3) as usize;
            }
            let l = &mut level[100..];
            l.sort_by(f64::total_cmp);
            println!("   {name:6} {ms:4.0} ms: limiting {:3.0} % of the time, burning {:3.0} %, 5 ms levels 10/50/90 %: {:.1} {:.1} {:.1}", 100.0 * own as f64 / all as f64, 100.0 * lit as f64 / all as f64, l[l.len() / 10], l[l.len() / 2], l[l.len() * 9 / 10]);
        }
    }
}
