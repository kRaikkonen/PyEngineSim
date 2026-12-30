//! Crank-driven blowers, sitting between throttle and ports (blower_pr).
//!
//! Roots: two lobed rotors carry pockets of air across; when a pocket opens to
//! the outlet the manifold's higher pressure rushes back into it.  That
//! back-flow, once per lobe, is the whine.  The cfg's `blower_ratio` is the
//! order of that whine: pockets per turn times drive ratio.
//!
//! Centrifugal: a compressor wheel on step-up gears; `blower_ratio` is the
//! gear.  Gear mesh and vanes sound.

use super::compressor::Compressor;
use super::rotor_voice::RotorVoice;
use crate::engine_estimate::EngineEstimate;
use crate::maths::*;
use std::f64::consts::PI;
use v2_base::dsp::Rng;
use v2_base::{Bus, Cfg, P_ATM, T_AMB};

/// Sound power of a spur / helical gear pair, VDI 2159: 77.1 + 12.3 lg(kW) dB;
/// about a quarter of it is the mesh tone, the rest hides in the engine.
fn gear_mesh_pa(kw: f64) -> f64 {
    pa_at_1m(0.25 * 5.13e-5 * pow(kw.max(1e-6), 1.23))
}

#[derive(Default)]
pub struct BlowerSound {
    pub mono: f32,
    pub wheel: f32,
    pub casing: f32,
}

pub struct Blower {
    kind: Kind,
    est: EngineEstimate,
    ratio: f64,
    boost: f64,
    pr: Glide,
    /// turns of the rotor (Roots) or of the crank-side gear (wheel), 0..1
    turns: f64,
    beat: usize,
    sr: f64,
}

enum Kind {
    Roots(Roots),
    Wheel(Wheel),
}

struct Roots {
    /// flow pulsation re mean flow at order 1, 2, 3 of the lobe passing
    flow: [f64; 3],
    /// outlet pressure pulsation re (p2 - p1): 2-5 % twisted, 5-10 % straight
    outlet: [f64; 3],
    /// lobes per rotor: once per rotor turn the rotors repeat
    lobes: f64,
    /// 0 = bypass shut (boost) .. 1 = open
    bypass: Glide,
    lid: f64,
    /// over one rotor turn: the three lobe orders, then the timing gears; the
    /// lobes are not identical (a few per cent once and twice per turn)
    turn: Vec<[f32; 4]>,
    /// what each of them sends up the inlet and through the lid (Pa at 1 m)
    mono: [Ramp; 4],
    casing: [Ramp; 4],
    target: f64,
}

/// Steps of one rotor turn in its table.
const TURN: usize = 1024;

fn rotor_turn(lobes: f64) -> Vec<[f32; 4]> {
    (0..=TURN)
        .map(|i| {
            let a = 2.0 * PI * i as f64 / TURN as f64;
            let uneven = 1.0 + 0.10 * a.sin() + 0.05 * (2.0 * a + 1.0).sin();
            let lobe = |k: f64| (uneven * (a * lobes * (k + 1.0) + k).sin()) as f32;
            [lobe(0.0), lobe(1.0), lobe(2.0), (30.0 * a).sin() as f32]
        })
        .collect()
}

struct Wheel {
    comp: Compressor,
    voice: RotorVoice,
    /// teeth of the wheel on the crank side
    teeth: f64,
    hiss: SweepBand,
    hiss_f: Ramp,
    hiss_in: Ramp,
    hiss_case: Ramp,
    mesh: Ramp,
    target: f64,
    rng: Rng,
}

