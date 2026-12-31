//! |P/F| of the body per path, dB re 20 uPa/N, and its peaks:  pf <car> ...
use v2_base::{testkit, Cfg, Rig};
use v2_voice::shell::{Shell, PATHS};
fn main() {
    let fleet = testkit::fleet();
    for key in std::env::args().skip(1) {
        let c = Cfg::from_fleet(&fleet, &key).unwrap();
        let r = Rig::new(&c);
        let s = Shell::new(&c, &r, 48_000.0);
        println!("{key}: cabin modes {:?}, mass {}", s.air_modes().iter().map(|f| f.round()).collect::<Vec<_>>(), c.vehicle_mass);
        for (q, name) in ["mount L", "mount R", "strut", "hanger"].iter().enumerate().take(PATHS) {
            let db = |f: f64| 20.0 * (s.at(q, f) / 20e-6).log10();
            let top = (0..400).map(|i| 30.0 * 10f64.powf(i as f64 / 400.0)).map(|f| (db(f), f)).fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
            print!("  {name:8} peak {:5.1} at {:4.0} |", top.0, top.1);
            for f in [30.0, 40.0, 50.0, 60.0, 67.0, 75.0, 85.0, 100.0, 117.0, 133.0, 150.0, 175.0, 200.0, 250.0, 300.0, 400.0, 600.0] {
                print!(" {f:.0}:{:.0}", db(f));
            }
            println!();
        }
    }
}
