"""Lamborghini Murcielago LP670-4 SV (6.5 V12, 60 degrees), preset "6".

FROM THE CAR (sources):
  * 6496 cc, bore 88 x stroke 89 mm, compression 11.0 (+-0.2):1, 670 PS at
    8000 rpm, 660 Nm at 6500 rpm; dry sump; Lamborghini LIE sequential
    multipoint injection, drive-by-wire.  [lambocars.com LP670-4 SV specs;
    supercarnostalgia.com LP670-4 SV; Wikipedia "Lamborghini Murcielago"]
  * Firing order 1-7-4-10-2-8-6-12-3-9-5-11, two in-line sixes at 60
    degrees; cylinders 1-6 one bank, 7-12 the other, numbered from the end
    opposite the power output.  Each bank fires every 120 degrees, each
    group of three (1-3, 4-6, 7-9, 10-12) every 240 degrees.  [kfz-tech.de
    Lamborghini V12 book project; enginehistory.org firing orders]  (The
    core takes the firing angles from the preset, which agree.)
  * The gearbox is ahead of the engine (Countach/Diablo layout), so the
    output end faces the cabin and cylinders 1 and 7 sit at the REAR, next
    to the catalysts.  [supercarnostalgia.com; classicandsportscar.com;
    Lamborghini media heritage text]  So groups 1-3 / 7-9 are the rear
    (near) groups and 4-6 / 10-12 the front (far) ones.
  * Four tubular manifolds, two 3-into-1 per bank (factory parts catalogue
    251.01-251.04 as read for core_exhaust.murcielago_exhaust; the
    Eurospares catalogue lists front and rear manifolds per side, e.g. rear
    left 07M253033A); the factory headers are tubular [Supersprint LP640
    and SV pages].
  * Per bank, as Supersprint describes the stock system (LP640 page):
    one catalyst with two outlets; "1->2 branching pipes, one branch going
    into the silencer, the other into the bypass valve"; ONE silencer unit
    ("bulky and heavy, 41 kg"); "2->1 collector pipes, one branch coming
    from the silencer, one from the bypass valve, converging into the
    tailpipes".  The aftermarket parts "collect the gas coming from the
    silencer/bypass pipes and from the bypass valves in two single exit
    pipes" and keep the OEM silencer's inlets and outlets [Supersprint
    LP640 page; the SV page lists right and left part sets, which fit
    per-bank exits]: so the silencer has one inlet and one outlet per bank,
    and each bank reaches the tail in its own exit pipe.
  * EUROPEAN specification: no secondary catalysts.  USA-spec cars carry
    factory secondary catalysts in the link pipes (Fabspeed / Elite
    Performance "secondary cat bypass" pipes: European cars came without
    them); the catalyst part numbers 07M251717H / 07M251718H on the
    Eurospares SV list are the USA ones.  The model is the European car.
  * The SV silencer is redesigned and lighter than the LP640's [newatlas
    SV launch], and the SV has a single central, "flat and extremely wide"
    tailpipe, wider and flatter than the LP640's [newatlas; supercarnostalgia;
    goauto Geneva 2009], "just above the two-level carbon diffuser" [evo,
    SV launch news].  Aftermarket SV kits fit two 120 mm tips in the central
    opening [Supersprint SV], so the opening is about 0.25-0.30 m wide.
  * Variable-geometry intake with three modes made by two butterflies (one
    in the plenum, one in a bypass duct) worked by the LIE units; left and
    right carbon airboxes (left lower airbox 07M133837B); continuous VVT on
    intake and exhaust.  [autotrader.co.nz LP640 review; autozine;
    newatlas; SAE 2005-24-095 (Ceccarani et al., Lamborghini R&D);
    Eurospares SV intake snippets]  No switching speeds are published.
  * The bypass valve follows rpm and throttle in auto mode; Corsa makes it
    louder.  [paramount-performance; teamspeed forum]  No speed published.
  * The Murcielago's factory headers are "closer to equal length" than the
    early Diablo's (FerrariChat thread "Early Diablo headers": one forum
    reply, qualitative, LOW confidence).  Most production headers are not
    truly equal length (general header practice).
  * General catalyst sizing: "The catalytic converter monolith volume is
    typically 0.5 to 1 times of the engine swept volume" [NPTEL (IIT
    Kanpur), Emission Control for SI Engines, lecture 21, Engine Exhaust
    Aftertreatment] -- 1.62-3.25 l for each bank's converter here.

ESTIMATED (nothing published; each with its plausible range).  [C] marks a
value CHOSEN INSIDE ITS RANGE TO RESEMBLE THE CLASSIC (Leo, 2026-11-16:
"keeping it real enough, make these cars resemble the classic"); there is
no recording of this car, so the classic voice is the reference inside the
real ranges.  What each [C] choice does is listed under CHOSEN TO RESEMBLE
THE CLASSIC.
  * bore pitch BORE_PITCH 0.10 m (0.095-0.11; 88 mm bores);
  * primaries: bore PRIMARY_D 45 mm [C] (38-45), mean length 0.42 m
    (0.35-0.50);
  * COLLECTOR PLACEMENT (one assumption, from which both numbers below
    follow): each 3-into-1 collector sits at the rear (catalyst) end of its
    group, the usual packaging when the catalysts are behind the engine;
      - so the far group's collector is three bore pitches further from the
        catalyst: GROUP_OFFSET = 3 x BORE_PITCH = 0.30 m (0.285-0.33);
        (the other consistent placement, both collectors mid-bank, gives
        about 0 and reverses the primary pattern of the rear group);
      - and inside a group the straight-line port-to-collector distances
        differ by one bore pitch per cylinder, of which the header designer
        equalises the fraction EQUALISED = 0.75 (0.5-1.0: "closer to equal
        length", not equal), leaving PRIMARY_STEP = 0.025 m per cylinder
        (0-0.05), the cylinder nearest the collector shortest.  This is the
        weakest-founded number of the file and the largest single lever on
        the sub-orders (step 0 removes most of order 0.5);
  * manifolds (collector to catalyst) mean MANIFOLD_MEAN 0.45 m [C]
    (0.25-0.45), 51 mm;
  * catalyst, one brick per bank, sized from the rule above: volume
    1.62-3.25 l, frontal area CAT_AREA_X 4-6 x the link pipe (124-152 mm
    across), length CAT_LEN 0.10-0.20 m, the three tied by the volume.
    (Phase 1 had 3 x and 0.08-0.15 m, 0.7-1.4 l: under the rule.  A 3 x
    brick holding the rule's volume would be 0.18-0.36 m long, and its
    400 cpsi channels would drop 25-50 kPa at full power by the laminar
    law -- too much for a 670 PS engine -- so the brick gets wider, not
    longer.)  Chosen: 5 x, 0.20 m [C] (3.0 l, 0.93 x the bank's swept
    volume); wall loss 40 dB/m at 1 kHz (narrow-channel visco-thermal loss,
    core_exhaust's catalyst); flow resistance CAT_R 2e4 (1-3e4: 3-9 kPa at
    the rated ~0.3 kg/s per bank).  Open item: by the laminar law
    (Shah-London, 400 cpsi, as aventador._brick_kpa) this 5 x, 0.20 m brick
    drops 10-15 kPa at 0.21-0.30 kg/s per bank, i.e. r about 5e4; the
    phase-2 audit measured CAT_R 5e4 at J 59.9 (worst 25/27) against 61.6
    here.  The brick's acoustic pipe is its full frontal area (100 % open;
    core_exhaust's A3 brick uses 75 %, which here gives J 62.6-62.7, worst
    22-24 / 27-28);
  * link pipes 62 mm (factory catalogue outlet, as read for core_exhaust);
    their lengths are nominal +-30 % (no drawing): cat outlet CAT_OUT_LEN
    0.10 (0.07-0.13, nominal), to the silencer TO_BOX_LEN 0.455 [C]
    (0.245-0.455), silencer pipe BOX_OUT_LEN
    0.175 [C] (0.175-0.325), bypass in 0.12, bypass 0.40, the 2-into-1
    joins JOIN_LEN 0.035 [C] (0.035-0.065), exit pipes EXIT_LEN 0.175 [C]
    (0.175-0.325);
  * the silencer: one unit with a half per bank, BOX_L 25 l in all [C]
    (25-45: lighter than the LP640's 41 kg box), 0.25 m long, lined; the
    internal connection between the halves is unknown (separate halves
    here; fully shared, SHARED_BOX, is the other end of the range);
  * bypass valves: core_exhaust's butterfly (open 0.4 dynamic heads,
    0.2-0.6; shut, a 30 dB leak, 20-40).  Schedule: open above FLAP_RPM
    3500 rpm (2500-4500) with the pedal down -- load at least
    FLAP_RPM_LOAD 0.3 (0.2-0.5) -- or at any speed above 60 % load; a shut
    throttle keeps them shut.  "Follows rpm and throttle" (above) is read as
    BOTH; phase 1 read it as either, which left the valves open on a
    closed-throttle overrun (see THE OVERRUN);
  * the tip: both exit pipes end in one flat shell TIP_W x TIP_H =
    0.28 x 0.09 m (width 0.25-0.30 from the opening; height 0.07-0.11, an
    estimate of "flat"), TIP_LEN 0.08 m long [C] (0.08-0.25).  The shell is
    a pipe of the slot's area and its mouth an open end of the equal-area
    radius (0.090 m), so end mass and radiation resistance are consistent
    with the pipe that feeds them.  The core has a circular piston's
    directivity; the angle given to it is the one at which a circular
    piston of that radius rolls off like the 0.28 x 0.09 m rectangle does
    toward the listener, matched to second order in k (2J1(x)/x ~
    1 - x^2/8 against sinc(u) sinc(v) ~ 1 - (u^2 + v^2)/6).  The other end
    of the range -- the two 62 mm pipes reaching the mouth themselves --
    would be two open ends of radius 0.031 m;
  * the tip centre TIP_HEIGHT 0.50 m above the road [C] (0.35-0.50: just
    above the diffuser), pointing straight back; every open end is placed
    by core_exhaust.outlet() from the listener being built for (default:
    the classic's chase camera, 6 m behind the car, 0.5 m off the centre
    line, ear 1.2 m);
  * cylinders: random charge spread SPREAD_WOT 2.5 % at full load (2-3 %:
    the injector and combustion share of the 2-5 % an EFI engine shows --
    the air share is now computed, see the plenum) plus 2 % x (1 - MAP)
    at part throttle (0-5 %: plate and port tolerances); the charge of each
    cylinder follows what it breathes through its own runner (follow_flow
    1: physics, not a level); NO per-cylinder trims (none is known); block
    paths: the core's default 2 dB lognormal spread (1-4 dB); full-load COV
    of IMEP 1.2 % (1-3 %), which also drives the core's entropy waves;
  * the block's radiating centre 1.3 m ahead of the rear (1.2-1.7: the
    V12's middle, its rear end near the rear axle) and 0.50 m up
    (0.40-0.60), as core_exhaust's mid-engine default;
  * intake: two half plenums of 6 l (4-9), each six bore pitches long, its
    six runners (0.35 m, 0.25-0.45; 48 mm, 44-52) joining it where their
    cylinders sit (the plenum's waves reach each cylinder at its own
    place, so the air share differs from cylinder to cylinder: 1.4-6.6 %
    standard deviation at full load, 3.2 % at part load in this model); one
    70 mm throttle per
    bank (60-80; the number of throttle bodies is not confirmed) feeding
    its half at THROTTLE_END = the rear end [C] (rear, middle or front;
    an assumption: no source gives the throttle position or count); an 80 mm balance duct (70-90) through the plenum
    flap (the same butterfly as the bypass valves), open above 5000 rpm
    (3500-6000); two airboxes of 7 l (5-10); mouths 110 mm (90-130) 0.9 m
    either side of the centre, 1.8 m ahead of the tail (1.5-2.2), 0.9 m up
    (0.6-1.1), facing outward; the bypass-duct flap is not drawn;
  * jet mixing noise (core: Lighthill at its literature constant) is left
    off: at the gate's four points it moves nothing (measured on this
    file: every band and order the same, one centroid 1 Hz);
  * NOT MODELLED: the body's shielding of the intake mouths from a listener
    behind the car (my estimate 5-15 dB); the core radiates them as
    free-field monopoles.

CHOSEN TO RESEMBLE THE CLASSIC.  Scored as tools/v2_gate.py scores (its
four points) against the classic's mean of three runs; J = mean of the
worst band and worst main order + mean of the per-point worsts + the RMS
of every prominent band/order difference + 10 x the centroid distance in
octaves (lower = more like the classic).  Each line gives what putting that
one value back to its phase-1 value does (leave-one-out from the final
file; worst band / worst main order in dB):
  * THROTTLE_END = the rear end (rear / middle / front; an assumption,
    above): middle J +2.8 (worst 20/31), front J +11.6
    (32/32);
  * the catalyst, CAT_AREA_X 5 and CAT_LEN 0.20 m (area 4-6 x, length
    0.10-0.20 m, volume 1.62-3.25 l; here 3.0 l): against the middle of
    that region (5 x, 0.15 m) J +1.2 (23/28); against phase-1's 3 x 0.12 m
    brick, which is under the sizing rule, J +10.3 (24/30) -- the longer
    brick absorbs more (40 dB/m), which darkens the top as the classic is
    dark there;
  * TIP_LEN 0.08 m (0.08-0.25): J +5.2 (25/29);
  * TO_BOX_LEN 0.455 m (0.245-0.455): J +5.1 (29/29);
  * EXIT_LEN 0.175 m (0.175-0.325): J +5.0 (27/28);
  * BOX_OUT_LEN 0.175 m (0.175-0.325): J +3.8 (26/28);
  * BOX_L 25 l (25-45): J +2.4 (25/27);
  * MANIFOLD_MEAN 0.45 m (0.25-0.45): J +1.7 (24/27);
  * PRIMARY_D 45 mm (38-45): J +1.7 (24/27);
  * JOIN_LEN 0.035 m (0.035-0.065): J +1.4 (24/28);
  * TIP_HEIGHT 0.50 m (0.35-0.50): J +0.8 (24/28).
  With all of them: J 61.6, worst 23/27 (the phase-1 file on this core:
  J 112.2, worst 43/50).  Searched inside the ranges (this session's
  coordinate search, and this phase's earlier one-at-a-time sweeps) and
  left at their nominal values because they moved J by less than 1 (or
  the wrong way):
  the bypass-in length, the catalyst resistance, the cat outlet length,
  the primaries' mean length and EQUALISED (1.0 costs J +10), the silencer
  length, the bypass length, SHARED_BOX, the tip's width and height, the
  valve leak and loss, the block's place, the random spread (2.5 % against
  3 %: J -0.07), the plate spread, COV, the whole intake's dimensions and
  places, the plenum-flap speed, jet noise.  Not a choice: the plenum
  along the bank is the real geometry; phase-1's lumped plenum (all six
  runners at one node) would cost J +16.5 (worst order 48).

THE OVERRUN.  The bypass valves now stay shut on a closed throttle (the
schedule above).  Drive render (tools/v2_render.py, levels.py sections,
dBFS raw / ear-weighted, 2026-11-16): full -12.06 / -16.86, lift -15.03 /
-24.72, so the lift is 2.97 dB (raw) and 7.85 dB (ear-weighted) under full
load; the core's meter reads full load 94.8-102.8 dB SPL at the chase
camera and the lift 82.7-91.7.  The same file with phase-1's either-or
schedule (valves open on the lift above 3500 rpm): lift -0.94 dB raw but
+0.88 dB ear-weighted against full load, 94.7-95.3 dB SPL -- the lift then
played as loud as full load, through the open bypasses.  (The classic's
own lift is 1.23 dB above its full load raw, 0.56 dB under it
ear-weighted.)

AGAINST THE CLASSIC (tools/v2_gate.py 6, core ABI 7, both voices at the
chase camera, 2026-11-16): worst band 24 dB, worst main order 27 dB (the phase-1 file
on this core: 43 / 50).  Per point, worst band / worst main order, v2
centroid against the classic's:
  * 2430 rpm, throttle 0.25 (valves shut): 6 / 17, 98 Hz against 118;
  * 4050 rpm WOT: 17 / 27, 224 Hz against 182;
  * 6075 rpm WOT: 19 / 18, 521 Hz against 434;
  * 7452 rpm WOT: 24 / 24, 570 Hz against 240.
At the start of this tuning the centroids were 274 / 418 / 1373 / 1292 Hz.

STILL UNLIKE THE CLASSIC (by numbers, this file against the classic):
  1. The low-order body.  Order 0.5 at 6075 / 7452 rpm is -26 / -27
     (classic -8 / -4), order 1 -17 / -21 (-8 / -5), the band below 100 Hz
     -26 / -27 (-7 / -4); order 2 at 2430 / 4050 rpm is -21 / -29 (-5 /
     -2).  Here those lines come only from real differences between the
     cylinders: the primary step (0.025 m), the plenum's breathing split
     (std 1.4-6.6 % at full load, 3.2 % at part load in this model; with
     the random part 6.0 / 5.2 / 3.3 / 6.8 % at the four gate points
     (2430 rpm part load, 4050, 6075, 7452 rpm), above the 2-5 % typical
     of EFI at three of them; at 4050 and 7452 rpm the plenum's own
     resonance splits each bank: cylinders
     3 / 9 +10.5 %, 5-6 / 11-12 -6..-8.5 % at 7452 rpm) and the 2.5 %
     random spread.  An open end radiates d(flow)/dt, so for equal flow
     amplitude order 0.5 sits 21.6 dB under order 6.  The classic makes its
     body with a cylinder spread of +-30 % loudness and +-52 % decay
     (cyl_spread 0.55, 6-10x a real EFI spread), a block layer that
     radiates down to 62 Hz (a real block does not, and a V12 has no free
     1st/2nd-order forces), two low shelves (+6 dB, +9 dB at 110 Hz) that
     are EQ, and near in-duct pressure.  None of those are drawn here.
  2. The rasp: orders the gate does not score (classic under -15 dB) are
     much stronger in v2: 4.5 at 4050 / 6075 / 7452 rpm -7 / -2 / -12
     (classic -26 / -29 / -34); 4 and 5 at 7452 rpm -10 / -16 (-35 / -33);
     5 at 4050 rpm -18 (-39); 1 at 2430 rpm -12 (-24).  Causes: the 0.30 m
     group-to-catalyst offset that follows from the collector placement
     leaves the odd multiples of 1.5 uncancelled at each bank's catalyst;
     the plenum split above modulates the pair rate (order 3) and puts
     lines at 3 +- 0.5 k (4, 4.5, 5 at 7452 rpm).  Mean worst unscored
     excess over the four points: 21.9 dB (27.1 at the start).
  3. Brightness.  At 7452 rpm the 0.8-1.6 kHz band is -11 dB (classic
     -25); at 4050 rpm the top is too dark instead, 1.6-3.2 kHz -35 (-18).
     At 6 m the straight-back tip is about 8 degrees off its axis (the
     listener 0.5 m aside and 0.7 m above it), so it beams (core);
     shear-layer refraction is not modelled.
  4. No real recording of this car exists, so whether the real SV has more
     low-order body than this physics can only be settled by one taken
     from behind the car.
"""
from __future__ import annotations

