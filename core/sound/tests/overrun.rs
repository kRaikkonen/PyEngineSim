//! The overrun against full load: what the closed forms say a lift does to
//! the source, and the two pieces of physics that kept a lift from being
//! softer than it is (2026-11-16, Core B):
//!
//!   * an open end moves the air outside by the VOLUME it puts out -- a hot
//!     tailpipe pushes it T / t_ambient times as hard as the same kg/s of
//!     cold air (the far field of a monopole is rho_air dQ/dt / 4 pi r);
//!   * what a cylinder pushes back into its intake port (overlap into a
//!     shut throttle's vacuum) is the first to come back, hot and burned --
//!     not charge air, and not destroyed when the charge is trapped.

mod common;

use common::*;
use es_sound::gas::{GasModel, Nozzle, R_GAS};
use es_sound::math;
use es_sound::{Control, Engine, Network, NetworkSpec, NodeSpec};

const RATE: f64 = 48_000.0;

fn c_of(t: f64) -> f64 {
    let g = GasModel { gamma_const: 0.0 };
    (g.gamma(t) * R_GAS * t).sqrt()
}

/// A valve node, one pipe as hot as `heat` of the port gas, an open end 1 m
/// from the listener, side-on.
fn hot_pipe(heat: f64) -> NetworkSpec {
    let mut p = Plumber::new();
    let v = p.node(NodeSpec::Valve { cylinder: 0 });
    let n = p.pipe(v, 0.6, circle(0.05), heat, 0.0);
    p.make(n, NodeSpec::Open { radius: 0.025, noise: 0.0, distance: 1.0, height: 0.0, angle_deg: 90.0 });
    p.spec
}

/// rho_air dQ/dt / (4 pi r), Q = q / rho_gas: what leaves a pipe of gas at
/// T is heard T / t_ambient times as loud as the same mass flow of air.
#[test]
fn a_hot_end_pushes_the_air_harder() {
    let gas = GasModel { gamma_const: 0.0 };
    let t_amb = 293.0;
    for (heat, t_port) in [(0.0, 900.0), (1.0, 900.0), (0.5, 1100.0)] {
        let spec = hot_pipe(heat);
        let mut net = Network::new(&spec, 1, RATE).unwrap();
        net.set_steepening(false);
        net.set_gas(&gas, t_port, &[1.0; 6], &[1.0; 2], true);
        let t_pipe = t_amb + heat * (t_port - t_amb);
        let vol = t_pipe / t_amb;
        // the radiation pole of a 25 mm end, side-on (network.rs)
        let k = 1.0 - math::exp(-c_of(t_amb) / (0.025 * RATE));
        let (mut q_prev, mut y, mut worst, mut peak) = (0.0, 0.0, 0.0f64, 0.0f64);
        for i in 0..6000 {
            let q_in = if i < 2000 { 0.05 * (1.0 + (i as f64 * 0.013).sin()) } else { 0.0 };
            net.arrive();
            net.scatter(&[q_in]);
            let q = net.q_out;
            y += k * ((q - q_prev) * RATE * vol - y);
            q_prev = q;
            worst = worst.max((net.dq_out - y).abs());
            peak = peak.max(y.abs());
        }
        println!("heat {heat}: pipe {t_pipe:.0} K, x{vol:.3}, worst {:.1e} of peak {peak:.3e}", worst / peak);
        assert!(worst <= 1.0e-12 * peak, "heat {heat}: {worst:e} against {peak:e}");
    }
}

