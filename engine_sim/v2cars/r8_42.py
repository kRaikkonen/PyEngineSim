"""Audi R8 4.2 FSI (2007-2012, engine BYH; preset ``audiv8``): the v2 voice's
exhaust and intake, from the car's hardware.

Every number below is either FROM THE CAR (source named) or an ENGINEERING
ESTIMATE with the range it could plausibly take.  Where the R8's own sources
are silent and the documented sister engine (the RS4's BNS, same 4.2 FSI
family, Audi Self-Study Programme 377) is used, it says so: that is an
INFERENCE, not an R8 fact.

HOW THE ESTIMATES ARE SET (Leo, 2026-11-16: "keeping it real enough, make
these cars resemble the classic").  No recording of this car exists, so the
classic voice is the reference INSIDE the physical ranges.  An estimate
marked [CLASSIC] was chosen inside its range because it brings v2 closer to
the classic -- "chosen inside its range to resemble the classic" -- scored
as tools/v2_gate.py scores (bands and main orders against the classic at
held points) on the gate's four points AND seven more held points, so that
the choice is not a fit to four.  The ranges come from the hardware and
were not widened for it (one was narrowed, on physical grounds: the link
pipe's bore).  Unmarked estimates keep their phase-1 value (the middle of
the range, or the best-supported value in it).  What each choice is worth,
and what stays unlike the classic and why, is in the notes at the end.

FROM THE CAR (with sources)
  Engine
  * 90 degree V8, firing order 1-5-4-8-6-3-7-2 at 90 degree intervals, so
    each bank fires at 90-180-270-180 degrees (cross-plane crank).  84.5 x
    92.8 mm, 4163 cc, compression about 12.5:1.  [SSP 377 "The 4.2 l V8 FSI
    engine", pp. 8-9 (RS4 BNS; the R8's BYH is the same engine family)]
  * FSI = direct injection.  Both camshafts are turned by hydraulic swivel
    motors, "adjustment range of the camshafts is 42 crank angle degrees",
    with "implementation of 'internal exhaust gas recirculation' through
    the use of a corresponding valve overlap"; no lift switching.  The
    high-revving engine's valve opening angles are 230 (intake) and 220
    (exhaust) crank degrees, lift 11 mm.  [SSP 377 pp. 16, 31; Audi R8 2008
    owner's manual: "variable camshaft adjustment for intake and exhaust
    camshafts"]  The preset's "port" and "AVS" tags belong to the classic
    voice and are left alone; the core is told about neither.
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

INFERRED FROM THE SISTER ENGINE (RS4 BNS, SSP 377) -- not documented for
the R8 itself
  * A fan-type 4-into-2-into-1 manifold per bank with "the individual pipes
    kept apart until they merge" for good pulse separation [SSP 377 pp.
    32-33, RS4].  The R8 sources say only "equal-length pipes"; the later RS5
    4.2 FSI is described with 4-into-1 manifolds.  A 4-into-1 is therefore
    equally possible; the module keeps the 4-2-1 of the documented sister
    engine (``P["manifold"]``; the 4-into-1 alternative is measured in the
    notes).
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
    is also plausible.  (Each bank fires at 90-180-270-180 degrees, so no
    two of its cylinders discharge into the same state of the pipes, and
    the square-law losses and the shocks mix the bank's half orders: with
    every cylinder given the same charge and burn -- spread 0,
    follow_flow 0 -- orders 1, 2 and 3 still come out at -16/-7/-17 dB of
    the total at 4125 rpm and -5/-11/-10 at 6188 rpm, full throttle
    (measured, see the notes).  Identical pulses on a rigid train would
    cancel them exactly; the pipes do not.  No voicing spread is needed
    for the integer orders.)
  Dimensions (value, range)
  * Primaries 36 mm [CLASSIC] (36-40) x 0.34 m [CLASSIC] (0.30-0.45);
    secondaries 48 mm [CLASSIC] (42-48) x 0.18 m [CLASSIC] (0.18-0.30);
    collector to primary catalyst 0.05 m [CLASSIC] (0.05-0.15).
    4-into-1 alternative: primaries 0.45 m (0.35-0.60).  Wall loss of the
    primaries 4 dB/m at 1 kHz (2-6, the shared _manifold helper's figure).
  * Primary catalyst (metal substrate, SSP 377 p. 32 for the RS4): brick
    0.08 m (0.06-0.10), 2.75 x the pipe area (2-3.5), linear resistance
    1.0e4 Pa s/kg (0.5e4-1.5e4: 1-3 kPa at the rated 0.2 kg/s per bank),
    channel absorption 40 dB/m (20-60).
  * Link pipe from the manifold module to the silencer behind the gearbox:
    60 mm bore (54-61: aftermarket R8 V8 mid-pipes are 2.25-2.5 in tube, a
    size quoted by its OUTSIDE diameter, 57-64 mm, less walls of 1.2-1.6
    mm; phase 1's 55-65 reached past the larger tube's bore) x 0.95 m
    [CLASSIC] (0.8-1.4).
  * Main catalyst at the silencer inlet: 0.12 m (0.10-0.15), 3 x the pipe
    area (2.5-4), 1.0e4 Pa s/kg (0.5e4-1.5e4), 40 dB/m (20-60).
  * Silencer volume per bank 12 l [CLASSIC] (12-25 l; the casing spans
    most of the rear, and the OEM rear section weighs about 40 kg --
    tmcmotorsport vendor claim -- consistent with a large box).  Path (a):
    two chambers of half the volume each, 0.27 m long (0.20-0.35), joined
    by a tube 0.20 m (0.10-0.30) of 0.75 x the pipe area (0.5-1.0);
    "sound-absorbing reflection silencer" -> lined, 20 dB/m at 1 kHz
    (10-30).  Path (b): a perforated straight-through pipe 0.55 m
    (0.40-0.70) in packing, 35 dB/m at 1 kHz (20-50; a Sabine estimate for
    a packed 60 mm perforate gives about 25-50).  The chambers' entry and
    exit losses are Borda-Carnot (Network.chamber): physics, not
    estimates.
  * Short connecting stubs (catalyst outlet 0.08 m, chamber inlet 0.05 m,
    flap housing 0.10 m, airbox neck 0.05 m): fittings no source resolves,
    each 0.03-0.15 m; at these lengths they move only resonances above
    about 1.5 kHz.
  * The flaps: butterfly valves in the tailpipe bore, built with the one
    valve model of core_exhaust (`Network.butterfly`).  Open: 0.4 dynamic
    heads (0.2-0.6, a butterfly with its shaft at full opening).  Shut: the
    leak round the disc, a linear resistance that passes a small wave
    30 dB down (20-40, core_exhaust.SHUT_TL_DB: closing a butterfly
    raised a muffler's transmission loss by 15-20 dB, Talegaonkar, Agrewale
    and Vora, SAE 2016-28-0193, which a leakier disc could not do).  Phase 1
    stated the leak as a clearance gap of 2 % of the bore round a 3 mm rim
    (a laminar slit, 12 mu l / (rho w h^3), mu 3.4e-5 Pa s for air at
    750 K, Incropera & DeWitt Table A.4): that passes a small wave only
    about 6.6 dB down, against the 15-20 dB measured, so that gap was too
    wide (20-40 dB is a radial clearance of 0.16-0.07 mm) and the loss is
    now stated directly.  A shut flap with a turbulent loss alone passes a
    small wave almost whole (dp = k q|q| vanishes for small q).
  * Tailpipes 65 mm bore (55-75; the visible trims are larger) x 0.25 m
    (0.15-0.35); the two of a pair 0.12 m apart (0.10-0.14); the pairs
    centred 0.65 m either side of the centre line [CLASSIC] (0.50-0.65,
    inside the 1904 mm body); 0.38 m above the road (0.32-0.45: in the
    lower bumper, above the diffuser openings, on a car 1252 mm tall);
    pointing straight back.
  * Gas temperature along the path, as the network's ``heat`` (0 = outside
    air, 1 = port gas): primaries 1.0, secondaries 0.95 (the shared
    _manifold helper), collector 0.94, primary catalyst 0.92, link 0.78,
    main catalyst 0.70, catalyst outlet 0.68, silencer 0.66-0.56, tailpipes
    0.50.  Each +-0.1: a 1.1 m link at 0.2 kg/s loses some 100-200 K; the
    silencer more.  (An open end radiates by its volume velocity, so the
    tailpipes' 0.50 also sets how hard they push the air: at full load
    about 700 K, 2.4 x the outside air's push.)
  * Flap map (an INFERENCE from the RS4, see above): open at or above 4500
    rpm (3700-5000) AND at a charge of at least 0.35 of full (0.25-0.50;
    "shut at low load", so shut on a closed-throttle overrun).  Hysteresis
    300 rpm (200-500) and 0.05 of charge (0.03-0.10): a modelling choice
    standing for the ECU's debounce, not a car fact.  The flaps sit on the
    car's own control channel CH_FREE[0] (channel 3), set by `operating`
    (the documented hook for a car's own valves); the shared CH_FLAP is not
    used.
  * Cam phasing at part load: the engine's internal exhaust gas
    recirculation by valve overlap (FROM THE CAR, SSP 377 p. 16, above);
    the map is not published.  The core's valve events are core_spec's
    generic head (266/270 degrees, 25 degrees of overlap at zero lift; at
    1 mm lift 233/232 degrees -- the RS4's are 230/220 -- and -11 degrees
    of overlap); `operating` moves them as the phasers would: at part load
    the intake events 20 degrees earlier and the exhaust events 30 degrees
    later [CLASSIC] (each 0-42, the phasers' authority; this counts from
    the generic head as the minimum-overlap end of both phasers' travel --
    an assumption: SSP 377 p. 16 says the adjusters lock at standstill
    with the intake in advance and the exhaust in retard, i.e. at the
    maximum-overlap end, and the generic head's place in that travel is
    not known), i.e. 50 degrees
    more overlap, 39 degrees at 1 mm lift (a third-party description of
    the engine gives 47 degrees of maximum overlap for the internal EGR --
    australiancar.reviews, not verified -- which a shift of 30 + 30 would
    pass; 30 + 30 scored the same as 20 + 30); none at full load, where the
    charge is wanted.  The shift is whole at a manifold pressure of 0.40
    atm and below, nothing at 0.85 atm and above, linear between (a
    modelling choice: whole at 0.30-0.50, gone at 0.80-0.90); none at the
    idle speed -- "when idling, minimal valve
    overlapping ... optimising even running" (MS Motorservice Technipedia,
    "Camshaft adjustment for pollutant reduction") -- and whole from twice
    the idle speed, linear between (whole at 1.5-2.5 x idle); none while
    the fuel is cut on the overrun (no burn to dilute: a modelling
    choice).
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
  * Charge spread 2 % [CLASSIC] (real direct-injection engines 2-5 %).
    ``follow_flow`` = 1: each cylinder's share of the charge follows what it
    really drew through its own runner -- the physics, not a level (0
    would throw that away).

WHERE IT IS HEARD FROM: the shared chase camera (core_exhaust.CHASE: 6 m
behind the car, 0.5 m off the centre line, 1.2 m up).  The block stands at
the core's mid-engine place (core_exhaust.block_where: 1.3 m ahead of the
rear, 0.50 m up; 7.35 m from the listener); this module gives no block()
of its own.

NOT MODELLED: the BYH's real cam profiles (only the phasing is modelled, as
a shift of core_spec's generic head), the tumble flaps, the body's
shielding of the intake mouths (it would make them quieter at the rear
listener), valvetrain / injector / mechanical noise, jet mixing noise
(Lighthill at its literature constant changes nothing measurable at the
gate's points on this car -- four 65 mm tips keep the exit speed low --
and stays off, as for every car without a recording to check it against).

WHAT THIS DOES NOT REPRODUCE OF THE CLASSIC VOICE: see the notes at the end.
"""
from __future__ import annotations

