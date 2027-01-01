//! Pipe and box sizes, worked out from the cfg the way an engineer would
//! size them: from the gas that has to go through.
//!
//! The cfg gives one pipe radius, one primary length and one total length.
//! Its radius is a PRIMARY's (19-28 mm on engines of 5-8 litres) on nearly
//! every car, so the main pipe is sized from the engine's rated flow, and the
//! total length is never less than the way from the engine to the mouth.

use v2_base::{Body, Cfg, Kind, Rig};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Header {
    /// all runners into one collector
    Single,
    /// runners pair up (or go in threes) into secondaries first
    Stepped,
    /// a cast log: runners enter one after another
    Log,
}

/// One silencer box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxKind {
    /// perforated tube through packing
    Packed,
    /// two chambers with connecting tubes
    Chambered,
}

#[derive(Clone, Copy, Debug)]
pub struct Silencer {
    pub kind: BoxKind,
    /// gas volume inside the shell (m^3)
    pub volume: f64,
    /// an open flap leads part of the gas past it (`silencer_volume`)
    pub past: bool,
}

#[derive(Clone, Debug)]
pub struct Sizes {
    /// air at rated power (kg/s, whole engine)
    pub rated: f64,
    /// section of a main pipe: per kg/s of flow, and at least
    pipe: [f64; 2],
    pub primary_area: f64,
    pub primary_radius: f64,
    /// length of each port's runner, valve to first merge (m)
    pub primary: Vec<f64>,
    /// collector each port really belongs to (a boxer's banks corrected)
    pub collectors: Vec<Vec<usize>>,
    pub header: Header,
    /// ports that merge first, per collector (one group unless stepped)
    pub groups: Vec<Vec<Vec<usize>>>,
    /// secondaries' length for a stepped header
    pub secondary: f64,
    /// main pipe of ONE collector, and of the joined system (areas)
    pub branch_area: f64,
    pub main_area: f64,
    /// collectors run into one pipe
    pub joined: bool,
    /// length after the headers to the mouth (m), pipes and boxes together
    pub run: f64,
    /// extra length of the second collector's pipe
    pub unequal_run: f64,
    pub cat: bool,
    pub gpf: bool,
    pub cat_channel_radius: f64,
    /// boxes along the pipe, first to last, per separate system
    pub boxes: Vec<Silencer>,
    /// connecting tubes inside a chambered box re the main pipe's area
    pub tube_ratio: f64,
    pub turbo: bool,
    pub screamer: bool,
    // intake
    pub runner: f64,
    pub runner_area: f64,
    pub plenum: f64,
    pub throttle_area: f64,
    pub itb: bool,
    pub airbox: f64,
    pub snorkel: f64,
    pub snorkel_area: f64,
    pub pod: bool,
    pub ram: bool,
    /// side-branch resonators on the ducts before and behind the airbox
    pub resonators: bool,
}

/// Exhaust gas speed a system is laid out for at rated power (m/s).  Text
/// books and stock systems: 90-130; the middle.
const MAIN_SPEED: f64 = 110.0;

