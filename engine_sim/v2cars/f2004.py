"""Ferrari F2004 (Tipo 053 3.0 V10, Formula 1, 2004) for the v2 core.

The engine is a 90 degree V10 on shared crankpins.  Each bank fires evenly
every 144 degrees, and the second bank fires 90 degrees after the first, so
the gaps go 90/54/90/54.  Each bank's 144 degree beat is order 2.5.  It is
the loudest line in Leo's real F2004 onboard recording and in the classic.

FROM THE CAR (with sources)
  * 90 degree V10, 2997 cc, 4 valves per cylinder, pneumatic valve return,
    Magneti Marelli electronic injection; 865 hp at 18300 rpm in race trim,
    about 920 hp at 19000 rpm in qualifying.  [en.wikipedia.org/wiki/
    Ferrari_V10_engine; en.wikipedia.org/wiki/Ferrari_F2004]  So the
    preset's classing of "7" as mechanical injection is wrong; it feeds only
    the classic's cylinder spread, not this file.
  * Bore and stroke: Wikipedia's "Ferrari V10 engine" lists the Tipo 053 as
    98 x 39.75 mm, 2998.3 cc, 19000 rpm, with no primary source.  The core
    takes the preset's 96 x 41.4 mm (Wikipedia's figures for the Tipo
    049/051), 2996.6 cc, which fits Ferrari's official 2997 cc better.  A car
    file cannot change the bore; it would move only the core's bore-derived
    valve sizes.
  * Exhaust: "two outlet pipes" (Wikipedia, Tipo 049-053).  Per bank:
    primaries, a collector and a tail, the collector and tail one welded
    piece, in Inconel 625 at 0.7 mm; stepped primaries (+4-8 kW at
    17500 rpm); no emissions rules, so no catalyst and no silencer; the
    exhaust points backward in every year but 2007.  [Nishimori et al.,
    Honda R&D Tech. Review F1 Special 2009, "Development of Induction and
    Exhaust Systems for Third-Era Honda F1 Engines", sec. 3.2 -- a
    contemporary 90 degree V10, used as the proxy]
  * Exits: upward through the top of the bodywork, Ferrari's layout since
    1998; on the F2004 smaller and closer to the centre line than on the
    F2003-GA [grandprix.com, Peter Wright, "Exhaust pipes"; Wikipedia
    Ferrari F2004]; megaphone-type ("a megafono"), the upward blow guided
    by bodywork [circusf1.com, F2004 technical analysis, 2020].
  * Car: 4545 mm long, 959 mm high.  [Wikipedia Ferrari F2004]
  * Intake (Honda as the proxy, same paper sec. 2.1): an airbox with the
    filter inside, front-mounted on the engine, fed from a high aperture
    on the roll hoop; a splitter between the banks in the 2004 V10 airbox
    (+7 kW), because interference between the banks amplified standing
    waves in the box; intake runner length continuously variable (VIS)
    until the 2006 rules.  Forum sources say Ferrari ran moving trumpets
    from 1999.
  * Throttles: one per cylinder.  Early-2000s F1 butterflies were about
    three times thicker than later ones and cost about 10 hp against barrel
    throttles [crash.net, "Technical focus: throttles"].  Ferrari's type is
    not published.
  * Firing: preset "7", 1-6-5-10-2-7-3-8-4-9 (each bank: positions
    1-5-2-3-4).  The 90/54 principle is from Honda's summary paper (sec.
    3.1, same Review).  The 053's own firing order is NOT published.

ESTIMATED (ENGINEERING ESTIMATES, plausible range in brackets)
  Exhaust (one per bank, the second bank mirrored):
  * Primaries 0.50 m [0.35-0.65], equal in a bank.  The 053's length is not
    published; 0.50 m is the middle of the range.  It is ALSO where the
    order-2.5 lead holds: 0.40 m loses it at 13875 rpm (order 3 leads),
    0.45-0.60 m keeps it.  Within 0.40-0.60 m the centroid at 17000 rpm
    swings between about 900 and 2300 Hz, so no brightness claim follows
    from this choice.  38 mm, stepping to 44 mm halfway [36-48 mm; step at
    0.33-0.67 of the length].
  * Extra wall loss 0.7 dB/m [0-1.4] on top of the core's own visco-thermal
    loss (about 0.6-0.7 dB/m at 1 kHz in 1100 K gas at 38-44 mm): a
    turbulent boundary layer at Mach 0.2-0.3 adds up to as much again.
  * Gas heat fractions 0.98 / 0.95 / 0.93 / 0.92 (first half, second half
    of the primaries, collector, tail) [tail 0.80-0.97].  Energy balance:
    0.7 mm Inconel radiating at about 1150 K (0.8 sigma T^4, about
    85 kW/m^2) over 0.32 m^2 of primaries per bank is about 26 kW, a 65 K
    drop of about 0.33 kg/s per bank, 7 % of port gas over ambient; the
    collector and tail add 2 %.  At part load the flow is a third and the
    drop larger (the core holds one value).
  * Collector 0.10 m x 60 mm [0.08-0.15 m, 55-65 mm]; tail 0.30 m x 65 mm
    [0.20-0.45 m, 60-70 mm], of which the last 0.12 m [0.08-0.15] is the
    megaphone, a cone opening to 86 mm [75-100]: a 5 degree half angle,
    the usual limit for a diffuser without separation [3.5-7].  Four steps.
  * Exits 0.20 m either side of the centre line [0.15-0.30], 0.65 m above
    the road [0.55-0.75], 1.1 m ahead of the rear of the car [0.8-1.4],
    pointing up and back 15 degrees from vertical [0-45].
  * Jet mixing noise ON (Lighthill U^8 at the core's literature constant,
    no level in this file).  LISTENING RISK: Leo rejected an uncalibrated
    "jet rasp" in 2026-09.  Check against the real onboard: at full load,
    13900-17000 rpm, the band below 100 Hz stays 18-22 dB under the real
    car's floor (-21..-23 dB of total; that floor also holds wind and tyre
    noise of an onboard camera).
  Intake:
  * Airbox: two ducts, one per bank (the splitter), 0.025 m^2 each [total
    0.03-0.07 m^2], meeting at the front under the snorkel.  Trumpets join
    at the bore pitch, 0.106 m [0.104-0.112]: the 96 mm bore plus a 10 mm
    bridge (a 98 mm bore gives 0.108 m).  Cylinder 1 of each bank nearest
    the front (not known; reversing it moves single orders 1-3 dB).  The
    1-D duct is valid only below its first cross mode, about 1.1 kHz for a
    0.16 m wide half-box: above order 3.8 at 17000 rpm it is not right.
  * Runner (port + throttle + trumpet) 0.22 m x 50 mm at its shortest
    [0.15-0.30 m, 46-54 mm], throttle halfway.  VIS: the trumpet half is on
    length channel 0; its length follows the tuning law L = 0.22 m x
    18300 / rpm (shortest at race peak power), limited by a travel of
    0.05 m [0.03-0.08; 30 mm on a 1992 Honda V12, Autosport forum].  At the
    top of that range (0.08) order 0.5 at 9250 rpm rises from -26 to -11:
    a sensitive airbox resonance, not chosen here.
  * Extra runner loss 0.3 dB/m [0-0.6], the same turbulent allowance on the
    core's 0.33 dB/m (25 mm radius, cold); airbox and snorkel 0 dB/m
    [0-0.1]: at about 10 m/s the core's visco-thermal loss stands alone.
  * Throttle wide open 0.3 dynamic heads [0 for a barrel or slide, 0.3 for
    a thick butterfly]: a 10 hp (1.2 %) deficit is about 1.1 kPa during
    the intake stroke at about 80 m/s through 50 mm, i.e. 0.3 heads.  Its
    linear term is set so the plate turns linear below 3 % [1-5] of the
    rated per-runner flow, as a leak does (the core's rule for orifices:
    flow reversing through it must not be a kink).
  * Snorkel 0.40 m x 0.035 m^2 [0.3-0.8 m, 0.025-0.045 m^2]; inlet radius
    0.085 m [0.07-0.105] (0.023 m^2); its centre 0.84 m up [0.80-0.86],
    so its top (0.925 m) stays under the 959 mm car; 2.1 m ahead of the
    rear [1.8-2.4], facing forward.  The core's directivity uses sin(angle)
    only, so a mouth facing away from the listener (170 degrees) would
    beam at him like one facing him.  It is given 90 degrees, side-on,
    the nearest the core can say.  A real unflanged mouth radiates less
    still to its rear, and the airbox and roll hoop shadow it; neither is
    modelled.
  * Throttle tolerance: ten throttles at small openings do not pass equal
    air.  Charge spread 0.03 + 0.10 x (1 - MAP) [plate term 0.05-0.15; 0.03
    is the core's default at full throttle].  The 0.2 cap is the core's
    allowed range; the spread never exceeds 0.13.

WHAT THIS GIVES (tools/v2_gate.py, listener 1 m behind, 0.5 m off centre)
  Against the real onboard (16500-18500 rpm, 200 frames), orders relative
  to order 2.5, at 17020 rpm: v2 1 / 1.5 / 2 / 4 / 4.5 / 5 = about -16 /
  -22 / -18 / -32 / -22 / -20 against real -20 / -9 / -23 / -15 / -8 / -5.
  Order 0.5: v2 about -37 (jet off: about -41) against real -21 (-25 at
  15000-16500) and classic -12.  The airbox lights orders 1, 1.5, 2 and 3
  (without the intake they fall 7-31 dB), but in a pattern unlike the real
  car's 1.5 / 4.5 / 3 / 6.  Which pattern a position-dependent path gives is set by the
  firing order, which is unpublished.  Order 5 stays 15 dB under the real
  car.  Centroid at 17020 rpm about 1220 Hz (real 1245, classic 905).

NOT PRODUCIBLE, so NOT HERE: the classic's low body.  At full load its
order 0.5 sits at -7..-14 dB of total; at part load (5550 rpm, 25 %) its
order 1 sits at -2 dB, 14 dB above the firing lines, with a centroid of
about 130 Hz.  It comes from a per-cylinder personality of +-44 %
amplitude and +-76 % decay keyed to mechanical injection, which the 053
did not have.  Real cylinder spread (2-5 %, the plate term above) gives
lines 25-40 dB down; open pipes radiating as monopoles cannot carry the
rest.  The classic also paints one order profile, measured at
16500-18500 rpm, at every speed; below about 15000 rpm v2 is judged
against physics, not the classic.  Held at 14245 rpm with the throttle
shut (MAP 0.18, no fuel cut) the core plays 131.6 dB SPL against 129.1 at
full throttle (the old networks: 1.7 dB apart); that is core-side (the
overrun), and these networks widen it by about 1 dB.
"""
from __future__ import annotations

