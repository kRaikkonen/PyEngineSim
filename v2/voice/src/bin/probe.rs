//! One operating point, everything at once, for tools/v2_audit.py:
//!
//!   probe <car> --rpm 5000 --pedal 1 [--secs 2] [--settle 2.2] [--before 1] [--gear 3] [--sr 48000]
//!       one line of JSON on stdout, then 32-bit floats, one frame per sample:
//!       the crank's place in the cycle (0..1), every layer at both ears of all
//!       three places (Pa), every source on the bus (Pa at 1 m) and every force
//!       on the body (N), and the flow and pressures along the exhaust.  --before: the pedal while settling (1, then --pedal 0
//!       = a lift out of full load)
//!   probe <car> --calibration
//!       the 76 numbers of the silent run, for v2_create_calibrated
//!   probe <car> --pipes
//!       what its exhaust is made of, for the web page to draw and to rebuild:
//!       bore (mm) of one pipe for all the gas and of each of two, the boxes'
//!       kinds and litres (all pipes together), whether a flap leads past the last
//!   probe <car> --gains 900,3000,5000
//!       the playback gain (dB, 1 Pa re full scale) at those speeds, per place

use std::io::Write;
use v2_base::{Bus, Cfg, Drive, Json, Rig};
use v2_voice::listener::Listener;
use v2_voice::master::{Calibration, Master};
use v2_voice::{Core, NoDenormals, VIEWS};

const SOURCES: [(&str, fn(&Bus) -> f32); 21] = [
    ("tips", |b| b.gas.tip.iter().sum()),
    ("screamer", |b| b.gas.screamer),
    ("intake", |b| b.gas.intake),
    ("at_intake", |b| b.boost.at_intake),
    ("casing", |b| b.boost.casing + b.boost.electric),
    ("bov", |b| b.boost.bov),
    ("block", |b| b.metal.block),
    ("header_shell", |b| b.metal.header_shell),
    ("intake_shell", |b| b.metal.intake_shell),
    ("pipe_shell", |b| b.metal.pipe_shell),
    ("gearbox", |b| b.metal.gearbox),
    ("mount_l", |b| b.metal.mount[0]),
    ("mount_r", |b| b.metal.mount[1]),
    ("strut", |b| b.metal.strut),
    ("hanger", |b| b.metal.hanger),
    // along the exhaust: flow out of all valves (kg/s), then pressures (Pa)
    ("mdot_ex", |b| b.gas.cyl.iter().map(|c| c.mdot_ex).sum()),
    ("port", |b| b.gas.cyl[0].p_port_ex - v2_base::P_ATM as f32),
    ("ac_header", |b| b.gas.ac_header[0]),
    ("ac_pipe", |b| b.gas.ac_pipe[0]),
    ("ac_silencer", |b| b.gas.ac_silencer),
    ("ac_plenum", |b| b.gas.ac_plenum),
];

