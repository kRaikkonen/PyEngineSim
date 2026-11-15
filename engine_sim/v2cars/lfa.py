"""Lexus LFA (1LR-GUE, 4.8 l 72 degree V10, even firing): the v2 voice.

Preset keys "lfax" (the sound-hardware experiment) and "5".

FROM THE CAR (sources; confidence)
  Engine
    * 72 degree V10, bore x stroke 88 x 79 mm, CR 12.0, 412 kW at 8700 rpm,
      redline 9000 rpm (motor-fan.jp/article/15180 and /1395343;
      en.wikipedia.org/wiki/Toyota_LR_engine; high).
    * fully even firing, banks alternating, so each bank fires every 144
      degrees (archive.yamaha.com news 2009-10-21; toyotatimes.jp
      series/sound/004_1; high).  The preset's 1-6-5-10-2-7-3-8-4-9 with
      cylinders 1-5 on one bank gives exactly that (medium for numbering).
    * port injection; DOHC four valves; VVT-i (LFA catalogue 2011).
  Exhaust (Lexus LFA catalogue 2011 "Equal length exhaust system", high)
    * separate, equal-length, large-diameter 5-into-1 manifold per bank,
      stainless; "almost equal length (+-40 mm)" (developer interview,
      motor-fan.jp/article/15180; Yamaha Motor Technical Review 47gr05).
    * a catalytic converter per bank right after the manifold.
    * full dual pipes, then a SUB MUFFLER per bank ("a smaller silencer
      box"), then the titanium multi-stage main silencer behind the rear
      transaxle.
    * main silencer valve-actuated, dual stage: at 3000 rpm and below the
      valve is shut and the gas goes through several chambers, the banks
      entering separately, and leaves by the single LOWER tailpipe; above
      3000 rpm it bypasses into ONE resonance chamber and leaves almost
      directly by the two UPPER tailpipes; three stacked outlets, two over
      one, on the centre line (catalogue; media.lexus.co.uk
      'sounds-spectacular'; motor-fan.jp/article/15180; high).
    * the banks MERGE in the main silencer (10-2-1): Sango chose this so
      that the 2.5-order family of the two banks cancels and order 5 with
      its integer harmonics ('Octave Harmony') remains (K. Torimoto, JSAE
      Journal 70(7):73-79, 2016, abstract; high for the layout).
  Intake (catalogue 2011 'Symmetrical intake system'; global.toyota
  detail 308263; high)
    * ten individual electronic throttle bodies, one per cylinder,
      DOWNSTREAM of a horizontally split resin surge tank in the V
      (catalogue: "independent, electronically controlled throttle body"
      per cylinder); short runners, curl funnels inside the tank.
    * two air cleaners; a primary port always open and a secondary port
      that opens at 3000 rpm; the primary inlet duct is porous (lossy).
    * the tank sits directly beneath the bonnet (catalogue); air enters
      at the front of the engine bay (diagnosis brief: centre bonnet
      inlet; medium).
    * half orders were deliberately LEFT IN the intake (a 'rumble'):
      the connector positions were tuned so the cylinders' resonances
      nearly, not exactly, match (toyotatimes.jp series/sound/004_1).

ESTIMATED (none of these is published; each is an ENGINEERING ESTIMATE
inside the stated plausible range, not fitted to the classic voice)
  Exhaust
    * primary 40 mm bore (38-45 mm), mean length 0.50 m (0.35-0.60 m; the
      tuned-length rule for an 8700 rpm power peak gives ~0.5 m);
    * which cylinder gets which length inside the sourced +-40 mm:
      PRIMARY_OFFSETS (the assignment is unknown);
    * the merge into the 5-1 collector: one primary's jet expanding into
      the collector loses (1 - a_pri/a_col)^2 = 0.31 of its dynamic head
      (Borda-Carnot, 40 into 60 mm; converging-junction data 0.2-0.8);
      it damps the primaries' own resonances, which the +-40 mm lengths
      would otherwise turn into an uneven, half-order V10;
    * collector 0.20 m x 60 mm; dual pipes 60 mm (55-70 mm);
    * catalyst 0.12 m, 3x pipe area, linear resistance 2e4 Pa/(kg/s)
      (1e4-4e4: 3-6 kPa at full flow);
    * tunnel pipe 1.6 m to the sub muffler, 1.3 m on (2.6-3.4 m in all,
      from the front-mid engine to behind the transaxle);
    * sub muffler: straight-through (the gas stays in a perforated core
      tube at the pipe's bore), 0.30 m, packing 4 dB/m at 1 kHz (3-10
      dB/m).  A reflective box was tried: it darkened the top end by
      10-20 dB at 6750-8280 rpm, against Sango's brief to keep the high
      orders;
    * bank path difference 20 mm on one side (10-30 mm);
    * main silencer, valve open: ONE resonance chamber of 6 l, 0.25 m
      (4-10 l), entered with Borda-Carnot expansion losses; both banks
      meet in it (the 10-2-1 merge);
    * main silencer, valve shut ('several chambers', banks separate): per
      bank a 6 l and a 4 l chamber (0.25 / 0.18 m) joined by 45 mm tubes,
      then an 8 l outlet chamber both banks share (6-12 l each), packing
      10 dB/m (5-30); the lower tailpipe 0.80 m ('the longer lower pipe';
      0.6-1.1 m);
    * the valve: 0.4 dynamic heads open; shut, its leakage passes a small
      wave at about -34 dB (-25..-45 dB) -- see SHUT;
    * tailpipes 60 mm; upper outlets +-50 mm off the centre line (40-80
      mm), 0.45 m up (0.38-0.52 m); lower outlet 0.33 m up (0.28-0.40 m);
      all pointing straight back (core_exhaust.outlet: listener 1 m behind,
      0.5 m off the centre line, ear 1.2 m).
  Intake
    * runner (funnel mouth to valve) 0.28 m x 45 mm (0.20-0.35 m; 42-50
      mm), the throttle plate 0.08 m in from the funnel;
    * surge tank 7 l (1-2 x the displacement), 0.50 m long (the length of
      a bank), drawn as five segments with the two runners of each pair
      of cylinders tapped at each node;
    * the two connectors at the second and fourth node (positions and
      heights unpublished: 'tuned so the resonances nearly match');
    * air cleaners 5 l each (4-8 l), ducts 80 mm (70-90 mm); the porous
      primary duct 10 dB/m (5-20 dB/m);
    * the inlet mouth 3.3 m ahead of the rear, 1.05 m up (3.0-3.6 m;
      0.95-1.15 m).  Its angle is given side-on (90): the core's piston
      directivity holds only in front of an end, and the car body that
      shields it from a listener behind is not modelled.
  Cylinders
    * charge spread 0.03 (real metering and breathing scatter 0.02-0.05),
      left at the core's default.  follow_flow = 1 and a 4 % plate
      spread at part load were tried: neither moved any gate number by
      more than 1 dB, so neither is set.
  Burn: the core_voice textbook trends (nothing car-specific is known).

NOT MODELLED (the core cannot): the titanium shell's own radiation, the
surge tank's radiating walls, the cabin sound channel, body shielding.
Jet mixing noise (Network.jet) is left off: no LFA recording to check it
against yet.

AGAINST THE CLASSIC (tools/v2_gate.py lfax, 2026-11-15): order 5 leads
at 2700 rpm part load (valve shut), 6750 and 8280 rpm WOT, as in the
classic; the classic's sub-bass body (orders 0.5/1 within 2-9 dB of the
total, bands below 200 Hz at -2..-9) has no physical source outside the
car and is 25-35 dB short here; at 4500 rpm WOT the primaries' own
resonance (~640 Hz) and its harmonics lead instead of order 5.
"""
from __future__ import annotations

