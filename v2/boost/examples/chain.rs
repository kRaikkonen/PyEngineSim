//! The machines on the REAL gas side (no metal, no ear).
//!   cargo run --release -p v2-boost --example chain -- steady [car ...]
//!   ... -- step [car ...]     pedal down at a held speed: time to 90 % boost
//!   ... -- idle [car ...]     idle over 8 s
use v2_base::{testkit, Bus, Cfg, Rig, P_ATM};
use v2_boost::{Boost, Ecu, Turbine};
use v2_gas::Gas;

const SR: f64 = 48e3;

struct Car {
    bus: Bus,
    ecu: Ecu,
    boost: Boost,
    gas: Gas,
    rig: Rig,
    pedal: f64,
}

#[derive(Default, Clone, Copy)]
struct Mean {
    boost: f64,
    plenum: f64,
    p3: f64,
    p4: f64,
    t3: f64,
    m: f64,
    air: f64,
    w: [f64; 4],
    gate: f64,
    turb: f64,
    ratio: f64,
    imep: f64,
    t_charge: f64,
    /// turbine power out of the real pulses, and out of their mean state
    pulsed: f64,
    /// lowest and highest charge pressure
    swing: (f64, f64),
}

impl Car {
    fn new(c: &Cfg) -> Car {
        let rig = Rig::new(c);
        Car { bus: Bus::default(), ecu: Ecu::new(c, &rig, SR), boost: Boost::new(c, &rig, SR), gas: Gas::new(c, &rig, SR), rig, pedal: 0.0 }
    }
    fn step(&mut self, rpm: f64, pedal: f64, gear: i32) {
        self.pedal += (pedal - self.pedal) / (0.02 * SR);
        let b = &mut self.bus;
        b.drive.rpm = rpm as f32;
        b.drive.pedal = if (self.pedal - pedal).abs() < 1e-3 { pedal as f32 } else { self.pedal as f32 };
        b.drive.gear = gear;
        b.omega = (rpm * std::f64::consts::PI / 30.0) as f32;
        b.crank_deg += rpm * 6.0 / SR;
        if b.crank_deg >= 720.0 {
            b.crank_deg -= 720.0;
        }
        self.ecu.step(b);
        self.boost.step(b);
        self.gas.step(b);
    }
    fn run(&mut self, rpm: f64, pedal: f64, gear: i32, secs: f64) -> Mean {
        let mut s = Mean { swing: (1e9, 0.0), ..Default::default() };
        // whole cycles, unless a short step of a transient is wanted
        let cyc = if secs < 0.1 { secs } else { (secs * rpm / 120.0).ceil() * 120.0 / rpm };
        let n = (cyc * SR) as usize;
        let cols = self.rig.collectors.len().min(4) as f64;
        let mut v: Vec<f64> = self.bus.gas.cyl.iter().map(|c| c.volume as f64).collect();
        for _ in 0..n {
            self.step(rpm, pedal, gear);
            let b = &self.bus;
            s.boost += (b.boost.p_charge * b.boost.blower_pr) as f64 - P_ATM;
            s.plenum += b.gas.p_plenum as f64;
            for c in 0..cols as usize {
                s.p3 += b.gas.p_coll[c] as f64 / cols;
                s.p4 += b.gas.p_down[c] as f64 / cols;
                s.t3 += b.gas.t_coll[c] as f64 / cols;
                s.m += b.gas.mdot_coll[c] as f64;
                s.gate += b.boost.wastegate_area[c] as f64;
                s.turb += b.boost.turbine_area[c] as f64;
            }
            if let Some((d, a, _)) = self.boost.sizes() {
                let t = Turbine { area: a * 1e-4, r: 0.46e-3 * d };
                let (at, wg) = (b.boost.turbine_area[0] as f64, b.boost.wastegate_area[0] as f64);
                let w = b.boost.shaft[0] as f64;
                s.pulsed += t.torque((b.gas.mdot_coll[0] as f64).max(0.0) * at / (at + wg), b.gas.p_coll[0] as f64, b.gas.t_coll[0] as f64, b.gas.p_down[0] as f64, w).0 * w;
            }
            for k in 0..4 {
                s.w[k] += b.boost.shaft[k] as f64;
            }
            let now = b.boost.p_charge as f64;
            s.swing = (s.swing.0.min(now), s.swing.1.max(now));
            s.air += b.gas.air as f64;
            s.ratio += b.boost.turbine_t_ratio as f64;
            s.t_charge += b.boost.t_charge as f64;
            for k in 0..self.rig.n {
                let c = &b.gas.cyl[k];
                let dv = c.volume as f64 - v[k];
                // gross: compression and expansion strokes only
                if c.phase_deg < 180.0 || c.phase_deg >= 540.0 {
                    if dv.abs() < 1e-5 { s.imep += c.p as f64 * dv; }
                }
                v[k] = c.volume as f64;
            }
        }
        let k = 1.0 / n as f64;
        s.imep /= self.rig.swept_total() * cyc * rpm / 120.0;
        for x in [&mut s.boost, &mut s.plenum, &mut s.p3, &mut s.p4, &mut s.t3, &mut s.m, &mut s.gate, &mut s.turb, &mut s.air, &mut s.ratio, &mut s.t_charge, &mut s.pulsed] {
            *x *= k;
        }
        for w in &mut s.w {
            *w *= k * 9.549e-3;
        }
        s
    }
}

