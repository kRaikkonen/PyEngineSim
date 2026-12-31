//! What one cylinder and its exhaust valve do at a steady point: the numbers
//! behind "is a blow-down, or the breath of a closed throttle, the right size".
//!
//!   cargo run --release --example breath -- ek9 5500 0 [secs after the lift]
//!
//! pedal 0 is a lift out of full load.  Volumes are litres at the gas's own
//! temperature and 1 atm; "p2" is the firing order's share of the volume flow.

use v2_base::{Cfg, Drive, Rig, P_ATM};
use v2_voice::{Core, NoDenormals};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let _q = NoDenormals::new();
    let fleet = v2_base::testkit::fleet();
    let c = Cfg::from_fleet(&fleet, &a[0]).unwrap();
    let rig = Rig::new(&c);
    let (rpm, pedal): (f64, f64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let after: f64 = a.get(3).map_or(1.0, |x| x.parse().unwrap());
    let sr = 48000.0;
    let mut core = Core::new(&c, &rig, sr);
    let mut d = Drive { rpm: rpm as f32, pedal: 1.0, gear: 3, speed: 30.0, ..Drive::default() };
    for _ in 0..(2.2 * sr) as usize {
        core.step(d);
    }
    d.pedal = pedal as f32;
    for _ in 0..(after * sr) as usize {
        core.step(d);
    }
    let cycles = 24;
    let n = (cycles as f64 * 120.0 / rpm * sr) as usize;
    let (mut p_evo, mut t_evo, mut evo, mut p_bdc, mut k_evo) = (0.0, 0.0, 0.0, 0.0, 0.0f64);
    let (mut m_out, mut m_in, mut v_out, mut v_in) = (0.0, 0.0, 0.0, 0.0);
    let (mut top_out, mut top_in, mut port_hi, mut port_lo) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut mt, mut plenum, mut thr, mut fuel, mut hc, mut tc, mut adv) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut re, mut im, mut mean, mut heat) = (0.0, 0.0, 0.0, 0.0);
    let mut last = core.bus.gas.cyl[0];
    let mut map = [[0.0f64; 5]; 48];
    for _ in 0..n {
        core.step(d);
        let g = &core.bus.gas;
        let s = g.cyl[0];
        if last.lift_ex <= 0.0 && s.lift_ex > 0.0 {
            p_evo += s.p as f64;
            t_evo += s.t as f64;
            evo += s.phase_deg as f64;
            k_evo += 1.0;
        }
        if last.phase_deg < 180.0 && s.phase_deg >= 180.0 {
            p_bdc += s.p as f64;
        }
        let dt = 1.0 / sr;
        let (m, t) = (s.mdot_ex as f64, if s.mdot_ex >= 0.0 { s.t } else { g.t_coll[0] } as f64);
        let v = m * 287.0 * t / P_ATM * 1e3;
        if m > 0.0 {
            m_out += m * dt;
            v_out += v * dt;
            mt += m * t * dt;
        } else {
            m_in -= m * dt;
            v_in -= v * dt;
        }
        top_out = top_out.max(v);
        top_in = top_in.max(-v);
        port_hi = port_hi.max(s.p_port_ex as f64);
        port_lo = port_lo.min(s.p_port_ex as f64 - P_ATM);
        plenum += g.p_plenum as f64 / n as f64;
        thr += core.bus.ecu.throttle as f64 / n as f64;
        hc += core.bus.ecu.high_cam as f64 / n as f64;
        fuel += core.bus.ecu.cyl[0].fuel as f64 / n as f64;
        adv += core.bus.ecu.cyl[0].spark_adv_deg as f64 / n as f64;
        tc += g.t_coll[0] as f64 / n as f64;
        heat += s.heat as f64 * dt;
        let q = (s.phase_deg as f64).to_radians() * rig.n as f64 / 2.0;
        re += v * q.cos();
        im += v * q.sin();
        mean += v;
        let b = &mut map[(s.phase_deg as usize / 15).min(47)];
        b[0] += 1.0;
        b[1] += s.p as f64;
        b[2] += m;
        b[3] += s.p_port_ex as f64;
        b[4] += s.lift_ex as f64;
        last = s;
    }
    let cy = cycles as f64;
    println!(
        "{} {} rpm pedal {} | plenum {:.3} bar, plate {:.4}, high cam {:.1}, fuel {:.2}, spark {:.0} | EVO {:.0}: p {:.2} bar T {:.0} K; p at BDC {:.2} | out {:.3} g {:.3} l at {:.0} K, in {:.3} g {:.3} l | peak flow out {:.0} in {:.0} l/s, firing order {:.0} l/s, mean {:.0} | port {:.2}..{:.2} bar | T_coll {:.0} K | heat {:.0} J",
        a[0], rpm, pedal, plenum * 1e-5, thr, hc, fuel, adv, evo / k_evo, p_evo / k_evo * 1e-5, t_evo / k_evo, p_bdc / k_evo * 1e-5,
        m_out / cy * 1e3, v_out / cy, mt / m_out, m_in / cy * 1e3, v_in / cy, top_out, top_in,
        2.0 * (re * re + im * im).sqrt() / n as f64, mean / n as f64, (port_hi) * 1e-5, (port_lo + P_ATM) * 1e-5, tc, heat / cy
    );
    if a.len() > 4 {
        for (i, b) in map.iter().enumerate().skip(6).take(24) {
            println!("   {:3} deg  p {:6.3} bar  port {:6.3} bar  flow {:8.2} g/s  lift {:.2}", i * 15 + 7, b[1] / b[0] * 1e-5, b[3] / b[0] * 1e-5, b[2] / b[0] * 1e3, b[4] / b[0]);
        }
    }
}