import math

from ..core_exhaust import (CH_FLAP, CH_FREE, CH_THROTTLE, LOSS_NOISE, OPEN, ORIFICE, SHUT,
                            TAIL_NOISE, VALVE, VALVE_NOISE, EAR_HEIGHT, Network,
                            active_listener, circle, outlet)

# ---- exhaust estimates (ranges in the docstring; C = chosen inside its
#      range to resemble the classic, see CHOSEN TO RESEMBLE THE CLASSIC)
BORE_PITCH = 0.10
PRIMARY_D = 0.045               # C [0.038-0.045]
PRIMARY_MEAN = 0.42
EQUALISED = 0.75
PRIMARY_STEP = (1.0 - EQUALISED) * BORE_PITCH          # 0.025 m
GROUP_OFFSET = 3.0 * BORE_PITCH                         # 0.30 m
MANIFOLD_MEAN = 0.45            # C [0.25-0.45]
LINK_D = 0.062
OUTLET_D = 0.051
CAT_AREA_X = 5.0                # C [4-6] brick frontal area / link-pipe area
CAT_LEN = 0.20                  # C [0.10-0.20], volume 1.62-3.25 l (here 3.0 l)
SEC_CAT = False                 # European car; USA cars: True
SEC_CAT_LEN = 0.10
BOX_L = 25.0                    # C [25-45], both halves together
TIP_W = 0.28
TIP_H = 0.09
TIP_LEN = 0.08                  # C [0.08-0.25]
TIP_HEIGHT = 0.50               # C [0.35-0.50]
TIP_MERGED = True               # False: the two pipes reach the mouth
MID_BANK = False                # range end: both collectors mid-bank
SHARED_BOX = False              # range end: one volume shared by both banks
TO_BOX_LEN = 0.455              # C [0.245-0.455]
BOX_LEN = 0.25
BOX_OUT_LEN = 0.175             # C [0.175-0.325]
BYPASS_LEN = 0.40
EXIT_LEN = 0.175                # C [0.175-0.325]
CAT_R = 2.0e4
CAT_OUT_LEN = 0.10
BYPASS_IN_LEN = 0.12
JOIN_LEN = 0.035                # C [0.035-0.065]
FLAP_RPM = 3500.0
FLAP_RPM_LOAD = 0.3             # [0.2-0.5]: the pedal the speed rule needs
FLAP_LOAD = 0.6
FLAP_K = 0.4
FLAP_TL_DB = 30.0
JET = False

