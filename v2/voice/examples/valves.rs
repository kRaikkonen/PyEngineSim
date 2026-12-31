//! The valve gear in the whole car.
//!   valves <car> map                         ecu, filling and torque over speed and pedal
//!   valves <car> at <rpm> ...                full load at these speeds
//!   valves <car> idle                        how evenly it idles
//!   valves <car> lobes <rpm> <out.f32> [secs]  the same speed on the small and on the
//!                                            big lobe: <out>.low, <out>.high (chase, Pa)
//!   valves <car> pull <from> <to> <secs> <out.f32>   a full-load pull; per cycle on stdout
use std::io::Write;
use v2_base::{testkit, Cfg, Drive};
use v2_voice::{View, Voice};

const SR: f64 = 48_000.0;

/// Net work per cycle and cylinder from pressure and volume (bar of IMEP).
struct Work {
    last: Vec<(f64, f64)>,
    sum: f64,
    swept: f64,
}
impl Work {
    fn new(c: &Cfg) -> Work {
        let n = c.cylinders.len();
        let swept = c.cylinders.iter().map(|y| 0.7854 * y.bore * y.bore * y.stroke).sum::<f64>();
        Work { last: vec![(0.0, 0.0); n], sum: 0.0, swept }
    }
    fn step(&mut self, v: &Voice) {
        for (l, y) in self.last.iter_mut().zip(&v.bus().gas.cyl) {
            let now = (y.p as f64, y.volume as f64);
            if l.1 > 0.0 {
                self.sum += 0.5 * (l.0 + now.0) * (now.1 - l.1);
            }
            *l = now;
        }
    }
    fn take(&mut self, cycles: f64) -> f64 {
        let w = self.sum / (self.swept * cycles) / 1e5;
        self.sum = 0.0;
        w
    }
}

fn drive(rpm: f64, pedal: f64) -> Drive {
    Drive { rpm: rpm as f32, pedal: pedal as f32, gear: 4, speed: 30.0, ..Drive::default() }
}

fn save(path: &str, x: &[f32]) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    for v in x {
        f.write_all(&v.to_le_bytes()).unwrap();
    }
}

fn car(c: &Cfg) -> Voice {
    let mut v = Voice::in_pascal(c, SR);
    v.set_view(View::Chase);
    v.set_open(true);
    v
}

