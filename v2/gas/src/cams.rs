//! Valve events: when each valve opens, how far, and how much gas area that
//! gives.  Angles are crank degrees of a four-stroke cycle, 0 = firing TDC,
//! 180 = expansion BDC, 360 = gas-exchange TDC, 540 = compression BDC.  A
//! rotary's port events are written in the same scale (its shaft angle x 2/3).

use v2_base::{Cfg, Kind, Rig};

/// One valve's motion over the cycle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    /// lobe centre and half duration, seat to seat
    pub centre: f64,
    pub half: f64,
    /// lift at this setting re the fully open valve
    pub lift: f64,
}

impl Event {
    fn mix(a: Event, b: Event, x: f64) -> Event {
        let f = |p: f64, q: f64| p + (q - p) * x;
        Event { centre: f(a.centre, b.centre), half: f(a.half, b.half), lift: f(a.lift, b.lift) }
    }
    pub fn opens(&self) -> f64 {
        self.centre - self.half
    }
    pub fn closes(&self) -> f64 {
        self.centre + self.half
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    pub ex: Event,
    pub inl: Event,
}

/// How a valve (or a rotary port) uncovers its area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// (1-x^2)^2 (1 + 0.35 x^2): bucket / finger followers, lift curve 56 %
    /// full, soft ramps (1 mm of lift some 25 deg off the seat)
    Direct,
    /// (1-x^2)^2: pushrods and rockers must accelerate more softly, 53 % full
    Pushrod,
    /// a rotor apex sweeping a peripheral port: opens and closes in a small
    /// part of the event and stands fully open between
    Port,
}

impl Shape {
    /// lift 0..1 at x = -1..1 across the event
    #[inline(always)]
    pub fn at(self, x: f64) -> f64 {
        let u = 1.0 - x * x;
        if u <= 0.0 {
            return 0.0;
        }
        match self {
            Shape::Direct => u * u * (1.35 - 0.35 * u),
            Shape::Pushrod => u * u,
            Shape::Port => {
                let s = ((1.0 - x.abs()) / 0.32).min(1.0);
                s * s * (3.0 - 2.0 * s)
            }
        }
    }

    /// Half of the event during which the lift is above `share` of its peak,
    /// re the half duration seat to seat.
    fn reach(self, share: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..40 {
            let x = 0.5 * (lo + hi);
            if self.at(x) > share {
                lo = x;
            } else {
                hi = x;
            }
        }
        lo
    }

    /// Seat to seat duration of a lobe whose duration was measured at 1 mm of
    /// valve lift, as cam cards of overhead cams are.
    fn seat_to_seat(self, at_1mm: f64, lift_mm: f64) -> f64 {
        at_1mm / self.reach(1.0 / lift_mm.max(1.5))
    }
}

/// One side's valves: count, head diameter, and the resulting gas area.
#[derive(Clone, Copy, Debug)]
pub struct Valves {
    /// effective curtain area at full lift (m^2, Cd included)
    curtain: f64,
    /// effective throat area (m^2)
    throat: f64,
    /// geometric throat area, for sizing the port behind it
    pub port_area: f64,
}

impl Valves {
    fn poppet(n: f64, d: f64, lift: f64) -> Valves {
        let pi = std::f64::consts::PI;
        // Curtain pi D L with a 45 degree seat, Cd 0.75; throat 0.87 D less
        // the stem, Cd 0.9.  Together: Cf = 0.52 of the head area at
        // L/D = 0.3, inside the 0.50-0.60 flow benches report.
        let throat = n * pi / 4.0 * (0.87 * d) * (0.87 * d) * 0.95;
        Valves { curtain: n * pi * d * lift * 0.9 * 0.75, throat: throat * 0.9, port_area: throat }
    }
    fn slot(area: f64) -> Valves {
        // a peripheral / side port is a plain hole: the curtain IS the port
        Valves { curtain: area * 0.75 * 1.6, throat: area * 0.96, port_area: area }
    }
    /// Effective area (m^2) at a lift 0..1.
    #[inline(always)]
    pub fn cda(&self, lift: f64) -> f64 {
        let c = self.curtain * lift;
        let r = c / self.throat;
        c / (1.0 + r * r).sqrt()
    }
}

/// What the valve gear can do besides opening the valves.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Gear {
    Plain,
    /// a pin (or a shifted cam piece) puts one of two lobes to work
    TwoLobes,
    /// an eccentric between cam and valve sets any lift between two
    Continuous,
}

