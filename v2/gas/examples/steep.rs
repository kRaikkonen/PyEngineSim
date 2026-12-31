//! What the steepening scheme does to a small wave that rides on a big one:
//! exact theory only shifts it.  steep
use v2_gas::line::Steepener;
fn main() {
    let sr = 48000.0;
    for (bias, stages, adv) in [(1.0e4, 16, 4.0), (2.0e4, 16, 8.0), (4.0e4, 16, 16.0), (-1.0e4, 16, 4.0)] {
        print!("bias {bias:7.0} Pa, {stages} stages, {adv} samples of advance:");
        for f in [1000.0, 2000.0, 4000.0, 8000.0] {
            let mut st = Steepener::new(stages);
            let lam = adv / stages as f32 / (bias as f32).abs();
            let n = 4800;
            let w = 2.0 * std::f64::consts::PI * f / sr;
            let (mut c, mut s) = (0.0, 0.0);
            for i in 0..2 * n {
                let y = st.step((bias + 100.0 * (w * i as f64).sin()) as f32, lam, 0.0) as f64;
                if i >= n {
                    c += y * (w * i as f64).cos();
                    s += y * (w * i as f64).sin();
                }
            }
            let g = 2.0 / n as f64 * f64::hypot(c, s) / 100.0;
            print!("  {f:.0} Hz {:6.2} dB", 20.0 * g.log10());
        }
        println!();
    }
}
