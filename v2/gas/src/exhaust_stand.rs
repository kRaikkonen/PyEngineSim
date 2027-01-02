//! Test stand for single parts of the exhaust: a part between two pipes with
//! no reflection at their far ends, hot gas flowing through, and either a
//! faint white sound sent in (transmission loss) or none (its own noise).
//! Part of the unit tests only; `tools/v2_parts.py` runs it and does the sums.
use super::*;
use v2_base::dsp::Rng;

/// Incident wave before the part and wave behind it, plus the flow's state.
struct Run {
    t: f64,
    flow: f64,
    area: f64,
    white: f64,
    noisy: bool,
    sr: f64,
}

fn run(r: &Run, s: &Sizes, part: &mut dyn FnMut(&mut Builder, usize) -> usize) -> (Vec<f64>, Vec<f64>, f64, f64) {
    let mut b_ = Builder { net: Net::new(1, r.t, 0.02, r.sr).by_volume(), sr: r.sr, seed: 7, rough: DRAWN, crest: 0.0, open: None, grit: 0.0, s };
    let first = b_.line(0.4, r.area, Feed::Given(0), r.flow);
    let last = part(&mut b_, first);
    let last = {
        let next = b_.line(0.4, b_.net.lines[last].area, Feed::Lines(vec![last]), r.flow);
        b_.net.junctions.push(Junction::new(vec![b(last), a(next)], 0.0, r.sr));
        next
    };
    let mut net = b_.net;
    if !r.noisy {
        net.losses.iter_mut().for_each(|n| n.turb = None);
        net.gates.iter_mut().for_each(|g| g.unsteady = 0.0);
    }
    net.given[0] = r.t;
    net.source_t[0] = r.t;
    let (ea, eb) = (a(first), b(last));
    let mut rng = Rng::new(3);
    let k = 1.0 / (0.03 * r.sr);
    let (mut back, mut on) = (0.0, 0.0);
    let (mut sent, mut got) = (Vec::new(), Vec::new());
    let settle = (1.5 * r.sr) as usize;
    let n = settle + (4.0 * r.sr) as usize;
    for i in 0..n {
        if i % 128 == 0 {
            net.control(128.0);
            let (t, p) = (net.lines[first].t, P_ATM + net.lines[first].mean_p());
            net.gates.iter_mut().for_each(|g| g.control(r.flow, t, (0.53 * p).max(1.03 * P_ATM), 128.0));
        }
        net.arrive();
        back += k * (net.waves.inc[ea] - back);
        on += k * (net.waves.inc[eb] - on);
        let f = r.flow * net.lines[first].t / T_REF;
        let ramp = (i as f64 / (0.5 * r.sr)).min(1.0);
        net.waves.out[ea] = back + ramp * f * net.waves.z[ea] + r.white * rng.gauss();
        net.scatter();
        // 3 kPa behind the part on the whole
        net.waves.out[eb] = 3e3 * ramp - on;
        if i >= settle {
            sent.push(net.waves.inc[b(first)]);
            got.push(net.waves.out[a(last)]);
        }
        net.depart();
    }
    (sent, got, net.waves.y[ea], net.waves.y[eb] * 1.0)
}