pub struct Valvetrain {
    pub shape: Shape,
    pub ex: Valves,
    pub inl: Valves,
    gear: Gear,
    /// timing with the phasers parked, on the big lobe and on the small one
    /// (or at the least lift of a continuous drive)
    big: Timing,
    small: Timing,
    /// how far full demand turns the cams (crank deg): exhaust, intake
    travel: [f64; 2],
    /// peak lift of the working lobes, exhaust and intake (mm)
    pub lift_mm: [f64; 2],
}

/// Peak lift, seat-to-seat duration and centre of one lobe, and whether
/// somebody measured it.
#[derive(Clone, Copy)]
struct Lobe {
    lift_mm: f64,
    dur: f64,
    centre: f64,
    known: bool,
}

impl Valvetrain {
    pub fn new(c: &Cfg, rig: &Rig) -> Valvetrain {
        if rig.kind == Kind::Rotary {
            return Valvetrain::rotary(c);
        }
        let bore = c.cylinders[0].bore;
        // Lobe centres (deg from gas-exchange TDC) and seat-to-seat durations
        // by grade of cam.  Ranges from published cam cards: economy 215-235,
        // road 235-250, sports 255-270, race 280-310.
        let (e_c, e_d, i_c, i_d, l_over_d) = match c.cam_profile.as_str() {
            "mild" => (114.0, 230.0, 112.0, 228.0, 0.25),
            "hot" => (109.0, 264.0, 108.0, 264.0, 0.31),
            "race" => (105.0, 290.0, 104.0, 292.0, 0.35),
            _ => (113.0, 244.0, 111.0, 242.0, 0.28),
        };
        let switched: [bool; 2] = c.switched_sides().into();
        // A road car has to idle clean enough for its catalyst: what the cfg
        // calls hot or race is then a milder cam than a racing engine's.  (Not
        // a lobe that only works at speed: to be free of that is why there are
        // two.)
        let tame = |d: f64, stock: f64, free: bool| if c.has_cat && e_d > 250.0 && !free { d - 0.4 * (d - stock) } else { d };
        let (e_d, i_d) = (tame(e_d, 244.0, switched[0]), tame(i_d, 242.0, switched[1]));
        let in_block = c.one_cam();
        let (shape, extra) = if in_block { (Shape::Pushrod, 6.0) } else { (Shape::Direct, 0.0) };
        // head diameters re bore: the usual packing in a pent-roof (4, 5) or
        // wedge / hemi (2, 3) chamber
        let (ni, di, ne, de) = match c.valves_per_cyl.round() as i32 {
            i32::MIN..=2 => (1.0, 0.51, 1.0, 0.41),
            3 => (2.0, 0.36, 1.0, 0.42),
            4 => (2.0, 0.39, 2.0, 0.33),
            _ => (3.0, 0.32, 2.0, 0.33),
        };
        // The working lobes: measured, or by grade.  Outermost index: 0
        // exhaust, 1 intake.
        let lobe = |lift: f64, dur: f64, centre: f64, rule: Lobe| {
            let lift_mm = if lift > 0.0 { lift } else { rule.lift_mm };
            Lobe {
                lift_mm,
                dur: if dur > 0.0 { shape.seat_to_seat(dur, lift_mm).clamp(120.0, 330.0) } else { rule.dur },
                centre: if centre > 0.0 { centre } else { rule.centre },
                known: dur > 0.0,
            }
        };
        let rule = |d: f64, dur: f64, centre: f64| Lobe { lift_mm: l_over_d * d * bore * 1e3, dur: dur + extra, centre, known: false };
        let mut big = [
            lobe(c.cam_ex_lift_mm, c.cam_ex_dur_deg, c.cam_ex_centre_deg, rule(de, e_d, e_c)),
            lobe(c.cam_in_lift_mm, c.cam_in_dur_deg, c.cam_in_centre_deg, rule(di, i_d, i_c)),
        ];

        // The other lobes.
        let mut small = big;
        let gear = if switched[0] || switched[1] {
            let by_load = c.switched_by_load();
            let own = [
                (c.cam_ex_low_lift_mm, c.cam_ex_low_dur_deg, c.cam_ex_centre_deg, 107.0),
                (c.cam_in_low_lift_mm, c.cam_in_low_dur_deg, c.cam_in_centre_deg, 111.0),
            ];
            for k in 0..2 {
                if switched[k] {
                    let (lift, dur, centre, usual) = own[k];
                    // Without figures.  Both sides: 0.70 (K20A) and 0.83 (C30A)
                    // of the lift, 235-240 deg seat to seat (C30A).  Exhaust
                    // alone: the same lift, 3/4 of the duration (EA855 evo).
                    // By load: a short, low lobe that throttles by closing
                    // early, 0.35-0.6 of the lift, 130-150 deg at 1 mm.
                    let (part, dur0) = match (by_load, switched[1]) {
                        (true, _) => (0.45, 170.0),
                        (_, true) => (0.76, 236.0),
                        _ => (1.0, 0.76 * big[0].dur),
                    };
                    // Two lobes for two speeds share their centre (C30A: within
                    // 4 deg).  Otherwise the short one gives up one end only:
                    // an economy lobe opens where the big one does and shuts
                    // early; a short exhaust lobe opens very late, not to blow
                    // into a neighbour's overlap, and shuts with the long one,
                    // just after TDC (Audi on its 2.0 TFSI: 2 deg after).
                    let mut l = lobe(lift, dur, centre, Lobe { lift_mm: part * big[k].lift_mm, dur: dur0 + extra, centre: usual, known: false });
                    if by_load || !switched[1] {
                        l.centre = big[k].centre - 0.5 * (big[k].dur - l.dur);
                    }
                    small[k] = l;
                }
            }
            Gear::TwoLobes
        } else if c.valve_lift == "continuous" {
            Gear::Continuous
        } else {
            Gear::Plain
        };

        // --- phasers ----------------------------------------------------------
        // Demand 0 is where they park for idle: intake late, exhaust early,
        // least overlap.  The lobe centres above are mid-travel, where the car
        // makes its torque.  One cam in the block carries both sides: they
        // turn together, the overlap stays; it idles where its card says and
        // turns late from there.
        let (ex, inl) = c.phaser_range();
        let travel = if in_block { [inl, inl] } else { [ex, -inl] };
        let mid = if in_block { 0.0 } else { 0.5 };

        // The speed it idles at tells how much overlap its cams can have:
        // what flows back from exhaust to plenum in one overlap goes with
        // about overlap^2 (width x lift) over speed, and past half a cylinder
        // of burnt gas nothing lights.  34 deg seat to seat at 900 rpm on a
        // shut plate (big-cam road engines sit at 30-50), 80 at 3600.
        // Only the overlap side of the lobes gives way, on the lobe it idles
        // on, and not where the lobe is known.
        let most = 34.0 * (c.idle_rpm.max(300.0) / 900.0).powf(0.6) + if in_block { 0.0 } else { 0.5 * (ex + inl) };
        let idles_on = if gear == Gear::TwoLobes { small } else { big };
        let overlap = 0.5 * (idles_on[0].dur + idles_on[1].dur) - idles_on[0].centre - idles_on[1].centre;
        let excess = (overlap - most).max(0.0);
        for (k, mut l) in idles_on.into_iter().enumerate() {
            if !l.known {
                l.dur -= 0.5 * excess;
                l.centre += 0.25 * excess;
            }
            small[k] = l;
            // a side without a second lobe idles on the one it works with
            if gear != Gear::TwoLobes || !switched[k] {
                big[k] = l;
            }
        }

        let place = |l: &[Lobe; 2]| Timing {
            ex: Event { centre: 360.0 - l[0].centre - mid * travel[0], half: 0.5 * l[0].dur, lift: l[0].lift_mm / big[0].lift_mm },
            inl: Event { centre: 360.0 + l[1].centre - mid * travel[1], half: 0.5 * l[1].dur, lift: l[1].lift_mm / big[1].lift_mm },
        };
        let (big_t, mut small_t) = (place(&big), place(&small));
        if gear == Gear::Continuous {
            // Valvetronic / MultiAir: the intake valve is the throttle.  Least
            // lift 0.2-0.3 mm of 9.5-10 (0.18 of 9.9, BMW's N52)
            small_t.inl.centre = 360.0 + big[1].centre - 25.0 - mid * travel[1];
            small_t.inl.lift = 0.03;
            small_t.inl.half = 0.5 * 130.0;
        }
        let head = |n: f64, d: f64, lift_mm: f64| Valves::poppet(n, d * bore, lift_mm * 1e-3);
        Valvetrain { shape, ex: head(ne, de, big[0].lift_mm), inl: head(ni, di, big[1].lift_mm), gear, big: big_t, small: small_t, travel, lift_mm: [big[0].lift_mm, big[1].lift_mm] }
    }

