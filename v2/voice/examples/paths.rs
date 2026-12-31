//! Impulse responses of the listener, one source at a time, as raw floats for
//! tools/v2_paths.py.
//!   paths <car> [sr]   ->  "name name ...\n" then for each view and source
//!                          16384 frames of two ears, f32

use std::io::Write;
use v2_base::{testkit, Bus, Cfg, Rig};
use v2_voice::listener::Listener;
use v2_voice::VIEWS;

fn main() {
    let key = std::env::args().nth(1).unwrap_or("a3".into());
    let sr: f64 = std::env::args().nth(2).map_or(48_000.0, |s| s.parse().unwrap());
    let c = Cfg::from_fleet(&testkit::fleet(), &key).expect("car");
    let rig = Rig::new(&c);
    let put: [(&str, fn(&mut Bus, f32)); 7] = [
        ("tip", |b, x| b.gas.tip[0] = x),
        ("intake", |b, x| b.gas.intake = x),
        ("block", |b, x| b.metal.block = x),
        ("header", |b, x| b.metal.header_shell = x),
        ("manifold", |b, x| b.metal.intake_shell = x),
        ("casing", |b, x| b.boost.casing = x),
        ("bov", |b, x| b.boost.bov = x),
    ];
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    writeln!(out, "{}", put.map(|p| p.0).join(" ")).unwrap();
    for v in VIEWS {
        for (_, f) in &put {
            let mut l = Listener::new(&c, &rig, sr);
            l.set_view(v);
            let mut b = Bus::default();
            for _ in 0..(0.1 * sr) as usize {
                l.step(&b);
            }
            for i in 0..16_384 {
                f(&mut b, if i == 0 { 1.0 } else { 0.0 });
                for x in l.step(&b) {
                    out.write_all(&x.to_le_bytes()).unwrap();
                }
            }
        }
    }
}