from ..core_exhaust import (CH_THROTTLE, EAR_HEIGHT, LOSS_NOISE, OPEN, ORIFICE, TAIL_NOISE,
                            VALVE, VALVE_NOISE, Network, _banks, circle, outlet, rated_air_flow)

# ---- exhaust (estimates; see the docstring)
PRIMARY = 0.50
PRIMARY_D = (0.038, 0.044)       # stepped halfway
PRIMARY_LOSS = 0.7               # dB/m at 1 kHz, beyond the core's visco-thermal
HEAT = (0.98, 0.95, 0.93, 0.92)  # primary a, primary b, collector, tail
COLLECTOR = (0.10, 0.060)
TAILPIPE = (0.30, 0.065)         # collector to exit, megaphone included
MEGAPHONE = (0.12, 0.086, 4)     # length, exit diameter, steps
OUTLET_X = 0.20                  # m either side of the centre line
OUTLET_HEIGHT = 0.65
OUTLET_AHEAD = 1.1               # m ahead of the rear of the car
OUTLET_AXIS = (0.0, -0.259, 0.966)  # up and back, 15 degrees from vertical

# ---- intake (estimates)
BORE_PITCH = 0.106
AIRBOX_AREA = 0.05               # both halves together
RUNNER = (0.22, 0.050)           # at its shortest
RUNNER_LOSS = 0.3                # dB/m, beyond the core's visco-thermal
BOX_LOSS = 0.0
PLATE_HEADS = 0.3                # a wide-open butterfly, dynamic heads
PLATE_LINEAR = 0.03              # linear below this share of the rated runner flow
VIS_RPM = 18300.0                # race peak power: the runner at its shortest
VIS_TRAVEL = 0.05                # m
SNORKEL = (0.40, 0.035)
INLET_RADIUS = 0.085
INLET_HEIGHT = 0.84
INLET_AHEAD = 2.1
INLET_ANGLE = 90.0               # side-on: see the docstring (core directivity)
PLATE_SPREAD = 0.10              # charge spread added at closed throttle
BASE_SPREAD = 0.03               # the core's default (cylinder.rs)
SPREAD_MAX = 0.2                 # the core's allowed range


