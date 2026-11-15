"""Ferrari 458 Italia (F136 FB, 4.5 litre flat-plane V8, direct injection,
naturally aspirated) for the v2 core: the exhaust and the intake as the car
is built where a source says so, every other number a labelled ENGINEERING
ESTIMATE set at the middle of its plausible range -- NOT chosen against the
classic voice.  (An earlier version of this file picked the primary and
link lengths by smallest error against the classic; that was withdrawn.)

FROM THE CAR
  * F136 FB: 4497 cc, bore 94 x stroke 81 mm, CR 12.5, flat-plane crank,
    direct injection (200 bar, split injection), dry sump; 570 CV at
    9000 rpm, 540 Nm at 6000 rpm; three tailpipes in the centre of the tail.
    [https://en.wikipedia.org/wiki/Ferrari_F136_engine ; Ferrari press
    release reprint, automotiveaddicts.com/5830 ; press kit quoted by
    newatlas.com/ferrari-458-italia-debuts-at-frankfurt/12850 ; high]
    (The preset's injection='port' and 'F1-Trac VVT' label are wrong; they
    touch only the classic chain, not this file.)
  * Firing order 1-8-3-6-4-5-2-7 (Ferrari numbering): each bank fires its
    positions 1-3-4-2 front to rear, 180 degrees apart, the banks
    alternating every 90 degrees.  The preset fires each bank in index
    order, so FIRING_POS maps firing slot -> position when the primaries
    get their own lengths.  [FerrariChat threads 644205, 248842; medium]
  * Exhaust manifold 4-into-1 per bank.  [FerrariChat post 140796876, a
    header maker; the same post reportedly calls the stock parts basic
    "log" style manifolds, i.e. NOT tuned equal-length headers; Fabspeed's
    page calls them "bulky factory headers" with "compromised mass
    production header tubing"; low-medium]  No source gives the OEM
    primary length; see PRI_LEN below.
  * Stock primary tube about 1.5 in -> 35 mm bore (1.5 in OD, ~1.6 mm wall).
    [quoted for a Fabspeed 458 header listing ("1.875 in / 44.5 mm
    primaries, larger than the stock 1.5 in tubes") in web search
    summaries; NOT on the Fabspeed product page fetched 2026-11-15, which
    gives no diameters; low-medium]
  * Manifold-to-cat connection about 45 mm: capristo.de gives its own
    manifold's "connection diameter of the tubes" as 50 mm, "5 mm more than
    original".  Taking the 45 mm as the COLLECTOR outlet is an
    interpretation.  [capristo.de 458 manifold text; low-medium]
  * Cat pipe about 60-63.5 mm: iPE's 63.5 mm cat pipe "fits stock cat
    pipe".  [cargym.com iPE 458 kit; low-medium]
  * No pre-catalyst; one main catalyst per bank, joined to the central
    section by a flexible element.  [press kit via newatlas ; Eurospares
    diagram 0016, separate RH/LH cats; high / medium]
  * TWO rear silencers, valved: RH 260103, LH 263065 (sold as the "OEM
    mufflers (valved)" pair); triple tips a separate part 261898.  [Eurospares
    260103 ; andysautosport.com ; listings for 261898; medium]  Mirror parts
    always carry two numbers, so this is no evidence of a path difference.
  * One on/off vacuum valve per bank routes that bank into or past its main
    silencer; shut at idle and low speed in every mode (gas leaves by the
    centre pipe); when open "the vast majority of the volume" goes out of
    the larger outer pipes.  [FerrariChat 147126321, 309877, 412400 ;
    Fabspeed valvetronic page; medium]
  * Valve opening: autozine: "Get passed a quarter of throttle travel, the
    exhaust bypass valve opens"; Signature Autohaus: "open at 3500 RPM
    regardless if you are in Sport or Race".  [both verbatim; low-medium]
    Owners report about 2500-3000 rpm in Race.  [FerrariChat 393750]
  * Intake: aluminium manifold, "short, almost straight inlet tracts"; TWO
    plenums with three pneumatic valves in the central section between
    them; four valve configurations over the rev range.  [press kit via
    newatlas; high (layout), no lengths]  Intake valve 37.8 mm (replacement
    valve listings, medium).  Combustion air from the flank / C-pillar
    ducts.  [FerrariChat 138855796; low]

ESTIMATED (no source; plausible range in brackets; the P key in capitals)
  * PRI_LEN 0.40 m mean primary [0.25-0.60]: 0.15 m drop from the port +
    about 1.5 bore spacings along the bank + bends to a collector behind
    the bank.  Compact, because the stock part is described as a 'log'-type
    manifold, not a tuned header (Bell's tuned-length rule, 0.5-0.8 m for
    6000-9000 rpm, applies to performance headers and was NOT used).
  * PRI_DL +-0.04 m front (longest) to rear (shortest) [0 to +-0.15]: 0 is
    a true equal-length tubular part (production scatter +-2-4 % is
    +-0.01 m); +-0.15 m is a log manifold collecting at the rear (three
    bore spacings).  Placed on the real firing positions (FIRING_POS).
  * COL_LEN 0.15 m [0.08-0.25]; COL_D 45 mm (see above).
  * Catalyst 0.12 m brick [0.10-0.16], 3 x the pipe area (107 mm brick
    [100-120]), 2.5e4 Pa s/kg linear resistance, CAT_DB 40 dB/m: project
    conventions from core_exhaust (a3_exhaust), not measured on this car.
  * LINK_LEN 0.80 m cat -> rear silencer [0.6-1.1]: the length of the
    seven-speed transaxle the silencers sit behind.  PIPE_D 62 mm [60-63.5].
  * Each rear silencer one lined chamber, BOX_L 10 l [6-15], 0.35 m long,
    BOX_DB 12 dB/m lining [6-20]; the valve sits on a second outlet of the
    box (valved muffler); 50 mm always-open outlet toward the centre tip.
  * Centre tip: the two silencers' centre outlets join in a Y (y_len
    0.30 m [0.2-0.5]) and leave through one 60 mm tail.  UNVERIFIED: one
    owner (seen only in a search summary) says the centre tip holds two
    separate pipes (four outlets); Supersprint's "connecting pipe Y
    (central exit)" is aftermarket.  MERGE=0 builds the two-pipe version.
    Y_DL, a left/right path difference before the merge, 0 [0-0.15]:
    mirror routing is the likely layout; not measured.
  * Outer tips: TIP_X +-0.135 m from the centre line [0.10-0.17], TIP_H
    0.40 m up [0.35-0.50], the centre tip 0.07 m higher (triangle
    cluster); TIP_R 45 mm radius at the exit [35-55] (OEM-replacement tip
    trims are 102-115 mm across), CENTRE_R 35 mm [25-45] (owners: the
    outer pipes are the larger); all point straight back.  Distance, angle
    and ground image come from core_exhaust.outlet for the standard
    listener (1 m behind, 0.5 m off centre, ear 1.2 m).
  * Valve rule (FLAP_RPM 3500, FLAP_THROTTLE 0.25): open when rpm >= 3500
    OR the throttle is strictly PAST a quarter.  OR, because each source
    names its condition as sufficient on its own (FLAP_OR=0 gives AND,
    which only differs at rpm >= 3500 with the throttle closed, e.g. on the
    overrun).  Strict '>', because autozine says "passed" a quarter.  No
    hysteresis (none published).  CONSEQUENCE: the gate's part-load point
    (2700 rpm, throttle exactly 0.25) has the valves SHUT.
  * Cylinders: SPREAD 0.03 charge standard deviation (core default) [0.02-
    0.05]; FOLLOW_FLOW 0 (measured: setting it to 1 changes the gate by
    < 1 dB); block weights the core's 2 dB lognormal default.
  * Intake: RUN_LEN 0.20 m [0.15-0.25] ("short"), RUN_D 46 mm [42-50]
    (1.2 x the intake valve); PLENUM_L 4.5 l per bank [3-6]; one 80 mm
    throttle per plenum [70-90]; three balance passages 50 mm x 0.30 m
    [40-60 mm, 0.2-0.4 m] opening at BAL_RPM 3500 / 5500 / 7000 [each
    3000-8000; Ferrari publishes no figure]; one airbox per side
    AIRBOX_L 6 l [4-10], 90 mm mouth [80-110] 0.6 m of duct from the box,
    on the flank 1.7 m ahead of the tail, 1.0 m up.  The intake is near
    silent behind the car: removing it changes the gate by <= 1 dB (part of
    the reason: core_voice holds the throttle orifice at x80-90 of wide-open
    at WOT to reproduce the simulator's MAP of 0.87-0.96 bar).
  * Project conventions copied from core_exhaust, not car data: the heat
    fraction of each pipe (1.0 primaries, 0.92 collector, 0.86 cat, 0.74
    link, 0.62-0.45 silencer to tail; they set the sound speed and so the
    resonances; plausible +-0.1), wall losses (primaries PRI_DB 4 dB/m,
    cat 40, silencer 12), short connectors (box in 0.10 m, box outlets
    0.05 m, tails 0.15 m), loss coefficients (Borda-Carnot entry, 0.5 x
    contraction, valve 0.4), flow-noise fractions (TAIL/LOSS/VALVE_NOISE),
    jet noise OFF (Leo rejected an uncalibrated rasp; turning it on changes
    the gate by < 1 dB here).

MEASURED with tools/v2_gate.py 4 (this file, 2026-11-15, ABI-5 core with
shocks).  Band columns are octaves ENDING at the edge named.  dB of total.
  worst band / worst main order:  2700/25 % 19/31,  4500 WOT 8/10,
  6750 WOT 30/30,  8280 WOT 28/28   ->  overall 30 / 31.
  Leading line: 2700/25 % order 12 (-7, valves shut; order 4 -8) vs the
  classic's order 2 (-3); 4500 order 2 (-9; order 4 -13) vs 1.5 (-3);
  6750 order 4 (-7) vs 4 (-5); 8280 order 6 (-6; 2 -7, 4 -8) vs 0.5/1 (-4).
  Without the classic's body orders 0.5/1/1.5 the WOT points' worst main
  order is 7 / 2 / 7 dB; the part-load point stays 31 (orders 2 / 2.5).
  Against a classic with a realistic cylinder spread (cyl_spread 0.09):
  25 / 25.
  SENSITIVITY (gate worst band / worst main order) -- the estimates matter:
    PRI_LEN 0.25: 34/35  0.30: 28/37  0.40: 30/31  0.50: 36/36  0.60: 20/38
    PRI_DL  0: 33/37  0.04: 30/31  0.10: 25/35
    LINK_LEN 0.60: 29/31  0.80: 30/31  1.10: 37/37
    Y_DL 0.15: 31/32;  MERGE 0: 35/35;  FLAP_OR 0: 30/31;  SPREAD 0.05: 29/33
  The spread over the ranges is set mostly by the 0.5/1 lines at WOT (see
  below); the values above are the mid-range ones, not the best ones.

WHAT STAYS UNLIKE THE CLASSIC, AND WHY
  * The low body at WOT (classic: orders 0.5/1 at -4..-7 at 6750-8280,
    1.5 at -3 at 4500; more than half the energy below 200 Hz at 8280).
    v2: 0.5/1 at -22..-37, <200 Hz bands at -22..-37.  A flat-plane V8 has
    no first-order force or couple; these lines exist only through
    cylinder-to-cylinder differences of a few %.  The classic draws them
    with a +-30-70 % per-cylinder loudness personality, lumped pulses, a
    tanh drive and stacked low shelves -- not reproduced here.
  * The part-load order-2 lead (classic order 2 at -3 over order 4).  With
    the valves shut both banks leave by the centre tip and order 2 cancels
    (-34).  A real flat-plane Ferrari V8 at idle behind the car (Mondial t,
    ymec.com/hp/signal2/car1.htm) peaks at the firing order too.  Only a
    measured bank-path difference before the merge, or one valve open,
    would bring it back; neither is known for this car.
  * 800-1600 Hz at WOT 6750-8280 is 13-16 dB stronger than the classic
    (orders 6-12; order 12 at 6750 -8 vs -19, order 6 at 8280 -6 vs -31),
    and the centroid is 1.3-2x the classic's.  Probable causes: the near
    listener (the outer tips 1.07 / 1.19 m away leave the per-bank odd
    orders 2/6 in antiphase un-cancelled; the ground image from 0.40 m
    tips to a 1.2 m ear combs with peaks near 580 and 1160 Hz) -- the
    classic listens from 6 m back with a 0.34 ms ground echo.
  * Above 6.4 kHz at 8280 rpm v2 is 9 dB under the classic (-32 vs -23);
    3.2-6.4 kHz is within 2 dB at 6750 and 8280.
  * In the drive (v2_render, light section, throttle 0.22, 2500-3500 rpm)
    the valves are mostly shut: centroid 454 Hz against the classic's 126,
    <100 Hz at -20 against -3.
"""
from __future__ import annotations