from ..core_exhaust import (CH_FREE, CH_THROTTLE, LOSS_NOISE, OPEN, ORIFICE, TAIL_NOISE,
                            VALVE, VALVE_NOISE, Network, _banks, circle, outlet)

# ---- exhaust estimates (see the docstring for the ranges)
PRIMARY_D = 0.040
PRIMARY_L = 0.50
# offsets inside the sourced +-40 mm, by position along each bank
# (ESTIMATE: which cylinder is long and which short is not published)
PRIMARY_OFFSETS = (0.00, +0.04, -0.02, +0.02, -0.04)
PIPE_D = 0.060
COLLECTOR_D = 0.060
# the merge into the collector: one primary's jet expanding into the
# collector loses (1 - a_pri/a_col)^2 of its dynamic head (Borda-Carnot):
# 0.31 for 40 into 60 mm (converging-junction data give 0.2-0.8)
MERGE_K = (1.0 - (PRIMARY_D / COLLECTOR_D) ** 2) ** 2
CAT_R = 2.0e4
TUNNEL_A, TUNNEL_B = 1.60, 1.30
SUB_L, SUB_LITRES, SUB_LOSS = 0.30, 3.0, 4.0
BANK_DL = 0.020
RES_LITRES = 6.0
# the meander path: per bank, chambers (length m, litres) joined by 45 mm
# tubes, then one outlet chamber both banks share (length m, litres)
MEANDER_CHAMBERS = ((0.25, 6.0), (0.18, 4.0))
OUTLET_BOX = (0.30, 8.0)
LOWER_L = 0.80
PACK_DB = 10.0
UPPER_X, UPPER_H, LOWER_H = 0.050, 0.45, 0.33

