//! The car as a layout: which cylinder feeds what, and where things sit.
//!
//! Every module that needs to know "where is it" or "who shares a pipe with
//! whom" reads it here, so they agree.  Dimensions that belong to one module
//! only (cam profiles, silencer chambers, casting modes, turbo maps ...) are
//! derived from `Cfg` inside that module.
//!
//! Car axes, metres: x right, y forward, z up; the origin is on the ground
//! under the middle of the car.

use crate::cfg::Cfg;

pub type P3 = [f64; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Piston,
    Radial,
    /// Each cfg "cylinder" is one chamber EVENT per 720 deg of shaft.
    Rotary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Car,
    /// single-seater, open cockpit
    Formula,
    Truck,
    Aircraft,
}

#[derive(Clone, Debug)]
pub struct Tip {
    pub pos: P3,
    /// inner radius of the mouth (m)
    pub radius: f64,
    /// collectors that reach this mouth (indices into Rig::collectors)
    pub collectors: Vec<usize>,
    /// unit vector the mouth points along
    pub dir: P3,
}

#[derive(Clone, Debug)]
pub struct Rig {
    pub kind: Kind,
    pub body: Body,
    pub diesel: bool,
    pub n: usize,
    /// crank angle of each cylinder's firing TDC (0..720)
    pub fire_deg: Vec<f64>,
    pub bank_angle_deg: Vec<f64>,
    /// 0 = first bank (angle <= 0 with a second bank present), 1 = second
    pub bank: Vec<usize>,
    pub banks: usize,
    /// position along the crankshaft from the engine's middle (m, + forward)
    pub axial: Vec<f64>,
    /// swept volume per event (m^3); a rotary's is the real chamber, 654 cc
    pub swept: Vec<f64>,
    /// physical exhaust port each cylinder empties into.  = its own index for
    /// a piston engine; a rotor's events share its housing's port.
    pub port: Vec<usize>,
    pub ports: usize,
    /// collector (first merge) each PORT belongs to
    pub collectors: Vec<Vec<usize>>,
    /// one short stub per port, no collector at all (aero engine stacks)
    pub stubs: bool,
    pub tips: Vec<Tip>,
    pub engine_pos: P3,
    pub intake_mouth: P3,
    /// middle of the under-car exhaust run (the pipe shell radiates from here)
    pub exhaust_mid: P3,
    pub gearbox_pos: P3,
    /// where a blow-off valve or an external wastegate vents
    pub vent_pos: P3,
    pub driver_ear: P3,
    /// estimated dry mass of the engine (kg)
    pub engine_mass: f64,
}