import itertools

from .. import core_exhaust as cx
from .. import corelib
from ..core_exhaust import (Network, circle, ORIFICE, OPEN, VALVE, CH_FREE,
                            CH_THROTTLE, TAIL_NOISE, LOSS_NOISE, VALVE_NOISE)

# the car's own control channel for its two flaps (core_voice leaves 3-5 to us)
CH_R8_FLAP = CH_FREE[0]

# ---- the numbers (see the docstring for sources / ranges; [CLASSIC]: chosen
#      inside its range to resemble the classic)
P = dict(
    manifold="4-2-1",       # inferred from the RS4 (SSP 377); "4-1" the alternative
    prim_len=0.34, prim_d=0.036,    # [CLASSIC] both
    prim_len_41=0.45,       # 4-into-1 alternative
    sec_len=0.18, sec_d=0.048,      # [CLASSIC] both
    col_len=0.05,                   # [CLASSIC]
    pipe_d=0.060,
    pcat_len=0.08, pcat_ratio=2.75, pcat_r=1.0e4, pcat_loss=40.0,
    link=0.95,                      # [CLASSIC]
    mcat_len=0.12, mcat_ratio=3.0, mcat_r=1.0e4, mcat_loss=40.0,
    box_l=12.0,             # litres per bank [CLASSIC]
    ch_len=0.27,
    refl_loss=20.0,         # dB/m at 1 kHz, the lined reflective chambers
    tube_len=0.20, tube_ratio=0.75,
    perf_len=0.55, perf_loss=35.0,
    tip_d=0.065,
    tip_len=0.25,
    pair_x=0.65, tip_gap=0.12, tip_h=0.38,      # pair_x [CLASSIC]
    heat_col=0.94, heat_pcat=0.92, heat_link=0.78, heat_mcat=0.70, heat_out=0.68,
    heat_box_a=0.66, heat_box=0.62, heat_box_b=0.56, heat_tip=0.50,
    # the flaps (Network.butterfly: open flap_k heads, shut flap_tl dB down)
    flap_k=0.4, flap_tl=30.0,
    flap_rpm=4500.0, flap_hyst=300.0, flap_load=0.35, flap_load_hyst=0.05,
    # cam phasing at part load: degrees LATER (the core's sign), intake / exhaust
    cam_pl_i=-20.0, cam_pl_e=30.0,          # [CLASSIC] both
    cam_map_full=0.40, cam_map_none=0.85,   # manifold pressure, fraction of 1 atm
    cam_idle_full=2.0,                      # x idle speed: the whole shift from here
    # intake
    runner=0.32, runner_d=0.044, plenum_l=8.0, throttle_d=0.090,
    duct=0.35, airbox_l=10.0, hose=1.2, hose_d=0.075,
    mouth_x=0.90, mouth_y=1.5, mouth_h=0.65,
    # cylinders
    spread=0.02,                            # [CLASSIC]
)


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
    node ``x`` (a 0.10 m valve body, on the car's own channel); returns the
    node behind it.  The one valve model of core_exhaust
    (`Network.butterfly`): open ``flap_k`` dynamic heads; shut (the channel
    x core_exhaust.SHUT) the leak round the disc, a linear resistance that
    passes a small wave ``flap_tl`` dB down."""
    p = P
    area = circle(d)
    y = n.pipe(x, 0.10, area, heat, name=name)
    return n.butterfly(y, area, heat, k_open=p["flap_k"], channel=CH_R8_FLAP,
                       tl_db=p["flap_tl"], shut=cx.SHUT)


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
    the spread is ``P["spread"]`` (inside the 2-5 % of real direct-injection
    engines)."""
    return dict(spread=P["spread"], follow_flow=1.0)


def _clamp01(v):
    return min(max(v, 0.0), 1.0)


def cam_shift(sim, op):
    """(intake, exhaust) cam shift in degrees LATER for the operating point
    ``op``: the part-load overlap of the docstring, faded in by manifold
    pressure and from idle, none on a fuel cut."""
    p = P
    if op.get("fuel_cut", 0):
        return 0.0, 0.0
    mapf = op["p_intake"] / corelib.P_ATM
    w = _clamp01((p["cam_map_none"] - mapf) / (p["cam_map_none"] - p["cam_map_full"]))
    idle = float(sim.engine.idle_rpm)
    w *= _clamp01((op["rpm"] - idle) / ((p["cam_idle_full"] - 1.0) * idle))
    return w * p["cam_pl_i"], w * p["cam_pl_e"]


def operating(sim, op):
    """The car's own hardware on the operating point: the two flaps on the
    car's own channel -- open at or above ``flap_rpm`` AND under load; shut
    at idle, at low load and at low rpm (SSP 377 p. 33, RS4), with a little
    hysteresis -- and the cam phasers (`cam_shift`), as the corelib.control
    arguments ``intake_phase_deg`` / ``exhaust_phase_deg``, which the shared
    operating point leaves at 0."""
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
    orifice[CH_R8_FLAP] = 1.0 if now else cx.SHUT
    op["orifice"] = orifice
    op["intake_phase_deg"], op["exhaust_phase_deg"] = cam_shift(sim, op)
    return op


# ---- NOTES: measured 2026-11-16 on core ABI 7 (the chase listener 6 m behind
# and 0.5 m off the centre line, the block placed, shut valves that shut,
# open ends radiating by volume velocity, the overrun fuel cut, entropy
# waves), with the values above.  Scripts and logs:
# D:/EngineSim/_claude_scratch/v2p2/r8_42/.
#
# GATE, tools/v2_gate.py audiv8 (worst scored band / worst main order, dB;
#   per point 2475 rpm at throttle 0.25, then 4125, 6188, 7590 rpm full):
#   the phase-1 file on this core   17 / 27   (4/27, 17/27, 17/16, 16/19)
#   this file                       12 / 14   (2/13, 3/3, 12/14, 7/8)
#   v2 / classic, orders in dB of the total, bands as shares of it:
#   2475, 0.25: all scored bands within 2 dB (unscored: 800-1600 Hz 4 dB
#     short, 1.6-20 kHz 19-34 dB short), centroid 142 / 118 Hz.  Orders
#     2 -10/-11, 3 -4/-5, 1.5 -21/-11, 2.5 -17/-4, 4.5 -23/-12; the firing
#     order 4 is -4 against -24 (unscored).
#   4125, full (flaps shut): bands within 4 dB up to 800 Hz, centroid 233 /
#     216 Hz.  Orders 1 -14/-11, 1.5 -17/-14, 2 -6/-4, 4 -2/-4.  Above
#     800 Hz 3-35 dB short (unscored: the classic is under -20 there).
#   6188, full: 20-100 Hz -20/-8, centroid 342 / 366 Hz.  Orders 0.5 -20/-8,
#     1 -5/-5, 2.5 -23/-8, 4 -8/-13, 4.5 -16/-9; 3.2-6.4 kHz -34/-20.
#   7590, full: 20-100 Hz -13/-6, 400-800 Hz -4/-10, centroid 336 / 263 Hz.
#     Orders 0.5 -13/-6, 1 -5/-3, 2 -13/-13, 4.5 -19/-11.
#   (The classic varies by about 1 dB from run to run; v2 is repeatable.)
# SEVEN MORE HELD POINTS (2062 and 2888 rpm at throttle 0.25, 2475 at 0.12;
#   3465, 4785, 5528, 6930 rpm full), scored the same way against the
#   classic: the phase-1 values (with this flap model) 19 / 25, mean band
#   5.7, mean order 11.3 dB; this file 14 / 18, 4.5 / 6.8.
# EACH [CLASSIC] CHOICE MOVED BACK ALONE to its phase-1 value (scored as the
#   gate scores against averaged classic runs: worst band / worst order,
#   mean band / mean order, on the gate's points | on the seven more):
#     this file              12.4/14.3  3.4/5.4  |  13.8/18.1  4.5/6.8
#     primaries 0.38 m       10.3/15.4  3.5/6.2  |  14.7/24.9  4.9/7.3
#     primaries 38 mm        11.9/15.9  3.5/5.5  |  13.6/20.4  4.6/7.2
#     secondaries 0.24 m     10.2/15.0  3.5/5.5  |  13.1/26.7  4.9/7.1
#     secondaries 45 mm      11.3/14.7  3.7/5.7  |  14.2/20.6  4.6/7.2
#     collector 0.10 m       11.3/14.8  3.4/5.5  |  14.0/19.2  4.5/6.9
#     link 1.10 m            11.4/15.5  3.7/5.9  |  15.3/21.4  4.7/7.6
#     silencer 18 l          12.5/13.9  3.9/6.4  |  14.8/26.4  5.2/7.2
#     tip pairs at 0.58 m    14.5/15.1  3.6/6.1  |  13.8/19.4  4.7/7.4
#     spread 3 %             16.1/15.9  3.7/5.7  |  13.5/18.7  4.6/6.9
#     no intake cam shift    12.4/14.3  3.5/5.3  |  18.6/20.3  4.7/7.0
#     no exhaust cam shift   13.2/19.8  4.2/6.8  |  17.5/21.1  4.9/7.7
#     no cam shift at all    12.4/18.1  4.1/6.9  |  16.3/21.9  4.8/7.9
#   Every move back is worse on the sum of the two sets; some single
#   numbers improve (a fit to the classic inside the ranges is still a fit:
#   single orders swing by 5-10 dB across the ranges, the band shares and
#   centroids much less).  The link pipe's 60 mm stayed: 61 mm scored the
#   same.  Toward the classic the spread would go below 2 %, out of its
#   range (spread 0: 7.8/16.3, 2.9/5.1); it stays at the range's floor.
# THE 4-INTO-1 ALTERNATIVE (P["manifold"] = "4-1", the rest as above),
#   primaries 0.35 / 0.45 / 0.60 m: gate's points 13.0/17.7, 12.0/16.4,
#   11.8/31.6; the seven more 29.8/22.3, 21.9/17.6, 18.5/22.8 -- the
#   sister engine's 4-2-1 stays the closer.  Jet noise on: no scored
#   number moves.
# IDENTICAL CYLINDERS (spread 0, follow_flow 0): orders 1/2/3 at full
#   throttle -16/-7/-17 dB (4125 rpm), -5/-11/-10 (6188), -4/-13/-15
#   (7590) -- the pipes, not a spread, make them.  At 2475 rpm / 0.25 the
#   cam shift lifts order 2 from -30 to -8 (classic -11): each cylinder of
#   a bank meets a different exhaust pulse in its overlap.
# DRIVE, tools/v2_render.py audiv8 (../v2_demo; v2 / classic):
#   cmp.py centroids: idle 88 / 99 Hz, light 136 / 129, full 309 / 538 (the
#     phase-1 file on this core: 61, 122, 295).  Light-throttle bands within
#     3 dB of the classic up to 1.6 kHz, 13-25 dB short above.  Full: within
#     4 dB up to 800 Hz, 4-22 dB short above 800 Hz.  Idle: 400-1600 Hz
#     18-24 dB short.
#   levels.py, dBFS raw (ear-weighted): v2 idle -24.2 (-41.5), light -11.9
#     (-23.5), full -12.6 (-17.3), lift -22.8 (-30.2); classic -9.1 (-25.4),
#     -9.5 (-22.8), -12.1 (-18.0), -9.5 (-18.0).  The lift plays 10.2 dB
#     (12.9 ear-weighted) under full throttle.
#   lines.py, idle sections: -73.0 and -76.3 dB (no control-block tone).
# OVERRUN, held with the throttle shut (fuel cut, flaps shut, MAP 0.02-0.03
#   atm, the idle governor's trim at its real overrun value 0, cam shift 0)
#   against full throttle at the same speed, ear-weighted dB SPL at the
#   listener (phase-2 audit; the tuner's first rows came from a probe that
#   left the cold-start idle trim on, MAP 0.15-0.21, no fuel cut): 4950 rpm
#   78.6 / 93.9, 6188 80.4 / 91.7, 7425 86.6 / 94.2, and 84.9 / 88.3 at
#   6765 rpm where full throttle dips.
# THE LISTENER'S OFFSET (shared, not this car's; core_exhaust keeps 0.5 m,
#   range 0-1 m): on the gate's points 0.0 m 12.8/30.7, 0.5 m 12.4/14.3,
#   1.0 m 8.6/10.2, 1.5 m 11.4/8.4 (mean order 10.8, 5.4, 3.4, 3.8).
#
# WHAT IS UNLIKE THE CLASSIC, AND WHY
#   * Order 0.5 and the 20-100 Hz share at high speed (6188 rpm: -20 against
#     -8; 7590: -13 against -6).  The two banks' half orders leave their
#     tailpipes in antiphase (bank B fires bank A's pattern a turn later);
#     6 m behind the car and 0.5 m off its centre line the two pairs' paths
#     differ by about 0.1 m, under 2 % of a wavelength at 50-60 Hz, so they
#     cancel to about -19 dB of one bank.  The classic voices its 'bank
#     character' with a fixed 18 degree crank delay on one bank, a +-41 %
#     per-cylinder loudness spread and runners of 0.315-0.885 m -- none of
#     which the car has.  Wider tip pairs (0.65 m, the top of the range)
#     are as far as the hardware goes; the listener's offset is not this
#     file's to move.
#   * The firing order 4 at part load (-4 against -24) and the half orders
#     1.5 / 2.5 / 4.5 at 2475, 6188 and 7590 rpm (7-15 dB short): the same
#     voicing, which buries the firing order under the per-cylinder spread.
#   * The top end at full throttle: 3.2-20 kHz 14-35 dB short, the drive's
#     full-throttle centroid 309 against 538 Hz.  Part of it is the
#     classic's whine resonators (the odd quarter-wave harmonics nearest
#     3.5, 5 and 6.5 kHz), which could not ring through two catalysts and a
#     packed silencer; part is real content the core does not model yet
#     (valvetrain, injectors, mechanical noise, shell radiation).
#   * The idle is darker above 400 Hz (18-24 dB short), and quieter as
#     played (the playback's dynamics and the core's limiter, not this car).
#   * The classic's continuous valve brightening and its "AVS" lift step at
#     5115 rpm have no counterpart in the car (two on/off flaps, cam phasing
#     only).