#[test]
#[ignore = "a measurement, not a check: tools/v2_parts.py"]
fn parts() {
    let dir = std::env::var("V2_PARTS").expect("directory to write to");
    let sr: f64 = std::env::var("V2_SR").map_or(48e3, |s| s.parse().unwrap());
    let key = std::env::var("V2_CAR").unwrap_or("a3".into());
    let share: f64 = std::env::var("V2_FLOW").map_or(0.55, |s| s.parse().unwrap());
    let fleet = v2_base::testkit::fleet();
    let c = Cfg::from_fleet(&fleet, &key).unwrap();
    let rig = Rig::new(&c);
    let s = Sizes::new(&c, &rig);
    let flow = share * s.rated / s.collectors.len() as f64;
    let whole = if s.joined { share * s.rated } else { flow };
    let get = |n: &str, d: f64| std::env::var(n).map_or(d, |s| s.parse().unwrap());
    // (cm^2) throat of the turbine, open gate
    let (throat, gate) = (get("V2_THROAT", 3.0) * 1e-4, get("V2_GATE", 1.0) * 1e-4);
    let ca = s.branch_area.min(1.6 * s.primary_area);
    let r_ch = s.cat_channel_radius;
    let vd = rig.swept_total() / s.collectors.len() as f64;
    let volume = 0.7 * vd;
    let rho = P_ATM / (R_GAS * T_REF);
    let r1 = 28.4 * 3.9e-5 * 0.13 / (4.0 * r_ch * r_ch * rho * (0.72 * volume / 0.13));
    let rated = s.rated / s.collectors.len() as f64;
    let nozzle = |b_: &mut Builder, prev: usize, throat: f64, gate: f64| {
        let d = b_.line(0.15, s.branch_area, Feed::Lines(vec![prev]), rated);
        let mut g = Gate::new(Some(b(prev)), a(d), crate::thermo::HOT, 0.005, 99, sr);
        g.mass = WHEEL_LONG * sr;
        super::set_gate(&mut g, throat, gate);
        b_.net.gates.push(g);
        d
    };
    type Part<'p> = Box<dyn FnMut(&mut Builder, usize) -> usize + 'p>;
    let mut list: Vec<(&str, f64, f64, f64, Part)> = vec![
        ("turbine", 1150.0, flow, ca, Box::new(|b_, p| nozzle(b_, p, throat, 0.0))),
        ("turbine_gate", 1150.0, flow, ca, Box::new(|b_, p| nozzle(b_, p, throat, gate))),
        ("cat", 1000.0, flow, s.branch_area, Box::new(|b_, p| b_.brick(p, volume, 0.13, r_ch, r1, 0.08, s.branch_area, rated))),
        ("gpf", 900.0, flow, s.branch_area, Box::new(|b_, p| b_.brick(p, volume, 0.15, r_ch, 4000.0 / rated, 0.08, s.branch_area, rated))),
        ("pipe", 800.0, whole, s.main_area, Box::new(|b_, p| b_.pipe(p, 0.6, s.main_area, 0.1, s.rated))),
    ];
    for (i, k) in s.boxes.iter().enumerate() {
        let s = &s;
        let c = &c;
        list.push((["box1", "box2"][i], 750.0, whole, s.main_area, Box::new(move |b_, p| {
            let (l, _) = b_.silencer(p, k, s.main_area, c, s.rated);
            let t = b_.pipe(l, 0.1, s.main_area, 0.5, s.rated);
            b_.way_out(t, shell::OUTLET);
            t
        })));
    }
    for (name, t, flow, area, part) in &mut list {
        for noisy in [false, true] {
            let r = Run { t: *t, flow: *flow, area: *area, white: if noisy { 0.0 } else { 3.0 }, noisy, sr };
            let (sent, got, ya, yb) = run(&r, &s, part);
            let mut out = vec![sr, r.t, r.flow, r.area, ya, yb, s.main_area, s.branch_area];
            out.extend(&sent);
            out.extend(&got);
            let bytes: Vec<u8> = out.iter().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(format!("{dir}/{key}_{name}_{}.bin", if noisy { "noise" } else { "loss" }), bytes).unwrap();
        }
    }
}

