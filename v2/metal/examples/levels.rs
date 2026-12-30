//! Levels at 1 m and mount forces for a list of cars (default: the check set)
//! against Ricardo's regression (DOT-HS-805-832, fig. 12).
#[path = "../tests/common/mod.rs"]
mod common;
use common::*;
use v2_base::testkit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let keys: Vec<String> = if args.is_empty() { testkit::CHECK.iter().map(|s| s.to_string()).collect() } else { args };
    let sr = 48000.0;
    println!("{:9} {:>5} {:>4} | {:>6} {:>6} | {:>6} {:>6} {:>6} {:>6} {:>6} | {:>6} {:>6} {:>6} {:>6} | {:>6}",
        "car", "rpm", "load", "dBA", "ricrdo", "block", "header", "pipe", "intake", "gear", "mntL N", "mntR N", "strut", "hanger", "Nm rms");
    let rows: Vec<String> = std::thread::scope(|scope| {
        let work: Vec<_> = keys.iter().map(|key| scope.spawn(move || table(key, sr))).collect();
        work.into_iter().map(|w| w.join().unwrap()).collect()
    });
    print!("{}", rows.concat());
}

fn table(key: &str, sr: f64) -> String {
    let mut text = String::new();
    {
        let cfg = car(key);
        let red = cfg.redline_rpm;
        for (rpm, load, gear) in [(cfg.idle_rpm, 0.03, 0), (0.35 * red, 1.0, 3), (0.65 * red, 1.0, 3), (red, 1.0, 3), (red, 0.0, 3)] {
            let mut b = Bench::new(car(key), sr);
            b.drive(gear, rpm);
            if load < 0.01 {
                b.fired = 0.0;
            }
            let x = b.hold(rpm, load, 0.8, 1 << 16);
            let get = |f: &dyn Fn(&v2_base::MetalOut) -> f32| x.iter().map(f).collect::<Vec<f32>>();
            let a = |f: &dyn Fn(&v2_base::MetalOut) -> f32| dba(&get(f), sr);
            let rms = |f: &dyn Fn(&v2_base::MetalOut) -> f32| {
                let s = spectrum(&get(f));
                band(&s, sr / x.len() as f64, 18.0, 2000.0).sqrt()
            };
            let bore = b.cfg.cylinders[0].bore * 1e3;
            let n = rpm / 60.0;
            let want = if b.rig.diesel { 43.0 * n.log10() + 60.0 * bore.log10() - 98.0 } else { 50.0 * n.log10() + 60.0 * bore.log10() - 116.5 };
            text += &format!("{:9} {:5.0} {:4.2} | {:6.1} {:6.1} | {:6.1} {:6.1} {:6.1} {:6.1} {:6.1} | {:6.0} {:6.0} {:6.0} {:6.0} | {:6.0}\n",
                key, rpm, load, a(&airborne), want, a(&|m| m.block), a(&|m| m.header_shell), a(&|m| m.pipe_shell),
                a(&|m| m.intake_shell), a(&|m| m.gearbox), rms(&|m| m.mount[0]), rms(&|m| m.mount[1]), rms(&|m| m.strut), rms(&|m| m.hanger), rms(&|m| m.torque_ripple));
        }
    }
    text
}
