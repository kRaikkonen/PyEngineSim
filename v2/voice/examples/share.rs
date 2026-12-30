//! % of real time per car: the voice's own share (tracking, crank, listener,
//! output) in each place, measured alone, and the modules.
//!   cargo run --release -p v2-voice --example share [car,car]

use std::time::Instant;
use v2_base::{testkit, Bus, Cfg, Drive, Rig};
use v2_voice::listener::Listener;
use v2_voice::master::Master;
use v2_voice::{Core, NoDenormals, Voice, VIEWS};

fn main() {
    let sr = 48_000.0;
    let fleet = testkit::fleet();
    let pick = std::env::args().nth(1).unwrap_or(testkit::CHECK.join(","));
    let _quiet = NoDenormals::new();
    println!("{:<8} {:>8} | {:>8} {:>8} {:>8} {:>8} | {:>9} {:>8}", "car", "modules", "chase", "cabin", "bay", "output", "whole", "made, s");
    for key in pick.split(',') {
        let c = Cfg::from_fleet(&fleet, key).unwrap();
        let rig = Rig::new(&c);
        let d = Drive { rpm: 0.8 * c.redline_rpm as f32, pedal: 1.0, gear: 3, speed: 30.0, ..Drive::default() };
        let n = sr as usize;
        let mut core = Core::new(&c, &rig, sr);
        // a stretch of real signals to listen to
        let mut tape: Vec<Bus> = Vec::with_capacity(4096);
        for _ in 0..n / 2 {
            core.step(d);
        }
        let t = Instant::now();
        for _ in 0..n {
            core.step(d);
        }
        let modules = 100.0 * t.elapsed().as_secs_f64();
        for _ in 0..4096 {
            core.step(d);
            tape.push(core.bus);
        }
        let mut row = Vec::new();
        for v in VIEWS {
            let mut l = Listener::new(&c, &rig, sr);
            l.set_view(v);
            for b in &tape {
                l.step(b); // past the change of place
            }
            let mut s = 0.0;
            let t = Instant::now();
            for i in 0..n {
                s += l.step(&tape[i & 4095])[0];
            }
            row.push(100.0 * t.elapsed().as_secs_f64());
            assert!(s.is_finite());
        }
        let mut m = Master::new(&c, None, sr);
        let mut l = Listener::new(&c, &rig, sr);
        let e = l.step_layers(&tape[9]);
        let t = Instant::now();
        let mut s = 0.0;
        for i in 0..n {
            let g = m.gains(3000.0 + i as f64 * 0.01, VIEWS[0], VIEWS[0]);
            s += m.play(e.map(|x| x.map(|y| y * g.0))).0[0];
        }
        row.push(100.0 * t.elapsed().as_secs_f64());
        assert!(s.is_finite());
        let t = Instant::now();
        let mut v = Voice::new(&c, sr);
        let made = t.elapsed().as_secs_f64();
        v.set_drive(d);
        let mut buf = vec![0.0; 2 * n];
        let t = Instant::now();
        v.render(&mut buf);
        let whole = 100.0 * t.elapsed().as_secs_f64();
        println!(
            "{key:<8} {modules:>7.2}% | {:>7.2}% {:>7.2}% {:>7.2}% {:>7.2}% | {whole:>8.2}% {made:>8.2}",
            row[0], row[1], row[2], row[3]
        );
    }
}
