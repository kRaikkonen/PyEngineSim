"""Audi R8 4.2 FSI (2007-2012, engine BYH; preset ``audiv8``): the v2 voice's
exhaust and intake, from the car's hardware.

Every number below is either FROM THE CAR (source named) or an ENGINEERING
ESTIMATE with the range it could plausibly take.  Where the R8's own sources
are silent and the documented sister engine (the RS4's BNS, same 4.2 FSI
family, Audi Self-Study Programme 377) is used, it says so: that is an
INFERENCE, not an R8 fact.  The values are the middle of their ranges (or
the best-supported value inside them), NOT the in-range values that score
closest to the classic voice: how far the result moves across the ranges is
in the notes at the end.

FROM THE CAR (with sources)
  Engine
  * 90 degree V8, firing order 1-5-4-8-6-3-7-2 at 90 degree intervals, so
    each bank fires at 90-180-270-180 degrees (cross-plane crank).  84.5 x
    92.8 mm, 4163 cc, compression about 12.5:1.  [SSP 377 "The 4.2 l V8 FSI
    engine", pp. 8-9 (RS4 BNS; the R8's BYH is the same engine family)]
  * FSI = direct injection; hydraulic cam phasing on both camshafts, no lift
    switching.  [SSP 377 pp. 16, 31; Audi R8 2008 owner's manual: "variable
    camshaft adjustment for intake and exhaust camshafts"]  The preset's
    "port" and "AVS" tags belong to the classic voice and are left alone;
    the core is told about neither.
  * 420 hp at 7800 rpm, 430 Nm 4500-6000 rpm, 8250 rpm maximum.  [Audi press
    text, reproduced at conceptcarz.com/z12271/Audi-R8.aspx]
  Exhaust
  * "An exhaust manifold with equal-length pipes for all cylinders".  [Audi
    MediaCenter, "The Audi R8 - Engine and drivetrain"]
  * A close-coupled primary catalyst integrated in each manifold module (the
    "catalytic converter with integrated exhaust manifold" is one part per
    bank, left and right).  [Audi press text (audiworld.com reprint); OEM
    parts listing 420251211LX]
  * The two main catalysts are housed IN the silencer; "a large silencer
    volume", the exhaust branches "systematically separated"; two exhaust
    flaps; with the flaps shut the silencer works as "a sound-absorbing
    reflection silencer", open the sound is "sportily voluminous".  [Audi
    press text, reprinted at audiworld.com and autoblog.com, 2007-01-17]
  * Two muffler valves on vacuum lines, at the rear section; the airbox at
    the rear of the engine fed by two hoses, one MAF meter each.  [Fabspeed
    R8 V8 X-pipe and AWE R8 4.2 SwitchPath installation guides]
  * Four round tailpipes in two pairs, "at the right and left above the
    diffuser openings", integrated in the rear bumper.  [Audi press text
    (conceptcarz); Supersprint R8 4.2 product page]
  * Rear overhang 782 mm; body width 1904 mm; height 1252 mm.  [auto-data.net
    R8 4.2 FSI quattro (2007)]
  Intake
  * Straight cast-aluminium trumpets 23 cm long into one fixed manifold;
    a dual-branch intake drawing from beneath the side blades.  [Audi press
    text (audiworld reprint)]  The side blade sits "between the wheel arch
    and the roof section" [Audi press text (conceptcarz)], i.e. just ahead
    of the rear wheel arch.
  * Tumble flaps in the lower manifold at low speed and load.  [Audi press
    text; SSP 377 p. 24]  NOT modelled (one state, open).
  Physical constants
  * Viscosity of the exhaust gas in the silencer (taken as air at 750 K):
    3.4e-5 Pa s.  [Incropera & DeWitt, Fundamentals of Heat and Mass
    Transfer, Table A.4 (air, 750 K: 343.7e-7 N s/m^2)]

INFERRED FROM THE SISTER ENGINE (RS4 BNS, SSP 377) -- not documented for
the R8 itself
  * A fan-type 4-into-2-into-1 manifold per bank with "the individual pipes
    kept apart until they merge" for good pulse separation [SSP 377 pp.
    32-33, RS4].  The R8 sources say only "equal-length pipes"; the later RS5
    4.2 FSI is described with 4-into-1 manifolds.  A 4-into-1 is therefore
    equally possible; the module keeps the 4-2-1 of the documented sister
    engine (``P["manifold"]``; the 4-into-1 alternative scores within a few
    dB on the gate, see the notes at the end).
  * One flap per bank, shut at idle, low load and low rpm, mapped on load,
    rpm, gear and the Sport button [SSP 377 p. 33, RS4].  Thresholds from RS4
    owners (same engine, low confidence): normal mode shut below about
    4500-5000 rpm, Sport about 3700 rpm [forum.rs246.com threads].
  * The 90 mm throttle and the fixed (not variable-length) manifold [SSP 377
    p. 25, RS4].
  * (SSP 377 p. 32's sentence about a rear silencer that is "a common
    component of both exhaust pipes" with the pipes "clearly separated" is
    the Q7's; the RS4's line is that its FRONT silencers share one casing
    with the pipes kept separate.  Either way: one casing, two separate
    banks -- what the R8 press text says too.)

ESTIMATED (no source gives the number; each with its plausible range)
  Topology (a MODELLED topology, not a sourced one)
  * The silencer's internal routing.  The R8 text says only: main
    catalysts inside, large volume, branches separated, flaps shut = an
    absorbing reflection silencer, flaps open = "voluminous" (a further
    cross-section).  Modelled per bank: after the main catalyst, (a) an
    always-open path through two lined reflective chambers joined by a tube
    to one tailpipe of the pair, and (b) a packed perforated straight-through
    pipe, then the flap, to the other tailpipe.  No drawing or photograph of
    the internals was found.
  * Pairing of the 4-2-1 (if a 4-2-1): the two pairs whose members fire
    furthest apart (270 degrees, cyclic over 720), derived from each
    cylinder's cycle_offset_deg, not from list positions.  On Audi's
    numbering with the real firing order that is 1+3 and 2+4 on bank 1 and
    5+6 and 7+8 on bank 2.  (The preset's offsets are reassigned by
    presets._apply_crank_plane to a generic cross-plane set -- 0/90/270/540
    on one bank, 180/360/450/630 on the other -- whose bank pattern is the
    same as Audi's but whose cylinder labels do not map to Audi's; pairing
    by angle makes the labels irrelevant.)  The alternative, adjacent pairs,
    is also plausible.
  Dimensions (value, range)
  * Primaries 38 mm (36-40) x 0.38 m (0.30-0.45); secondaries 45 mm (42-48)
    x 0.24 m (0.18-0.30); collector to primary catalyst 0.10 m (0.05-0.15).
    4-into-1 alternative: primaries 0.45 m (0.35-0.60).  Wall loss of the
    primaries 4 dB/m at 1 kHz (2-6, the shared _manifold helper's figure).
  * Primary catalyst (metal substrate, SSP 377 p. 32 for the RS4): brick
    0.08 m (0.06-0.10), 2.75 x the pipe area (2-3.5), linear resistance
    1.0e4 Pa s/kg (0.5e4-1.5e4: 1-3 kPa at the rated 0.2 kg/s per bank),
    channel absorption 40 dB/m (20-60).
  * Link pipe from the manifold module to the silencer behind the gearbox:
    60 mm (55-65; aftermarket R8 V8 mid-pipes are 2.25-2.5 in) x 1.1 m
    (0.8-1.4).
  * Main catalyst at the silencer inlet: 0.12 m (0.10-0.15), 3 x the pipe
    area (2.5-4), 1.0e4 Pa s/kg (0.5e4-1.5e4), 40 dB/m (20-60).
  * Silencer volume per bank 18 l (12-25 l; the casing spans most of the
    rear, and the OEM rear section weighs about 40 kg -- tmcmotorsport vendor
    claim -- consistent with a large box).  Path (a): two chambers of half
    the volume each, 0.27 m long (0.20-0.35), joined by a tube 0.20 m
    (0.10-0.30) of 0.75 x the pipe area (0.5-1.0); "sound-absorbing
    reflection silencer" -> lined, 20 dB/m at 1 kHz (10-30).  Path (b): a
    perforated straight-through pipe 0.55 m (0.40-0.70) in packing, 35 dB/m
    at 1 kHz (20-50; a Sabine estimate for a packed 60 mm perforate gives
    about 25-50).  The chambers' entry and exit losses are Borda-Carnot
    (Network.chamber): physics, not estimates.
  * Short connecting stubs (catalyst outlet 0.08 m, chamber inlet 0.05 m,
    flap housing 0.10 m, airbox neck 0.05 m): fittings no source resolves,
    each 0.03-0.15 m; at these lengths they move only resonances above
    about 1.5 kHz.
  * The flaps: butterfly valves in the tailpipe bore.  Open: 0.4 dynamic
    heads (0.2-0.6, a butterfly with its shaft at full opening).  Shut:
    sound and gas leak through the clearance gap around the disc, 2 % of
    the bore (1-3 %; exhaust flaps are not sealed, they keep a gap for
    thermal growth), with a discharge coefficient of 0.6 (0.6-0.7,
    sharp-edged gap) for its turbulent loss and a laminar slit of the
    disc's edge, 3 mm (2-5), for its linear resistance (12 mu l / (rho w
    h^3)).  (A shut flap with a turbulent loss alone passes small sound
    almost freely -- dp = k q|q| vanishes for small q.)
  * Tailpipes 65 mm bore (55-75; the visible trims are larger) x 0.25 m
    (0.15-0.35); the two of a pair 0.12 m apart (0.10-0.14); the pairs
    centred 0.58 m either side of the centre line (0.50-0.65, inside the
    1904 mm body); 0.38 m above the road (0.32-0.45: in the lower bumper,
    above the diffuser openings, on a car 1252 mm tall); pointing straight
    back.
  * Gas temperature along the path, as the network's ``heat`` (0 = outside
    air, 1 = port gas): primaries 1.0, secondaries 0.95 (the shared
    _manifold helper), collector 0.94, primary catalyst 0.92, link 0.78,
    main catalyst 0.70, catalyst outlet 0.68, silencer 0.66-0.56, tailpipes
    0.50.  Each +-0.1: a 1.1 m link at 0.2 kg/s loses some 100-200 K; the
    silencer more.
  * Flap map (an INFERENCE from the RS4, see above): open at or above 4500
    rpm (3700-5000) AND at a charge of at least 0.35 of full (0.25-0.50;
    "shut at low load", so shut on a closed-throttle overrun).  Hysteresis
    300 rpm (200-500) and 0.05 of charge (0.03-0.10): a modelling choice
    standing for the ECU's debounce, not a car fact.  The flaps sit on the
    car's own control channel CH_FREE[0] (channel 3), set by `operating`
    (the documented hook for a car's own valves); the shared CH_FLAP is not
    used.
  Intake
  * Runner 0.23 m trumpet + 0.09 m head port (0.08-0.10) = 0.32 m, 44 mm
    (40-48), wall loss 2 dB/m (1-4); plenum 8 l (6-10) as a 0.40 m section
    (0.30-0.50); a wide-open plate costs 0.3 dynamic heads (0.2-0.4, as
    the shared plenum_intake); duct of throttle bore 0.35 m (0.20-0.50);
    one airbox 10 l (8-15), 0.30 m long (0.25-0.40), lined by its filter,
    8 dB/m (4-12); two hoses 1.2 m (0.8-1.6) of 75 mm (70-85) to two mouths
    beneath the side blades: 0.90 m either side of the centre line
    (0.85-0.95), 1.5 m ahead of the rear (1.2-1.9: the rear overhang is
    0.78 m and the side blade starts at the rear wheel arch), 0.65 m up
    (0.50-0.85), facing outwards.
  Cylinders
  * The core's default charge spread, 3 % (real direct-injection engines
    2-5 %).  ``follow_flow`` = 1: each cylinder's share of the charge
    follows what it really drew through its own runner -- the physics, not
    a level (0 would throw that away).

NOT MODELLED: the BYH's real cam timing and 42 degrees of phasing (core_spec
gives the generic "hot" head; no car hook exists for it), the tumble flaps,
the body's shielding of the intake mouths (it would make them quieter at
the rear listener), valvetrain / injector / mechanical noise, jet mixing
noise (left off: uncalibrated against a recording of this car).

WHAT THIS DOES NOT REPRODUCE OF THE CLASSIC VOICE: see the notes at the end.
"""
from __future__ import annotations

