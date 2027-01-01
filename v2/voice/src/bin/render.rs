//! Offline renders.
//!
//!   render <car> [--mode drive|steady|sweep] [--out x.wav] [--view chase|cabin|bay]
//!          [--place 0|1|2|3]     open road, street, tunnel, car park (1; with --pascal 0)
//!          [--stems] [--sr 48000] [--log x.csv] [--fleet presets.json | --cfg car.json]
//!          [--rate 60]            how often the drive is updated, Hz
//!          [--pascal]             32-bit float, 1.0 = 1 Pa at the ear, no playback curve
//!          [--float]              32-bit float, as played
//!   steady: --rpm 3000 --pedal 1.0 --secs 4 [--gear 3]
//!   sweep:  --rpm 1000 --rpm2 7000 --pedal 1.0 --secs 10
//!
//! Beside the sound: x.csv with t, rpm, pedal, gear, speed, part (and a few
//! readings), 100 lines a second.  `--stems` adds x_exhaust.wav and so on.

use std::io::Write;
use v2_base::{Cfg, Drive, Json, Rig};
use v2_voice::ride::Ride;
use v2_voice::{wav, View, Voice};

const PARTS: [&str; 4] = ["exhaust", "intake", "metal", "boost"];

struct Args(Vec<String>);

impl Args {
    fn text(&self, name: &str) -> Option<&str> {
        self.0.iter().position(|a| a == name).and_then(|i| self.0.get(i + 1)).map(|s| s.as_str())
    }
    fn num(&self, name: &str, or: f64) -> Result<f64, String> {
        match self.text(name) {
            None => Ok(or),
            Some(t) => t.parse().map_err(|_| format!("{name} {t}: not a number")),
        }
    }
    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|a| a == name)
    }
}

fn run() -> Result<(), String> {
    let a = Args(std::env::args().skip(1).collect());
    let key = a.0.first().filter(|k| !k.starts_with("--")).ok_or("which car?  render <key> [--mode drive|steady|sweep] ...")?;
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let cfg = match a.text("--cfg") {
        Some(p) => Cfg::parse(&read(p)?)?,
        None => {
            let p = a.text("--fleet").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/presets.json"));
            Cfg::from_fleet(&Json::parse(&read(p)?)?, key)?
        }
    };
    let sr = a.num("--sr", 48_000.0)?;
    let mode = a.text("--mode").unwrap_or("drive");
    let out = a.text("--out").map(String::from).unwrap_or(format!("{key}_{mode}.wav"));
    let view = match a.text("--view").unwrap_or("chase") {
        "chase" => View::Chase,
        "cabin" => View::Cabin,
        "bay" => View::Bay,
        v => return Err(format!("no view '{v}'")),
    };
    let rig = Rig::new(&cfg);
    let t0 = std::time::Instant::now();
    let mut voice = if a.has("--pascal") { Voice::in_pascal(&cfg, sr) } else { Voice::new(&cfg, sr) };
    let built = t0.elapsed().as_secs_f64();
    voice.set_view(view);
    voice.set_place(a.num("--place", voice.place() as f64)? as usize);
    voice.set_tone(a.num("--tone", 0.0)? as f32);

    // where the car is at time t
    let (r1, pedal) = (a.num("--rpm", 3000.0)?, a.num("--pedal", 1.0)?);
    let r2 = if mode == "sweep" { a.num("--rpm2", cfg.redline_rpm)? } else { r1 };
    let secs = a.num("--secs", if mode == "sweep" { 10.0 } else { 4.0 })?;
    let gear = a.num("--gear", 3.0)?.clamp(0.0, cfg.gear_ratios.len() as f64) as usize;
    let mut ride = Ride::new(&cfg, &rig);
    let mut at = |t: f64| -> Option<(Drive, &'static str)> {
        if mode == "drive" {
            while ride.t < t && !ride.done {
                ride.advance(0.001);
            }
            return (!ride.done).then(|| (ride.drive(), ride.part.name()));
        }
        // a sweep holds both ends for a moment
        let u = ((t - 0.5) / (secs - 1.0).max(0.1)).clamp(0.0, 1.0);
        let rpm = r1 + (r2 - r1) * if mode == "sweep" { u } else { 0.0 };
        let speed = if gear > 0 {
            rpm * std::f64::consts::PI / 30.0 / (cfg.gear_ratios[gear - 1] * cfg.final_drive) * cfg.wheel_radius
        } else {
            0.0
        };
        let d = Drive { rpm: rpm as f32, pedal: pedal as f32, gear: gear as i32, speed: speed as f32, ..Drive::default() };
        (t < secs).then_some((d, if mode == "sweep" { "sweep" } else { "steady" }))
    };
    if !["drive", "steady", "sweep"].contains(&mode) {
        return Err(format!("no mode '{mode}'"));
    }

    let rate = a.num("--rate", 60.0)?.clamp(5.0, 1000.0);
    let width = if a.has("--stems") { 10 } else { 2 };
    let mut sound: Vec<f32> = Vec::new();
    let mut log = String::from("t,rpm,pedal,gear,speed,part,boost_bar,plenum_bar,gain_db\n");
    // the caller's clock and the audio blocks do not run together in the app
    // either: blocks of 128 samples, updates whenever they are due
    let mut block = vec![0.0f32; 128 * width];
    let (mut next, mut next_log, mut n) = (0.0, 0.0, 0usize);
    let t1 = std::time::Instant::now();
    let mut now = at(0.0);
    while let Some((d, part)) = now {
        let t = n as f64 / sr;
        if t >= next {
            next += 1.0 / rate;
            now = at(t);
            voice.set_drive(d);
        }
        if t >= next_log {
            next_log += 0.01;
            let b = voice.bus();
            log.push_str(&format!(
                "{:.4},{:.1},{:.3},{},{:.2},{},{:.3},{:.3},{:.2}\n",
                t, d.rpm, d.pedal, d.gear, d.speed, part,
                (b.boost.p_charge * b.boost.blower_pr - v2_base::P_ATM as f32) * 1e-5,
                b.gas.p_plenum * 1e-5, voice.master().gain_db(view),
            ));
        }
        if width == 2 {
            voice.render(&mut block);
        } else {
            voice.render_parts(&mut block);
        }
        sound.extend(&block);
        n += 128;
    }
    let took = t1.elapsed().as_secs_f64();

    let float = a.has("--pascal") || a.has("--float");
    let path = std::path::PathBuf::from(&out);
    let save = |p: &std::path::Path, ch: usize| {
        let x: Vec<f32> = sound.chunks_exact(width).flat_map(|f| [f[ch], f[ch + 1]]).collect();
        wav::write(p, &x, 2, sr as u32, float).map_err(|e| format!("{}: {e}", p.display()))
    };
    save(&path, 0)?;
    if width == 10 {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("out").to_string();
        for (i, name) in PARTS.iter().enumerate() {
            save(&path.with_file_name(format!("{stem}_{name}.wav")), 2 + 2 * i)?;
        }
    }
    let logp = a.text("--log").map(std::path::PathBuf::from).unwrap_or(path.with_extension("csv"));
    std::fs::File::create(&logp).and_then(|mut f| f.write_all(log.as_bytes())).map_err(|e| format!("{}: {e}", logp.display()))?;
    let len = n as f64 / sr;
    println!(
        "{} | {} | {:.1} s in {:.2} s = {:.1} % of real time (made in {:.2} s) | trim {:.1} dB | faults {} | {}",
        cfg.name, mode, len, took, 100.0 * took / len, built, voice.master().trim_db(), voice.faults(), out
    );
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("render: {e}");
        std::process::exit(2);
    }
}