def exhaust(eng):
    """Two open 5-into-1 systems, one per bank, out through the megaphone
    periscopes."""
    n = Network(note="F2004: 5-into-1 per bank into megaphone periscopes; dimensions estimated")
    n.ear_height = EAR_HEIGHT
    n.jet = True
    h = HEAT
    mega_l, mega_d, steps = MEGAPHONE
    for i, cyls in enumerate(_banks(eng)):
        col = n.node()
        for k in cyls:
            v = n.node(VALVE, index=k)
            y = n.pipe(v, 0.5 * PRIMARY, circle(PRIMARY_D[0]), h[0], PRIMARY_LOSS,
                       name="primary %da" % (k + 1))
            n.join(y, col, 0.5 * PRIMARY, circle(PRIMARY_D[1]), h[1], PRIMARY_LOSS,
                   name="primary %db" % (k + 1))
        x = n.pipe(col, COLLECTOR[0], circle(COLLECTOR[1]), h[2], name="collector %d" % (i + 1))
        x = n.pipe(x, TAILPIPE[0] - mega_l, circle(TAILPIPE[1]), h[3], name="periscope %d" % (i + 1))
        for s in range(steps):
            d = TAILPIPE[1] + (mega_d - TAILPIPE[1]) * (s + 0.5) / steps
            x = n.pipe(x, mega_l / steps, circle(d), h[3], name="megaphone %d.%d" % (i + 1, s + 1))
        side = OUTLET_X if i == 0 else -OUTLET_X
        n.make(x, OPEN, radius=0.5 * mega_d, noise=TAIL_NOISE,
               **outlet(side, OUTLET_HEIGHT, y=OUTLET_AHEAD, axis=OUTLET_AXIS))
    return n