fn run() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let text = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)).cloned();
    let num = |n: &str, or: f64| text(n).and_then(|t| t.parse::<f64>().ok()).unwrap_or(or);
    let key = a.first().ok_or("which car?")?;
    let fleet = text("--fleet").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/presets.json").into());
    let json = std::fs::read_to_string(&fleet).map_err(|e| format!("{fleet}: {e}"))?;
    let c = Cfg::from_fleet(&Json::parse(&json)?, key)?;
    let rig = Rig::new(&c);
    let sr = num("--sr", 48_000.0);
    let mut out = std::io::BufWriter::with_capacity(1 << 20, std::io::stdout().lock());

    if a.iter().any(|x| x == "--calibration") {
        // for the web page, which has no threads to do it with
        let r: Vec<String> = Calibration::run(&c, &rig, sr, None).row().iter().map(|x| format!("{x:.4}")).collect();
        writeln!(out, "[{}]", r.join(",")).map_err(|e| e.to_string())?;
        return Ok(());
    }
    if a.iter().any(|x| x == "--pipes") {
        let s = v2_gas::sizes::Stock::new(&c);
        let b: Vec<String> = s.boxes.iter().map(|(k, v)| format!("[\"{}\",{:.2}]", if *k == v2_gas::sizes::BoxKind::Packed { "perforated" } else { "chambered" }, 1e3 * v)).collect();
        writeln!(out, "{{\"bore\":[{:.1},{:.1}],\"boxes\":[{}],\"valve\":{},\"sets\":{}}}", 2e3 * s.radius[0], 2e3 * s.radius[1], b.join(","), s.valve, format!("{:?}", s.sets).replace(' ', "")).map_err(|e| e.to_string())?;
        return Ok(());
    }
    if let Some(list) = text("--gains") {
        let t = std::time::Instant::now();
        let cal = Calibration::run(&c, &rig, sr, None);
        let took = t.elapsed().as_secs_f64();
        let rows: Vec<String> = list
            .split(',')
            .filter_map(|r| r.parse::<f64>().ok())
            .map(|rpm| {
                let g: Vec<String> = VIEWS
                    .iter()
                    .map(|v| format!("{:.2}", 20.0 * Master::new(&c, Some(&cal), sr).gains(rpm, *v, *v).0.log10()))
                    .collect();
                format!("[{}]", g.join(","))
            })
            .collect();
        writeln!(out, "{{\"gains\":[{}],\"seconds\":{took:.2}}}", rows.join(",")).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let _quiet = NoDenormals::new();
    let (rpm, pedal, gear) = (num("--rpm", 3000.0), num("--pedal", 1.0), num("--gear", 3.0));
    let gear = gear.clamp(0.0, c.gear_ratios.len() as f64) as usize;
    let speed = if gear > 0 {
        rpm * std::f64::consts::PI / 30.0 / (c.gear_ratios[gear - 1] * c.final_drive) * c.wheel_radius
    } else {
        0.0
    };
    let mut d = Drive { rpm: rpm as f32, pedal: pedal as f32, gear: gear as i32, speed: speed as f32, ..Drive::default() };
    let mut names = vec!["phase".to_string()];
    for v in ["chase", "cabin", "bay"] {
        for l in ["exhaust", "intake", "metal", "boost"] {
            names.extend(["l", "r"].map(|e| format!("{v}_{l}_{e}")));
        }
    }
    names.extend(SOURCES.iter().map(|s| format!("src_{}", s.0)));
    let uneven = rig.collectors.iter().any(|col| {
        // the firings one collector gathers, per 720 deg: equal gaps or not
        let mut f: Vec<f64> = (0..rig.n).filter(|k| col.contains(&rig.port[*k])).map(|k| rig.fire_deg[k]).collect();
        f.sort_by(f64::total_cmp);
        let gap = 720.0 / f.len() as f64;
        (0..f.len()).any(|i| ((f[(i + 1) % f.len()] - f[i]).rem_euclid(720.0) - gap).abs() > 0.15 * gap && f.len() > 1)
    });

    let mut core = Core::new(&c, &rig, sr);
    let mut ear = Listener::new(&c, &rig, sr);
    let settle = num("--settle", if c.is_turbo() { 2.2 } else { 1.0 });
    let (s, n) = ((settle * sr) as usize, (num("--secs", 2.0) * sr) as usize);
    let t = std::time::Instant::now();
    let before = num("--before", pedal);
    d.pedal = before as f32;
    for _ in 0..s {
        core.step(d);
    }
    let took = t.elapsed().as_secs_f64();
    // the foot moves in 60 ms; what follows is listened to after a third of a
    // second, with the pipes still hot and a turbo still turning
    if before != pedal {
        for i in 0..(0.33 * sr) as usize {
            let u = (i as f64 / (0.06 * sr)).min(1.0);
            d.pedal = (before + (pedal - before) * u) as f32;
            core.step(d);
        }
    }
    d.pedal = pedal as f32;
    for _ in 0..(0.2 * sr) as usize {
        core.step(d);
        ear.everywhere(&core.bus);
    }
    let b = &core.bus;
    writeln!(
        out,
        "{{\"sr\":{sr},\"n\":{n},\"cylinders\":{},\"body\":\"{:?}\",\"layout\":\"{}\",\"uneven\":{uneven},\"header_unequal_m\":{},\
         \"tips\":{},\"cpu\":{:.4},\"boost_bar\":{:.3},\"plenum_bar\":{:.3},\"throttle\":{:.4},\"names\":[\"{}\"]}}",
        rig.n, rig.body, c.engine_layout, c.header_unequal_m, rig.tips.len(), took / settle,
        (b.boost.p_charge * b.boost.blower_pr - v2_base::P_ATM as f32) * 1e-5, b.gas.p_plenum * 1e-5, b.ecu.throttle,
        names.join("\",\"")
    )
    .map_err(|e| e.to_string())?;
    let mut row: Vec<f32> = Vec::with_capacity(names.len());
    for _ in 0..n {
        core.step(d);
        row.clear();
        row.push((core.bus.crank_deg / 720.0) as f32);
        for v in ear.everywhere(&core.bus) {
            row.extend(v.iter().flatten());
        }
        row.extend(SOURCES.iter().map(|s| (s.1)(&core.bus)));
        for x in &row {
            out.write_all(&x.to_le_bytes()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("probe: {e}");
        std::process::exit(2);
    }
}