# ---- intake estimates
RUNNER_L, RUNNER_D, PLATE_AT = 0.28, 0.045, 0.08
TANK_LITRES, TANK_L = 7.0, 0.50
CLEANER_LITRES, DUCT_D, POROUS_DB = 5.0, 0.080, 10.0
MOUTH_Y, MOUTH_H, MOUTH_D = 3.3, 1.05, 0.100

CH_PORT2 = CH_FREE[0]           # the secondary intake port's valve
PORT2_RPM = 3000.0              # sourced (catalogue)
CH_EXVALVE = CH_FREE[1]         # the main silencer's valve
EXVALVE_RPM = 3000.0            # sourced (catalogue: shut at 3000 rpm and below)
# A shut valve's resistance multiplier.  The orifice carries a small linear
# part r (1 % of the pipe's wave impedance, negligible open); shut, it is
# r x 1e4 = 100 x the wave impedance, so a small wave leaks through at about
# -34 dB (ENGINEERING ESTIMATE of a shut butterfly's leakage: -25..-45 dB).
# With the quadratic part alone, a shut valve with no mean flow through it
# would pass small waves almost untouched.
SHUT = 1.0e4


def _valve(n, x, area, heat, channel, name):
    """A butterfly valve after node ``x`` on control ``channel``: 0.4
    dynamic heads open, plus a linear part of 1 % of the wave impedance.
    Returns the node behind it."""
    y = n.pipe(x, 0.10, area, heat, name=name)
    n.loss(y, 0.4, area, heat)
    t = n.t_ambient + heat * (1100.0 - n.t_ambient)
    z = (1.33 * 287.0 * t) ** 0.5 / area             # Pa per kg/s
    n.nodes[y].r = 0.01 * z
    n.nodes[y].index = channel
    return y