import itertools
import math

from .. import core_exhaust as cx
from .. import corelib
from ..core_exhaust import (Network, circle, ORIFICE, OPEN, VALVE, CH_FREE,
                            CH_THROTTLE, TAIL_NOISE, LOSS_NOISE, VALVE_NOISE)

# the car's own control channel for its two flaps (core_voice leaves 3-5 to us)
CH_R8_FLAP = CH_FREE[0]

# ---- the numbers (see the docstring for sources / ranges)
P = dict(
    manifold="4-2-1",       # inferred from the RS4 (SSP 377); "4-1" the alternative
    prim_len=0.38, prim_d=0.038,
    prim_len_41=0.45,       # 4-into-1 alternative
    sec_len=0.24, sec_d=0.045,
    col_len=0.10,
    pipe_d=0.060,
    pcat_len=0.08, pcat_ratio=2.75, pcat_r=1.0e4, pcat_loss=40.0,
    link=1.10,
    mcat_len=0.12, mcat_ratio=3.0, mcat_r=1.0e4, mcat_loss=40.0,
    box_l=18.0,             # litres per bank
    ch_len=0.27,
    refl_loss=20.0,         # dB/m at 1 kHz, the lined reflective chambers
    tube_len=0.20, tube_ratio=0.75,
    perf_len=0.55, perf_loss=35.0,
    tip_d=0.065,
    tip_len=0.25,
    pair_x=0.58, tip_gap=0.12, tip_h=0.38,
    heat_col=0.94, heat_pcat=0.92, heat_link=0.78, heat_mcat=0.70, heat_out=0.68,
    heat_box_a=0.66, heat_box=0.62, heat_box_b=0.56, heat_tip=0.50,
    # the flaps
    flap_k=0.4, flap_leak=0.02, flap_cd=0.6, flap_edge=0.003,
    flap_rpm=4500.0, flap_hyst=300.0, flap_load=0.35, flap_load_hyst=0.05,
    # intake
    runner=0.32, runner_d=0.044, plenum_l=8.0, throttle_d=0.090,
    duct=0.35, airbox_l=10.0, hose=1.2, hose_d=0.075,
    mouth_x=0.90, mouth_y=1.5, mouth_h=0.65,
)
MU_GAS = 3.4e-5           # Pa s, air at 750 K (Incropera Table A.4)


