//! What the cams do at full load, on the test stand:
//!   cams <car> vvt [pedal [lobe 0|1]]   net IMEP (bar), filling, burnt share
//!                             over speed and phaser demand 0, 1/4 .. 1
//!   cams <car> lobes          the same on the small and on the big lobe
//!   cams <car> events         opening and closing, seat to seat and at 1 mm
use v2_base::{testkit, Cfg, Rig};
use v2_gas::bench::Bench;
use v2_gas::cams::Valvetrain;

fn point(c: &Cfg, x: f64, pedal: f64, vvt: Option<f64>, high: Option<f64>) -> (f64, f64, f64) {
    let mut b = Bench::new(c, 48_000.0);
    b.command(x * c.redline_rpm, pedal);
    if let Some(v) = vvt {
        b.bus.ecu.vvt = v as f32;
    }
    if let Some(h) = high {
        b.bus.ecu.high_cam = h as f32;
    }
    b.settle(1.2);
    let r = b.read(0.5);
    let (ve, xr) = b.filling(&r);
    (r.mean_imep() / 1e5, ve, xr)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let fleet = testkit::fleet();
    let what = a.get(1).map_or("events", |s| s.as_str());
    let pedal = a.get(2).and_then(|p| p.parse().ok()).unwrap_or(1.0);
    for key in a[0].split(',') {
        let c = Cfg::from_fleet(&fleet, key).unwrap();
        println!("{key}: {} | switch at {:.0} rpm, phasers (ex, in) {:?}", c.name, c.switch_rpm(), c.phaser_range());
        let speeds: Vec<f64> = (0..11).map(|i| 0.25 + 0.075 * i as f64).collect();
        match what {
            "events" => {
                let t = Valvetrain::new(&c, &Rig::new(&c));
                for (high, vvt) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)] {
                    let e = t.timing(vvt, high);
                    println!(
                        "  high {high} vvt {vvt}: ex {:5.0} BBDC {:5.0} ATDC lift {:.2} | in {:5.0} BTDC {:5.0} ABDC lift {:.2} | overlap {:4.0}",
                        180.0 - e.ex.opens(), e.ex.closes() - 360.0, e.ex.lift, 360.0 - e.inl.opens(), e.inl.closes() - 540.0, e.inl.lift, e.ex.closes() - e.inl.opens()
                    );
                }
            }
            _ => {
                let cases: Vec<(Option<f64>, Option<f64>)> = if what == "vvt" {
                    [0.0, 0.25, 0.5, 0.75, 1.0].iter().map(|v| (Some(*v), a.get(3).and_then(|h| h.parse().ok()))).collect()
                } else {
                    vec![(None, Some(0.0)), (None, Some(1.0))]
                };
                for x in speeds {
                    let row: Vec<(f64, f64, f64)> = std::thread::scope(|s| {
                        let h: Vec<_> = cases.iter().map(|k| { let c = &c; s.spawn(move || point(c, x, pedal, k.0, k.1)) }).collect();
                        h.into_iter().map(|h| h.join().unwrap()).collect()
                    });
                    let t: Vec<String> = row.iter().map(|r| format!("{:6.2} {:4.2} {:4.1}%", r.0, r.1, 100.0 * r.2)).collect();
                    println!("  {:.3} {:5.0}: {}", x, x * c.redline_rpm, t.join(" | "));
                }
            }
        }
    }
}