from ..core_exhaust import (CH_FLAP, CH_FREE, CH_THROTTLE, LOSS_NOISE, OPEN, ORIFICE,
                            TAIL_NOISE, VALVE, VALVE_NOISE, Network, _banks, circle,
                            outlet)

EAR = 1.2
SHUT = 3000.0          # a shut butterfly: its loss x 3000 (core_voice's convention)

# The preset fires each bank's cylinders in index order, 180 degrees apart;
# the F136 fires each bank's positions 1-3-4-2 front to rear.  So the
# cylinder that fires in slot j of its bank stands at FIRING_POS[j]
# (0 = front).
FIRING_POS = (0, 2, 3, 1)

# Every number below is named and ranged in the module docstring (FROM THE
# CAR / ESTIMATED).  pos_map=0 (primaries in index order) and the other
# switches exist for the sensitivity runs only.
P = dict(
    # manifold
    pri_d=0.035, pri_len=0.40, pri_dl=0.04, pri_db=4.0, pos_map=1,
    col_d=0.045, col_len=0.15,
    # catalyst, link
    cat_len=0.12, cat_area_x=3.0, cat_r=2.5e4, cat_db=40.0,
    link_len=0.80, pipe_d=0.062,
    # rear silencer (one per bank) and tips
    box_l=10.0, box_len=0.35, box_db=12.0, box_out_d=0.050, y_len=0.30, y_dl=0.0,
    tail_len=0.15, tip_d=0.070, centre_len=0.15, centre_d=0.060, merge=1,
    tip_x=0.135, tip_h=0.40, centre_h=0.47, tip_r=0.045, centre_r=0.035, jet=0,
    # bypass valves
    flap_rpm=3500.0, flap_throttle=0.25, flap_or=1,
    # cylinders
    spread=0.03, follow_flow=0.0,
    # intake
    run_len=0.20, run_d=0.046, plenum_l=4.5, throttle_d=0.080,
    bal_len=0.30, bal_d=0.050, bal_rpm=(3500.0, 5500.0, 7000.0),
    airbox_l=6.0, mouth_d=0.090, duct_len=0.60,
    mouth_x=0.95, mouth_y=1.70, mouth_h=1.00, intake_on=1,
)