# ---- cylinders
SPREAD_WOT = 0.025              # [0.02-0.03]: what is not the plenum's air
SPREAD_PLATE = 0.02
FOLLOW_FLOW = 1.0

# ---- intake estimates
HALF_PLENUM_L = 6.0
THROTTLE_D = 0.070
AIRBOX_L = 7.0
MOUTH_D = 0.110
MOUTH_X = 0.9
MOUTH_Y = 1.8
MOUTH_H = 0.9
RUNNER_LEN = 0.35
RUNNER_D = 0.048
PLENUM_LEN = 0.40               # (the lumped form only)
PLENUM_LUMPED = False           # True: the phase-1 form, all runners at one node
THROTTLE_END = "rear"           # C [rear, middle, front]: where each throttle feeds its half
BALANCE_D = 0.080
PLENUM_FLAP_RPM = 5000.0
CH_PLENUM = CH_FREE[0]

# ---- combustion and the block
CCV_FULL = 0.012                # core_voice.burn's full-load COV of IMEP [0.01-0.03]
BLOCK_Y = 1.3                   # [1.2-1.7]; = core_exhaust.BLOCK_LAYOUT["mid"]
BLOCK_Z = 0.50                  # [0.40-0.60]


def _groups():
    """Per bank: the rear (near) group and the front (far) group, each
    ordered from the rear forward (cylinder 1 / 7 rearmost)."""
    return [([0, 1, 2], [3, 4, 5]), ([6, 7, 8], [9, 10, 11])]


