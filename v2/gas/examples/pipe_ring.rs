//! How long the exhaust rings: the answer of every duct end to a one-sample
//! pressure impulse at a port, as the difference of two deterministic runs.
//!   ring <car> <cold|idle|load|lift> <frozen|run> <file> [port] [strikes]
//! `frozen`: the engine is brought to the point, then every valve is replaced
//! by its own mean flow (a closed, blowing wall).  `run`: the engine keeps
//! running in both.
//! File: one line of JSON (the network as it stands), then f32 rows, per
//! strike SPAN rows of [inc, out] for all line ends and d(m)/dt of all mouths.
//! Read by tools/v2_pipe_ring.py.
use std::fmt::Write as _;
use std::io::Write as _;
use v2_base::BoostOut;
use v2_gas::bench::Bench;

const SPAN: usize = 24000;
const KICK: f32 = 200.0;

struct Stand {
    b: Bench,
    m: Vec<f64>,
    t: Vec<f64>,
    boost: BoostOut,
    frozen: bool,
    i: usize,
}

impl Stand {
    fn new(key: &str, point: &str, frozen: bool) -> Stand {
        let mut b = Bench::car(key, 48000.0);
        let red = b.cfg.redline_rpm;
        let (rpm, pedal) = match point {
            "cold" => (0.0, 0.0),
            "idle" => (b.cfg.idle_rpm, 0.0),
            "load" => (0.65 * red, 1.0),
            _ => (0.65 * red, 0.0),
        };
        b.command(rpm, pedal);
        if point != "cold" {
            b.settle(2.0);
        }
        let ports = b.gas.exhaust.port_end.clone();
        let cold = point == "cold";
        let m = ports.iter().map(|e| if cold { 0.0 } else { b.gas.exhaust.net.lines[e / 2].mean_flow() }).collect();
        let t = if cold { vec![300.0; ports.len()] } else { b.gas.exhaust.net.given.clone() };
        let boost = b.bus.boost;
        let mut s = Stand { b, m, t, boost, frozen: frozen || cold, i: 0 };
        if cold {
            for _ in 0..20000 {
                s.b.gas.exhaust.control(&s.t, &s.boost, 1.0, 128.0);
            }
        }
        if s.frozen {
            for _ in 0..96000 {
                s.tick();
            }
        }
        s
    }
    fn tick(&mut self) {
        if !self.frozen {
            self.b.tick();
            return;
        }
        let x = &mut self.b.gas.exhaust;
        if self.i % 128 == 0 {
            x.control(&self.t, &self.boost, 1.0, 128.0);
        }
        self.i += 1;
        let n = x.ports.len();
        let zero = [0.0; 8];
        x.net.arrive();
        x.step(&self.m, &zero[..n], &zero[..n], &[[0.0; 2]; 8][..n], &self.boost);
        x.net.depart();
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let frozen = a[3] == "frozen";
    let port: usize = a.get(5).map_or(0, |v| v.parse().unwrap());
    let strikes: usize = a.get(6).map_or(1, |v| v.parse().unwrap());
    let mut p = Stand::new(&a[1], &a[2], frozen);
    let mut q = Stand::new(&a[1], &a[2], frozen);
    let x = &p.b.gas.exhaust;
    let mut j = String::from("{");
    let _ = write!(j, "\"car\":\"{}\",\"span\":{SPAN},\"kick\":{KICK},\"port_end\":{:?},\"lead\":{:?},\"tips\":{:?},\"strike\":{},\"lines\":[", a[1], x.port_end, x.lead, x.tips, x.port_end[port]);
    let sep = |i: usize| if i > 0 { "," } else { "" };
    for (i, l) in x.net.lines.iter().enumerate() {
        let _ = write!(j, "{}{{\"l\":{},\"a\":{},\"rw\":{},\"rough\":{},\"t\":{},\"u\":{},\"rho\":{},\"y\":{},\"open\":{}}}", sep(i), l.length, l.area, l.wall_radius, l.roughness, l.t, l.velocity(), l.rho(), l.y.v, l.open);
    }
    j += "],\"junctions\":[";
    for (i, n) in x.net.junctions.iter().enumerate() {
        let _ = write!(j, "{}{{\"cap\":{},\"ends\":[", sep(i), n.cap.v);
        for (k, e) in n.ends.iter().enumerate() {
            let _ = write!(j, "{}{{\"end\":{},\"k\":{:?},\"ks\":{},\"m\":{}}}", sep(k), e.end, e.k, e.ks, e.m);
        }
        j += "]";
        if let Some(b) = &n.branch {
            let _ = write!(j, ",\"branch\":[{},{},{}]", b.l, b.r, b.c.v);
        }
        j += "}";
    }
    j += "],\"losses\":[";
    for (i, n) in x.net.losses.iter().enumerate() {
        let _ = write!(j, "{}{{\"a\":{},\"b\":{},\"r1\":{},\"k\":{:?},\"ks\":{},\"area\":{},\"q\":{},\"m\":{}}}", sep(i), n.a, n.b, n.r1, n.k, n.ks, n.area, n.q.v, n.m);
    }
    j += "],\"gates\":[";
    for (i, n) in x.net.gates.iter().enumerate() {
        let _ = write!(j, "{}{{\"a\":{},\"b\":{},\"vent\":{},\"area\":{},\"m\":{},\"mv\":{},\"pu\":{}}}", sep(i), n.a.unwrap_or(0), n.b, n.vent.map_or(-1, |v| v as i64), n.area, n.m, n.m_vent, n.p_up);
    }
    j += "],\"mouths\":[";
    for (i, n) in x.net.mouths.iter().enumerate() {
        let _ = write!(j, "{}{{\"end\":{},\"r\":{},\"k\":{:?},\"r1\":{},\"m\":{},\"q\":{}}}", sep(i), n.end, n.radius, n.k, n.r1, n.m, n.q.v);
    }
    j += "]}\n";
    let mut out: Vec<u8> = j.into_bytes();
    for s in 0..strikes {
        // strikes fall on different crank angles
        for _ in 0..(s * 1237) % 4801 {
            p.tick();
            q.tick();
        }
        let e = q.b.gas.exhaust.port_end[port];
        q.b.gas.exhaust.net.lines[e / 2].strike(KICK);
        for _ in 0..SPAN {
            p.tick();
            q.tick();
            let (a, b) = (&p.b.gas.exhaust.net, &q.b.gas.exhaust.net);
            let mut row = |x: &[f64], y: &[f64]| {
                for (x, y) in x.iter().zip(y) {
                    out.extend_from_slice(&((y - x) as f32).to_le_bytes());
                }
            };
            row(&a.waves.inc, &b.waves.inc);
            row(&a.waves.out, &b.waves.out);
            row(&a.mouth_out, &b.mouth_out);
        }
    }
    std::fs::File::create(&a[4]).unwrap().write_all(&out).unwrap();
}