impl Rig {
    pub fn new(c: &Cfg) -> Rig {
        let n = c.n();
        let kind = if c.is_rotary {
            Kind::Rotary
        } else if c.is_radial {
            Kind::Radial
        } else {
            Kind::Piston
        };
        let body = if c.gearbox_type == "aircraft" {
            Body::Aircraft
        } else if c.open_cockpit {
            Body::Formula
        } else if c.vehicle_mass > 5000.0 {
            Body::Truck
        } else {
            Body::Car
        };
        let mut bank_angle_deg: Vec<f64> = c.cylinders.iter().map(|k| k.bank_angle_deg).collect();
        // In a flat four the pistons that reach TDC together face each other
        // across the crank (that is what makes it a boxer).  A cfg that puts
        // two of them on one side numbered them bank by bank: swap one pair.
        if n == 4 && kind == Kind::Piston && bank_angle_deg.iter().all(|a| (a.abs() - 90.0).abs() < 1.0) {
            let turn = |k: usize| c.cylinders[k].cycle_offset_deg.rem_euclid(360.0);
            if (turn(0) - turn(1)).abs() < 1.0 && bank_angle_deg[0] == bank_angle_deg[1] {
                bank_angle_deg.swap(1, 2);
            }
        }
        let has_two = kind == Kind::Piston
            && bank_angle_deg.iter().any(|a| *a > 10.0)
            && bank_angle_deg.iter().any(|a| *a < -10.0);
        let bank: Vec<usize> = bank_angle_deg
            .iter()
            .map(|a| (has_two && *a > 0.0) as usize)
            .collect();
        let banks = if has_two { 2 } else { 1 };
        let fire_deg: Vec<f64> = c.cylinders.iter().map(|k| k.cycle_offset_deg).collect();

        // along the crank: bore pitch ~1.12 bores; a narrow-V staggers its bores
        let mut axial = vec![0.0; n];
        let bore = c.cylinders[0].bore;
        match kind {
            Kind::Radial => {
                for k in 0..n {
                    axial[k] = if n > 9 { (k % 2) as f64 - 0.5 } else { 0.0 } * 1.1 * bore;
                }
            }
            _ => {
                for b in 0..banks {
                    let idx: Vec<usize> = (0..n).filter(|k| bank[*k] == b).collect();
                    // a bank that is itself a narrow V (VR, W)
                    let staggered = idx.iter().any(|k| {
                        (bank_angle_deg[*k] - bank_angle_deg[idx[0]]).abs() > 1.0
                    });
                    let pitch = bore * if staggered { 0.78 } else { 1.12 };
                    let mut slot: Vec<usize> = idx.clone();
                    if staggered {
                        // the cfg may list a narrow V row by row: interleave the rows
                        let mut rows: Vec<Vec<usize>> = Vec::new();
                        for k in &idx {
                            match rows
                                .iter_mut()
                                .find(|r| (bank_angle_deg[r[0]] - bank_angle_deg[*k]).abs() < 1.0)
                            {
                                Some(r) => r.push(*k),
                                None => rows.push(vec![*k]),
                            }
                        }
                        slot.clear();
                        let longest = rows.iter().map(|r| r.len()).max().unwrap_or(0);
                        for i in 0..longest {
                            for r in &rows {
                                if i < r.len() {
                                    slot.push(r[i]);
                                }
                            }
                        }
                    }
                    let m = (slot.len() as f64 - 1.0) * 0.5;
                    for (i, k) in slot.iter().enumerate() {
                        axial[*k] = (m - i as f64) * pitch;
                    }
                }
            }
        }

        let swept: Vec<f64> = c
            .cylinders
            .iter()
            .map(|k| match kind {
                Kind::Rotary => 654.0e-6,
                _ => std::f64::consts::FRAC_PI_4 * k.bore * k.bore * k.stroke,
            })
            .collect();

        // ports: a rotor fires once per shaft turn, always into the same port
        let mut port = vec![0usize; n];
        let mut ports = 0;
        if kind == Kind::Rotary {
            let mut seen: Vec<f64> = Vec::new();
            for k in 0..n {
                let a = fire_deg[k].rem_euclid(360.0);
                let i = seen.iter().position(|s| (s - a).abs() < 1.0).unwrap_or_else(|| {
                    seen.push(a);
                    seen.len() - 1
                });
                port[k] = i;
            }
            ports = seen.len();
        } else {
            for (k, p) in port.iter_mut().enumerate() {
                *p = k;
                ports += 1;
            }
        }

        let stubs = body == Body::Aircraft && kind == Kind::Piston;
        let mut collectors: Vec<Vec<usize>> = Vec::new();
        if stubs {
            collectors = (0..ports).map(|p| vec![p]).collect();
        } else if banks == 2 && c.exhaust_grouping == "firing" {
            // a cross-bank manifold: every other firing shares a collector
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|a, b| fire_deg[*a].total_cmp(&fire_deg[*b]));
            collectors = vec![Vec::new(), Vec::new()];
            for (i, k) in order.iter().enumerate() {
                collectors[i % 2].push(*k);
            }
        } else if banks == 2 {
            collectors = vec![Vec::new(), Vec::new()];
            for k in 0..n {
                collectors[bank[k]].push(k);
            }
        } else if kind == Kind::Radial {
            collectors = vec![Vec::new(), Vec::new()];
            for k in 0..n {
                collectors[(bank_angle_deg[k].rem_euclid(360.0) > 180.0) as usize].push(k);
            }
        } else if kind == Kind::Piston
            && n == 6
            && c.is_turbo()
            && (c.turbo_layout == "twin" || matches!(c.induction_subtype.as_str(), "twin" | "sequential"))
        {
            // a twin-turbo straight six: front three, rear three
            collectors = vec![(0..3).collect(), (3..6).collect()];
        } else {
            collectors.push((0..ports).collect());
        }