def _slot_angle(dist, height):
    """The angle to give the core's circular piston (equal-area radius) so
    that it rolls off toward the listener being built for (by default the
    chase camera) like the TIP_W x TIP_H rectangle: second-order match,
    x^2/8 = (u^2 + v^2)/6."""
    L = active_listener()
    dx = L.x                             # the tip is on the centre line
    dz = L.z - height
    sx, sz = dx / dist, dz / dist        # direction cosines off the axis
    a = math.sqrt(TIP_W * TIP_H / math.pi)
    rect = math.sqrt((0.5 * TIP_W * sx) ** 2 + (0.5 * TIP_H * sz) ** 2)
    s = math.sqrt(4.0 / 3.0) * rect / a
    return math.degrees(math.asin(min(s, 1.0)))


def exhaust(eng):
    n = Network(note="Murcielago SV (EU): per-bank layout after Supersprint's description "
                     "of the stock system; lengths estimated (see v2cars/murcielago.py)")
    n.flap_rpm, n.flap_load = FLAP_RPM, FLAP_LOAD
    n.ear_height = EAR_HEIGHT
    a_pri, a_out, a_link = circle(PRIMARY_D), circle(OUTLET_D), circle(LINK_D)
    half_area = 0.5 * BOX_L * 1.0e-3 / BOX_LEN
    exits = []
    for bank, (rear, front) in enumerate(_groups()):
        cat_in = n.node()
        for g, cyls in enumerate((rear, front)):
            y = n.node()
            # collector at the rear end of the group: the rearmost cylinder
            # of the group has the shortest primary (MID_BANK: the rear
            # group's collector at its front end, both mid-bank)
            for j, k in enumerate(cyls):
                jj = (2 - j) if (MID_BANK and g == 0) else j
                length = PRIMARY_MEAN + PRIMARY_STEP * (jj - 1)
                n.join(n.node(VALVE, index=k), y, length, a_pri, 1.0, 4.0,
                       name="primary %d" % (k + 1))
            off = 0.0 if MID_BANK else GROUP_OFFSET
            ln = MANIFOLD_MEAN + (0.5 if g == 1 else -0.5) * off
            n.join(y, cat_in, max(ln, 0.05), a_out, 0.95,
                   name="manifold %d%s" % (bank + 1, "rf"[g]))
        x = n.pipe(cat_in, CAT_LEN, CAT_AREA_X * a_link, 0.86, 40.0, name="catalyst %d" % (bank + 1))
        n.make(x, ORIFICE, r=CAT_R)
        split = n.pipe(x, CAT_OUT_LEN, a_link, 0.80, name="cat out %d" % (bank + 1))
        # silencer branch: link pipe, (secondary cat on USA cars), the
        # bank's half of the silencer
        y = n.pipe(split, TO_BOX_LEN, a_link, 0.70, name="to silencer %d" % (bank + 1))
        if SEC_CAT:
            y = n.pipe(y, SEC_CAT_LEN, 3.0 * a_link, 0.66, 40.0, name="secondary cat %d" % (bank + 1))
            n.make(y, ORIFICE, r=2.0e4)
            y = n.pipe(y, 0.05, a_link, 0.64, name="sec cat out %d" % (bank + 1))
        if SHARED_BOX:
            if bank == 0:
                box = n.node()
                box_out = n.node()
            n.loss(y, (1.0 - a_link / half_area) ** 2, a_link, 0.6)
            n.join(y, box, BOX_LEN, half_area, 0.55, 12.0, name="silencer %d" % (bank + 1))
            y = n.pipe(box_out, BOX_OUT_LEN, a_link, 0.48, name="silencer pipe %d" % (bank + 1))
            if bank == 1:
                n.join(box, box_out, 0.02, 2.0 * half_area, 0.55, name="silencer core")
        else:
            y = n.chamber(y, a_link, BOX_LEN, half_area, 0.55, 12.0, name="silencer %d" % (bank + 1))
            y = n.pipe(y, BOX_OUT_LEN, a_link, 0.48, name="silencer pipe %d" % (bank + 1))
        # bypass branch: the valve (core_exhaust's butterfly: 0.4 heads
        # open, its leak when shut), then straight on
        z = n.pipe(split, BYPASS_IN_LEN, a_link, 0.75, name="bypass in %d" % (bank + 1))
        n.butterfly(z, a_link, 0.7, k_open=FLAP_K, channel=CH_FLAP, tl_db=FLAP_TL_DB)
        z = n.pipe(z, BYPASS_LEN, a_link, 0.65, name="bypass %d" % (bank + 1))
        # the bank's 2-into-1 collector pipe and its exit pipe
        col = n.node()
        n.join(y, col, JOIN_LEN, a_link, 0.50, name="silencer join %d" % (bank + 1))
        n.join(z, col, JOIN_LEN, a_link, 0.55, name="bypass join %d" % (bank + 1))
        exits.append(n.pipe(col, EXIT_LEN, a_link, 0.45, name="exit pipe %d" % (bank + 1)))
    n.jet = JET
    if TIP_MERGED:
        # both exit pipes end in the one flat tip shell
        a_tip = TIP_W * TIP_H
        shell = n.node()
        for i, y in enumerate(exits):
            n.join(y, shell, JOIN_LEN, a_link, 0.45, name="into tip %d" % (i + 1))
        x = n.pipe(shell, TIP_LEN, a_tip, 0.42, name="tip shell")
        where = outlet(0.0, TIP_HEIGHT)
        where["angle_deg"] = _slot_angle(where["distance"], TIP_HEIGHT)
        n.make(x, OPEN, radius=math.sqrt(a_tip / math.pi), noise=TAIL_NOISE, **where)
    else:
        for i, y in enumerate(exits):
            side = 0.06 if i == 0 else -0.06
            n.make(y, OPEN, radius=0.5 * LINK_D, noise=TAIL_NOISE, **outlet(side, TIP_HEIGHT))
    return n