    /// Port timing in shaft degrees of a 1080 deg cycle, x 2/3.  Street: the
    /// 13B-REW's published events (exhaust opens 75 BBDC, closes 48 ATDC;
    /// intake opens 45 ATDC, closes 50 ABDC); race: the R26B's peripheral
    /// intake (82 BTDC to 80 ABDC; exhaust 73 BBDC to 65 ATDC).
    fn rotary(c: &Cfg) -> Valvetrain {
        let ev = |open: f64, close: f64| Event {
            centre: (open + close) / 3.0,
            half: (close - open) / 3.0,
            lift: 1.0,
        };
        let race = c.cam_profile == "race";
        let t = if race {
            Timing { ex: ev(197.0, 605.0), inl: ev(458.0, 890.0) }
        } else {
            Timing { ex: ev(195.0, 588.0), inl: ev(585.0, 860.0) }
        };
        Valvetrain {
            shape: Shape::Port,
            ex: Valves::slot(if race { 1.15e-3 } else { 9.5e-4 }),
            inl: Valves::slot(if race { 1.4e-3 } else { 1.35e-3 }),
            gear: Gear::Plain,
            big: t,
            small: t,
            travel: [0.0; 2],
            // a port has no lift: the open share x 10
            lift_mm: [10.0; 2],
        }
    }