impl Sizes {
    /// Section of a main pipe for this flow at rated power (m^2).
    pub fn size(&self, flow: f64) -> f64 {
        (flow * self.pipe[0]).max(self.pipe[1])
    }
    pub fn new(c: &Cfg, rig: &Rig) -> Sizes {
        let pi = std::f64::consts::PI;
        let turbo = c.is_turbo();
        let bore = if rig.kind == Kind::Rotary { 0.086 } else { c.cylinders[0].bore };
        let vd = rig.swept_total();
        let boost = c.boost_bar.max(0.0);

        // --- how much gas ---------------------------------------------------
        // boosted charge is denser by most of the pressure ratio
        let density = 1.18 * (1.0 + 0.75 * boost);
        let mut rated = density * vd * 0.5 * c.redline_rpm / 60.0 * 0.95;
        if c.power_limit_kw > 0.0 {
            // ~1 kg/s of air per MW of petrol engine
            rated = rated.min(c.power_limit_kw * 1.05e-3);
        }
        let n_col = rig.collectors.len().max(1) as f64;

        // --- primaries ------------------------------------------------------
        // A primary is 0.40-0.54 of the bore (area 1.0-1.2 x the exhaust
        // valves' throat); the cfg's number is used inside that range.  A
        // turbo manifold is made as small as the ports to keep the
        // pulses: 0.40 of the bore is the exhaust port's own exit.
        let r1 = c.exhaust_radius_m.clamp(0.20 * bore, if turbo { 0.20 } else { 0.27 } * bore);
        let primary_area = pi * r1 * r1;
        let race = c.straight_cut || c.cam_profile == "race" || c.redline_rpm >= 8500.0;
        let equality = if c.header_equal >= 0.0 {
            c.header_equal.min(1.0)
        } else if c.header_equality >= 0.0 {
            c.header_equality.min(1.0)
        } else if race {
            0.9
        } else if c.header() == "log" {
            0.0
        } else {
            0.35
        };
        let collectors = collectors(rig);
        let per = collectors.iter().map(|k| k.len()).max().unwrap_or(1);
        // what a cast / integrated manifold leaves of the nominal runner
        let in_head = c.in_head_manifold();
        let short = if in_head {
            0.25
        } else if c.hot_v {
            0.65
        } else {
            1.0
        };
        // A cast manifold on a road engine carries the turbo at arm's length
        // from the head: runners of 0.15-0.25 m, about two bores.  Longer ones
        // are tubular race headers (equality given), or a boxer's, whose cfg
        // says how unequal they are.
        let cast = turbo && !race && !in_head && equality < 0.5 && c.header_unequal_m == 0.0;
        let longest = if cast { 2.2 * bore } else { f64::MAX };
        let nominal = (c.exhaust_primary_m * short).min(longest).max(0.08);
        let header = match c.header() {
            "log" => Header::Log,
            "4-1" => Header::Single,
            "4-2-1" | "tri-y" => Header::Stepped,
            // "auto": equal race headers go n-1; a road car's four (or six)
            // cylinders pair up first.  A turbo manifold has no room for it.
            _ if !turbo && per % 2 == 0 && per >= 4 && equality < 0.8 && !rig.stubs => Header::Stepped,
            _ => Header::Single,
        };
        // stepped: partners fire as far apart as they can
        let groups: Vec<Vec<Vec<usize>>> = collectors
            .iter()
            .map(|col| {
                let mut order = col.clone();
                order.sort_by(|p, q| rig.fire_deg[port_cyl(rig, *p)].total_cmp(&rig.fire_deg[port_cyl(rig, *q)]));
                if header == Header::Stepped && order.len() >= 4 {
                    (0..2).map(|g| order.iter().skip(g).step_by(2).cloned().collect()).collect()
                } else {
                    vec![order]
                }
            })
            .collect();
        let mut primary = vec![nominal; rig.ports];
        if !rig.stubs {
            // A four's two pairs (1-4, 2-3) both straddle the middle of the
            // engine: that is where they merge, and all four are measured from
            // there.  (Only a pair's own two pipes have to be alike for the
            // half orders to go; the outer pair stays a little longer.)
            let four = !turbo && header == Header::Stepped && rig.banks == 1 && per == 4;
            let sets: Vec<&Vec<usize>> = if four { collectors.iter().collect() } else { groups.iter().flatten().collect() };
            for group in sets {
                // The outlet is in the middle of a turbo manifold, at the
                // rear of a header that leads under the car.  What the
                // packaging does not equalise, stays as distance along the
                // engine.
                let x: Vec<f64> = group.iter().map(|p| rig.axial[port_cyl(rig, *p)]).collect();
                let out = if turbo {
                    x.iter().sum::<f64>() / x.len() as f64 + 0.12 * bore
                } else if four {
                    x.iter().sum::<f64>() / x.len() as f64
                } else {
                    x.iter().cloned().fold(f64::MAX, f64::min)
                };
                let d: Vec<f64> = x.iter().map(|x| (x - out).abs()).collect();
                let mean = d.iter().sum::<f64>() / d.len() as f64;
                for (p, d) in group.iter().zip(&d) {
                    primary[*p] = nominal + (1.0 - equality) * (d - mean);
                }
            }
        }
        // Built to a tolerance, never equal to the millimetre.
        for (i, l) in primary.iter_mut().enumerate() {
            let t = ((i * 7 + 3) % 5) as f64 / 2.0 - 1.0;
            *l = (*l * (1.0 + 0.012 * t)).max(0.10);
        }
        if c.header_unequal_m > 0.0 && collectors.len() == 2 {
            for p in &collectors[1] {
                primary[*p] += c.header_unequal_m;
            }
        }
        // port in the head
        for l in primary.iter_mut() {
            *l += if in_head { 0.4 } else { 0.9 } * bore;
        }
        // One bank longer than the other: only where somebody measured it, as a
        // length (above) or as crank degrees, read at 85 % of redline (28 deg
        // = 0.43 m, against 0.45 m given for the same boxer).
        //
        // An engine without a figure gets none here.  Its banks still differ,
        // by what packaging leaves: runner by runner along the engine (above),
        // and 4 % of the front pipe, 2-4 cm (exhaust.rs).  Builders route both
        // sides alike, because more costs scavenging on one bank; those that
        // do not (a boxer with one turbo at the side) are known for it.  What
        // makes a cross-plane V8 uneven is its crank, not its headers.
        let unequal_run = if c.header_unequal_m == 0.0 && collectors.len() == 2 {
            640.0 * c.header_unequal_phys_deg.max(0.0) / (6.0 * 0.85 * c.redline_rpm)
        } else {
            0.0
        };

        // --- main pipe ------------------------------------------------------
        let hot = 850.0; // K, mid-system at full load
        let rho = 1.1 * v2_base::P_ATM / (287.0 * hot);
        let joined = !rig.stubs && rig.tips.iter().any(|t| t.collectors.len() > 1) && collectors.len() > 1;
        // cfg radius well above any primary of this bore: it IS the main pipe
        let given = if c.exhaust_radius_m > 0.31 * bore { pi * c.exhaust_radius_m * c.exhaust_radius_m } else { 0.0 };
        let least = given.max(1.15 * primary_area);
        let size = |flow: f64| (flow / (rho * MAIN_SPEED)).max(least);
        let branch_area = size(rated / n_col);
        let main_area = if joined { size(rated) } else { branch_area };

        // --- lengths --------------------------------------------------------
        let tip = rig.tips.iter().fold([0.0; 3], |a, t| {
            let k = 1.0 / rig.tips.len() as f64;
            [a[0] + k * t.pos[0], a[1] + k * t.pos[1], a[2] + k * t.pos[2]]
        });
        let e = rig.engine_pos;
        // down from the ports and along the car: not a straight line
        let way = (e[1] - tip[1]).abs() + 0.5 * (e[2] - tip[2]).abs();
        let total = if matches!(rig.body, Body::Car | Body::Truck) { c.exhaust_total_m.max(1.05 * way) } else { c.exhaust_total_m };
        let run = (total - nominal).max(0.12);

        // --- silencers ------------------------------------------------------
        let vd_real = if rig.kind == Kind::Rotary { 0.75 * vd } else { vd };
        let systems = if joined { 1.0 } else { n_col };
        let total_box = silencer_volume(c, rig, vd_real, turbo) / systems;
        let boxes = if total_box > 0.35 * vd_real / systems {
            let (front, main) = silencers(c, total_box > 1.6 * vd_real / systems);
            // A resonator under the floor and the main silencer at the back;
            // the front one is the small one: a quarter (estimate, 0.15-0.4).
            // A flap sits at the main one.
            let past = c.has_cat && flaps(c, rig);
            match front {
                Some(front) => vec![Silencer { kind: front, volume: 0.25 * total_box, past: false }, Silencer { kind: main, volume: 0.75 * total_box, past }],
                None => vec![Silencer { kind: main, volume: total_box, past }],
            }
        } else {
            Vec::new()
        };

        // --- intake ---------------------------------------------------------
        let valves = crate::cams::Valvetrain::new(c, rig).inl;
        // the port narrows a little under the valves
        let runner_area = 0.92 * valves.port_area;
        let itb = c.individual_throttle;
        let cold = 1.18; // kg/m^3
        // plate: 75 m/s mean at rated flow (a boosted one passes denser air)
        let mut throttle_area = rated / (density * 75.0);
        if itb {
            throttle_area = if c.throttle_bore_mm > 0.0 {
                pi / 4.0 * (c.throttle_bore_mm * 1e-3).powi(2)
            } else {
                1.05 * runner_area
            };
        }
        let pod = c.intake_filter == "pod";
        let ram = rig.body == Body::Formula || (itb && !c.has_cat);
        let litres = vd * 1e3;
        let airbox = 1e-3 * if ram { 3.0 * litres } else { (2.2 * litres).clamp(5.0, 25.0) };
        // the snorkel is the tuned, narrow part of a road intake; a race box
        // has a wide ram scoop
        let speed = if ram || pod { 30.0 } else { 50.0 };
        let snorkel_area = rated / (cold * speed);
        let snorkel = if pod {
            if c.pod_pipe_m > 0.0 { c.pod_pipe_m } else { 0.25 }
        } else if ram {
            0.45
        } else {
            0.40
        };
        let bpp = 25.4e-3 / c.cat_cells_cpsi.clamp(100.0, 1200.0).sqrt();
        Sizes {
            rated,
            pipe: [1.0 / (rho * MAIN_SPEED), least],
            primary_area,
            primary_radius: r1,
            primary,
            collectors,
            header,
            groups,
            secondary: 0.6 * nominal,
            branch_area,
            main_area,
            joined,
            run,
            unequal_run,
            cat: c.has_cat && !rig.stubs,
            gpf: c.has_gpf,
            // cell pitch less a 0.11 mm wall and the washcoat
            cat_channel_radius: 0.5 * (bpp - 0.16e-3),
            boxes,
            // the tubes, and the holes in the baffles beside them
            // (`exhaust_openness` opens the passages inside a box as well)
            tube_ratio: 0.8 + 0.4 * c.exhaust_openness.clamp(0.0, 1.0),
            turbo,
            screamer: turbo && c.wastegate == "external",
            runner: c.intake_runner_m + 0.9 * bore,
            runner_area,
            plenum: vd_real * if turbo { 0.8 } else { 1.1 },
            throttle_area,
            itb,
            airbox,
            snorkel,
            snorkel_area,
            pod,
            ram,
            // every homologated car with its box on (parts lists have a
            // "resonator chamber" for one Honda after the other); not an open
            // cone, a race engine or a car without a catalyst
            resonators: c.has_cat && !pod && !ram,
        }
    }
}