impl Blower {
    /// `boost` in Pa at the redline.
    pub fn new(c: &Cfg, est: &EngineEstimate, boost: f64, roots: bool, sr: f64) -> Blower {
        let ratio = if c.blower_ratio > 0.0 { c.blower_ratio } else { 9.0 };
        let kind = if roots {
            // a blower under carburettors is a GMC-type: three nearly straight
            // lobes, every pocket opens at once.  Later ones have four lobes
            // twisted 160 deg, so the opening is spread and mostly cancels.
            let old = c.injection == "carb" || c.injection == "mech";
            let lobes = if old { 3.0 } else { 4.0 };
            Kind::Roots(Roots {
                flow: if old { [0.10, 0.045, 0.02] } else { [0.04, 0.012, 0.004] },
                outlet: if old { [0.06, 0.025, 0.010] } else { [0.02, 0.007, 0.003] },
                lobes,
                turn: rotor_turn(lobes),
                mono: [Ramp::default(); 4],
                casing: [Ramp::default(); 4],
                target: 1.0,
                bypass: Glide::new(1.0, 0.07, sr / SLOW as f64),
                // the lid: ~7 mm of ribbed aluminium, 19 kg/m^2, mass law less
                // 5 dB for a panel that can ring; 0.06 m^2 per 4 litres
                lid: (0.06 * est.swept / 4e-3 / (4.0 * PI)).sqrt(),
            })
        } else {
            // wheel sized to give the boost at the redline on the known gear
            let w = ratio * est.redline * PI / 30.0;
            let air = est.air(est.redline, P_ATM + boost, est.t_charge(P_ATM + boost, 0.0));
            let (mut lo, mut hi) = (0.02, 0.6);
            let any = Compressor::new(0.2, 1.0);
            for _ in 0..50 {
                let d: f64 = 0.5 * (lo + hi);
                let tip = 0.5 * d * w;
                let psi = any.head(air / (RHO0 * d * d * tip), tip / C0).0;
                if (1.0 + psi * tip * tip / (CP_AIR * T_AMB)).max(0.1).powf(3.5) < 1.0 + boost / P_ATM {
                    lo = d
                } else {
                    hi = d
                }
            }
            let comp = Compressor::new(hi, 1.0);
            let mut rng = Rng::new(0xb10);
            Kind::Wheel(Wheel {
                voice: RotorVoice::new(comp.d2, comp.blades, &mut rng, sr),
                comp,
                // an 11-13 tooth pinion is the smallest that will not undercut;
                // the step-up is made in two stages, so the first wheel has
                // about pinion x sqrt(ratio) teeth
                teeth: (17.0 * ratio.sqrt()).round(),
                hiss: SweepBand::default(),
                hiss_f: Ramp::default(),
                hiss_in: Ramp::default(),
                hiss_case: Ramp::default(),
                mesh: Ramp::default(),
                target: 1.0,
                rng,
            })
        };
        Blower { kind, est: est.clone(), ratio, boost, pr: Glide::new(1.0, 0.03, sr), turns: 0.0, beat: 0, sr }
    }