/// A cylinder at light load, its valves overlapping into the manifold's
/// vacuum: what it pushes into its intake port comes back first, as burned
/// as it left.  So the fresh charge it traps each cycle is what it drew
/// from the port net -- not that plus its own exhaust come back.  (A fired
/// cylinder: its burn leaves the residual all burned, so in a steady state
/// the fresh it traps is exactly the net intake.)
#[test]
fn what_is_pushed_into_the_intake_comes_back_first() {
    let c = cruise(1500.0, 0.3 * P_ATM);
    let mut e = running(&a3(1), RATE, &c, 12.0);
    let n = samples_per(4.0, c.rpm, RATE);
    e.cylinder_mut(0).ledger = Default::default();
    let (mut pushed, mut pushed_burned) = (0.0, 0.0);
    let mut back_max = 0.0f64;
    for _ in 0..n {
        let (m0, b0) = {
            let k = &e.cylinders()[0];
            (k.m, k.m_burned)
        };
        e.tick();
        let k = &e.cylinders()[0];
        if k.q_intake < 0.0 {
            let dm = -k.q_intake / RATE;
            pushed += dm;
            pushed_burned += dm * b0 / m0;
        }
        back_max = back_max.max(k.pocket().0);
    }
    let k = &e.cylinders()[0];
    let net_in = k.ledger.m_intake / 4.0;
    println!(
        "pushed back {:.3e} kg/cycle ({:.0} % burned), net drawn {net_in:.3e}, trapped fresh {:.3e}",
        pushed / 4.0,
        100.0 * pushed_burned / pushed.max(1e-30),
        k.drawn
    );
    assert!(pushed > 0.2 * net_in, "the test needs a real overlap backflow: {pushed} vs {net_in}");
    assert!(back_max > 0.0);
    // the fresh charge trapped is the net intake, to the bookkeeping's EMA
    assert!((k.drawn / net_in - 1.0).abs() < 0.02, "trapped fresh {} against net drawn {net_in}", k.drawn);
}