def _half_plenum(n, bank, a_run, a_thr):
    """One bank's half plenum along the bank: its six runners join it at
    their own places, one bore pitch apart (cylinder 1 / 7 at the rear end),
    so each cylinder breathes against the plenum's waves where it sits;
    the throttle feeds it at THROTTLE_END through a 0.05 m neck.  Returns
    (the node the throttle orifice is, the plenum's middle)."""
    span = 6.0 * BORE_PITCH
    a_plen = HALF_PLENUM_L * 1.0e-3 / span
    # places along the plenum: the two ends, the six runners, the middle
    places = sorted({0.0, span, 0.5 * span} | {(j + 0.5) * BORE_PITCH for j in range(6)})
    node = {x: n.node() for x in places}
    for i, (x0, x1) in enumerate(zip(places, places[1:])):
        n.join(node[x0], node[x1], x1 - x0, a_plen, 0.0, 2.0,
               name="plenum %d.%d" % (bank + 1, i + 1))
    for j in range(6):
        k = 6 * bank + j
        n.join(n.node(VALVE, index=k), node[(j + 0.5) * BORE_PITCH], RUNNER_LEN, a_run, 0.0,
               2.0, name="runner %d" % (k + 1))
    feed = {"rear": 0.0, "middle": 0.5 * span, "front": span}[THROTTLE_END]
    x = n.pipe(node[feed], 0.05, a_thr, 0.0, name="throttle neck %d" % (bank + 1))
    return x, node[0.5 * span]


