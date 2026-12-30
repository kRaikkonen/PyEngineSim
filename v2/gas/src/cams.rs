//! Valve events: when each valve opens, how far, and how much gas area that
//! gives.  Angles are crank degrees of a four-stroke cycle, 0 = firing TDC,
//! 180 = expansion BDC, 360 = gas-exchange TDC, 540 = compression BDC.  A
//! rotary's port events are written in the same scale (its shaft angle x 2/3).

use v2_base::{Cfg, Kind, Rig};

/// One valve's motion over the cycle.
#[derive(Clone, Copy, Debug)]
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

#[derive(Clone, Copy, Debug)]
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

pub struct Valvetrain {
    pub shape: Shape,
    pub ex: Valves,
    pub inl: Valves,
    /// cams at rest, and with full phasing demand
    parked: Timing,
    phased: Timing,
    /// the small lobe of a two-stage cam, or the least lift of a continuous one
    small: Option<Timing>,
}

fn timing(ex_centre: f64, ex_dur: f64, in_centre: f64, in_dur: f64) -> Timing {
    Timing {
        ex: Event { centre: 360.0 - ex_centre, half: 0.5 * ex_dur, lift: 1.0 },
        inl: Event { centre: 360.0 + in_centre, half: 0.5 * in_dur, lift: 1.0 },
    }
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
        // A road car has to idle clean enough for its catalyst: what the cfg
        // calls hot or race is then a milder cam than a racing engine's.
        let (e_d, i_d) = if c.has_cat && e_d > 250.0 { (e_d - 0.4 * (e_d - 244.0), i_d - 0.4 * (i_d - 242.0)) } else { (e_d, i_d) };
        let (shape, extra) = match c.valvetrain.as_str() {
            "ohv" => (Shape::Pushrod, 6.0),
            _ => (Shape::Direct, 0.0),
        };
        let mut base = timing(e_c, e_d + extra, i_c, i_d + extra);
        // The speed it idles at tells how much overlap its cams can have:
        // what flows back from exhaust to plenum in one overlap goes with
        // about overlap^2 (width x lift) over speed, and past half a cylinder
        // of burnt gas nothing lights.  34 deg seat to seat at 900 rpm on a
        // shut plate (big-cam road engines sit at 30-50), 80 at 3600.
        // Only the overlap side of the lobes gives way.
        let has_phaser = c.valve_lift == "phasing" || !c.variable_valve.is_empty();
        let most = 34.0 * (c.idle_rpm.max(300.0) / 900.0).powf(0.6) + if has_phaser { 30.0 } else { 0.0 };
        let excess = (base.ex.closes() - base.inl.opens() - most).max(0.0);
        base.ex.half -= 0.25 * excess;
        base.ex.centre -= 0.25 * excess;
        base.inl.half -= 0.25 * excess;
        base.inl.centre += 0.25 * excess;
        // head diameters re bore: the usual packing in a pent-roof (4, 5) or
        // wedge / hemi (2, 3) chamber
        let (ni, di, ne, de) = match c.valves_per_cyl.round() as i32 {
            i32::MIN..=2 => (1.0, 0.51, 1.0, 0.41),
            3 => (2.0, 0.36, 1.0, 0.42),
            4 => (2.0, 0.39, 2.0, 0.33),
            _ => (3.0, 0.32, 2.0, 0.33),
        };
        let inl = Valves::poppet(ni, di * bore, l_over_d * di * bore);
        let ex = Valves::poppet(ne, de * bore, l_over_d * de * bore);

        // Phasers: 40 deg of authority on the intake cam and 20 on the
        // exhaust (typical 40-50 / 20-30).  Parked is the idle setting,
        // least overlap; the lobe centres above are mid-travel, where the
        // car makes its torque.
        let (mut parked, mut phased) = (base, base);
        if has_phaser {
            parked.inl.centre += 20.0;
            parked.ex.centre -= 10.0;
            phased.inl.centre -= 20.0;
            phased.ex.centre += 10.0;
        }
        let small = match c.valve_lift.as_str() {
            // VTEC / AVS / VarioCam: the everyday lobe is a mild one
            "two-stage" => {
                let mut t = timing(107.0, 226.0 + extra, 111.0, 224.0 + extra);
                t.inl.lift = 0.62;
                t.ex.lift = 0.72;
                Some(t)
            }
            // Valvetronic / MultiAir: the intake valve is the throttle
            "continuous" => {
                let mut t = base;
                t.inl.centre -= 25.0;
                // least lift 0.2-0.3 mm of 9.5-10
                t.inl.lift = 0.03;
                t.inl.half = 0.5 * 130.0;
                Some(t)
            }
            _ => None,
        };
        Valvetrain { shape, ex, inl, parked, phased, small }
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
            parked: t,
            phased: t,
            small: None,
        }
    }

    /// The cycle's timing for the ecu's demands (0..1 each).
    pub fn timing(&self, vvt: f64, high: f64) -> Timing {
        let mix = |a: Timing, b: Timing, x: f64| Timing { ex: Event::mix(a.ex, b.ex, x), inl: Event::mix(a.inl, b.inl, x) };
        let t = mix(self.parked, self.phased, vvt.clamp(0.0, 1.0));
        match self.small {
            None => t,
            Some(s) => {
                // the small lobe rides on the same phaser
                let mut s = s;
                s.inl.centre += t.inl.centre - 0.5 * (self.parked.inl.centre + self.phased.inl.centre);
                s.ex.centre += t.ex.centre - 0.5 * (self.parked.ex.centre + self.phased.ex.centre);
                mix(s, t, high.clamp(0.0, 1.0))
            }
        }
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
                assert!((98.0..155.0).contains(&t.ex.opens()), "{key} EVO {}", t.ex.opens());
                assert!((352.0..425.0).contains(&t.ex.closes()), "{key} EVC {}", t.ex.closes());
                assert!((290.0..410.0).contains(&t.inl.opens()), "{key} IVO {}", t.inl.opens());
                // a throttling lobe is short and shuts long before BDC
                let least = if c.valve_lift == "continuous" && high < 0.5 { 470.0 } else { 530.0 };
                assert!((least..632.0).contains(&t.inl.closes()), "{key} IVC {}", t.inl.closes());
            }
        }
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
