//! The way from each source to the ears: a click on one bus signal, and what
//! arrives.  For measuring (tools/v2_ways.py).
//!   ways <car> <chase|bay|cabin> [sr] [seconds]
//! One line of JSON (names, sr, n), then per source n frames of (left, right),
//! 32-bit floats.  tip0, tip1, tips (all mouths in step), pipe, gearbox, block,
//! header, inshell, intake, and the forces: mount, strut, hanger (Pa per N).

use std::io::Write;
use v2_base::{testkit, Bus, Cfg, Rig};
use v2_voice::listener::Listener;
use v2_voice::VIEWS;

type Put = fn(&mut Bus, f32);
const SOURCES: [(&str, Put); 13] = [
    ("tip0", |b, x| b.gas.tip[0] = x),
    ("tip1", |b, x| b.gas.tip[1] = x),
    ("tips", |b, x| b.gas.tip.iter_mut().for_each(|t| *t = x)),
    ("pipe", |b, x| b.metal.pipe_shell = x),
    ("gearbox", |b, x| b.metal.gearbox = x),
    ("block", |b, x| b.metal.block = x),
    ("header", |b, x| b.metal.header_shell = x),
    ("inshell", |b, x| b.metal.intake_shell = x),
    ("intake", |b, x| b.gas.intake = x),
    ("mount_l", |b, x| b.metal.mount[0] = x),
    ("mount_r", |b, x| b.metal.mount[1] = x),
    ("strut", |b, x| b.metal.strut = x),
    ("hanger", |b, x| b.metal.hanger = x),
];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let c = Cfg::from_fleet(&testkit::fleet(), &a[1]).unwrap();
    let r = Rig::new(&c);
    let view = ["chase", "cabin", "bay"].iter().position(|v| *v == a[2]).expect("chase, cabin or bay");
    let sr: f64 = a.get(3).map_or(48_000.0, |s| s.parse().unwrap());
    let n = (a.get(4).map_or(0.4, |s| s.parse::<f64>().unwrap()) * sr) as usize;
    let names: Vec<String> = SOURCES.iter().map(|s| format!("\"{}\"", s.0)).collect();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    writeln!(out, "{{\"sr\":{sr},\"n\":{n},\"names\":[{}]}}", names.join(",")).unwrap();
    for (_, put) in SOURCES {
        let mut l = Listener::new(&c, &r, sr);
        l.set_view(VIEWS[view]);
        let mut b = Bus::default();
        // past the fade from place to place
        for _ in 0..(0.1 * sr) as usize {
            l.step(&b);
        }
        for i in 0..n {
            put(&mut b, if i == 0 { 1.0 } else { 0.0 });
            for y in l.step(&b) {
                out.write_all(&y.to_le_bytes()).unwrap();
            }
        }
    }
}
