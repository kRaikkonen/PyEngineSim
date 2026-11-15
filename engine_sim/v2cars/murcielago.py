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
    tailpipes".  The SV aftermarket parts "collect the gas coming from the
    silencer/bypass pipes and from the bypass valves in two single exit
    pipes" and keep the OEM silencer's inlets and outlets [Supersprint SV
    page]: so the silencer has one inlet and one outlet per bank, and each
    bank reaches the tail in its own exit pipe.
  * EUROPEAN specification: no secondary catalysts.  USA-spec cars carry
    factory secondary catalysts in the link pipes (Fabspeed / Elite
    Performance "secondary cat bypass" pipes: European cars came without
    them); the catalyst part numbers 07M251717H / 07M251718H on the
    Eurospares SV list are the USA ones.  The model is the European car.
  * The SV silencer is redesigned and lighter than the LP640's [newatlas
    SV launch], and the SV has a single central, "flat and extremely wide"
    tailpipe, wider and flatter than the LP640's [newatlas; supercarnostalgia;
    goauto Geneva 2009], "just above the two-level carbon diffuser" [evo SV
    review].  Aftermarket SV kits fit two 120 mm tips in the central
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

ESTIMATED (nothing published; each with its plausible range):
  * bore pitch BORE_PITCH 0.10 m (0.095-0.11; 88 mm bores);
  * primaries 41 mm bore (38-45), mean 0.42 m (0.35-0.50);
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
  * catalyst brick 0.12 m (0.08-0.15) at 3x the link area, r 2e4 (1-3e4);
  * link pipes 62 mm (factory catalogue outlet, as read for core_exhaust),
    link lengths +-30 %;
  * the silencer: one unit with a half per bank, 15 l each (total 30 l,
    25-45), lined; the internal connection between the halves is unknown
    (separate halves here; fully shared is the other end of the range);
  * bypass valves open above 3500 rpm or 60 % load (2500-4500 rpm);
  * the tip: both exit pipes end in one flat shell TIP_W x TIP_H =
    0.28 x 0.09 m (width 0.25-0.30 from the opening; height 0.07-0.11, an
    estimate of "flat"), TIP_LEN 0.15 m long (0.08-0.25).  The shell is a
    pipe of the slot's area and its mouth an open end of the equal-area
    radius (0.090 m), so end mass and radiation resistance are consistent
    with the pipe that feeds them.  The core has a circular piston's
    directivity; the angle given to it is the one at which a circular
    piston of that radius rolls off like the 0.28 x 0.09 m rectangle does
    toward this listener, matched to second order in k (2J1(x)/x ~
    1 - x^2/8 against sinc(u) sinc(v) ~ 1 - (u^2 + v^2)/6).  The other end
    of the range -- the two 62 mm pipes reaching the mouth themselves --
    would be two open ends of radius 0.031 m;
  * the tip centre TIP_HEIGHT 0.42 m above the road (0.35-0.50: just above
    the diffuser), pointing straight back, heard from the standard listener
    (core_exhaust.outlet);
  * cylinder-to-cylinder charge: random spread 3 % at full load (2-5 % for
    EFI) plus 2 % x (1 - MAP) at part throttle (0-5 %: plate and port
    tolerances); the charge of each cylinder follows what it breathes
    through its own runner (follow_flow 1: physics, not a level); NO
    per-cylinder trims (none is known); block paths: the core's default
    2 dB lognormal spread;
  * intake: two half plenums of 6 l (4-9), joined by a balance duct through
    the plenum flap, one 70 mm throttle per bank (60-80; the number of
    throttle bodies is not confirmed), two airboxes of 7 l (5-10), mouths
    110 mm (90-130) 0.9 m either side of the centre, 1.8 m ahead of the
    tail (1.5-2.2), 0.9 m up (0.6-1.1), facing outward; the plenum flap
    opens above 5000 rpm (3500-6000); the bypass-duct flap is not drawn.
  * NOT MODELLED: the body's shielding of the intake mouths from a listener
    behind the car (my estimate 5-15 dB); the core radiates them as
    free-field monopoles.

