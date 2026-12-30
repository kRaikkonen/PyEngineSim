//! One line per car of the fleet: dB(A) at 1 m, idle and rated speed, against
//! Ricardo's regression, and which part leads.
#[path = "../tests/common/mod.rs"]
mod common;
use common::*;
use v2_base::testkit;

fn main() {
    let sr = 48000.0;
    let fleet = testkit::fleet();
    let keys: Vec<String> = fleet.keys().into_iter().map(|k| k.to_string()).collect();
    let lines: Vec<String> = keys
        .chunks(12)
        .flat_map(|some| {
            std::thread::scope(|scope| {
                let work: Vec<_> = some.iter().map(|k| scope.spawn(move || line(k, sr))).collect();
                work.into_iter().map(|w| w.join().unwrap()).collect::<Vec<_>>()
            })
        })
        .collect();
    print!("{}", lines.concat());
}

fn line(key: &str, sr: f64) -> String {
    let mut text = format!("{key:11}");
    let red = car(key).redline_rpm;
    for (rpm, load, gear) in [(car(key).idle_rpm, 0.03, 0), (0.5 * red, 1.0, 3), (red, 1.0, 3)] {
        let mut b = Bench::new(car(key), sr);
        b.drive(gear, rpm);
        let x = b.hold(rpm, load, 0.4, 1 << 15);
        let level = |f: &dyn Fn(&v2_base::MetalOut) -> f32| dba(&x.iter().map(f).collect::<Vec<f32>>(), sr);
        let bore = b.cfg.cylinders[0].bore * 1e3;
        let n = rpm / 60.0;
        let want = if b.rig.diesel { 43.0 * n.log10() + 60.0 * bore.log10() - 98.0 } else { 50.0 * n.log10() + 60.0 * bore.log10() - 116.5 };
        let all = level(&airborne);
        text += &format!(
            " | {rpm:5.0} {all:6.1} ({:+5.1}) b{:4.0} h{:4.0} p{:4.0} i{:4.0} g{:4.0}",
            all - want,
            level(&|m| m.block),
            level(&|m| m.header_shell),
            level(&|m| m.pipe_shell),
            level(&|m| m.intake_shell),
            level(&|m| m.gearbox)
        );
    }
    text + "\n"
}