/// (samples, imep, trapped air flow g/s, plenum bar, vvt, high)
fn steady(c: &Cfg, rpm: f64, pedal: f64, settle: f64, secs: f64) -> (Vec<f32>, f64, f64, f64, f64, f64) {
    let mut v = car(c);
    v.set_drive(drive(rpm, pedal));
    for _ in 0..(settle * SR) as usize {
        v.step();
    }
    let mut w = Work::new(c);
    // whole cycles
    let n = ((secs * rpm / 120.0).round() * 120.0 / rpm * SR) as usize;
    let (mut out, mut air, mut p) = (Vec::with_capacity(n), 0.0, 0.0);
    for _ in 0..n {
        let s = v.step();
        out.push(0.5 * (s[0] + s[1]));
        w.step(&v);
        air += v.bus().gas.cyl.iter().map(|y| y.mdot_in as f64).sum::<f64>();
        p += v.bus().gas.p_plenum as f64;
    }
    let (e, m) = (&v.bus().ecu, n as f64);
    (out, w.take(m / SR * rpm / 120.0), air / m * 1e3, p / m / 1e5, e.vvt as f64, e.high_cam as f64)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let c = Cfg::from_fleet(&testkit::fleet(), &a[0]).unwrap();
    let num = |i: usize, d: f64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match a[1].as_str() {
        "map" => {
            for pedal in [0.12, 0.25, 0.45, 1.0] {
                for x in [0.25, 0.4, 0.55, 0.7, 0.85, 1.0] {
                    let r = steady(&c, x * c.redline_rpm, pedal, 2.5, 0.5);
                    println!("{:6} pedal {pedal:4.2} {:5.0} rpm: imep {:5.2} bar, {:5.1} g/s, plenum {:4.2} bar, vvt {:4.2}, high {:3.1}", a[0], x * c.redline_rpm, r.1, r.2, r.3, r.4, r.5);
                }
            }
        }
        "at" => {
            for rpm in a[2..].iter().filter_map(|x| x.parse::<f64>().ok()) {
                let r = steady(&c, rpm, 1.0, 2.5, 1.0);
                // friction and pumps of a road engine, bar (Heywood's fit)
                let k = rpm / 1000.0;
                let brake = r.1 - (0.97 + 0.15 * k + 0.05 * k * k);
                let litres = c.cylinders.iter().map(|y| 785.4 * y.bore * y.bore * y.stroke).sum::<f64>();
                println!("{} {rpm:.0} {:.2} {:.0}", a[0], r.1, brake * litres * 100.0 / (4.0 * std::f64::consts::PI));
            }
        }
        "idle" => {
            let mut v = car(&c);
            v.set_drive(Drive { gear: 0, speed: 0.0, ..drive(c.idle_rpm, 0.0) });
            for _ in 0..(8.0 * SR) as usize {
                v.step();
            }
            let n = (60.0 * 120.0 / c.idle_rpm * SR) as usize;
            let swept = 0.7854 * c.cylinders[0].bore.powi(2) * c.cylinders[0].stroke;
            let (mut last, mut w, mut all) = ((0.0, 0.0, 0.0), 0.0, Vec::new());
            for _ in 0..n {
                v.step();
                let y = &v.bus().gas.cyl[0];
                let now = (y.p as f64, y.volume as f64, y.phase_deg as f64);
                if last.1 > 0.0 {
                    w += 0.5 * (now.0 + last.0) * (now.1 - last.1);
                }
                if now.2 < last.2 - 300.0 {
                    all.push(w / swept / 1e5);
                    w = 0.0;
                }
                last = now;
            }
            let all = &all[1..];
            let m = all.iter().sum::<f64>() / all.len() as f64;
            let sd = (all.iter().map(|x| (x - m).powi(2)).sum::<f64>() / all.len() as f64).sqrt();
            println!("{:6} idle {:.0} rpm: imep {m:.2} bar, scatter {:.0} %, plenum {:.2} bar, vvt {:.2}", a[0], c.idle_rpm, 100.0 * sd / m, v.bus().gas.p_plenum / 1e5, v.bus().ecu.vvt);
        }
        "lobes" => {
            let rpm = num(2, 5000.0);
            for (name, at) in [("low", 1.2), ("high", 0.8)] {
                let mut k = c.clone();
                k.cam_switch_rpm = at * rpm;
                let r = steady(&k, rpm, 1.0, 3.0, num(4, 3.0));
                println!("{:6} {rpm:5.0} rpm {name:4}: imep {:6.2} bar, {:6.1} g/s, plenum {:5.3} bar, vvt {:4.2}, high {:3.1}", a[0], r.1, r.2, r.3, r.4, r.5);
                save(&format!("{}.{name}", a[3]), &r.0);
                let mut v = car(&k);
                v.set_view(View::Bay);
                v.set_drive(drive(rpm, 1.0));
                let mut e = [0f64; v2_voice::scene::LAYERS];
                for i in 0..(3.5 * SR) as usize {
                    v.step();
                    if i as f64 > 2.5 * SR {
                        for (e, p) in e.iter_mut().zip(v.parts()) {
                            *e += 0.5 * (p[0] as f64).powi(2) + 0.5 * (p[1] as f64).powi(2);
                        }
                    }
                }
                let db: Vec<String> = e.iter().map(|e| format!("{:.1}", 10.0 * (e / SR / 4e-10).max(1e-9).log10())).collect();
                println!("       engine bay, dB per layer: {}", db.join(" "));
            }
        }
        _ => {
            let (from, to, secs) = (num(2, 3000.0), num(3, 7000.0), num(4, 4.0));
            let mut v = car(&c);
            v.set_drive(drive(from, 1.0));
            for _ in 0..(2.5 * SR) as usize {
                v.step();
            }
            let (mut out, mut w, mut deg, mut last) = (Vec::new(), Work::new(&c), 0.0, 0.0f32);
            let n = (secs * SR) as usize;
            for i in 0..n {
                let rpm = from + (to - from) * i as f64 / n as f64;
                if i % 480 == 0 {
                    v.set_drive(drive(rpm, 1.0));
                }
                let s = v.step();
                out.push(0.5 * (s[0] + s[1]));
                w.step(&v);
                deg += rpm * 6.0 / SR;
                let h = v.bus().ecu.high_cam;
                if (h >= 0.5) != (last >= 0.5) {
                    println!("switch {} at sample {i}, {rpm:.0} rpm", if h >= 0.5 { "up" } else { "down" });
                }
                last = h;
                if deg >= 720.0 {
                    println!("cycle {i} {rpm:.0} {:.3}", w.take(deg / 720.0));
                    deg = 0.0;
                }
            }
            save(&a[5], &out);
        }
    }
}
