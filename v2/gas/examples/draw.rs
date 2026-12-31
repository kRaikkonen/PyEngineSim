//! Mean pressures along the intake at rated flow: `draw <car>..`
use v2_base::{testkit, BoostOut, Cfg, Rig, P_ATM};
use v2_gas::{intake::Intake, sizes::Sizes};
fn main() {
    for key in std::env::args().skip(1) {
        let c = Cfg::from_fleet(&testkit::fleet(), &key).unwrap();
        let rig = Rig::new(&c);
        let s = Sizes::new(&c, &rig);
        let mut i = Intake::new(&c, &rig, &s, 1, 48000.0);
        let mut m = 0.0;
        let mut p = vec![0.0; 8];
        for n in 0..60000 {
            if n % 128 == 0 { i.control(&BoostOut::default(), 5000.0, 128.0); }
            m = s.rated / rig.ports as f64 * (n as f64 / 8000.0).min(1.0);
            i.net.arrive();
            i.step(&vec![m; rig.ports], 1.0, &BoostOut::default());
            i.net.depart();
            if n >= 48000 { for (k, j) in i.net.junctions.iter().enumerate() { p[k] += j.p / 12000.0; } }
        }
        let v = |a: f64| s.rated / a / 1.2;
        println!("{key}: rated {:.3} kg/s, port {:.0} m/s, throttle {:.0} m/s, snorkel {:.0} m/s {:.2} m, airbox {:.1} l; junctions {:?} Pa (atm {P_ATM})", s.rated, m / s.runner_area / 1.2, v(s.throttle_area), v(s.snorkel_area), s.snorkel, s.airbox * 1e3, p.iter().map(|x| x.round()).collect::<Vec<_>>());
    }
}