    /// `need` 0..1 scales the blower's part (a twincharged engine lets go of
    /// it once the turbo works).
    pub fn step(&mut self, bus: &mut Bus, need: f64) -> BlowerSound {
        let w = sane(bus.omega, 0.0, 3000.0, 0.0);
        let rpm = w * 30.0 / PI;
        let air = sane(bus.gas.air, 0.0, 5.0, 0.0);
        let turn = w / (2.0 * PI) / self.sr;
        let p_after = sane(bus.gas.p_plenum, 2e3, 1e6, P_ATM);
        self.beat = (self.beat + 1) % SLOW;
        let mut out = BlowerSound::default();
        match &mut self.kind {
            Kind::Roots(r) => {
                if self.beat == 0 {
                    // leakage past the lobes costs a slow rotor most of its flow
                    let x = rpm / self.est.redline;
                    let limit = self.est.p_allowed(rpm) - P_ATM;
                    let gain = self.boost.min(limit).max(0.0) * (1.0 - 0.5 * pow(0.5, x / 0.125)) * smooth(0.0, 0.08, x);
                    // vacuum between plate and rotors holds the bypass open
                    let before = p_after / (self.pr.y * P_ATM);
                    let open = r.bypass.to(smooth(0.90, 0.70, before));
                    r.target = 1.0 + gain / P_ATM * (1.0 - open) * need;
                    let pr = self.pr.y;

                    let hz = self.ratio * w / (2.0 * PI);
                    // air the rotors move: the engine's plus what the bypass returns
                    let idle_by = 0.5 * self.est.air(rpm, 0.5 * P_ATM, T_AMB);
                    let moved = need * (air + open * idle_by) + (1.0 - need) * idle_by;
                    let dp = (pr - 1.0) * P_ATM * before.min(1.0);
                    for k in 0..3 {
                        let f = hz * (k + 1) as f64;
                        let seen = rendered(f, self.sr);
                        // back-flow grows with the pressure it has to fill up to
                        let q = moved * r.flow[k] * (0.3 + 1.2 * (pr - 1.0));
                        r.mono[k].aim(q * 2.0 * PI * f / (4.0 * PI) * seen);
                        // mass law, 20 lg(f m) - 47 dB, less 5; the charge cooler
                        // in the lid takes 6
                        let through = (398.0 / (f.max(80.0) * 19.0)).min(1.0) * 0.5;
                        // below its first mode (ribbed, ~350 Hz) the lid is a
                        // spring, and 0.2 m of radius is a small source up to
                        // ka = 1 (275 Hz)
                        let (stiff, ka) = ((f / 350.0).powi(2), f / 275.0);
                        let through = through * stiff / (1.0 + stiff) * ka / (1.0 + ka * ka).sqrt();
                        r.casing[k].aim(dp * r.outlet[k] * through * r.lid * seen);
                    }
                    let kw = air * CP_AIR * T_AMB * (pow(pr, 0.2857) - 1.0) / 0.62 * 1e-3 + 0.4 * x;
                    // timing gears: ~30 teeth on the rotor shaft
                    let gear = 30.0 * hz / r.lobes;
                    r.casing[3].aim(gear_mesh_pa(kw) * std::f64::consts::SQRT_2 * rendered(gear, self.sr));
                }
                self.pr.to(r.target);
                self.turns = wrap(self.turns + turn * self.ratio / r.lobes, 1.0);
                let at = self.turns * TURN as f64;
                let i = (at as usize).min(TURN - 1);
                let (a, b, x) = (&r.turn[i], &r.turn[i + 1], (at - i as f64) as f32);
                for k in 0..4 {
                    let v = a[k] + x * (b[k] - a[k]);
                    out.mono += r.mono[k].go() * v;
                    out.casing += r.casing[k].go() * v;
                }
            }
            Kind::Wheel(c) => {
                let ws = w * self.ratio;
                let n = white3(&mut c.rng);
                if self.beat == 0 {
                    let r2 = 0.5 * c.comp.d2;
                    let tip = ws * r2;
                    let ur = tip.max(25.0);
                    let ma = tip / C0;
                    // it draws what the engine draws, through carburettor and plate
                    let before = (p_after / self.pr.y).clamp(5e3, 1.2 * P_ATM);
                    let rho = before / (R_AIR * T_AMB);
                    let scale = rho * 4.0 * r2 * r2 * ur;
                    let phi = (air / scale).max(c.comp.phi_surge(ma) * 0.9);
                    let psi = c.comp.head(phi, ma).0.max(0.0);
                    let limit = self.est.p_allowed(rpm) / P_ATM;
                    let pr = pow(1.0 + psi * tip * tip / (CP_AIR * T_AMB), 3.5);
                    c.target = (1.0 + (pr - 1.0) * need).min(limit.max(1.0));

                    let kw = air * c.comp.work(phi, ma) * tip * tip * 1e-3;
                    let cx = phi * ur / 0.30;
                    let mrel = ((0.72 * tip).powi(2) + cx * cx).sqrt() / C0;
                    c.voice.look(ws, tip, kw, mrel, n[0]);
                    let (a, b) = RotorVoice::broadband(tip, kw);
                    let f = (0.5 * c.voice.blade_hz(ws)).clamp(800.0, 7000.0) / self.sr;
                    let per = 1.0 / SweepBand::noise_gain(f as f32, 0.7) as f64;
                    c.hiss_f.aim(f);
                    c.hiss_in.aim(a.sqrt() * per);
                    c.hiss_case.aim(b.sqrt() * per);
                    let mesh = rendered(c.teeth * w / (2.0 * PI), self.sr);
                    c.mesh.aim(gear_mesh_pa(kw) * std::f64::consts::SQRT_2 * mesh);
                }
                self.pr.to(c.target);
                let s = c.voice.run(ws);
                let hiss = c.hiss.run(n[1], c.hiss_f.go(), 0.7);
                self.turns = wrap(self.turns + turn, 1.0);
                let mesh = sin_cos(2.0 * PI * c.teeth * self.turns).0 as f32;
                out.wheel = s.inlet + hiss * c.hiss_in.go();
                out.casing = s.casing + hiss * c.hiss_case.go() + c.mesh.go() * mesh;
                bus.boost.shaft[0] = ws as f32;
            }
        }
        bus.boost.blower_pr = self.pr.y.max(1.0) as f32;
        out
    }

    pub fn pr(&self) -> f64 {
        self.pr.y.max(1.0)
    }
}