def build_exhaust(eng, pri_l=PRIMARY_L, offsets=PRIMARY_OFFSETS, merge_k=MERGE_K,
                  sub="straight", sub_litres=SUB_LITRES, sub_loss=SUB_LOSS, bank_dl=BANK_DL,
                  res_litres=RES_LITRES, pri_d=PRIMARY_D, pipe_d=PIPE_D, heights=True,
                  jet=False, lower_l=LOWER_L, pack_db=PACK_DB):
    """The exhaust; the keyword arguments are the estimates above (for
    sensitivity runs), the defaults the car's values."""
    n = Network(note="LFA: 10-2-1 from Lexus/Sango; dimensions estimated (v2cars/lfa.py)")
    # the silencer valve is driven by `operating` on its own channel, not
    # by core_voice's CH_FLAP rule (which leaves a shut valve transparent
    # to small waves: see _valve)
    n.flap_rpm = 0.0
    a_pri, a_pipe = circle(pri_d), circle(pipe_d)
    a_tube = circle(0.045)
    a_out_box = OUTLET_BOX[1] * 1e-3 / OUTLET_BOX[0]
    res_in = n.node()                               # the one resonance chamber
    quiet = n.node()                                # the meander path's outlet box
    for i, cyls in enumerate(_banks(eng)):
        col = n.node()
        for j, k in enumerate(cyls):
            L = pri_l + (offsets[j] if offsets else 0.0)
            v = n.node(VALVE, index=k)
            if merge_k > 0.0:
                y = n.pipe(v, L - 0.03, a_pri, 1.0, 4.0, name="primary %d" % (k + 1))
                n.loss(y, merge_k, a_pri, 1.0)
                n.join(y, col, 0.03, a_pri, 1.0, 4.0, name="merge %d" % (k + 1))
            else:
                n.join(v, col, L, a_pri, 1.0, 4.0, name="primary %d" % (k + 1))
        x = n.pipe(col, 0.20, a_pipe, 0.92, name="collector %d" % (i + 1))
        x = n.pipe(x, 0.12, 3.0 * a_pipe, 0.85, 40.0, name="catalyst %d" % (i + 1))
        n.make(x, ORIFICE, r=CAT_R)
        dl = bank_dl if i == 1 else 0.0
        x = n.pipe(x, TUNNEL_A + dl, a_pipe, 0.68, name="tunnel pipe %da" % (i + 1))
        if sub == "chamber":
            x = n.chamber(x, a_pipe, SUB_L, sub_litres * 1e-3 / SUB_L, 0.60, sub_loss,
                          name="sub muffler %d" % (i + 1))
            split = n.pipe(x, TUNNEL_B, a_pipe, 0.52, name="tunnel pipe %db" % (i + 1))
        elif sub:
            # straight through: the gas stays in the perforated core tube at
            # the pipe's bore; the packing round it absorbs
            x = n.pipe(x, SUB_L, a_pipe, 0.60, sub_loss, name="sub muffler %d" % (i + 1))
            split = n.pipe(x, TUNNEL_B, a_pipe, 0.52, name="tunnel pipe %db" % (i + 1))
        else:
            split = n.pipe(x, TUNNEL_B + SUB_L, a_pipe, 0.52, name="tunnel pipe %db" % (i + 1))
        # valve open: past the chambers into the resonance chamber
        y = _valve(n, split, a_pipe, 0.46, CH_EXVALVE, "valve in %d" % (i + 1))
        y = n.pipe(y, 0.10, a_pipe, 0.44, name="bypass %d" % (i + 1))
        a_res = res_litres * 1e-3 / 0.25
        n.loss(y, (1.0 - a_pipe / a_res) ** 2, a_pipe, 0.44)
        n.join(y, res_in, 0.02, a_pipe, 0.44, name="into chamber %d" % (i + 1))
        # valve shut: the meander path, each bank on its own through its
        # chambers into the shared outlet chamber
        y = n.pipe(split, 0.08, a_pipe, 0.44, name="chamber in %d" % (i + 1))
        for c, (cl, cv) in enumerate(MEANDER_CHAMBERS):
            y = n.chamber(y, a_pipe if c == 0 else a_tube, cl, cv * 1e-3 / cl,
                          0.42 - 0.02 * c, pack_db, a_out=a_tube,
                          name="chamber %d%s" % (i + 1, "abc"[c]))
            y = n.pipe(y, 0.12, a_tube, 0.40 - 0.02 * c, name="chamber tube %d%s" % (i + 1, "abc"[c]))
        n.loss(y, (1.0 - a_tube / a_out_box) ** 2, a_tube, 0.38)
        n.join(y, quiet, 0.02, a_tube, 0.38, name="into outlet chamber %d" % (i + 1))
    quiet = n.pipe(quiet, OUTLET_BOX[0], a_out_box, 0.37, pack_db, name="outlet chamber")
    y = n.pipe(quiet, 0.02, a_pipe, 0.36, name="lower exit")
    quiet = n.loss(y, 0.5 * (1.0 - a_pipe / a_out_box), a_pipe, 0.36)
    a_res = res_litres * 1e-3 / 0.25
    res_out = n.pipe(res_in, 0.25, a_res, 0.42, 4.0, name="resonance chamber")
    for j, x_off in enumerate((UPPER_X, -UPPER_X)):    # the two upper tailpipes
        y = n.pipe(res_out, 0.02, a_pipe, 0.41, name="upper exit %d" % (j + 1))
        n.loss(y, 0.5 * (1.0 - a_pipe / a_res), a_pipe, 0.41)
        y = n.pipe(y, 0.28, a_pipe, 0.40, name="upper tailpipe %d" % (j + 1))
        kw = outlet(x_off, UPPER_H) if heights else dict(distance=outlet(x_off, UPPER_H)["distance"])
        n.make(y, OPEN, radius=0.5 * pipe_d, noise=TAIL_NOISE, **kw)
    y = n.pipe(quiet, lower_l, a_pipe, 0.36, name="lower tailpipe")
    kw = outlet(0.0, LOWER_H) if heights else dict(distance=outlet(0.0, LOWER_H)["distance"])
    n.make(y, OPEN, radius=0.5 * pipe_d, noise=TAIL_NOISE, **kw)
    if heights:
        n.ear_height = 1.2
    n.jet = bool(jet)
    return n