def intake(eng):
    """The roll-hoop inlet, a snorkel, and a split airbox over the vee: one
    duct per bank, the five trumpets of that bank standing in it along the
    engine.  Each runner has its own throttle (an orifice on CH_THROTTLE)
    and a trumpet of variable length (length channel 0)."""
    n = Network(note="F2004: roll-hoop inlet, split airbox, ten variable trumpets; "
                     "dimensions estimated", valve_noise=VALVE_NOISE)
    n.ear_height = EAR_HEIGHT
    a_run = circle(RUNNER[1])
    m = len(eng.cylinders)
    k_plate = PLATE_HEADS / (2.0 * n.density(0.0) * a_run * a_run)
    r_plate = PLATE_LINEAR * (rated_air_flow(eng) / m) * k_plate
    # core_voice sets the throttle from the TOTAL air flow: with one plate per
    # runner each passes a tenth of it, so the equivalent single plate is
    # k / (number of plates)^2
    n.throttle_k = k_plate / float(m * m)
    front = n.node()
    for b, cyls in enumerate(_banks(eng)):
        pos = [front] + [n.node() for _ in range(4)]
        for p in range(4):
            n.join(pos[p], pos[p + 1], BORE_PITCH, 0.5 * AIRBOX_AREA, 0.0, BOX_LOSS,
                   name="airbox %d.%d" % (b + 1, p + 1))
        for j, k in enumerate(cyls):
            v = n.node(VALVE, index=k)
            y = n.pipe(v, 0.5 * RUNNER[0], a_run, 0.0, RUNNER_LOSS, name="port %d" % (k + 1))
            n.make(y, ORIFICE, k=k_plate, r=r_plate, index=CH_THROTTLE,
                   throat=a_run, noise=LOSS_NOISE)
            n.join(y, pos[min(j, 4)], 0.5 * RUNNER[0], a_run, 0.0, RUNNER_LOSS,
                   name="trumpet %d" % (k + 1))
            n.pipes[-1].channel = 0
    x = n.pipe(front, SNORKEL[0], SNORKEL[1], 0.0, BOX_LOSS, name="snorkel")
    kw = outlet(0.0, INLET_HEIGHT, y=INLET_AHEAD, axis=(0.0, 1.0, 0.0))
    kw["angle_deg"] = INLET_ANGLE
    n.make(x, OPEN, radius=INLET_RADIUS, noise=TAIL_NOISE, **kw)
    return n


def operating(sim, op):
    """Ten throttles at small openings do not pass equal air; the trumpets
    lengthen as the speed falls (VIS)."""
    mapf = op["p_intake"] / 101325.0
    op["spread"] = min(BASE_SPREAD + PLATE_SPREAD * max(1.0 - mapf, 0.0), SPREAD_MAX)
    half = 0.5 * RUNNER[0]
    want = RUNNER[0] * VIS_RPM / max(op["rpm"], 1.0)
    ext = min(max(want - RUNNER[0], 0.0), VIS_TRAVEL)
    op["length_scale"] = ((half + ext) / half, 1.0)
    return op