AGAINST THE CLASSIC (tools/v2_gate.py 6, core ABI 5 with shocks, 2026-11-15):
worst band 46 dB, worst main order 52 dB -- this file does NOT resemble
the classic, and no number inside its ranges makes it do so.
  * 2430 rpm, throttle 0.25: centroid 432 Hz (classic 117); 400-800 Hz
    holds most of the power (-1 dB, classic -21); order 12 at -6 (classic
    -24), order 2 at -30 (classic -4), order 1.5 at -21 (classic -7).
  * 4050 rpm WOT: centroid 445 Hz (classic 182); order 6 leads (-3, classic
    -21) with 7.5 at -8 (classic -29); order 2 at -43 (classic -2); the top
    is dark: 3.2-6.4 kHz -59 (classic -26).
  * 6075 / 7452 rpm WOT: order 4.5 leads (-2 / -0; classic -28 / -33) -- the
    group-to-catalyst offset of 0.30 m leaves it uncancelled; orders 0.5 /
    1 at -54..-37 / -60..-43 (classic -8..-4 / -8..-5); below 100 Hz -53 /
    -37 (classic -7 / -4); centroid 584 / 636 Hz (classic 442 / 245).
    Above 1.6 kHz v2 is within about 5 dB of the classic here.
  * A broad resonance of the estimated tail system (cat outlet, bypass,
    exit pipes and tip shell, about 1.1 m of pipe; it moves with the bypass
    and exit lengths, not with the primaries or manifolds) puts 400-800 Hz
    at about 0 dB at every point; the strongest order inside it wins.
  The low-order lead of the classic -- orders 0.5 / 1 at 6000-7500 rpm and
  order 2 at 2400-4000 rpm, and the band below 100 Hz -- stays 25-50 dB
  under the classic.  The classic makes them with a cylinder
