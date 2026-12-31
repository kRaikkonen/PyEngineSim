//! Every car of the fleet, from its cfg alone, through everything a drive can
//! ask: finite, bounded, and inside the range engines live in.

use v2_base::{testkit, Cfg, P_ATM};
use v2_gas::bench::{spl, Bench};

fn check(cfg: &Cfg) -> Result<String, String> {
    let mut b = Bench::new(cfg, 48000.0);
    let red = cfg.redline_rpm;
    let idle = cfg.idle_rpm;
    let mut loudest: f64 = 0.0;
    let mut log = String::new();
    // name, rpm, pedal, seconds
    let points = [
        ("rest", 0.0, 0.0, 0.05),
        ("crank", 220.0, 0.0, 0.5),
        ("idle", idle, 0.0, 1.2),
        ("full, low", 0.35 * red, 1.0, 0.5),
        ("lift", 0.35 * red, 0.0, 0.2),
        ("full, mid", 0.6 * red, 1.0, 0.5),
        ("shift", 0.42 * red, 1.0, 0.2),
        ("redline", red, 1.0, 0.5),
        ("over", 1.2 * red, 1.0, 0.2),
        ("overrun", 0.9 * red, 0.0, 0.3),
        ("part", 0.4 * red, 0.3, 0.3),
        ("back to idle", idle, 0.0, 0.6),
    ];
    for (name, rpm, pedal, seconds) in points {
        // a step in everything at once: harder than any driver
        b.command(rpm, pedal);
        b.settle(0.5 * seconds);
        let r = b.read(0.5 * seconds);
        let g = &b.bus.gas;
        let bad = |what: &str, v: f64| Err(format!("{name}: {what} = {v}"));
        for (what, x) in [("tips", &r.tips), ("intake", &r.intake), ("screamer", &r.screamer)] {
            if let Some(v) = x.iter().find(|v| !v.is_finite() || v.abs() > 4e3) {
                return bad(what, *v as f64);
            }
        }
        for c in &g.cyl[..b.rig.n] {
            if !(0.02 * P_ATM..300.0 * P_ATM).contains(&(c.p as f64)) || !(110.0..4001.0).contains(&(c.t as f64)) || c.volume <= 0.0 {
                return bad("cylinder pressure", c.p as f64);
            }
            if !(-0.9..12.0).contains(&(c.p_port_ex as f64 / P_ATM - 1.0)) {
                return bad("port pressure", c.p_port_ex as f64);
            }
            if !(0.0..=1.001).contains(&c.lift_ex) || !(0.0..=1.001).contains(&c.lift_in) {
                return bad("lift", c.lift_ex as f64);
            }
        }
        // (the hottest cycle at "shift" of sf25, 48 drives with idle a little longer
        // each time: 300..335 bar, and 302..343 before the exhaust was changed)
        if r.gross_peak_p > 360e5 || r.port_peak > 12.0 * P_ATM {
            return bad("peak pressure", r.gross_peak_p.max(r.port_peak));
        }
        if !(0.01 * P_ATM..5.0 * P_ATM).contains(&(g.p_plenum as f64)) || !(230.0..700.0).contains(&g.t_plenum) {
            return bad("plenum", g.p_plenum as f64);
        }
        let l = spl(&r.tips);
        let imep = r.mean_imep() / 1e5;
        match name {
            "rest" if l > 20.0 => return bad("level at rest", l),
            "full, low" | "full, mid" | "redline" => {
                loudest = loudest.max(l);
                log += &format!(" {l:5.1}");
                if !(6.0..55.0).contains(&imep) {
                    return bad("full-load imep", imep);
                }
                if !(900.0..1750.0).contains(&r.t_port) {
                    return bad("gas temperature at the valve", r.t_port);
                }
            }
            "idle" => {
                log += &format!("idle {l:5.1} imep {imep:4.1}; full");
                if imep < 0.1 {
                    return bad("idle imep", imep);
                }
            }
            _ => {}
        }
        if !(-2.0..60.0).contains(&imep) && r.imep.iter().any(|c| !c.is_empty()) {
            return bad("imep", imep);
        }
    }
    if !(74.0..150.0).contains(&loudest) {
        return Err(format!("loudest full load {loudest:.1} dB"));
    }
    Ok(log)
}

#[test]
fn every_car() {
    let fleet = testkit::fleet();
    let cars: Vec<Cfg> = fleet.keys().iter().map(|k| Cfg::from_fleet(&fleet, k).unwrap()).collect();
    assert!(cars.len() >= 130);
    let keys = fleet.keys();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().min(12)) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(c) = cars.get(i) else { break };
                let r = check(c);
                out.lock().unwrap().push((keys[i].to_string(), r));
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    let mut failed = 0;
    for (k, r) in &out {
        match r {
            Ok(s) => println!("{k:10} {s}"),
            Err(e) => {
                failed += 1;
                println!("{k:10} FAILED {e}");
            }
        }
    }
    assert_eq!(failed, 0, "{failed} cars failed");
}