/// What is in the boxes: (front, main).  `silencer_layout` says it where a
/// source does: one word is the main silencer, two are front and main, and a
/// single box is written "none+packed".  Whatever it leaves open goes by rule:
/// a front box where there is `much` volume to house, always straight through,
/// and the main one after the old label `muffler_type`.
fn silencers(c: &Cfg, much: bool) -> (Option<BoxKind>, BoxKind) {
    let kind = |word: &str| match word.trim() {
        "packed" => Some(BoxKind::Packed),
        "chambered" => Some(BoxKind::Chambered),
        _ => None,
    };
    let (front, main) = match c.silencer_layout.split_once('+') {
        Some((front, main)) => (Some(kind(front)), main),
        None => (None, c.silencer_layout.as_str()),
    };
    let label = if c.muffler_type == "absorptive" { BoxKind::Packed } else { BoxKind::Chambered };
    (front.unwrap_or(much.then_some(BoxKind::Packed)), kind(main).unwrap_or(label))
}

/// Gas volume of all silencer boxes together (m^3).
///
/// A homologated car has to pass ISO 362 (50 km/h, full throttle, 7.5 m: 74 dB(A)
/// in Europe from 1995, 76 in Japan).  What that takes is a rule of thumb among
/// exhaust engineers: 10-12 x the displacement (eng-tips.com, weak); BMW gives
/// 35 l for the 4.0 l E92 M3, 8.8 x (training manual ST709).  Here: 10 x where
/// the cfg says "packed", down to 5 x for the openest car that still had to pass
/// (estimate, 4-8).  tools/v2_passby.py drives the test: at 8-11 x the exhaust
/// meets the limit by itself; at the 1.1-2.7 x that used to stand here it was
/// up to 20 dB over.
///
/// Behind a turbine 0.7 of that: it is a silencer too (6 x in all is a typical
/// figure, eng-tips.com, weak; estimate, 0.5-1).  And no more than a car has room
/// for: the M3's 35 l (estimate, 25-50).
///
/// A two-bank engine with a flap in each bank's pipe is heard past most of that
/// box: the open flap is a short cut to the tail pipe.  What is left working is
/// 1 x the displacement for the openest, 2.5 x more for a shut-up one (estimate,
/// 0.5-4).  One row has one box, and its flap only opens a second tail pipe
/// behind it.  A car that never had to pass anything: 2.5 x (1 - openness).  A
/// single-seater and an aeroplane have none.
fn silencer_volume(c: &Cfg, rig: &Rig, vd: f64, turbo: bool) -> f64 {
    let o = c.exhaust_openness.clamp(0.0, 1.0);
    if rig.body == Body::Formula || rig.body == Body::Aircraft {
        0.0
    } else if !c.has_cat {
        vd * 2.5 * (1.0 - o)
    } else if flaps(c, rig) {
        vd * left_by_flap(o)
    } else {
        shells(vd, o, turbo)
    }
}