def intake(eng):
    """Two airboxes, two throttles, two half plenums joined through the
    plenum flap (CH_PLENUM)."""
    n = Network(note="Murcielago SV intake: two airboxes and the plenum flap (sourced); "
                     "dimensions estimated", valve_noise=VALVE_NOISE)
    n.ear_height = EAR_HEIGHT
    a_run = circle(RUNNER_D)
    a_thr = circle(THROTTLE_D)
    k_each = 0.3 / (2.0 * 1.18 * a_thr * a_thr)
    # two throttles in parallel, each half the flow: the operating point's
    # scale applies to the total flow
    n.throttle_k = 0.25 * k_each
    halves = []
    for bank in range(2):
        if PLENUM_LUMPED:
            # (phase-1 form: all six runners at one node)
            plenum = n.node()
            for k in range(6 * bank, 6 * bank + 6):
                n.join(n.node(VALVE, index=k), plenum, RUNNER_LEN, a_run, 0.0, 2.0,
                       name="runner %d" % (k + 1))
            x = n.pipe(plenum, PLENUM_LEN, HALF_PLENUM_L * 1.0e-3 / PLENUM_LEN, 0.0, 2.0,
                       name="plenum %d" % (bank + 1))
            halves.append(plenum)
        else:
            x, mid = _half_plenum(n, bank, a_run, a_thr)
            halves.append(mid)
        n.make(x, ORIFICE, k=k_each, r=0.02 * k_each, index=CH_THROTTLE, throat=a_thr,
               noise=LOSS_NOISE)
        x = n.pipe(x, 0.35, a_thr, 0.0, name="duct %d" % (bank + 1))
        x = n.chamber(x, a_thr, 0.30, AIRBOX_L * 1.0e-3 / 0.30, 0.0, 8.0,
                      a_out=circle(MOUTH_D), name="airbox %d" % (bank + 1))
        x = n.pipe(x, 0.25, circle(MOUTH_D), 0.0, name="snorkel %d" % (bank + 1))
        side = 1.0 if bank == 0 else -1.0
        n.make(x, OPEN, radius=0.5 * MOUTH_D, noise=TAIL_NOISE,
               **outlet(side * MOUTH_X, MOUTH_H, y=MOUTH_Y, axis=(side, 0.0, 0.0)))
    # the balance duct through the plenum flap (core_exhaust's butterfly)
    a_bal = circle(BALANCE_D)
    y = n.pipe(halves[0], 0.15, a_bal, 0.0, name="balance 1")
    n.butterfly(y, a_bal, 0.0, k_open=FLAP_K, channel=CH_PLENUM, tl_db=FLAP_TL_DB)
    n.join(y, halves[1], 0.15, a_bal, 0.0, name="balance 2")
    return n