        let engine_pos: P3 = match (body, c.engine_layout.as_str()) {
            (Body::Aircraft, _) => [0.0, 1.0, 1.9],
            (Body::Truck, _) => [0.0, 2.0, 1.1],
            (_, "mid") => [0.0, -0.75, 0.45],
            (_, "rear") => [0.0, -1.65, 0.45],
            _ => [0.0, 1.35, 0.55],
        };
        let r = c.exhaust_radius_m * c.tip_scale;
        let side = |x: f64, y: f64, z: f64, dir: P3, collectors: Vec<usize>| Tip {
            pos: [x, y, z],
            radius: r,
            collectors,
            dir,
        };
        let back: P3 = [0.0, -1.0, 0.0];
        let all: Vec<usize> = (0..collectors.len()).collect();
        let dual = collectors.len() == 2 && c.exhaust_channels >= 2.0;
        let tips: Vec<Tip> = match body {
            Body::Aircraft if stubs => (0..ports)
                .map(|p| {
                    let s = if bank[p] == 0 { -1.0 } else { 1.0 };
                    side(s * 0.45, engine_pos[1] + axial[p], 2.05, [s * 0.6, -0.8, 0.0], vec![p])
                })
                .collect(),
            Body::Aircraft => vec![
                side(-0.45, engine_pos[1] - 0.6, 1.5, back, vec![0]),
                side(0.45, engine_pos[1] - 0.6, 1.5, back, vec![1]),
            ],
            // an F1 car's pipes end over the gearbox; the hybrid's is one, central
            Body::Formula if c.is_turbo() || !dual => {
                vec![side(0.0, -1.9, 0.75, back, all.clone())]
            }
            Body::Formula => {
                let up: P3 = [0.0, -0.9, 0.436];
                vec![side(-0.28, -1.35, 0.75, up, vec![0]), side(0.28, -1.35, 0.75, up, vec![1])]
            }
            // vertical stacks behind the cab
            Body::Truck => {
                let up: P3 = [0.0, 0.0, 1.0];
                vec![side(-1.1, 0.4, 3.4, up, all.clone()), side(1.1, 0.4, 3.4, up, all.clone())]
            }
            // both banks into one pipe under the car, and out on both sides
            Body::Car if dual && c.bank_joint == "y" => vec![
                side(-0.5, -2.2, 0.33, back, all.clone()),
                side(0.5, -2.2, 0.33, back, all.clone()),
            ],
            // both banks into one silencer, and out of the middle of it: several
            // pipes side by side there are one mouth to a listener
            Body::Car if dual && c.bank_joint == "box" => vec![side(0.0, -2.2, 0.42, back, all.clone())],
            Body::Car if dual => vec![
                side(-0.5, -2.2, 0.33, back, vec![0]),
                side(0.5, -2.2, 0.33, back, vec![1]),
            ],
            Body::Car => vec![side(0.5, -2.2, 0.33, back, all.clone())],
        };
        // the player's own pipes end where he drew them
        let design = c.exhaust_design.as_ref().filter(|_| !stubs);
        let tips = match design {
            None => tips,
            Some(d) => {
                // two pipes of a two-bank engine: each bank its own, the pipe
                // that starts further left for the left one
                let own = d.paths.len() == 2 && collectors.len() == 2 && !d.one;
                d.mouths()
                    .into_iter()
                    .enumerate()
                    .map(|(k, (pos, dir, radius))| Tip { pos, radius, collectors: if own { vec![d.banks()[k]] } else { all.clone() }, dir })
                    .collect()
            }
        };
        let intake_mouth: P3 = match (body, c.engine_layout.as_str()) {
            (Body::Aircraft, _) => [0.0, 0.8, 1.3],
            (Body::Formula, _) => [0.0, -0.05, 0.98],
            (Body::Truck, _) => [-1.0, 1.4, 2.4],
            (_, "mid") => [0.75, -0.55, 0.8],
            (_, "rear") => [0.0, -1.7, 0.95],
            _ => [0.45, 1.95, 0.6],
        };
        let tip_mid = tips.iter().fold([0.0; 3], |a, t| {
            let k = 1.0 / tips.len() as f64;
            [a[0] + t.pos[0] * k, a[1] + t.pos[1] * k, a[2] + t.pos[2] * k]
        });
        let exhaust_mid = [
            tip_mid[0],
            0.5 * (tip_mid[1] + engine_pos[1]),
            if body == Body::Car { 0.22 } else { 0.5 * (tip_mid[2] + engine_pos[2]) },
        ];
        // half way along, and nearer to a silencer if there is one
        let exhaust_mid = design.map_or(exhaust_mid, |d| {
            let at = d.boxes.last().map_or(0.5, |b| 0.5 * (0.5 + b.at));
            let p: Vec<P3> = d.paths.iter().map(|p| p.point(at * p.length())).collect();
            std::array::from_fn(|i| p.iter().map(|p| p[i]).sum::<f64>() / p.len() as f64)
        });
        let litres = swept.iter().sum::<f64>() * 1e3 / if kind == Kind::Rotary { 2.0 } else { 1.0 };
        let race = c.straight_cut && !c.has_cat;
        let density = match c.block_material.as_str() {
            "cast_iron" => 1.45,
            "cgi" => 1.25,
            "magnesium" => 0.85,
            _ => 1.0,
        };
        let engine_mass = match body {
            Body::Formula => 95.0 + 5.0 * n as f64 * 0.2,
            Body::Truck => 80.0 * litres,
            Body::Aircraft => 27.0 * litres,
            Body::Car => {
                (62.0 + 9.0 * n as f64 + 11.0 * litres) * density * if race { 0.85 } else { 1.0 }
            }
        };
        Rig {
            kind,
            body,
            diesel: c.is_diesel(),
            n,
            fire_deg,
            bank_angle_deg,
            bank,
            banks,
            axial,
            swept,
            port,
            ports,
            collectors,
            stubs,
            tips,
            engine_pos,
            intake_mouth,
            exhaust_mid,
            gearbox_pos: match (body, c.engine_layout.as_str()) {
                (Body::Truck, _) => [0.0, 0.9, 0.9],
                (Body::Aircraft, _) => [0.0, 2.0, 1.9],
                // in front of the engine, between the seats (Countach and after)
                (_, "mid") if c.gearbox_place == "ahead" => [0.0, -0.1, 0.35],
                (_, "mid") => [0.0, -1.5, 0.35],
                (_, "rear") => [0.0, -1.0, 0.35],
                _ => [0.0, 0.55, 0.4],
            },
            vent_pos: [0.35, engine_pos[1] + 0.2, engine_pos[2]],
            driver_ear: match body {
                Body::Formula => [0.0, 0.35, 0.95],
                Body::Truck => [-0.5, 1.7, 2.3],
                Body::Aircraft => [0.0, -1.2, 2.3],
                Body::Car => [-0.36, -0.15, 1.12],
            },
            engine_mass,
        }
    }
    /// Collector a cylinder's gas goes to.
    pub fn collector_of(&self, cyl: usize) -> usize {
        let p = self.port[cyl];
        self.collectors.iter().position(|c| c.contains(&p)).unwrap_or(0)
    }
    /// Total air the engine displaces per 720 deg (m^3).
    pub fn swept_total(&self) -> f64 {
        self.swept.iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit;

    #[test]
    fn every_car_has_a_layout() {
        let fleet = testkit::fleet();
        for key in fleet.keys() {
            let c = Cfg::from_fleet(&fleet, key).unwrap();
            let r = Rig::new(&c);
            assert_eq!(r.n, c.n(), "{key}");
            let mut seen = vec![0; r.ports];
            for col in &r.collectors {
                assert!(!col.is_empty(), "{key}: empty collector");
                for p in col {
                    seen[*p] += 1;
                }
            }
            assert!(seen.iter().all(|s| *s == 1), "{key}: ports {seen:?}");
            let mut reach = vec![0; r.collectors.len()];
            for t in &r.tips {
                assert!(t.radius > 0.005 && t.radius < 0.12, "{key}: tip {}", t.radius);
                for c in &t.collectors {
                    reach[*c] += 1;
                }
            }
            assert!(reach.iter().all(|s| *s >= 1), "{key}: a collector goes nowhere");
            assert!(r.tips.len() <= crate::MAX_TIPS);
            assert!((40.0..2200.0).contains(&r.engine_mass), "{key}: {} kg", r.engine_mass);
            if !r.stubs {
                assert!(r.collectors.len() <= 4);
            }
            for b in 0..r.banks {
                let mut ax: Vec<f64> = (0..r.n).filter(|k| r.bank[*k] == b).map(|k| r.axial[k]).collect();
                ax.sort_by(f64::total_cmp);
                assert!((ax.iter().sum::<f64>()).abs() < 1e-9, "{key}: bank not centred");
            }
        }
    }

    #[test]
    fn banks_that_join_reach_both_mouths() {
        let mut c = Cfg::from_fleet(&testkit::fleet(), "r35").unwrap();
        c.bank_joint = "y".into();
        let r = Rig::new(&c);
        assert_eq!(r.tips.len(), 2);
        assert!(r.tips.iter().all(|t| t.collectors == vec![0, 1]));
        c.bank_joint = String::new();
        assert!(Rig::new(&c).tips.iter().all(|t| t.collectors.len() == 1));
    }

    #[test]
    fn a_rotor_has_one_port() {
        let fleet = testkit::fleet();
        let r = |k: &str| Rig::new(&Cfg::from_fleet(&fleet, k).unwrap());
        assert_eq!(r("rx7").ports, 2);
        assert_eq!(r("787b").ports, 4);
        assert_eq!(r("merlin").tips.len(), 12);
        assert_eq!(r("aven").collectors.len(), 2);
        // EJ20: 1 and 3 on one side, 2 and 4 on the other
        assert_eq!(r("gdb").collectors, vec![vec![0, 2], vec![1, 3]]);
        assert_eq!(r("gt3").collectors, vec![vec![0, 1, 2], vec![3, 4, 5]]);
    }
}
