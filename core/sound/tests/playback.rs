//! The loudness curve (the output stage, not physics): played level =
//! reference x (level / level_ref)^dynamics, never lifting a sound read
//! below `Control::level_floor` any further.

mod common;

use common::*;
use es_sound::Control;

const RATE: f64 = 48_000.0;
const REFERENCE_LEVEL: f64 = 0.2;

/// The gain the curve plays a steady sound at, against its closed form.
#[test]
fn the_loudness_curve_lifts_down_to_its_floor() {
    let base = Control { p_exhaust: P_ATM, ..cruise(1500.0, 0.4 * P_ATM) };
    // where this sound sits: its level at the listener (no curve yet)
    let level = {
        let mut e = running_a3(RATE, &base, 6.0);
        e.prime(2.0);
        e.level()
    };
    // (a dynamics whose lift keeps the played sound under the rms headroom:
    //  the limiter is not what this checks)
    let d = 0.6;
    // a reference 40 dB above it: below the default floor, above a -60 dB one
    let level_ref = 100.0 * level;
    for (floor, rel_read) in [(es_sound::control::LEVEL_FLOOR, es_sound::control::LEVEL_FLOOR), (1.0e-3, 0.01)] {
        let c = Control { level_ref, dynamics: d, level_floor: floor, volume: 1.0, ..base };
        let mut e = running_a3(RATE, &c, 6.0);
        let mut twin = running_a3(RATE, &c, 6.0);
        e.prime(2.0);
        twin.prime(2.0);
        let n = 4800;
        let mut out = vec![0.0f32; n];
        let mut r = vec![0.0f32; n];
        e.render(&mut out, &mut r);
        let mut p = vec![0.0f64; n];
        for v in p.iter_mut() {
            *v = twin.tick().p_far;
        }
        // the gain at the end of the stretch (it eases toward its aim
        // every control block): the played over the physical sample
        let (mut num, mut den) = (0.0, 0.0);
        for i in n - 960..n {
            num += out[i] as f64 * p[i];
            den += p[i] * p[i];
        }
        let gain = num / den;
        let rel = (e.level() / level_ref).max(floor);
        let want = REFERENCE_LEVEL / level_ref * rel.powf(d - 1.0);
        println!("floor {floor:.4}: read {rel:.4} (expected about {rel_read}), gain {gain:.4e} against {want:.4e}");
        assert!((gain / want - 1.0).abs() < 0.02, "gain {gain} against {want}");
        let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let raw = (p.iter().map(|v| v * v).sum::<f64>() / n as f64).sqrt();
        assert!(peak < 0.7 && want * raw < 0.25, "the limiter must not act in this check: peak {peak}, rms {}", want * raw);
    }
}