def _flap_shut_factor(p=P):
    """How many times the open flap's loss the shut flap's is (the control
    channel multiplies both its turbulent and its linear term): the gap's
    turbulent loss over the open flap's 0.4 heads."""
    k_shut_heads = 1.0 / (p["flap_cd"] * p["flap_leak"]) ** 2
    return k_shut_heads / p["flap_k"]


SHUT = _flap_shut_factor()


def _pairs(eng, cyls):
    """The 4-2-1 pairing of one bank: the split into two pairs whose members
    fire furthest apart (cyclic over 720 degrees); positions into ``cyls``."""
    ang = [eng.cylinders[k].cycle_offset_deg % 720.0 for k in cyls]

    def sep(i, j):
        d = abs(ang[i] - ang[j]) % 720.0
        return min(d, 720.0 - d)

    best, best_s = None, -1.0
    for a, b in itertools.combinations(range(4), 2):
        rest = [i for i in range(4) if i not in (a, b)]
        s = min(sep(a, b), sep(*rest))
        if s > best_s + 1e-9:
            best, best_s = [[a, b], rest], s
    return best


def _flap(n, x, d, heat, name):
    """One of the car's butterfly flaps in a bore of diameter ``d`` after
    node ``x`` (on the car's own channel); returns the node behind it.

    Open: ``flap_k`` dynamic heads.  Shut (the channel x SHUT): the
    clearance gap's turbulent loss, and its laminar slit resistance, which
    the open flap carries divided by SHUT so that the shut one has it whole.
    """
    p = P
    area = circle(d)
    y = n.pipe(x, 0.10, area, heat, name=name)
    n.loss(y, p["flap_k"], area, heat)
    w = math.pi * d                              # the gap runs round the disc
    h = p["flap_leak"] * area / w                # and is this wide
    r_shut = 12.0 * MU_GAS * p["flap_edge"] / (n.density(heat) * w * h ** 3)
    nd = n.nodes[y]
    nd.r = r_shut / _flap_shut_factor(p)
    nd.index = CH_R8_FLAP
    return y