fn over<F: Fn(&str, &Cfg) -> String + Sync>(keys: &[String], f: F) {
    let fleet = testkit::fleet();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![String::new(); keys.len()]);
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= keys.len() {
                    break;
                }
                let r = f(&keys[i], &Cfg::from_fleet(&fleet, &keys[i]).unwrap());
                done.lock().unwrap()[i] = r;
            });
        }
    });
    for l in done.into_inner().unwrap() {
        println!("{l}");
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mode = a.first().map(String::as_str).unwrap_or("steady");
    let mut keys: Vec<String> = a.iter().skip(1).cloned().collect();
    let fleet = testkit::fleet();
    if keys.is_empty() || keys[0] == "all" {
        let all = !keys.is_empty();
        keys = fleet
            .keys()
            .into_iter()
            .filter(|k| (all || testkit::CHECK.contains(k)) && (mode == "idle" || Cfg::from_fleet(&fleet, k).unwrap().boost_bar > 0.02))
            .map(String::from)
            .collect();
    }
    // seconds each speed is held (V2_HOLD); the pipes' walls take ~20 s to warm
    let hold: f64 = std::env::var("V2_HOLD").ok().and_then(|h| h.parse().ok()).unwrap_or(4.0);
    match mode {
        "steady" => over(&keys, |k, c| {
            let mut o = format!("{k} {} want {:.2} bar, ready {:.0}, sizes {:?}\n", c.name, c.boost_bar, if c.turbo_full_rpm > 0.0 { c.turbo_full_rpm } else { (c.turbo_spool_frac + c.turbo_spool_width) * c.redline_rpm }, Car::new(c).boost.sizes().map(|s| (s.0.round(), (s.1 * 10.0).round() / 10.0, (s.2 * 10.0).round() / 10.0)));
            for x in [0.2, 0.27, 0.35, 0.45, 0.55, 0.65, 0.8, 0.95] {
                let mut car = Car::new(c);
                let rpm = (x * c.redline_rpm).max(1.1 * c.idle_rpm);
                car.run(rpm, 1.0, 3, hold - 0.5);
                let s = car.run(rpm, 1.0, 3, 0.5);
                let steady = car.boost.sizes().map_or(1.0, |(d, ..)| {
                    let w = s.w[0] / 9.549e-3;
                    let cols = car.rig.collectors.len().min(4) as f64;
                    Turbine { area: 1.0, r: 0.46e-3 * d }.torque(s.m / cols * s.turb / (s.turb + s.gate), s.p3, s.t3, s.p4, w).0 * w
                });
                o += &format!(
                    "  {x:.2} {rpm:5.0} | boost {:5.2}/{:4.2} pl {:4.2} | p3 {:4.2} p4 {:4.2} T3 {:4.0} m {:6.4} air {:6.4} ve {:4.2} | At {:4.1} wg {:4.1} Tr {:.3} | krpm {:4.0} {:4.0} | Tc {:3.0} imep {:4.1} | pulse x{:4.2} swing {:4.2}\n",
                    s.boost / 1e5, (car.boost.target(rpm) - P_ATM) / 1e5, s.plenum / 1e5, s.p3 / 1e5, s.p4 / 1e5, s.t3, s.m, s.air,
                    s.air / (s.plenum / 287.0 / s.t_charge * car.rig.swept_total() * rpm / 120.0), s.turb * 1e4, s.gate * 1e4, s.ratio, s.w[0], s.w[1], s.t_charge, s.imep / 1e5, s.pulsed / steady.max(1.0), (s.swing.1 - s.swing.0) / 1e5
                );
            }
            o
        }),
        "step" => over(&keys, |k, c| {
            let mut o = format!("{k:8}");
            for x in [0.25, 0.3, 0.375, 0.5, 0.65] {
                let rpm = x * c.redline_rpm;
                let mut car = Car::new(c);
                car.run(rpm, 0.25, 3, 2.0);
                let mut hist = Vec::new();
                for _ in 0..600 {
                    hist.push(car.run(rpm, 1.0, 3, 0.01).boost / 1e5);
                }
                let end = hist[550..].iter().sum::<f64>() / 50.0;
                let peak = hist.iter().cloned().fold(0.0, f64::max);
                let at = hist.iter().position(|b| *b > 0.9 * end).unwrap_or(600) as f64 * 0.01;
                o += &format!(" | {rpm:4.0}: {:.2}->{end:.2} pk{peak:.2} {at:.2} s", hist[0]);
            }
            o
        }),
        // a pull to 80 % of the redline, then 3 s coasting down to idle:
        // plenum, share of cylinders fed, and when late or stray fuel burns
        "coast" => over(&keys, |k, c| {
            let mut car = Car::new(c);
            car.run(0.8 * c.redline_rpm, 1.0, 3, 1.5);
            let n = c.cylinders.len();
            let mut last = vec![false; n];
            let (mut o, mut pops) = (format!("{k:8}"), Vec::new());
            let mut fed = 0.0;
            for i in 0..(3.0 * SR) as usize {
                let t = i as f64 / SR;
                let rpm = 0.8 * c.redline_rpm + (1.05 * c.idle_rpm - 0.8 * c.redline_rpm) * t / 3.0;
                car.step(rpm, 0.0, 3);
                for j in 0..n {
                    let y = &car.bus.ecu.cyl[j];
                    fed += (y.fuel > 0.0) as u8 as f64 / n as f64;
                    let odd = y.fuel > 0.0 && (!y.spark || y.spark_adv_deg < -10.0);
                    if odd && !last[j] {
                        pops.push(t);
                    }
                    last[j] = odd;
                }
                if (i + 1) % (0.5 * SR) as usize == 0 {
                    o += &format!(" | {:4.0} {:3.0}k fed {:.2} flap {:.1}", rpm, car.bus.gas.p_plenum * 1e-3, fed / (0.5 * SR), car.bus.ecu.exhaust_valve);
                    fed = 0.0;
                }
            }
            let list: Vec<String> = pops.iter().take(24).map(|t| format!("{t:.2}")).collect();
            o + &format!("\n         {} late: {}", pops.len(), list.join(" "))
        }),
        // 2.5 s full load at <share of redline>, 2.5 s lift: float32 columns
        // at_intake casing bov tip_sum shaft0 p_charge p_plenum air electric flap
        // screamer fuel0 into <dir>/<car>.f32:  chain dump <share> <dir> <car ...>
        "dump" => {
            let x: f64 = keys.remove(0).parse().unwrap();
            let dir = keys.remove(0);
            over(&keys, |k, c| {
                let rpm = x * c.redline_rpm;
                let mut car = Car::new(c);
                let mut bytes = Vec::new();
                for i in 0..(5.0 * SR) as usize {
                    car.step(rpm, if (i as f64) < 2.5 * SR { 1.0 } else { 0.0 }, 3);
                    let b = &car.bus;
                    for v in [
                        b.boost.at_intake, b.boost.casing, b.boost.bov, b.gas.tip.iter().sum(), b.boost.shaft[0], b.boost.p_charge,
                        b.gas.p_plenum, b.gas.air, b.boost.electric, b.ecu.exhaust_valve, b.gas.screamer, b.ecu.cyl[0].fuel,
                    ] {
                        bytes.extend(v.to_le_bytes());
                    }
                }
                std::fs::write(format!("{dir}/{k}.f32"), bytes).unwrap();
                format!("{k} {rpm:.0} rpm")
            })
        }
        // one pull, step by step: chain trace <share of redline> <car>
        "trace" => {
            let x: f64 = keys.remove(0).parse().unwrap();
            over(&keys, |k, c| {
                let rpm = x * c.redline_rpm;
                let mut car = Car::new(c);
                car.run(rpm, 0.25, 3, 3.0);
                let mut o = format!("{k} {rpm:.0}\n");
                for i in 0..60 {
                    let s = car.run(rpm, if i < 1 { 0.25 } else if i < 45 { 1.0 } else { 0.0 }, 3, 0.05);
                    o += &format!(
                        "{:5.2} s boost {:5.2} pl {:4.2} krpm {:5.1} {:5.1} p3 {:4.2} p4 {:4.2} T3 {:4.0} m {:6.4} wg {:4.1} thr {:.2} flap {:.2}\n",
                        i as f64 * 0.05, s.boost / 1e5, s.plenum / 1e5, s.w[0], s.w[1], s.p3 / 1e5, s.p4 / 1e5, s.t3, s.m, s.gate * 1e4, car.bus.ecu.throttle, car.bus.ecu.exhaust_valve
                    );
                }
                o
            })
        }
        "idle" => over(&keys, |k, c| {
            let mut o = format!("{k:8} {:5.0}", c.idle_rpm);
            let mut car = Car::new(c);
            for _ in 0..8 {
                let s = car.run(c.idle_rpm, 0.0, 0, 1.0);
                o += &format!(" | {:3.0}k {:.2}", s.plenum / 1e3, s.imep / 1e5);
            }
            o += &format!(" bar | plate {:.4} cam {:.2} flap {:.2}", car.bus.ecu.throttle, car.bus.ecu.high_cam, car.bus.ecu.exhaust_valve);
            o
        }),
        _ => eprintln!("steady | step | idle"),
    }
}
