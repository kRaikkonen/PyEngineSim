//! Drives one car through a scripted pull or lift with the stand-in engine and
//! writes the signals, 32-bit floats interleaved, one row per sample.
//!   cargo run --release -p v2-boost --example trace <car> <script> <out.f32>
//! script: rpm:pedal:seconds[:gear][,...]; rpm and pedal ramp from the last point.
//! Columns: t rpm pedal throttle p_plenum p_charge air shaft0 shaft1 wastegate
//!          p_coll0 at_intake casing bov electric blower_pr fuel0 spark0 adv0
//!          flap vvt high_cam cut_share
#[path = "../tests/common/mod.rs"]
mod common;

use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48e3;
    let mut c = common::car(&a[1], sr);
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap());
    let (mut rpm, mut pedal, mut t) = (None, 0.0, 0.0);
    for part in a[2].split(',') {
        let v: Vec<f64> = part.split(':').map(|x| x.parse().unwrap()).collect();
        let r0 = rpm.unwrap_or(v[0]);
        let p0 = if rpm.is_none() { v[1] } else { pedal };
        c.bus.drive.gear = v.get(3).map_or(3, |g| *g as i32);
        let n = (v[2] * sr) as usize;
        for i in 0..n {
            // the pedal moves in 60 ms, the revs take the whole leg
            let f = (i as f64 / (0.06 * sr)).min(1.0);
            c.step(r0 + (v[0] - r0) * i as f64 / n as f64, p0 + (v[1] - p0) * f);
            t += 1.0 / sr;
            let b = &c.bus;
            let dropped = b.ecu.cyl[..c.gas.rig.n].iter().filter(|c| c.fuel < 0.01 || !c.spark).count() as f32 / c.gas.rig.n as f32;
            let row = [
                t as f32, b.drive.rpm, b.drive.pedal, b.ecu.throttle, b.gas.p_plenum, b.boost.p_charge, b.gas.air,
                b.boost.shaft[0], b.boost.shaft[1], b.boost.wastegate_area[0], b.gas.p_coll[0], b.boost.at_intake,
                b.boost.casing, b.boost.bov, b.boost.electric, b.boost.blower_pr, b.ecu.cyl[0].fuel,
                b.ecu.cyl[0].spark as u8 as f32, b.ecu.cyl[0].spark_adv_deg, b.ecu.exhaust_valve, b.ecu.vvt, b.ecu.high_cam, dropped,
            ];
            for x in row {
                out.write_all(&x.to_le_bytes()).unwrap();
            }
        }
        rpm = Some(v[0]);
        pedal = v[1];
    }
}