    /// How far the phasers have turned the cams from where they park, in the
    /// direction each works: exhaust later, intake earlier (crank deg).
    pub fn turned(&self, vvt: f64) -> [f64; 2] {
        let v = vvt.clamp(0.0, 1.0);
        [v * self.travel[0], -v * self.travel[1]]
    }

    /// The cycle's timing for the ecu's demands (0..1 each).  `high` of a
    /// two-lobe gear is the oil pressure behind the pins: a pin is in or out,
    /// there is no lobe in between.  It can only move while its valve is shut,
    /// and each cylinder asks once a cycle, then: so the change runs through
    /// the firing order within one turn of the cams.
    pub fn timing(&self, vvt: f64, high: f64) -> Timing {
        let mut t = match self.gear {
            Gear::Plain => self.big,
            Gear::TwoLobes => {
                if high >= 0.5 {
                    self.big
                } else {
                    self.small
                }
            }
            Gear::Continuous => {
                let x = high.clamp(0.0, 1.0);
                Timing { ex: self.big.ex, inl: Event::mix(self.small.inl, self.big.inl, x) }
            }
        };
        let vvt = vvt.clamp(0.0, 1.0);
        t.ex.centre += vvt * self.travel[0];
        t.inl.centre += vvt * self.travel[1];
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use v2_base::testkit;

    #[test]
    fn events_are_sane_for_the_fleet() {
        let fleet = testkit::fleet();
        for key in fleet.keys() {
            let c = Cfg::from_fleet(&fleet, key).unwrap();
            let v = Valvetrain::new(&c, &Rig::new(&c));
            for (vvt, high) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let t = v.timing(vvt, high);
                // (a long exhaust lobe is parked early; a short one that shuts
                // with it opens about BDC, and later still when turned late)
                let latest = if high < 0.5 && c.switched_sides() == (true, false) { 205.0 } else { 165.0 };
                assert!((85.0..latest).contains(&t.ex.opens()), "{key} EVO {}", t.ex.opens());
                assert!((325.0..425.0).contains(&t.ex.closes()), "{key} EVC {}", t.ex.closes());
                assert!((290.0..410.0).contains(&t.inl.opens()), "{key} IVO {}", t.inl.opens());
                // a throttling lobe is short and shuts long before BDC
                let least = if (c.valve_lift == "continuous" || c.switched_by_load()) && high < 0.5 { 470.0 } else { 530.0 };
                assert!((least..640.0).contains(&t.inl.closes()), "{key} IVC {}", t.inl.closes());
            }
        }
    }

    fn train(key: &str) -> (Cfg, Valvetrain) {
        let c = Cfg::from_fleet(&testkit::fleet(), key).unwrap();
        let v = Valvetrain::new(&c, &Rig::new(&c));
        (c, v)
    }

    /// Phases at which a lobe passes 1 mm of valve lift.
    fn at_1mm(v: &Valvetrain, e: Event, lift_mm: f64) -> (f64, f64) {
        let up: Vec<f64> = (0..72_000).map(|i| i as f64 * 0.01).filter(|d| e.lift * v.shape.at((d - e.centre).abs() / e.half) * lift_mm >= 1.0).collect();
        (up[0], up[up.len() - 1])
    }