def _primary_lengths(n):
    """Primary length of each firing slot of a bank: the front position
    longest, the rear shortest (collector at the rear), +-pri_dl, placed on
    the real firing positions."""
    L, d = P["pri_len"], P["pri_dl"]
    pos = FIRING_POS if P["pos_map"] else tuple(range(n))
    return [L + d * (1.0 - 2.0 * pos[j] / (n - 1)) for j in range(n)]


def exhaust(eng):
    n = Network(note="458 Italia: 4-1 per bank, a cat per bank, a valved silencer per "
                     "bank, Y to the centre tip (parts lists); lengths estimated")
    n.flap_rpm, n.flap_load = P["flap_rpm"], 2.0     # `operating` sets the valves
    n.ear_height = EAR
    a_pri, a_col, a_pipe = circle(P["pri_d"]), circle(P["col_d"]), circle(P["pipe_d"])
    a_box = P["box_l"] * 1.0e-3 / P["box_len"]
    a_y, a_tail = circle(P["box_out_d"]), circle(P["tip_d"])
    n.jet = bool(P["jet"])
    centre = n.node() if P["merge"] else None
    for i, cyls in enumerate(_banks(eng)):
        side = 1.0 if i == 0 else -1.0
        col = n.node()
        for k, L in zip(cyls, _primary_lengths(len(cyls))):
            n.join(n.node(VALVE, index=k), col, L, a_pri, 1.0, P["pri_db"],
                   name="primary %d" % (k + 1))
        x = n.pipe(col, P["col_len"], a_col, 0.92, name="collector %d" % (i + 1))
        x = n.pipe(x, P["cat_len"], P["cat_area_x"] * a_pipe, 0.86, P["cat_db"],
                   name="catalyst %d" % (i + 1))
        n.make(x, ORIFICE, r=P["cat_r"])
        x = n.pipe(x, P["link_len"], a_pipe, 0.74, name="link %d" % (i + 1))
        # the rear silencer of this bank: one lined chamber with two outlets
        x = n.pipe(x, 0.10, a_pipe, 0.62, name="box in %d" % (i + 1))
        n.loss(x, (1.0 - a_pipe / a_box) ** 2, a_pipe, 0.62)
        box = n.pipe(x, P["box_len"], a_box, 0.55, P["box_db"], name="silencer %d" % (i + 1))
        # outlet 1, always open: toward the centre tip
        y = n.pipe(box, 0.05, a_y, 0.50, name="box out %d" % (i + 1))
        n.loss(y, 0.5 * (1.0 - a_y / a_box), a_y, 0.50)
        if P["merge"]:
            n.join(y, centre, P["y_len"] + (P["y_dl"] if i == 0 else 0.0), a_y, 0.48,
                   name="Y %d" % (i + 1))
        else:
            y = n.pipe(y, P["y_len"] + P["centre_len"], a_y, 0.46,
                       name="centre pipe %d" % (i + 1))
            n.make(y, OPEN, radius=0.5 * P["box_out_d"], noise=TAIL_NOISE,
                   **outlet(side * 0.025, P["centre_h"], ear=EAR))
        # outlet 2, through the valve: this bank's outer tailpipe
        y = n.pipe(box, 0.05, a_tail, 0.50, name="valve %d" % (i + 1))
        n.loss(y, 0.4 + 0.5 * (1.0 - a_tail / a_box), a_tail, 0.50)
        n.nodes[y].index = CH_FLAP
        y = n.pipe(y, P["tail_len"], a_tail, 0.48, name="outer tail %d" % (i + 1))
        n.make(y, OPEN, radius=P["tip_r"], noise=TAIL_NOISE,
               **outlet(side * P["tip_x"], P["tip_h"], ear=EAR))
    if P["merge"]:
        y = n.pipe(centre, P["centre_len"], circle(P["centre_d"]), 0.45, name="centre tail")
        n.make(y, OPEN, radius=P["centre_r"], noise=TAIL_NOISE,
               **outlet(0.0, P["centre_h"], ear=EAR))
    return n