def exhaust(eng):
    """Both banks: manifold module (equal-length primaries + primary cat),
    link pipe, the silencer (main catalyst, a lined reflective path to one
    tailpipe, a packed straight-through path behind the flap to the other)."""
    p = P
    n = Network(note="R8 4.2 FSI: layout from Audi press text / parts lists, manifold "
                     "and flaps inferred from the RS4 (SSP 377); dimensions estimated "
                     "(see v2cars/r8_42.py)")
    n.flap_rpm, n.flap_load = 0.0, 0.0     # core_voice leaves CH_FLAP alone; `operating` sets ours
    n.ear_height = cx.EAR_HEIGHT
    a_pri, a_sec, a_pipe = circle(p["prim_d"]), circle(p["sec_d"]), circle(p["pipe_d"])
    a_tip = circle(p["tip_d"])
    vol = p["box_l"] * 1.0e-3
    a_ch = 0.5 * vol / p["ch_len"]
    for i, cyls in enumerate(cx._banks(eng)):
        tag = " %d" % (i + 1)
        if p["manifold"] == "4-1":
            col = cx._manifold(n, cyls, p["prim_len_41"], a_pri)
        else:
            col = cx._manifold(n, cyls, p["prim_len"], a_pri, pairs=_pairs(eng, cyls),
                               a_sec=a_sec, sec_len=p["sec_len"])
        x = n.pipe(col, p["col_len"], a_pipe, p["heat_col"], name="collector" + tag)
        x = n.pipe(x, p["pcat_len"], p["pcat_ratio"] * a_pipe, p["heat_pcat"],
                   p["pcat_loss"], name="primary cat" + tag)
        n.make(x, ORIFICE, r=p["pcat_r"])
        x = n.pipe(x, p["link"], a_pipe, p["heat_link"], name="link" + tag)
        x = n.pipe(x, p["mcat_len"], p["mcat_ratio"] * a_pipe, p["heat_mcat"],
                   p["mcat_loss"], name="main cat" + tag)
        n.make(x, ORIFICE, r=p["mcat_r"])
        j = n.pipe(x, 0.08, a_pipe, p["heat_out"], name="cat out" + tag)
        # bank 1 (left) on the left of the car
        side = p["pair_x"] if i == 0 else -p["pair_x"]
        # (a) the reflective path: lined chamber, tube, lined chamber, the
        #     always-open tailpipe
        a_tube = p["tube_ratio"] * a_pipe
        y = n.pipe(j, 0.05, a_pipe, p["heat_box_a"], name="refl in" + tag)
        y = n.chamber(y, a_pipe, p["ch_len"], a_ch, p["heat_box"], p["refl_loss"],
                      a_out=a_tube, name="chamber a" + tag)
        y = n.pipe(y, p["tube_len"], a_tube, p["heat_box"], name="tube" + tag)
        y = n.chamber(y, a_tube, p["ch_len"], a_ch, p["heat_box_b"], p["refl_loss"],
                      a_out=a_tip, name="chamber b" + tag)
        y = n.pipe(y, p["tip_len"], a_tip, p["heat_tip"], name="tailpipe a" + tag)
        n.make(y, OPEN, radius=0.5 * p["tip_d"], noise=TAIL_NOISE,
               **cx.outlet(side + 0.5 * p["tip_gap"], p["tip_h"]))
        # (b) packed straight-through pipe, the flap, the second tailpipe
        y = n.pipe(j, p["perf_len"], a_pipe, p["heat_box"], p["perf_loss"],
                   name="perforate" + tag)
        y = _flap(n, y, p["tip_d"], p["heat_box_b"], "flap" + tag)
        y = n.pipe(y, p["tip_len"], a_tip, p["heat_tip"], name="tailpipe b" + tag)
        n.make(y, OPEN, radius=0.5 * p["tip_d"], noise=TAIL_NOISE,
               **cx.outlet(side - 0.5 * p["tip_gap"], p["tip_h"]))
    return n


