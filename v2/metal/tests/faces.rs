//! The engine's sides against the engine as one point.
mod common;
use common::*;
use v2_base::*;

const SR: f64 = 48e3;

/// Blows on every deck and main: (block, faces, the rest) as they go by.
fn blows(key: &str) -> Vec<Vec<[f64; 7]>> {
    let c = car(key);
    let rig = Rig::new(&c);
    let run = |hit: Option<(bool, usize)>| {
        let mut m = v2_metal::Metal::new(&c, &rig, SR);
        let mut bus = Bus { crank_deg: 60.0, ..Default::default() };
        let mut out = Vec::new();
        for i in 0..12_000 + 8192 {
            if let (Some((deck, k)), 12_000) = (hit, i) {
                m.hammer(deck, k, 0.01, 0.0);
            }
            m.step(&mut bus);
            if i >= 12_000 {
                let (b, f) = (bus.metal.block as f64, bus.metal.face.map(|v| v as f64));
                out.push([b, f[0], f[1], f[2], f[3], f[4], b - f.iter().sum::<f64>()]);
            }
        }
        out
    };
    let rest = run(None);
    (0..2 * rig.n)
        .map(|i| run(Some((i < rig.n, i % rig.n))).iter().zip(&rest).map(|(a, b)| std::array::from_fn(|j| a[j] - b[j])).collect())
        .collect()
}

#[test]
fn the_sides_carry_the_power_of_the_whole() {
    for key in ["ek9", "r34", "aven", "8"] {
        let all = blows(key);
        // above 700 Hz, where they are waves apart
        let power = |j: usize| -> f64 {
            all.iter()
                .map(|x| {
                    let y: Vec<f32> = x.iter().map(|v| v[j] as f32).collect();
                    band(&spectrum(&[vec![0.0; 8192], y].concat().split_off(4096).into_iter().chain(std::iter::repeat_n(0.0, 4096)).collect::<Vec<_>>()), SR / 16384.0, 700.0, 12_000.0)
                })
                .sum()
        };
        let one = power(0);
        let parts: Vec<f64> = (1..7).map(power).collect();
        let db = 10.0 * (parts.iter().sum::<f64>() / one).log10();
        println!("{key}: six parts out of step {db:+.2} dB re the point; shares {:?}", parts.iter().map(|p| (100.0 * p / one).round()).collect::<Vec<_>>());
        assert!(db.abs() < 1.5, "{key}: {db}");
        // a side is a part and not the whole engine under another name
        assert!(parts.iter().all(|p| *p < 0.8 * one), "{key}: {parts:?}");
    }
}