    #[test]
    fn a_measured_cam_opens_where_its_card_says() {
        // B16B, 1 mm: IN 18 BTDC / 45 ABDC, EX 45 BBDC / 10 ATDC (Honda)
        let (_, v) = train("ek9");
        let t = v.timing(0.0, 1.0);
        let (i, e) = (at_1mm(&v, t.inl, 11.5), at_1mm(&v, t.ex, 10.5));
        for (got, card) in [(i.0, 342.0), (i.1, 585.0), (e.0, 135.0), (e.1, 370.0)] {
            assert!((got - card).abs() < 1.0, "{got} for {card}");
        }
        // C30A, 1 mm: IN 5 BTDC / 45 ABDC, EX 40 BBDC / 5 ATDC
        let (_, v) = train("nsx");
        let t = v.timing(0.0, 1.0);
        let (i, e) = (at_1mm(&v, t.inl, 10.2), at_1mm(&v, t.ex, 9.0));
        for (got, card) in [(i.0, 355.0), (i.1, 585.0), (e.0, 140.0), (e.1, 365.0)] {
            assert!((got - card).abs() < 1.0, "{got} for {card}");
        }
    }

    #[test]
    fn a_pin_is_in_or_out() {
        for key in ["ek9", "ep3", "nsx", "fk8", "rs3", "a45", "rs5", "gt2rs"] {
            let (_, v) = train(key);
            let (lo, hi) = (v.timing(0.5, 0.0), v.timing(0.5, 1.0));
            assert!(lo != hi, "{key}: one lobe only");
            for i in 0..=20 {
                let t = v.timing(0.5, i as f64 / 20.0);
                assert!(t == lo || t == hi, "{key}: a lobe that no cam has");
            }
        }
    }

    #[test]
    fn only_the_side_that_has_two_lobes_changes() {
        for (key, ex, inl) in [("rs3", true, false), ("fk8", true, false), ("a45", true, false), ("rs5", false, true), ("gt2rs", false, true), ("ek9", true, true)] {
            let (_, v) = train(key);
            let (lo, hi) = (v.timing(0.5, 0.0), v.timing(0.5, 1.0));
            assert_eq!((lo.ex != hi.ex, lo.inl != hi.inl), (ex, inl), "{key}");
        }
        // wrong labels: no switch in these engines
        for key in ["1", "gt3", "991rs", "997rs4", "918", "audiv8", "d8gto"] {
            let (_, v) = train(key);
            assert!(v.timing(0.5, 0.0) == v.timing(0.5, 1.0), "{key}");
        }
    }

    #[test]
    fn phasers_turn_each_cam_by_its_own_range() {
        for (key, ex, inl) in [("ek9", 0.0, 0.0), ("1", 0.0, 0.0), ("ep3", 0.0, 50.0), ("2jzst", 0.0, 50.0), ("rs3", 42.0, 50.0), ("gt3", 30.0, 50.0)] {
            let (_, v) = train(key);
            let (park, full) = (v.timing(0.0, 1.0), v.timing(1.0, 1.0));
            assert!((full.ex.centre - park.ex.centre - ex).abs() < 1e-9, "{key} exhaust");
            assert!((park.inl.centre - full.inl.centre - inl).abs() < 1e-9, "{key} intake");
        }
        // one cam in the block: both turn together, the overlap stays
        let (_, v) = train("8");
        let of = |t: Timing| t.ex.closes() - t.inl.opens();
        assert!((of(v.timing(0.0, 1.0)) - of(v.timing(1.0, 1.0))).abs() < 1e-9);
        assert!(v.timing(1.0, 1.0).inl.centre > v.timing(0.0, 1.0).inl.centre + 30.0, "it turns late");
    }

    #[test]
    fn flow_coefficient_matches_benches() {
        let d = 0.034;
        let v = Valves::poppet(2.0, d, 0.3 * d);
        let cf = v.cda(1.0) / (2.0 * std::f64::consts::FRAC_PI_4 * d * d);
        assert!((0.48..0.62).contains(&cf), "Cf {cf}");
        // small lift: the curtain rules, area is linear in lift
        let r = v.cda(0.02) / v.cda(0.01);
        assert!((r - 2.0).abs() < 0.01);
    }
}