def cylinders(eng):
    return dict(spread=SPREAD_WOT, follow_flow=FOLLOW_FLOW)


def block(eng):
    return dict(y=BLOCK_Y, z=BLOCK_Z)


def burn(eng, rpm, load):
    from .. import core_voice
    ca50, burn_deg, ccv = core_voice.burn(eng, rpm, load)
    # core_voice.burn's full-load COV is 1.2 %; this car's estimate replaces it
    return ca50, burn_deg, ccv - 0.012 + CCV_FULL


def flap_open(rpm, load):
    """The bypass valves' schedule: open above FLAP_RPM with the pedal down
    (load at least FLAP_RPM_LOAD), or at any speed above FLAP_LOAD; a shut
    throttle -- the overrun -- keeps them shut."""
    return (rpm >= FLAP_RPM and load >= FLAP_RPM_LOAD) or load >= FLAP_LOAD


def operating(sim, op):
    rpm = op["rpm"]
    mapf = op["p_intake"] / 101325.0
    op["spread"] = SPREAD_WOT + SPREAD_PLATE * max(1.0 - mapf, 0.0)
    ori = list(op["orifice"])
    ori[CH_PLENUM] = 1.0 if rpm >= PLENUM_FLAP_RPM else SHUT
    # replaces core_voice's either-or rule for CH_FLAP (same load measure)
    ori[CH_FLAP] = 1.0 if flap_open(rpm, float(sim._charge_rel(mapf))) else SHUT
    op["orifice"] = ori
    return op
