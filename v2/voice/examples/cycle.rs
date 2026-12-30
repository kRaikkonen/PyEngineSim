//! One cylinder over its cycle, full load against closed throttle, with the
//! real modules together:  cycle <car> <share of redline>
use v2_base::{testkit, Cfg, Drive};
use v2_voice::Voice;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let c = Cfg::from_fleet(&testkit::fleet(), &a[1]).unwrap();
    let rpm = c.redline_rpm * a[2].parse::<f64>().unwrap();
    for pedal in [1.0f32, 0.0] {
        let mut v = Voice::in_pascal(&c, 48_000.0);
        v.set_drive(Drive { rpm: rpm as f32, pedal, gear: 3, speed: 30.0, ..Drive::default() });
        for _ in 0..144_000 {
            v.step();
        }
        let n = (48_000.0 * 120.0 / rpm) as usize;
        let mut rows = vec![[0f64; 7]; 48];
        let mut cnt = [0f64; 48];
        let (mut sq, mut last, mut dv2, mut heat) = (0.0, 0.0f64, 0.0, 0.0f64);
        for _ in 0..n * 20 {
            v.step();
            let g = &v.bus().gas;
            let y = &g.cyl[0];
            let i = ((y.phase_deg / 15.0) as usize).min(47);
            let q = y.mdot_ex as f64 * y.t as f64 * 1000.0;
            for (r, x) in rows[i].iter_mut().zip([y.p as f64 / 1e5, y.t as f64, y.mdot_ex as f64 * 1e3, y.p_port_ex as f64 / 1e5, y.lift_ex as f64, y.mdot_in as f64 * 1e3, y.p_port_in as f64 / 1e5]) {
                *r += x;
            }
            cnt[i] += 1.0;
            heat = heat.max(y.heat as f64);
            dv2 += (q - last).powi(2);
            last = q;
            sq += g.tip.iter().map(|t| (*t as f64).powi(2)).sum::<f64>();
        }
        let e = v.bus();
        println!("pedal {pedal} tip rms {:.1} dB, d(mT)/dt rms {:.3e}, heat max {heat:.2e}, fuel {}, coll T {:.0} p {:.2} down {:.2} turb {:.2e} wg {:.2e} flap {:.2} vvt {:.2}",
            10.0 * (sq / (n * 20) as f64 / 4e-10).log10(), (dv2 / (n * 20) as f64).sqrt(), e.ecu.cyl[0].fuel, e.gas.t_coll[0], e.gas.p_coll[0] / 1e5, e.gas.p_down[0] / 1e5, e.boost.turbine_area[0], e.boost.wastegate_area[0], e.ecu.exhaust_valve, e.ecu.vvt);
        for (i, r) in rows.iter().enumerate() {
            if (6..42).contains(&i) {
                let k = 1.0 / cnt[i].max(1.0);
                println!("{:4}  p {:6.2}  T {:5.0}  mex {:7.1} pport {:5.2} lift {:4.2}  min {:7.1} pin {:4.2}", i * 15, r[0] * k, r[1] * k, r[2] * k, r[3] * k, r[4] * k, r[5] * k, r[6] * k);
            }
        }
    }
}