/// ... re the displacement, of a box with an open way past it
fn left_by_flap(openness: f64) -> f64 {
    2.5 * (1.0 - openness) + 1.0
}

/// ... of the shells, whatever is led past them
fn shells(vd: f64, openness: f64, turbo: bool) -> f64 {
    (vd * (10.0 - 5.0 * openness) * if turbo { 0.7 } else { 1.0 }).min(35e-3)
}

/// A flap in each bank's pipe.
fn flaps(c: &Cfg, rig: &Rig) -> bool {
    rig.banks == 2 && c.stock_flap()
}

/// What a car's exhaust is made of, for whoever wants to draw it or to build
/// another (`design.rs`, the web page).
#[derive(Clone, Debug)]
pub struct Stock {
    /// radius of the pipe that takes all the gas, and of each of two that share it
    pub radius: [f64; 2],
    /// volume of each box along the pipe, all pipes together (m^3): the whole shell
    pub boxes: Vec<(BoxKind, f64)>,
    /// share of the last one that still works when a flap leads past it
    pub past: f64,
    /// ... and there is one
    pub valve: bool,
}

impl Stock {
    pub fn new(c: &Cfg) -> Stock {
        let mut c = c.clone();
        c.exhaust_design = None;
        let rig = Rig::new(&c);
        let s = Sizes::new(&c, &rig);
        let vd = rig.swept_total() * if rig.kind == Kind::Rotary { 0.75 } else { 1.0 };
        let systems = if s.joined { 1.0 } else { s.collectors.len() as f64 };
        let o = c.exhaust_openness.clamp(0.0, 1.0);
        let mut past = (vd * left_by_flap(o) / shells(vd, o, s.turbo)).min(1.0);
        let valve = c.stock_flap() && !s.boxes.is_empty();
        let mut boxes: Vec<(BoxKind, f64)> = s.boxes.iter().map(|b| (b.kind, b.volume * systems)).collect();
        if valve {
            // `boxes` are as large as what works of them.  (One row's flap opens a
            // second tail pipe in the model, and the box counts whole; to whoever
            // takes the flap away it is a larger one with a way past it, which
            // sounds the same.)
            if let Some(b) = boxes.last_mut() {
                let works = b.1;
                b.1 = (works / past).min(35e-3).max(works);
                past = works / b.1;
            }
        }
        Stock { radius: [s.rated, 0.5 * s.rated].map(|flow| (s.size(flow) / std::f64::consts::PI).sqrt()), boxes, past, valve }
    }
}