spread of +-30 % loudness and +-52 % decay (cyl_spread 0.55, 6-10x a real
EFI spread), a block layer that radiates down to 62 Hz (a real block does
not, and a V12 has no free 1st/2nd-order forces), two low shelves (+6 dB,
+9 dB at 110 Hz) that are EQ, and near in-duct pressure, where an open end
in the air radiates d(flow)/dt, a +6 dB/octave tilt.  None of those are
drawn here.  The 1.5-family harmonics (4.5, 7.5; exhaust group offset) and
the 3 / 9 family (the two unshielded intake mouths) are 10-30 dB stronger
than the classic's, which is most of the centroid gap.  Whether the real SV
has more low-order body than this can only be settled by a recording from
behind the car.
"""
from __future__ import annotations

import math

from ..core_exhaust import (CH_FLAP, CH_FREE, CH_THROTTLE, LOSS_NOISE, OPEN, ORIFICE,
                            TAIL_NOISE, VALVE, VALVE_NOISE, EAR_HEIGHT, LISTENER_BEHIND,
                            LISTENER_OFFSET, Network, circle, outlet)

# ---- exhaust estimates (ranges in the docstring)
BORE_PITCH = 0.10
PRIMARY_D = 0.041
PRIMARY_MEAN = 0.42
EQUALISED = 0.75
PRIMARY_STEP = (1.0 - EQUALISED) * BORE_PITCH          # 0.025 m
GROUP_OFFSET = 3.0 * BORE_PITCH                         # 0.30 m
MANIFOLD_MEAN = 0.35
LINK_D = 0.062
OUTLET_D = 0.051
CAT_LEN = 0.12
SEC_CAT = False                 # European car; USA cars: True
SEC_CAT_LEN = 0.10
BOX_L = 30.0                    # both halves together
TIP_W = 0.28
TIP_H = 0.09
TIP_LEN = 0.15
TIP_HEIGHT = 0.42
TIP_MERGED = True               # False: the two pipes reach the mouth
MID_BANK = False                # range end: both collectors mid-bank
SHARED_BOX = False              # range end: one volume shared by both banks
TO_BOX_LEN = 0.35
BOX_LEN = 0.25
BOX_OUT_LEN = 0.25
BYPASS_LEN = 0.40
EXIT_LEN = 0.25
FLAP_RPM = 3500.0
FLAP_LOAD = 0.6

# ---- cylinders
SPREAD_WOT = 0.03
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
PLENUM_FLAP_RPM = 5000.0
CH_PLENUM = CH_FREE[0]


def _groups():
    """Per bank: the rear (near) group and the front (far) group, each
    ordered from the rear forward (cylinder 1 / 7 rearmost)."""
    return [([0, 1, 2], [3, 4, 5]), ([6, 7, 8], [9, 10, 11])]


def _slot_angle(dist, height):
    """The angle to give the core's circular piston (equal-area radius) so
    that it rolls off toward the standard listener like the TIP_W x TIP_H
    rectangle: second-order match, x^2/8 = (u^2 + v^2)/6."""
    dx = LISTENER_OFFSET                 # the tip is on the centre line
    dz = EAR_HEIGHT - height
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
        x = n.pipe(cat_in, CAT_LEN, 3.0 * a_link, 0.86, 40.0, name="catalyst %d" % (bank + 1))
        n.make(x, ORIFICE, r=2.0e4)
        split = n.pipe(x, 0.10, a_link, 0.80, name="cat out %d" % (bank + 1))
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
        # bypass branch: the valve, then straight on
        z = n.pipe(split, 0.12, a_link, 0.75, name="bypass in %d" % (bank + 1))
        n.loss(z, 0.4, a_link, 0.7)
        n.nodes[z].index = CH_FLAP
        z = n.pipe(z, BYPASS_LEN, a_link, 0.65, name="bypass %d" % (bank + 1))
        # the bank's 2-into-1 collector pipe and its exit pipe
        col = n.node()
        n.join(y, col, 0.05, a_link, 0.50, name="silencer join %d" % (bank + 1))
        n.join(z, col, 0.05, a_link, 0.55, name="bypass join %d" % (bank + 1))
        exits.append(n.pipe(col, EXIT_LEN, a_link, 0.45, name="exit pipe %d" % (bank + 1)))
    if TIP_MERGED:
        # both exit pipes end in the one flat tip shell
        a_tip = TIP_W * TIP_H
        shell = n.node()
        for i, y in enumerate(exits):
            n.join(y, shell, 0.05, a_link, 0.45, name="into tip %d" % (i + 1))
        x = n.pipe(shell, TIP_LEN, a_tip, 0.42, name="tip shell")
        where = outlet(0.0, TIP_HEIGHT)
        where["angle_deg"] = _slot_angle(where["distance"], TIP_HEIGHT)
        n.make(x, OPEN, radius=math.sqrt(a_tip / math.pi), noise=TAIL_NOISE, **where)
    else:
        for i, y in enumerate(exits):
            side = 0.06 if i == 0 else -0.06
            n.make(y, OPEN, radius=0.5 * LINK_D, noise=TAIL_NOISE, **outlet(side, TIP_HEIGHT))
    return n


def intake(eng):
    """Two airboxes, two throttles, two half plenums joined through the
    plenum flap (CH_PLENUM)."""
    n = Network(note="Murcielago SV intake: two airboxes and the plenum flap (sourced); "
                     "dimensions estimated", valve_noise=VALVE_NOISE)
    n.ear_height = EAR_HEIGHT
    a_run = circle(0.048)
    a_thr = circle(THROTTLE_D)
    k_each = 0.3 / (2.0 * 1.18 * a_thr * a_thr)
    # two throttles in parallel, each half the flow: the operating point's
    # scale applies to the total flow
    n.throttle_k = 0.25 * k_each
    halves = []
    for bank in range(2):
        plenum = n.node()
        for k in range(6 * bank, 6 * bank + 6):
            n.join(n.node(VALVE, index=k), plenum, 0.35, a_run, 0.0, 2.0, name="runner %d" % (k + 1))
        x = n.pipe(plenum, 0.40, HALF_PLENUM_L * 1.0e-3 / 0.40, 0.0, 2.0, name="plenum %d" % (bank + 1))
        halves.append(plenum)
        n.make(x, ORIFICE, k=k_each, r=0.02 * k_each, index=CH_THROTTLE, throat=a_thr,
               noise=LOSS_NOISE)
        x = n.pipe(x, 0.35, a_thr, 0.0, name="duct %d" % (bank + 1))
        x = n.chamber(x, a_thr, 0.30, AIRBOX_L * 1.0e-3 / 0.30, 0.0, 8.0,
                      a_out=circle(MOUTH_D), name="airbox %d" % (bank + 1))
        x = n.pipe(x, 0.25, circle(MOUTH_D), 0.0, name="snorkel %d" % (bank + 1))
        side = 1.0 if bank == 0 else -1.0
        n.make(x, OPEN, radius=0.5 * MOUTH_D, noise=TAIL_NOISE,
               **outlet(side * MOUTH_X, MOUTH_H, y=MOUTH_Y, axis=(side, 0.0, 0.0)))
    # the balance duct through the plenum flap
    a_bal = circle(0.080)
    y = n.pipe(halves[0], 0.15, a_bal, 0.0, name="balance 1")
    n.loss(y, 0.4, a_bal, 0.0)
    n.nodes[y].index = CH_PLENUM
    n.join(y, halves[1], 0.15, a_bal, 0.0, name="balance 2")
    return n


def cylinders(eng):
    return dict(spread=SPREAD_WOT, follow_flow=FOLLOW_FLOW)


def operating(sim, op):
    rpm = op["rpm"]
    mapf = op["p_intake"] / 101325.0
    op["spread"] = SPREAD_WOT + SPREAD_PLATE * max(1.0 - mapf, 0.0)
    ori = list(op["orifice"])
    ori[CH_PLENUM] = 1.0 if rpm >= PLENUM_FLAP_RPM else 3000.0
    op["orifice"] = ori
    return op
