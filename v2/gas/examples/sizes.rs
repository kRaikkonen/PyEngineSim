//! What sizes.rs makes of each car: pipes, boxes, lengths.
use v2_base::{testkit, Cfg, Rig};
fn main() {
    for k in std::env::args().skip(1) {
        let c = Cfg::from_fleet(&testkit::fleet(), &k).unwrap();
        let rig = Rig::new(&c);
        let s = v2_gas::sizes::Sizes::new(&c, &rig);
        let d = |a: f64| 2e3 * (a / std::f64::consts::PI).sqrt();
        println!(
            "{k:6} rated {:.3} kg/s primary {:.0} mm x {:.2} m branch {:.0} main {:.0} mm joined {} run {:.2} m cat {} gpf {} tips {} boxes {:?}",
            s.rated, d(s.primary_area), s.primary[0], d(s.branch_area), d(s.main_area), s.joined, s.run, s.cat, s.gpf, rig.tips.len(),
            s.boxes.iter().map(|b| format!("{:?} {:.1} l", b.kind, 1e3 * b.volume)).collect::<Vec<_>>()
        );
    }
}