def intake(eng):
    """Eight 0.32 m runners into one plenum, the 90 mm throttle, a duct, the
    airbox, two hoses to the two mouths beneath the side blades."""
    p = P
    n = Network(note="R8 4.2 intake: trumpets / dual inlet from Audi, throttle from the "
                     "RS4; volumes estimated", valve_noise=VALVE_NOISE)
    n.ear_height = cx.EAR_HEIGHT
    a_run = circle(p["runner_d"])
    a_thr = circle(p["throttle_d"])
    plenum = n.node()
    for k in range(len(eng.cylinders)):
        n.join(n.node(VALVE, index=k), plenum, p["runner"], a_run, 0.0, 2.0,
               name="runner %d" % (k + 1))
    x = n.pipe(plenum, 0.40, p["plenum_l"] * 1.0e-3 / 0.40, 0.0, 2.0, name="plenum")
    # a wide-open plate still costs 0.3 of a dynamic head (as plenum_intake)
    n.throttle_k = 0.3 / (2.0 * 1.18 * a_thr * a_thr)
    n.make(x, ORIFICE, k=n.throttle_k, r=0.02 * n.throttle_k, index=CH_THROTTLE,
           throat=a_thr, noise=LOSS_NOISE)
    x = n.pipe(x, p["duct"], a_thr, 0.0, name="duct")
    a_hose = circle(p["hose_d"])
    box = n.chamber(x, a_thr, 0.30, p["airbox_l"] * 1.0e-3 / 0.30, 0.0, 8.0,
                    a_out=2.0 * a_hose, name="airbox")
    # (the box's exit loss is a node of two pipe ends: a short neck, then the
    #  two hose fittings)
    box = n.pipe(box, 0.05, 2.0 * a_hose, 0.0, name="airbox outlets")
    for s, sign in enumerate((1.0, -1.0)):
        y = n.pipe(box, p["hose"], a_hose, 0.0, name="hose %d" % (s + 1))
        n.make(y, OPEN, radius=0.5 * p["hose_d"], noise=TAIL_NOISE,
               **cx.outlet(sign * p["mouth_x"], p["mouth_h"], y=p["mouth_y"],
                           axis=(sign, 0.0, 0.0)))
    return n