/// Sound power (W) in the thirds of an octave from 100 Hz to 10 kHz that leaves the
/// tail of a silencer with nothing but a steady flow of cold air through it.
fn blown(part: &mut dyn FnMut(&mut Builder, usize) -> usize, d: f64, mach: f64, s: &Sizes, sr: f64) -> Vec<(f64, f64)> {
    let t = 293.0;
    let (area, c) = (PI * d * d / 4.0, (1.4 * R_GAS * t).sqrt());
    let flow = P_ATM / (R_GAS * t) * mach * c * area;
    let mut b_ = Builder { net: Net::new(1, t, 0.02, sr).by_volume(), sr, seed: 7, rough: DRAWN, crest: 0.0, open: None, grit: 0.0, s };
    let first = b_.line(0.3, area, Feed::Given(0), flow);
    let last = part(&mut b_, first);
    let r = (b_.net.lines[last].area / PI).sqrt();
    let m = b_.net.mouth(Mouth::new(b(last), r, sr));
    let mut net = b_.net;
    net.given[0] = t;
    net.source_t[0] = t;
    let (k, ea, mut back) = (1.0 / (0.03 * sr), a(first), 0.0);
    let (settle, n) = ((0.6 * sr) as usize, (3.0 * sr) as usize);
    let mut x = Vec::with_capacity(n);
    for i in 0..settle + n {
        if i % 128 == 0 {
            net.control(128.0);
        }
        net.arrive();
        back += k * (net.waves.inc[ea] - back);
        let ramp = (i as f64 / (0.2 * sr)).min(1.0);
        net.waves.out[ea] = back + ramp * flow * net.lines[first].t / T_REF * net.waves.z[ea];
        net.scatter();
        if i >= settle {
            x.push(net.mouth_out[m] * MONOPOLE);
        }
        net.depart();
    }
    // line by line under a Hann window
    let nb = 2048;
    let win: Vec<f64> = (0..nb).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / nb as f64).cos()).collect();
    let blocks: Vec<&[f64]> = x.chunks_exact(nb).collect();
    let third = |j: usize| {
        let f = 100.0 * 10f64.powf(j as f64 / 10.0);
        let (lo, hi) = (f / 1.122, f * 1.122);
        let steps = (((hi - lo) / (sr / nb as f64)).ceil() as usize).max(1);
        let mut p = 0.0;
        for q in 0..steps {
            let w = 2.0 * PI * (lo + (hi - lo) * (q as f64 + 0.5) / steps as f64) / sr;
            let (co, si) = (w.cos(), w.sin());
            for bl in &blocks {
                let (mut re, mut im, mut u, mut v) = (0.0, 0.0, 1.0, 0.0);
                for (y, g) in bl.iter().zip(&win) {
                    re += y * g * u;
                    im += y * g * v;
                    (u, v) = (u * co - v * si, u * si + v * co);
                }
                p += (re * re + im * im) * 2.0 / (0.375 * nb as f64 * sr) * (hi - lo) / steps as f64 / blocks.len() as f64;
            }
        }
        // free field: W = 4 pi p^2 / (rho c)
        (f, p * 4.0 * PI / (1.204 * 343.0))
    };
    (0..21).map(third).collect()
}

/// Obata and Hirata blew air through silencers and measured what came out (J. Acoust.
/// Soc. Japan 34(9), 1978, 532-540): inlet pipe 28 mm, chamber of 11 times its section,
/// 180 mm long; empty, and with a perforated tube through the wool.
#[test]
fn silencers_hiss_as_measured() {
    let sr = 48e3;
    let fleet = v2_base::testkit::fleet();
    let c = Cfg::from_fleet(&fleet, "a3").unwrap();
    let s = Sizes::new(&c, &Rig::new(&c));
    let d: f64 = 0.028;
    let area = PI * d * d / 4.0;
    let dba = |f: f64| {
        let q = f * f;
        let r = 12194f64.powi(2) * q * q / ((q + 20.6f64.powi(2)) * ((q + 107.7f64.powi(2)) * (q + 737.9f64.powi(2))).sqrt() * (q + 12194f64.powi(2)));
        (r * 1.2589).powi(2)
    };
    for (wool, want) in [(false, [55.1, 66.0, 73.4]), (true, [52.4, 63.3, 70.7])] {
        for (mach, want) in [0.058, 0.088, 0.117].into_iter().zip(want) {
            let flow = 1.2 * 343.0 * mach * area;
            let p = blown(
                &mut |b_, l| {
                    if wool {
                        let r = d / 2.0;
                        let volume = 6.43 * d * PI * ((r + PACK_THICKNESS).powi(2) - r * r);
                        let l = b_.packed(l, &Silencer { kind: BoxKind::Packed, volume, past: false }, area, flow);
                        return b_.pipe(l, 5.36 * d, area, 0.1, flow);
                    }
                    let c1 = b_.pipe(l, 6.43 * d, 11.03 * area, 1.0, flow);
                    b_.way_in(Shape::oval(11.03 * area, 6.43 * d), b(l), [0.0, 0.0], c1);
                    let t = b_.pipe(c1, 2.68 * d, area, 0.5, flow);
                    b_.way_out(t, [0.0, 0.0]);
                    t
                },
                d,
                mach,
                &s,
                sr,
            );
            let got = 10.0 * (p.iter().map(|(f, w)| w * dba(*f)).sum::<f64>() / 1e-12).log10();
            println!("{} M {mach}: {got:.1} dB(A), measured {want}", if wool { "wool " } else { "empty" });
            assert!((got - want).abs() < 2.5, "{wool} {mach}: {got:.1} for {want}");
        }
    }
}
