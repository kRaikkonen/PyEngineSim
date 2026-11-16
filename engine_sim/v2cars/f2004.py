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
  * Air filter (same paper sec. 2.1.1): required in the airbox; Honda ran
    a sponge-type filter until 2004 (a wet nonwoven one from that year's
    Italian GP); its "flow resistance ... is proportional to the square of
    flow velocity", so it is spread over the largest area the engine cover
    allows; a dry filter for a dusty event cost 4 kW.
  * Throttles: one per cylinder.  Early-2000s F1 butterflies were about
    three times thicker than later ones and cost about 10 hp against barrel
    throttles [crash.net, "Technical focus: throttles"].  Ferrari's type is
    not published.
  * Firing: preset "7", 1-6-5-10-2-7-3-8-4-9 (each bank: positions
    1-5-2-3-4).  The 90/54 principle is from Honda's summary paper (sec.
    3.1, same Review).  The 053's own firing order is NOT published.

ESTIMATED (ENGINEERING ESTIMATES, plausible range in brackets)
  Leo, 2026-11-16: keeping it real, make these cars resemble the classic.
  So where a value inside its range was chosen because it makes v2 more
  like the classic voice, it says CLASSIC CHOICE, with the measured effect
  (tools/v2_gate.py 7: worst band / worst main order dB, and the mean over
  the bands and orders it scores, at the chase camera).  Where Leo's real
  onboard recording decided (it wins over the classic: within about 1 dB of
  the best real-recording error, then the most classic-like), it says REAL
  CHOICE.  "Real error" below: v2 at the onboard camera against the clip,
  averaged over three speeds in each of its two rpm bands (15000-16500 and
  16500-18500), mean of the band and main-order errors scored as the gate
  scores (bands within 20 dB of the total, orders within 15 dB of the
  strongest), dB.
  Exhaust (one per bank, the second bank mirrored):
  * Primaries 0.53 m [0.45-0.65], equal in a bank.  The 053's length is not
    published.  Range: the collector sits at the rear of the bank, under
    the periscope, so cylinder 1's primary has to reach it: four bore
    pitches (0.42-0.45 m) plus the drop from the port, hence 0.45 m and
    not the 0.35 m phase 1 allowed; 0.65 m: a 2005 BAR-Honda V10 manifold
    sold as a race part is about 0.66 m overall (seller's figure).  CLASSIC
    CHOICE: at 13875 rpm 0.53 m puts order 7.5 9 dB under order 2.5 (-14
    against -5 dB of total; classic -15 / -2); at 0.55 m the two tie (-5 /
    -4).  The gate is 17/21 (mean 6.4/9.8) at 0.53 m, 24/27 at 0.52 m, 18/30
    at 0.54 m, 16/33 (mean 7.1/11.7) at 0.55 m, and the eight wide-open
    speeds 0.60-0.95 of the redline agree (mean 5.2/9.9 at 0.53 m against
    5.2/10.3 at 0.55 m).  Real error 2.9 dB (2.4 at 0.55 m, the best of
    the lengths tried, 0.51-0.59 m; 3.5 at 0.52 m, 3.8 at 0.51 m).  The
    balance at 13875 rpm is sensitive to this length: it is a resonance
    crossing order 7.5, not a robust trait.  The length also tunes the
    overrun resonance (see WHAT THIS GIVES): a lift held at 16650 rpm reads
    4.0 dB over full load at 0.53 m, 1.7 dB at 0.50 m.  (These sweeps
    scored v2 against one cached classic run, the plate term below at
    0.10.)  38 mm, stepping to 44 mm halfway [36-48 mm; step at 0.33-0.67
    of the length].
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
  * Exits 0.20 m either side of the centre line [0.15-0.30], 1.1 m ahead
    of the rear of the car [0.8-1.4], pointing up and back 15 degrees from
    vertical [0-45]; 0.55 m above the road [0.55-0.75: on top of the
    sidepods just ahead of the rear wheels, whose tops are at about
    0.66 m].  CLASSIC CHOICE, the bottom of the range: the chase camera
    (6 m behind, 1.2 m up) hears each exit also off the road, and the first
    notch of that comb sits at about 790 Hz for exits 0.65 m up -- on order
    2.5 at 17000-18500 rpm (709-770 Hz) -- and at about 940 Hz for 0.55 m.
    Order 2.5 at 17020 rpm: -12 dB of total at 0.65 m, -5 at 0.55 m, -17 at
    0.75 m (classic -2).  The eight wide-open speeds: band mean 6.8 at
    0.55 m against 7.6 at 0.65 m.  Real error 2.9 at 0.55 m (worst 11);
    the recording alone prefers higher exits: 2.69 / 2.66 / 2.53 / 2.57 at
    0.60 / 0.65 / 0.70 / 0.75 m (worst 7 / 8 / 10 / 12), so 0.55 m is 0.4 dB
    from the recording's best height, inside the 1 dB rule.
  * Jet mixing noise ON (Lighthill U^8 at the core's literature constant,
    no level in this file).  LISTENING RISK: Leo rejected an uncalibrated
    "jet rasp" in 2026-09.  Its share is small: see WHAT THIS GIVES.
  Intake:
  * Airbox: two ducts, one per bank (the splitter), 0.025 m^2 each [total
    0.03-0.07 m^2], meeting at the front under the snorkel.  Trumpets join
    at the bore pitch, 0.106 m [0.104-0.112]: the 96 mm bore plus a 10 mm
    bridge (a 98 mm bore gives 0.108 m).  Cylinder 1 of each bank nearest
    the front (not known; reversing it moves single orders 1-3 dB).  The
    1-D duct is valid only below its first cross mode, about 1.1 kHz for a
    0.16 m wide half-box: above order 3.8 at 17000 rpm it is not right.
  * Air filter between the snorkel and the box (Honda, above): a quadratic
    loss of 0.3 kPa at the rated air flow [0.1-0.6], linear below 3 % of it
    (the core's rule for orifices), in a 0.12 m^2 element [0.08-0.14: up
    to the box's plan, about 0.45 x 0.27 m; it sets only the band of the
    element's own flow noise] with 0.03 m of box either side [0.02-0.05:
    the clean and dirty plenums round a flat panel].  Range: an oiled
    foam element at the 3.1 m/s face velocity of 0.44 kg/s through
    0.12 m^2 drops 0.1-0.6 kPa (its inertial, square-law term dominates
    above about 1 m/s, as Honda says); Honda's dry filter cost 4 kW of
    about 650 (0.6 %), about 0.6 kPa more.  Modelled because it is there;
    it damps the box, and the recording agrees: with it the real error
    falls from 3.2 to 2.9 dB (at 0.55 m primaries 3.2 to 2.4), the gate
    hardly moves (17/21 against 15/23).  Its value hardly matters inside
    the range (0.15 / 0.3 / 0.6 kPa: gate 16/21, 17/21, 19/22, means within
    0.1 dB; real error 3.0 / 2.9 / 2.8), so the middle is kept.
  * Runner (port + throttle + trumpet) 0.30 m x 50 mm at its shortest
    [0.15-0.30 m, 46-54 mm], throttle halfway.  CLASSIC CHOICE within 1 dB
    of the recording's best (the recording alone prefers 0.28 m, 2.5
    against 2.9 dB), the top of the range.  With the rest of this file: real error 2.9 dB at 0.30 m, 2.5 at
    0.28 m, 3.3 at 0.26 m (the phase-1 file, 0.22 m with its other values:
    4.4); 0.28 m is less like the classic (gate 17/28 against 17/21; the
    eight wide-open speeds 27/36 against 26/29), 0.26 m about as like (gate
    14/24, mean 5.8/9.2, against 17/21, mean 6.1/9.5; the eight speeds
    23/31 against 26/29) -- a wash, so the recording decides.  VIS: the
    trumpet half is on length channel 0; its length follows the tuning law
    L = 0.30 m x 18300 / rpm (shortest at race peak power), limited by a
    travel of 0.05 m [0.03-0.08; 30 mm on a 1992 Honda V12, Autosport
    forum].  That law holds each runner's quarter wave near order 0.9 from
    18300 down to about 15700 rpm; below, the travel ends and the
    resonance stands at about 230 Hz.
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
  Cylinders:
  * Charge spread at full throttle 0.05 [0.02-0.05].  CLASSIC CHOICE, the
    top of the range; worth little now: gate 17/21 at 0.03, 0.04 and 0.05,
    means 6.5/10.3, 6.2/9.8, 6.4/9.8 (0.02: 19/24); real error 3.0 / 2.9 /
    2.9.  (With 0.55 m primaries it was worth more: 22/28 against 26/28,
    the eight speeds' mean 6.3/11.0 against 6.8/12.1.)
  * Throttle tolerance: ten throttles at small openings do not pass equal
    air (individual throttle bodies need their linkage synchronised to
    balance the idle air).  Charge spread 0.05 + 0.15 x (1 - MAP) [plate
    term 0.05-0.15].  CLASSIC CHOICE, the top of the range: the gate's
    part-load point (5550 rpm, 25 %) is 14/16 (mean 10.4/14.8) against
    15/18 (11.1/16.1) at 0.10 and 17/20 (12.4/18.6) at 0.05; wide open it
    is nothing (MAP 1), so the real recording cannot tell.  The 0.2 cap is
    the core's allowed range; the spread reaches 0.18 at idle and 0.1925
    on the overrun (MAP 0.05).
  * Each cylinder burns the air its own runner delivered (follow_flow 1
    [0-1]: the physical case; 0 hands every cylinder the tables' mean).
    The airbox's standing waves feed the ten runners unequally (Honda sec.
    2.1.1-2.1.2: cylinder-to-cylinder air variance, interference between
    the banks).  At 0.55 m primaries the gate mean is 7.1/11.7 with it
    against 8.2/13.4 without (worst 16/33 against 21/30: order 1.5 at
    13875 rpm falls to -41 against the classic's -8, hopeless either way);
    at 0.53 m half of it (0.5) gives 18/23, mean 6.8/11.1, against 17/21,
    6.4/9.8 at 1.

WHERE IT IS HEARD FROM
  * chase (the default): the classic's chase camera, 6 m behind the car,
    1.2 m up, half a metre off the centre line (core_exhaust.CHASE).  The
    exits come out 7.1 m away at about 70 degrees to their axes, the inlet
    8.1 m, the block 7.3 m.
  * onboard: the camera on the roll hoop (core_exhaust.ONBOARD, y 1.8 m
    ahead of the rear, 0.95 m up), where Leo's real onboard was recorded:
    the inlet 0.32 m away, the exits 0.83 m, the block 0.85 m.  Re-swept
    with this file inside its ranges: real error 2.5-2.9 dB anywhere in
    y 1.7-1.8 / z 0.90-1.00, 4.7-6.6 further forward, so the default
    camera stands (no onboard() here).
  * The block (core_exhaust.block_where, a single-seater's default) does
    not show at either camera: 20 m further back changes nothing.

WHAT THIS GIVES (2026-11-16, the core of that day; dB)
  Chase camera, tools/v2_gate.py 7, worst band / worst main order at
  5550 rpm 25 %, 9250, 13875, 17020 rpm wide open: 14/16, 17/17, 6/21,
  11/8, overall 17/21; the phase-1 file through the same core 29/27
  (29/27, 25/25, 24/26, 17/18).  Mean over the scored bands / orders
  6.1/9.5 against 10.7/17.1 (scored against one cached classic run, as
  the sweeps above).
  * Order 2.5 leads wide open at all three speeds (-5 / -5 / -6 dB of
    total; classic -6 / -2 / -2); order 7.5 is -14 at 13875 rpm (classic
    -15), where every band is within 6 dB of the classic.  (A real V10
    heard leaving at Eau Rouge: order 2.5 over order 5 by about 7 dB --
    memory eauroge-flyby; here 18-20 dB, the classic 10-19.)
  * Still off: order 1.5 at 13875 / 17020 rpm, -28 / -17 against -8 / -9;
    order 0.5 and the band under 100 Hz at 9250 rpm, -24 / -24 against
    -7 / -7; the part-load point, order 1 -15 against -2 and order 1.5 -23
    against -7 (see NOT PRODUCIBLE); the top at 17020 rpm, 3.2-6.4 kHz -5
    against -16 (centroids wide open 1640-2640 Hz against 870-910).
  Onboard camera against Leo's real onboard: real error 2.9 dB, worst 11
  (the phase-1 file through the same core 4.4, worst 17).  At the clip's
  two medians, bands mean / main orders mean: 15871 rpm 3.0 / 3.2, 17442
  rpm 2.6 / 7.6 (phase-1 file 3.2 / 2.8 and 4.2 / 8.3; the classic's
  onboard view 2.0 / 1.9 and 2.8 / 6.0).  At 17442 rpm the intake's order 1
  is still v2's strongest line onboard (the clip: 20 dB under order 2.5),
  order 3 is 10 dB over the clip, and orders 4.5 / 5 / 7.5 are 9-12 dB
  short (-19 / -17 / -18 against -8 / -5 / -9): the airbox lights orders 1
  and 3 where the real car lights 1.5 and 4.5, a pattern set by the
  unpublished firing order.  The jet's share: neither the gate nor the
  real error moves without it; the error counted over every band and every
  order either side shows rises from 7.4 to 8.0.
  Drive, tools/v2_render.py 7 (levels.py, dB re full scale, raw /
  ear-weighted): full -12.5 / -13.8, lift -14.3 / -15.1 (the lift 1.8 /
  1.3 under full); idle -14.0 / -16.5, light -14.2 / -16.0.  Held at one
  speed on the physical meter the overrun still passes full load in places
  -- the core's overrun resonance (Core B, 2026-11-16), which this primary
  length feeds: a lift at 16650 rpm reads 127.9 against 123.9 dB SPL at
  full (0.50 m primaries: 125.8 against 124.1); the closed throttle held
  at 12225 rpm 127.2 against 122.4 (phase-1 values: 126.1 against 122.7).
  lines.py reads -28 / -23 dB in the start and idle windows (the rule:
  under -40); so did the phase-1 file on this core (-25 / -29).  Not a
  control tone: the drive idles at 3910-3916 rpm, where engine order 23
  sits on 1500 Hz; the family stands only +2 dB over its own neighbourhood
  (lines_peak.py), and at a held idle the +-1 Hz power at exactly
  k x 1500 Hz is no higher than 3-6 Hz beside it at 3880, 3913 and
  3950 rpm.  It is the bright idle: above 800 Hz holds -6 dB of the total.

NOT PRODUCIBLE, so NOT HERE: the classic's low body.  At full load its
order 0.5 sits at -7..-14 dB of total and order 1.5 at -6..-9; at part
load (5550 rpm, 25 %) its order 1 sits at -2 dB, 14 dB above the firing
lines, with a centroid of about 130 Hz.  It comes from a per-cylinder
personality of +-44 % amplitude and +-76 % decay keyed to mechanical
injection, which the 053 did not have, under a +9 dB shelf at 110 Hz.
Real cylinder spread (2-5 %, the plate term above) gives lines 25-40 dB
down; open pipes radiating as monopoles cannot carry the rest.  Where the
real onboard and the classic disagree the recording wins: its order 0.5 is
-21 / -25 dB under order 2.5 (16500-18500 / 15000-16500 rpm), not the
classic's -12.  The classic also paints one order profile, measured at
16500-18500 rpm, at every speed; below about 15000 rpm v2 is judged
against physics, not the classic.
"""
from __future__ import annotations

from ..core_exhaust import (CH_THROTTLE, EAR_HEIGHT, LOSS_NOISE, OPEN, ORIFICE, TAIL_NOISE,
                            VALVE, VALVE_NOISE, Network, _banks, circle, outlet, rated_air_flow)

# ---- exhaust (estimates; see the docstring)
PRIMARY = 0.53                   # CLASSIC CHOICE inside 0.45-0.65
PRIMARY_D = (0.038, 0.044)       # stepped halfway
PRIMARY_LOSS = 0.7               # dB/m at 1 kHz, beyond the core's visco-thermal
HEAT = (0.98, 0.95, 0.93, 0.92)  # primary a, primary b, collector, tail
COLLECTOR = (0.10, 0.060)
TAILPIPE = (0.30, 0.065)         # collector to exit, megaphone included
MEGAPHONE = (0.12, 0.086, 4)     # length, exit diameter, steps
OUTLET_X = 0.20                  # m either side of the centre line
OUTLET_HEIGHT = 0.55             # CLASSIC CHOICE inside 0.55-0.75
OUTLET_AHEAD = 1.1               # m ahead of the rear of the car
OUTLET_AXIS = (0.0, -0.259, 0.966)  # up and back, 15 degrees from vertical

# ---- intake (estimates)
BORE_PITCH = 0.106
AIRBOX_AREA = 0.05               # both halves together
RUNNER = (0.30, 0.050)           # at its shortest; CLASSIC CHOICE inside 0.15-0.30 (recording: 0.28)
RUNNER_LOSS = 0.3                # dB/m, beyond the core's visco-thermal
BOX_LOSS = 0.0
PLATE_HEADS = 0.3                # a wide-open butterfly, dynamic heads
PLATE_LINEAR = 0.03              # linear below this share of the rated runner flow
VIS_RPM = 18300.0                # race peak power: the runner at its shortest
VIS_TRAVEL = 0.05                # m
FILTER_KPA = 0.3                 # air filter loss at the rated air flow (square law)
FILTER_AREA = 0.12               # m^2, the element's face
FILTER_GAP = 0.03                # m of box either side of the element
SNORKEL = (0.40, 0.035)
INLET_RADIUS = 0.085
INLET_HEIGHT = 0.84
INLET_AHEAD = 2.1
INLET_ANGLE = 90.0               # side-on: see the docstring (core directivity)

# ---- cylinders (estimates)
BASE_SPREAD = 0.05               # charge spread wide open; CLASSIC CHOICE inside 0.02-0.05
PLATE_SPREAD = 0.15              # added at closed throttle; CLASSIC CHOICE inside 0.05-0.15
SPREAD_MAX = 0.2                 # the core's allowed range
FOLLOW_FLOW = 1.0                # each cylinder burns what its runner delivered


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
    """The roll-hoop inlet, a snorkel, the air filter, and a split airbox
    over the vee: one duct per bank, the five trumpets of that bank standing
    in it along the engine.  Each runner has its own throttle (an orifice on
    CH_THROTTLE) and a trumpet of variable length (length channel 0)."""
    n = Network(note="F2004: roll-hoop inlet, filter, split airbox, ten variable trumpets; "
                     "dimensions estimated", valve_noise=VALVE_NOISE)
    n.ear_height = EAR_HEIGHT
    a_run = circle(RUNNER[1])
    m = len(eng.cylinders)
    q_rated = rated_air_flow(eng)
    k_plate = PLATE_HEADS / (2.0 * n.density(0.0) * a_run * a_run)
    r_plate = PLATE_LINEAR * (q_rated / m) * k_plate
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
    # the filter element: the box's clean side, the element (a square-law
    # loss of FILTER_KPA at the rated air flow, linear below 3 % of it), the
    # dirty side under the snorkel
    x = n.pipe(front, FILTER_GAP, AIRBOX_AREA, 0.0, BOX_LOSS, name="clean side")
    k_filter = FILTER_KPA * 1.0e3 / (q_rated * q_rated)
    n.make(x, ORIFICE, k=k_filter, r=0.03 * k_filter * q_rated, throat=FILTER_AREA,
           noise=LOSS_NOISE)
    x = n.pipe(x, FILTER_GAP, AIRBOX_AREA, 0.0, BOX_LOSS, name="dirty side")
    x = n.pipe(x, SNORKEL[0], SNORKEL[1], 0.0, BOX_LOSS, name="snorkel")
    kw = outlet(0.0, INLET_HEIGHT, y=INLET_AHEAD, axis=(0.0, 1.0, 0.0))
    kw["angle_deg"] = INLET_ANGLE
    n.make(x, OPEN, radius=INLET_RADIUS, noise=TAIL_NOISE, **kw)
    return n


def cylinders(eng):
    """How the ten cylinders differ: the full-throttle spread, and each one
    burning the air its own runner delivered."""
    return dict(spread=BASE_SPREAD, follow_flow=FOLLOW_FLOW)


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