def intake(eng):
    if not P["intake_on"]:
        return None
    n = Network(note="458 Italia: two plenums, three valved balance passages, side "
                     "intakes (Ferrari press kit); sizes estimated",
                valve_noise=VALVE_NOISE)
    n.ear_height = EAR
    a_run, a_thr, a_bal = circle(P["run_d"]), circle(P["throttle_d"]), circle(P["bal_d"])
    # the operating point scales one throttle_k for the whole engine's flow;
    # each of the two plates passes half of it: 4x per plate
    n.throttle_k = 0.3 / (2.0 * 1.18 * (2.0 * a_thr) ** 2)
    plenums = []
    for i, cyls in enumerate(_banks(eng)):
        pl = n.node()
        for k in cyls:
            n.join(n.node(VALVE, index=k), pl, P["run_len"], a_run, 0.0, 2.0,
                   name="runner %d" % (k + 1))
        plenums.append(pl)
    # three balance passages between the plenums, each with a pneumatic valve
    for j, ch in enumerate(CH_FREE):
        y = n.pipe(plenums[0], 0.5 * P["bal_len"], a_bal, 0.0, name="balance %da" % (j + 1))
        n.loss(y, 0.4, a_bal, 0.0)
        n.nodes[y].index = ch
        n.join(y, plenums[1], 0.5 * P["bal_len"], a_bal, 0.0, name="balance %db" % (j + 1))
    for i, pl in enumerate(plenums):
        side = 1.0 if i == 0 else -1.0
        x = n.pipe(pl, 0.30, P["plenum_l"] * 1.0e-3 / 0.30, 0.0, 2.0, name="plenum %d" % (i + 1))
        n.make(x, ORIFICE, k=4.0 * n.throttle_k, r=0.02 * 4.0 * n.throttle_k,
               index=CH_THROTTLE, throat=a_thr, noise=LOSS_NOISE)
        x = n.pipe(x, 0.20, a_thr, 0.0, name="duct %d" % (i + 1))
        x = n.chamber(x, a_thr, 0.25, P["airbox_l"] * 1.0e-3 / 0.25, 0.0, 8.0,
                      a_out=circle(P["mouth_d"]), name="airbox %d" % (i + 1))
        x = n.pipe(x, P["duct_len"], circle(P["mouth_d"]), 0.0, name="side duct %d" % (i + 1))
        n.make(x, OPEN, radius=0.5 * P["mouth_d"], noise=TAIL_NOISE,
               **outlet(side * P["mouth_x"], P["mouth_h"], y=P["mouth_y"],
                        axis=(side, 0.0, 0.0), ear=EAR))
    return n


def cylinders(eng):
    return dict(spread=P["spread"], follow_flow=P["follow_flow"])


def valves_open(rpm, throttle):
    """The bypass valves: open from FLAP_RPM, or once the throttle is PAST
    a quarter of its travel (strictly more than 0.25)."""
    by_rpm = rpm >= P["flap_rpm"]
    by_thr = throttle > P["flap_throttle"]
    return (by_rpm or by_thr) if P["flap_or"] else (by_rpm and by_thr)


def operating(sim, op):
    """The bypass valves and the three balance-passage valves of the intake."""
    rpm = op["rpm"]
    orf = list(op["orifice"])
    orf[CH_FLAP] = 1.0 if valves_open(rpm, float(getattr(sim, "throttle", 0.0))) else SHUT
    for ch, r_on in zip(CH_FREE, P["bal_rpm"]):
        orf[ch] = 1.0 if rpm >= r_on else SHUT
    op["orifice"] = orf
    return op
