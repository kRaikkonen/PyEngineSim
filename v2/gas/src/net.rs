//! A network of lines and nodes, stepped together: every line holds at least
//! two samples of delay, so the nodes of one sample are independent of each
//! other and of the order they are visited in.

use crate::line::{Line, LineSpec};
use crate::thermo::{exp_fast, pow_fast};
use crate::nodes::{Gate, Junction, Loss, Mouth, Waves};
use v2_base::T_AMB;

/// Where a line's gas comes from, for its temperature.
#[derive(Clone, Debug)]
pub enum Feed {
    /// the outlets of other lines, mixed by flow
    Lines(Vec<usize>),
    /// a temperature given from outside (exhaust port, plenum), by index
    Given(usize),
}

struct Heat {
    feed: Feed,
    /// transfer units, gas to wall, at rated flow
    ntu: f64,
    rated: f64,
    /// temperature of the wall (K)
    skin: f64,
    /// temperature factor at the entry (a turbine's work)
    drop: f64,
    out: f64,
}

pub struct Net {
    pub lines: Vec<Line>,
    heat: Vec<Heat>,
    pub waves: Waves,
    pub junctions: Vec<Junction>,
    pub losses: Vec<Loss>,
    pub gates: Vec<Gate>,
    pub mouths: Vec<Mouth>,
    /// d(m)/dt of each mouth, this sample (kg/s^2)
    pub mouth_out: Vec<f64>,
    pub given: Vec<f64>,
    /// compliances that follow a line's temperature: junction, volume, line
    caps: Vec<(usize, f64, usize)>,
    /// same for branches, isothermal (packing) or adiabatic (resonator)
    branches: Vec<(usize, f64, usize)>,
    sr: f64,
    /// thermal lag of the walls (s)
    lag: f64,
}

/// Stanton number, gas to wall.  Dittus-Boelter at Re 3e4-2e5 gives
/// 0.0026-0.0038; bends, joints and pulsation add a quarter to a half.
/// 0.0035-0.006.
const STANTON: f64 = 0.0045;

/// Rise of the wall over the outside air, re the gas's, at rated flow.  Bare
/// steel headers run at 800-900 K behind 1100-1200 K gas; the rest of a road
/// system sits under shields.  0.65-0.8.
const SKIN: f64 = 0.75;

pub fn c2(t: f64) -> f64 {
    crate::thermo::gamma(t) * crate::thermo::R_GAS * t
}

/// Ends of a line.
pub fn a(l: usize) -> usize {
    2 * l
}
pub fn b(l: usize) -> usize {
    2 * l + 1
}

impl Net {
    pub fn new(given: usize, t0: f64, lag: f64, sr: f64) -> Net {
        Net {
            lines: Vec::new(),
            heat: Vec::new(),
            waves: Waves { inc: Vec::new(), out: Vec::new(), y: Vec::new(), z: Vec::new() },
            junctions: Vec::new(),
            losses: Vec::new(),
            gates: Vec::new(),
            mouths: Vec::new(),
            mouth_out: Vec::new(),
            given: vec![t0; given],
            caps: Vec::new(),
            branches: Vec::new(),
            sr,
            lag,
        }
    }

    pub fn line(&mut self, spec: &LineSpec, feed: Feed, rated: f64) -> usize {
        let l = Line::new(spec, self.sr);
        let d = 2.0 * (spec.area / std::f64::consts::PI).sqrt();
        self.heat.push(Heat { feed, ntu: 4.0 * STANTON * spec.length / d, rated, skin: spec.t0, drop: 1.0, out: spec.t0 });
        self.waves.inc.extend([0.0; 2]);
        self.waves.out.extend([0.0; 2]);
        self.waves.y.extend([l.y.v; 2]);
        self.waves.z.extend([1.0 / l.y.v; 2]);
        self.lines.push(l);
        self.lines.len() - 1
    }
    pub fn turbine_drop(&mut self, line: usize, ratio: f64) {
        self.heat[line].drop = ratio;
    }
    pub fn outlet_t(&self, line: usize) -> f64 {
        self.heat[line].out
    }

    /// A junction with a volume (m^3) that breathes at `line`'s temperature.
    pub fn junction(&mut self, ends: Vec<usize>, volume: f64, line: usize) -> usize {
        let j = Junction::new(ends, volume / c2(self.lines[line].t), self.sr);
        self.junctions.push(j);
        self.caps.push((self.junctions.len() - 1, volume, line));
        self.junctions.len() - 1
    }
    /// Make the junction's branch volume follow `line`'s temperature; the
    /// volume given is already multiplied by gamma if it is isothermal.
    pub fn branch(&mut self, j: usize, br: crate::nodes::Branch, volume: f64, line: usize) {
        self.junctions[j].branch = Some(br);
        self.branches.push((j, volume, line));
    }
    pub fn mouth(&mut self, m: Mouth) -> usize {
        self.mouths.push(m);
        self.mouth_out.push(0.0);
        self.mouths.len() - 1
    }