def cylinders(eng):
    """Each cylinder's charge follows what it drew through its own runner;
    the spread stays the core's default (3 %, inside the 2-5 % of real
    direct-injection engines)."""
    return dict(follow_flow=1.0)


def operating(sim, op):
    """The two flaps on the car's own channel: open at or above ``flap_rpm``
    AND under load; shut at idle, at low load and at low rpm (SSP 377 p. 33,
    RS4), with a little hysteresis."""
    p = P
    rpm = op["rpm"]
    mapf = op["p_intake"] / corelib.P_ATM
    try:
        load = float(sim._charge_rel(mapf))
    except Exception:
        load = mapf
    was = getattr(sim, "_r8_flap_open", False)
    lo = p["flap_rpm"] - (p["flap_hyst"] if was else 0.0)
    now = rpm >= lo and load >= (p["flap_load"] - (p["flap_load_hyst"] if was else 0.0))
    sim._r8_flap_open = now
    orifice = list(op["orifice"])
    while len(orifice) <= CH_R8_FLAP:
        orifice.append(1.0)
    orifice[CH_R8_FLAP] = 1.0 if now else _flap_shut_factor(p)
    op["orifice"] = orifice
    return op


# ---- NOTES: measured, 2026-11-15, core ABI 5 (shocks, own-height ground
# image), tools/v2_gate.py audiv8 with the values above.
#
# Gate (v2 / classic; orders in dB of the total, bands as shares):
#   2475 rpm, throttle 0.25: centroid 119 / 119 Hz, all eight bands within
#     4 dB.  Orders: 2.5 -4 / -4, 1.5 -7 / -11, 2 -18 / -12, 3 -27 / -5,
#     4.5 -33 / -12; the firing order 4 is -5 against -24 (unscored).
#   4125 rpm, full, flaps shut: centroid 327 / 220 Hz.  Scored bands within
#     5 dB, but UNSCORED 400-800 Hz -6 / -21 (+15) and 800-1600 -12 / -25
#     (+13): with the flaps shut the firing order's harmonics (8, 12) pass
#     the reflective path.  Orders 4 -4 / -4, 1 -9 / -12, 2 -21 / -4,
#     4.5 -28 / -15.
#   6188 rpm, full, flaps open: centroid 375 / 352 Hz.  200-400 Hz -17 / -8,
#     6.4-20 kHz -52 / -27 (unscored).  Orders 0.5 -5 / -8, 1 -10 / -5,
#     2.5 -20 / -9, 4.5 -18 / -9.
#   7590 rpm, full: centroid 145 / 269 Hz.  1.6-3.2 kHz -28 / -16, and
#     unscored 3.2-6.4 kHz -45 / -21, above 6.4 kHz -61 / -29.  Orders
#     0.5 -3 / -6, 1 -4 / -3, 2 -28 / -13, 4.5 -21 / -11.
#   Worst scored band 12 dB, worst main order 22 dB.
# Drive (tools/v2_render.py, D:/EngineSim/_claude_scratch/v2pc/cmp.py),
#   centroids v2 / classic: idle 56 / 99 Hz, light 109 / 130 Hz, full
#   351 / 545 Hz.  Light: 400-800 Hz -16 / -22, 800-1600 -32 / -35.  Full:
#   1.6-3.2 kHz -19 / -11, 3.2-6.4 kHz -34 / -16, above -52 / -25.
#   lines.py, idle sections: -67 and -71 dB (no control-block tone).
# Overrun: held 6500 rpm, throttle shut (flaps shut): 83.0 dB SPL ear-
#   weighted against 93.6 at full throttle; in the drive's lift 89.7-89.9
#   against 93.9-94.7 at full throttle at the same speed (the simulator holds
#   the manifold at 0.02 bar there and never cuts fuel -- outside this
#   file).  The earlier +2.9 dB overrun came from the shut flap modelled as
#   a turbulent loss alone, which passes small sound almost freely.
#
# HOW FRAGILE: each estimate moved alone to either end of its range changes
#   the worst scored band from 12 to 8-15 dB and the worst main order from
#   22 to 16-32 dB (prim 0.45 m: 9/17; perforate 0.40 m: 8/31; packing
#   20 dB/m: 8/32, its 7590 rpm centroid 278 Hz; box 12 l: 12/28; adjacent
#   pairs: 10/18; 4-into-1 0.35 / 0.60 m: 11/17, 13/26).  Single orders at
#   single points swing by 10 dB or more inside the ranges; the band shares
#   and centroids move much less.  No in-range set was chosen for its score.
#
# WHAT IS UNLIKE THE CLASSIC, AND WHY
#   * Strong integer low orders with a buried firing order (order 3 at -5
#     at part load, order 2 at -4 at 4125 rpm, order 4.5 at -9..-15, the
#     firing order 4 at -24 at part load): the classic voices these with a
#     +-41 % per-cylinder loudness spread (cyl_spread 0.75), runner lengths
#     spread 0.315-0.885 m on a car with equal-length pipes, and a fixed
#     18 degree delay on one bank.  With identical pulses each cross-plane
#     bank cancels orders 1, 2 and 3 exactly; the real sources (2-5 %
#     spread, per-cylinder breathing, square-law losses in the silencer)
#     give order 1 at high speed (here -4 to -10, classic -3 to -5) but not
#     order 2 at mid speed or a suppressed firing order.  Not reproduced.
#   * The top end at full throttle (1.6-20 kHz, 8-32 dB short): part of it
#     is the classic's voicing -- whine resonators tuned to the odd
#     quarter-wave harmonics nearest 3.5, 5 and 6.5 kHz, which two catalysts
#     and a packed silencer would not let ring -- and part is real content
#     the core does not model yet (valvetrain, injectors, mechanical noise,
#     shell radiation).  Not faked here.
#   * 4125 rpm with the flaps shut is too bright in the mid band (see
#     above): the modelled reflective path is a guess at internals nobody
#     has published; a real reflection silencer may well cut 400-1600 Hz
#     harder.
#   * The idle is darker than the classic's (56 against 99 Hz).
#   * The classic's continuous valve brightening and its "AVS" lift step at
#     5115 rpm have no counterpart in the car (two on/off flaps, cam phasing
#     only).