/// What a lift does to the source, by the closed forms.  One cylinder into
/// a pipe that sends nothing back (its port: p_in + z q, z = c / A), full
/// load against a motored cylinder at a closed throttle, at one speed.
///
/// The exhaust valve opens on choked flow either way: OUT of a cylinder at
/// p_evo (blowdown) or IN from the port at p_port (the overrun's
/// cylinder is nearly empty).  For the first degrees, while the area is
/// small and neither side has moved, the flow is A(theta) Phi with
///   Phi = p_up psi*(gamma_up) / sqrt(R T_up),
/// so the onset of the two pulses -- and with it the top of their
/// spectra -- stands in the ratio Phi_full / Phi_over.  The mass the pulse
/// moves sets the low orders: the blowdown of V_evo from p_evo to the port
/// (isentropic) against the filling of V_evo from p_evo to p_port by gas at
/// T_port: (p_port - p_evo) V / (gamma R T_port).  The displacement stroke
/// is common to both.
#[test]
fn a_lift_starts_softer_than_a_blowdown() {
    let rpm = 4000.0;
    let gas = GasModel { gamma_const: 0.0 };
    let area = circle(0.032);
    let full = Control { p_exhaust: P_ATM, t_exhaust: 1000.0, ..wot(rpm, P_ATM) };
    let over = Control { fuel_cut: 1, p_exhaust: P_ATM, t_exhaust: 800.0, ..cruise(rpm, 0.25 * P_ATM) };
    let mut res = Vec::new();
    for c in [full, over] {
        let mut e = Engine::new(&a3(1), RATE).unwrap();
        let z = c_of(c.t_exhaust) / area;
        e.set_port_impedance(z, 0.0);
        e.force_control(&c);
        e.prime(12.0);
        let spec = a3(1);
        let n = samples_per(1.0, rpm, RATE);
        // the cylinder just before its exhaust valve opens, and the flow in
        // the first samples after
        let (mut evo, mut onset, mut q_all) = (None, Vec::new(), Vec::with_capacity(n));
        let dtheta = 6.0 * rpm / RATE;
        for _ in 0..2 * n {
            let before = e.cylinders()[0].clone();
            let s = e.tick();
            let th = e.crank_deg();
            let mid = math::wrap720(th - 0.5 * dtheta);
            let a = spec.exhaust.area_after(math::wrap720(mid - spec.exhaust.open_deg));
            if evo.is_none() && a > 0.0 && before.q_exhaust == 0.0 {
                evo = Some(before);
            }
            if evo.is_some() && onset.len() < 3 && a > 0.0 {
                onset.push((a, s.q_exhaust));
            }
            if evo.is_some() && q_all.len() < n {
                q_all.push(s.q_exhaust);
            }
        }
        let k = evo.expect("the valve opened");
        // the volume velocity at the port, and its derivative's power
        let rho = |q: f64| if q >= 0.0 { k.p / (R_GAS * k.t) } else { P_ATM / (R_GAS * c.t_exhaust) };
        let _ = rho;
        let rho_port = P_ATM / (R_GAS * c.t_exhaust);
        let dq: Vec<f64> = q_all.windows(2).map(|w| (w[1] - w[0]) * RATE / rho_port).collect();
        let power = dq.iter().map(|v| v * v).sum::<f64>() / dq.len() as f64;
        let (m_pos, m_neg) = q_all.iter().fold((0.0, 0.0), |(p, m), q| {
            if *q > 0.0 { (p + q / RATE, m) } else { (p, m - q / RATE) }
        });
        res.push((k, onset, power, m_pos, m_neg, c, gas));
    }
    let (kf, of, pf, mf_out, _, cf, _) = &res[0];
    let (ko, oo, po, mo_out, mo_back, co, _) = &res[1];
    // closed forms
    let g_full = gas.gamma(kf.t);
    let g_port = gas.gamma(co.t_exhaust);
    let phi_full = kf.p * Nozzle::new(g_full).psi_crit / (R_GAS * kf.t).sqrt();
    let phi_over = co.p_exhaust * Nozzle::new(g_port).psi_crit / (R_GAS * co.t_exhaust).sqrt();
    let onset_full: Vec<f64> = of.iter().map(|(a, q)| q / a).collect();
    let onset_over: Vec<f64> = oo.iter().map(|(a, q)| -q / a).collect();
    println!(
        "EVO: full p {:.2} bar T {:.0} K; overrun p {:.3} bar T {:.0} K, port {:.2} bar {:.0} K",
        kf.p / 1e5,
        kf.t,
        ko.p / 1e5,
        ko.t,
        co.p_exhaust / 1e5,
        co.t_exhaust
    );
    println!("onset flux full {onset_full:.1?} (Phi {phi_full:.1}), overrun {onset_over:.1?} (Phi {phi_over:.1})");
    for (q, phi) in onset_full.iter().zip([phi_full; 3]).chain(onset_over.iter().zip([phi_over; 3])) {
        assert!((q / phi - 1.0).abs() < 0.03, "onset {q:.2} against Phi {phi:.2}");
    }
    let hf_est = 20.0 * (phi_full / phi_over).log10();
    // the masses the pulses move
    let v_evo = kf.v;
    let g_c = gas.gamma(kf.t);
    let t_after = kf.t * (cf.p_exhaust / kf.p).powf((g_c - 1.0) / g_c);
    let m_bd = v_evo * (kf.p / (R_GAS * kf.t) - cf.p_exhaust / (R_GAS * t_after));
    let m_fill = (co.p_exhaust - ko.p) * ko.v / (g_port * R_GAS * co.t_exhaust);
    let lo_est = 20.0 * (m_bd / m_fill).log10();
    let got = 10.0 * (pf / po).log10();
    println!(
        "masses: blowdown {m_bd:.2e} kg (out {mf_out:.2e} all told), filling {m_fill:.2e} kg (back {mo_back:.2e}, out {mo_out:.2e})"
    );
    println!("estimate: EVO pulse by its mass {lo_est:+.1} dB, by its onset {hf_est:+.1} dB; the source's dQ/dt power {got:+.1} dB");
    assert!(*mo_back > 0.7 * m_fill && *mo_back < 1.6 * m_fill, "backflow {mo_back:e} against {m_fill:e}");
    // The opening pulse of a lift is 11-12 dB weaker by both closed forms;
    // the displacement stroke that follows it is not (the piston sweeps the
    // same volume at either load), so the whole source falls by less --
    // but by more than 3 dB: a lift is softer at its source.
    assert!(lo_est > 6.0 && hf_est > 6.0, "closed forms {lo_est} / {hf_est}");
    assert!(got > 3.0 && got < lo_est.max(hf_est) + 1.0, "source {got} dB against {lo_est} / {hf_est}");
}
