//! Engine truth table: `cargo run --release --example truth [-- car ...]`
use v2_gas::bench::{spl, Bench};

fn main() {
    let mut keys: Vec<String> = std::env::args().skip(1).collect();
    if keys.is_empty() {
        keys = v2_base::testkit::CHECK.iter().map(|s| s.to_string()).collect();
    } else if keys[0] == "all" {
        keys = v2_base::testkit::fleet().keys().iter().map(|s| s.to_string()).collect();
    }
    println!("car      rpm  ped |  VE   xr  imep  cov%  pmax Tport | port  plen pcol | dBtip dBin  Nm(net-ish)");
    for k in &keys {
        let mut b = Bench::car(k, 48000.0);
        let red = b.cfg.redline_rpm;
        for (rpm, ped) in [(b.cfg.idle_rpm, 0.0), (0.3 * red, 1.0), (0.5 * red, 1.0), (0.75 * red, 1.0), (red, 1.0), (0.5 * red, 0.25)] {
            b.command(rpm, ped);
            b.settle(1.5);
            let r = b.read(1.0f64.max(20.0 * 120.0 / rpm));
            let (ve, xr) = b.filling(&r);
            let nm = r.mean_imep() * b.rig.swept_total() / (4.0 * std::f64::consts::PI);
            println!(
                "{k:8} {rpm:5.0} {ped:4.2} | {ve:4.2} {xr:4.2} {:5.1} {:5.1} {:5.0} {:5.0} | {:4.2} {:5.2} {:4.2} | {:5.1} {:5.1} {:6.0}",
                r.mean_imep() / 1e5, 100.0 * r.cov(), r.gross_peak_p / 1e5, r.t_port, r.port_peak / 1e5,
                r.plenum / 1e5, r.p_coll / 1e5, spl(&r.tips), spl(&r.intake), nm
            );
        }
    }
}