/// The (first) cylinder behind a port.
pub fn port_cyl(rig: &Rig, port: usize) -> usize {
    rig.port.iter().position(|p| *p == port).unwrap_or(0)
}

/// Which ports share a collector.
///
/// `Rig` goes by the cfg's bank angles.  For a flat FOUR those are listed
/// 1,2 | 3,4 while its cylinders are numbered alternately left and right: as
/// written, two cylinders of one bank would reach TDC together, which a
/// boxer's crank cannot do (its opposed pistons do).  Where that shows, the
/// banks are put back so that pistons at TDC together face each other -- it
/// is what makes an unequal header speak in half orders.
fn collectors(rig: &Rig) -> Vec<Vec<usize>> {
    let flat = rig.banks == 2 && rig.n == 4 && rig.bank_angle_deg.iter().all(|a| a.abs() > 80.0);
    if flat {
        let together = |a: usize, b: usize| {
            let d = (rig.fire_deg[a] - rig.fire_deg[b]).rem_euclid(360.0);
            d.min(360.0 - d) < 1.0
        };
        if let [a, b] = rig.collectors[0][..] {
            if together(a, b) {
                // a's neighbour is the cylinder firing half a turn after it
                let next = (0..4)
                    .find(|k| ((rig.fire_deg[*k] - rig.fire_deg[a]).rem_euclid(720.0) - 180.0).abs() < 1.0)
                    .unwrap_or(b);
                let other: Vec<usize> = (0..4).filter(|k| *k != a && *k != next).collect();
                return vec![vec![a, next], other];
            }
        }
    }
    rig.collectors.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;
    use BoxKind::*;

    fn boxes(c: &Cfg) -> Vec<BoxKind> {
        Sizes::new(c, &Rig::new(c)).boxes.iter().map(|b| b.kind).collect()
    }
    fn car(key: &str) -> Cfg {
        let mut c = Cfg::from_fleet(&testkit::fleet(), key).unwrap();
        c.silencer_layout.clear();
        c
    }
    #[test]
    fn silencers_go_by_the_old_label_until_somebody_looked_inside() {
        // much silencer: two boxes; little of it: one
        let (mut much, mut little) = (car("a3"), car("aven"));
        for (label, main) in [("absorptive", Packed), ("reflective", Chambered)] {
            much.muffler_type = label.into();
            little.muffler_type = label.into();
            assert_eq!(boxes(&much), [Packed, main]);
            assert_eq!(boxes(&little), [main]);
        }
        little.silencer_layout = "packed".into();
        assert_eq!(boxes(&little), [Packed]);
        much.silencer_layout = "chambered".into();
        assert_eq!(boxes(&much), [Packed, Chambered]);
        much.silencer_layout = "none+packed".into();
        assert_eq!(boxes(&much), [Packed]);
        little.silencer_layout = "packed+chambered".into();
        assert_eq!(boxes(&little), [Packed, Chambered]);
        little.silencer_layout = "chambered+packed".into();
        assert_eq!(boxes(&little), [Chambered, Packed]);
    }
}