    /// Pressure at a line end after `scatter` (gauge).
    #[inline(always)]
    pub fn p(&self, end: usize) -> f64 {
        self.waves.inc[end] + self.waves.out[end]
    }

    #[inline(always)]
    pub fn arrive(&mut self) {
        for (i, l) in self.lines.iter_mut().enumerate() {
            let (at_a, at_b) = l.arrive();
            self.waves.inc[2 * i] = at_a;
            self.waves.inc[2 * i + 1] = at_b;
            self.waves.y[2 * i] = l.y.v;
            self.waves.y[2 * i + 1] = l.y.v;
            // One Newton step from the last sample's inverse: the admittance
            // glides by parts in 1e5, so this is exact to parts in 1e10.
            let z = self.waves.z[2 * i];
            let z = z * (2.0 - l.y.v * z);
            self.waves.z[2 * i] = z;
            self.waves.z[2 * i + 1] = z;
        }
    }

    #[inline(always)]
    pub fn scatter(&mut self) {
        let w = &mut self.waves;
        for n in &mut self.junctions {
            n.scatter(w);
        }
        for n in &mut self.losses {
            n.scatter(w);
        }
        for n in &mut self.gates {
            n.scatter(w);
        }
        for (n, o) in self.mouths.iter_mut().zip(&mut self.mouth_out) {
            *o = n.scatter(w);
        }
    }

    #[inline(always)]
    pub fn depart(&mut self) {
        for (i, l) in self.lines.iter_mut().enumerate() {
            l.depart(self.waves.out[2 * i], self.waves.out[2 * i + 1]);
        }
    }

    /// Control rate: temperatures down the pipe, then everything that
    /// depends on temperature or mean flow.  `n` samples per period.
    pub fn control(&mut self, n: f64) {
        // the gas in a line is replaced within 0.1 s; its wall takes seconds
        let k = 1.0 - (-n / self.sr / 0.1).exp();
        let ks = 1.0 - (-n / self.sr / self.lag).exp();
        for i in 0..self.lines.len() {
            let t_in = match &self.heat[i].feed {
                Feed::Given(g) => self.given[*g],
                Feed::Lines(v) => {
                    // the small floor keeps the mix defined at standstill
                    let (mut s, mut f) = (0.0, 0.0);
                    for l in v {
                        let m = self.lines[*l].mean_flow().max(0.0) + 1e-6;
                        s += m * self.heat[*l].out;
                        f += m;
                    }
                    s / f
                }
            } * self.heat[i].drop;
            let m = self.lines[i].mean_flow().abs() / self.heat[i].rated;
            // turbulent transfer falls slower than the flow does: St ~ Re^-0.2
            let h = &mut self.heat[i];
            let t_out = h.skin + (t_in - h.skin) * exp_fast(-h.ntu * pow_fast(m.max(1e-3), -0.2));
            let mean = (0.5 * (t_in + t_out)).clamp(240.0, 1600.0);
            // Lines are listed in the order the gas passes them, so a change
            // of temperature runs through the whole system in one pass.
            h.out = t_out;
            // Glowing or not, a wall under a car gives off as much as it takes
            // in at about two thirds of the gas's excess, less with little flow.
            let steady = T_AMB + (mean - T_AMB) * SKIN * m.min(1.0).sqrt();
            h.skin += ks * (steady - h.skin);
            let l = &mut self.lines[i];
            l.t += k * (mean - l.t);
            l.control(n);
        }
        for (j, v, l) in &self.caps {
            self.junctions[*j].cap.aim(v / c2(self.lines[*l].t), n);
        }
        for (j, v, l) in &self.branches {
            if let Some(b) = &mut self.junctions[*j].branch {
                b.c.aim(v / c2(self.lines[*l].t), n);
            }
        }
        let lines = &self.lines;
        for j in &mut self.junctions {
            j.control(|e| (lines[e / 2].rho(), lines[e / 2].area), n);
        }
        for s in &mut self.losses {
            // the denser side decides nothing much: use the upstream line
            let l = if s.m >= 0.0 { s.a } else { s.b } / 2;
            let rho = self.lines[l].rho();
            s.control(rho, self.sr, n);
        }
        for g in &mut self.gates {
            if let Some(e) = g.a {
                g.t[0] = self.lines[e / 2].t;
                g.slow = 1.0 / c2(g.t[0]).sqrt();
            }
            g.t[1] = self.lines[g.b / 2].t;
        }
        for m in &mut self.mouths {
            let rho = self.lines[m.end / 2].rho();
            m.control(rho, n);
        }
    }
}