def build_intake(eng, runner_l=RUNNER_L, runner_d=RUNNER_D, tank_litres=TANK_LITRES,
                 connectors=(1, 3), heights=True):
    n = Network(note="LFA intake: ten throttles after a split surge tank (catalogue); "
                     "dimensions estimated (v2cars/lfa.py)", valve_noise=VALVE_NOISE)
    a_run = circle(runner_d)
    banks = _banks(eng)
    # the tank: five nodes along the bank, closed at both ends
    seg = TANK_L / 5.0
    a_tank = tank_litres * 1e-3 / TANK_L
    nodes = [n.node()]
    n.pipe(nodes[0], 0.5 * seg, a_tank, 0.0, 2.0, name="tank end front")
    for _ in range(4):
        nodes.append(n.pipe(nodes[-1], seg, a_tank, 0.0, 2.0, name="tank"))
    n.pipe(nodes[-1], 0.5 * seg, a_tank, 0.0, 2.0, name="tank end rear")
    # each runner: funnel in the tank, the throttle plate, runner to the valve
    a_thr = circle(runner_d)
    k_each = 0.3 / (2.0 * 1.18 * a_thr * a_thr)      # a wide-open plate: 0.3 heads
    for b in banks:
        for j, k in enumerate(b):
            f = n.pipe(nodes[j], PLATE_AT, a_run, 0.0, 2.0, name="funnel %d" % (k + 1))
            n.make(f, ORIFICE, k=k_each, r=0.02 * k_each, index=CH_THROTTLE,
                   throat=a_thr, noise=LOSS_NOISE)
            n.join(f, n.node(VALVE, index=k), runner_l - PLATE_AT, a_run, 0.0, 2.0,
                   name="runner %d" % (k + 1))
    # ten plates in parallel: core_voice sizes the multiplier on the total flow
    n.throttle_k = k_each / (len(eng.cylinders) ** 2)
    # the two ports into the tank, two air cleaners, one mouth
    a_duct = circle(DUCT_D)
    mouth = n.node()
    for c, (tap, porous) in enumerate(((connectors[0], True), (connectors[1], False))):
        x = n.pipe(nodes[tap], 0.15, a_duct, 0.0, name="port %d" % (c + 1))
        if c == 1:                                   # the secondary port's valve
            x = _valve(n, x, a_duct, 0.0, CH_PORT2, "port 2 valve")
        x = n.pipe(x, 0.30, a_duct, 0.0, POROUS_DB if porous else 0.0, name="inlet hose %d" % (c + 1))
        a_box = CLEANER_LITRES * 1e-3 / 0.25
        x = n.chamber(x, a_duct, 0.25, a_box, 0.0, 8.0, name="air cleaner %d" % (c + 1))
        n.join(x, mouth, 0.35, a_duct, 0.0, POROUS_DB if porous else 0.0, name="duct %d" % (c + 1))
    x = n.pipe(mouth, 0.20, circle(MOUTH_D), 0.0, name="inlet")
    kw = outlet(0.0, MOUTH_H, y=MOUTH_Y)
    kw["angle_deg"] = 90.0
    if not heights:
        kw = dict(distance=kw["distance"])
    n.make(x, OPEN, radius=0.5 * MOUTH_D, noise=TAIL_NOISE, **kw)
    if heights:
        n.ear_height = 1.2
    return n


def exhaust(eng):
    return build_exhaust(eng)


def intake(eng):
    return build_intake(eng)


def operating(sim, op):
    """The silencer valve opens above 3000 rpm and the secondary intake
    port at 3000 rpm (catalogue)."""
    orf = list(op["orifice"])
    orf[CH_PORT2] = 1.0 if op["rpm"] >= PORT2_RPM else SHUT
    orf[CH_EXVALVE] = 1.0 if op["rpm"] > EXVALVE_RPM else SHUT
    op["orifice"] = orf
    return op
