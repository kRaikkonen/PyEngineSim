"""Lexus LFA (1LR-GUE, 4.8 l 72 degree V10, even firing): the v2 voice.

Preset keys "lfax" (the sound-hardware experiment) and "5".

FROM THE CAR (sources; confidence)
  Car
    * 4505 mm long on a 2605 mm wheelbase (en.wikipedia.org/wiki/Lexus_LFA;
      high); overhangs 940 mm front, 960 mm rear (auto-data.net 'Lexus LFA
      4.8 V10'; cararac.com/spec/lexus/lfa; medium: spec aggregators, the
      two agree), so the front axle stands 3.565 m ahead of the rear.
      Front-mid engine (behind the front axle), rear transaxle.
  Engine
    * 72 degree V10, bore x stroke 88 x 79 mm, CR 12.0, 412 kW at 8700 rpm,
      redline 9000 rpm (motor-fan.jp/article/15180 and /1395343;
      en.wikipedia.org/wiki/Toyota_LR_engine; high).
    * fully even firing, banks alternating, so each bank fires every 144
      degrees (archive.yamaha.com news 2009-10-21; toyotatimes.jp
      series/sound/004_1; high).  The preset's 1-6-5-10-2-7-3-8-4-9 with
      cylinders 1-5 on one bank gives exactly that (medium for numbering).
    * port injection; DOHC four valves; VVT-i (LFA catalogue 2011).
  Exhaust
    * a separate 5-into-1 stainless manifold per bank, each branch formed
      in one piece, "almost equal length (+-40 mm)" (developer interview,
      motor-fan.jp/article/15180; high).  (Toyota Times' sound article,
      series/sound/004_1, calls the LFA's exhaust and intake systems
      equal-length; its passage on unequal pipes making half orders is a
      general explanation, not about the LFA.  The +-40 mm is the only
      source for unequal primaries.)
    * per bank a catalytic converter right after the manifold, full dual
      pipes in the centre tunnel, a SUB MUFFLER per bank ("a smaller
      silencer box"), then the titanium multi-stage main silencer behind the
      rear transaxle, three tailpipes (Lexus LFA catalogue 2011,
      kurumacatalog.com 2011_Lexus_LFA_catalog.pdf, as read in the phase-1
      diagnosis; the phase-1 audit could not re-verify the per-bank
      catalyst and sub muffler online; medium).
    * main silencer valve-actuated, dual stage: at 3000 rpm and below the
      valve is shut and the gas goes through several chambers, the banks
      entering separately, and leaves by the single LOWER tailpipe; above
      3000 rpm it bypasses into ONE resonance chamber and leaves almost
      directly by the two UPPER tailpipes; the outlets are stacked, two over
      one, centred (media.lexus.co.uk 'sounds-spectacular';
      motor-fan.jp/article/15180; catalogue; high).  The lower pipe is the
      longer one (jalopnik.com 2070065, citing Maisteer; medium).
    * the banks MERGE in the main silencer (10-2-1), so that the two banks'
      2.5-order family cancels and order 5 with its integer harmonics
      remains (K. Torimoto (Sango), 'Exhaust sound development of Lexus
      LFA', JSAE Journal 70(7):73-79, 2016, abstract via J-GLOBAL; high for
      the layout, full text not read).
  Intake
    * ten individual electronic throttle bodies, one per cylinder,
      DOWNSTREAM of a horizontally split resin surge tank in the V; short
      runners, curl funnels inside the tank (global.toyota detail 308263;
      motor-fan.jp/article/1395343; catalogue; high).
    * a primary port always open and a secondary port that opens at 3000
      rpm; the primary inlet duct is porous (catalogue; media.lexus.co.uk;
      jalopnik.com 2070065; high).  Two air cleaners (catalogue only, not
      re-verified online).
    * half orders were put into the intake on purpose; the surge tank's air
      connectors were optimized in position and height (motor-fan.jp/
      article/15180; toyotatimes.jp series/sound/004_1; high, magnitude not
      published).
  Not published anywhere found: primary length and bore, collector, tunnel
  pipe and silencer dimensions and internals, tailpipe lengths and heights,
  outlet spacing, runner and tank dimensions, the inlet's place, cam data.
  Every one of those below is an ENGINEERING ESTIMATE [plausible range].

ESTIMATED.  Rule of 2026-11-16 (Leo: "keeping it real enough, make these
cars resemble the classic"): inside its physically justified range, an
estimate may take the value that makes v2 sound more like the classic
voice; each such choice is marked CLASSIC-LIKE below.  "Resemble" was
judged where physics can reach it (D:/EngineSim/_claude_scratch/v2p2/lfa:
a WOT sweep 4050-8550 rpm plus 2700/0.25 and 3600/0.22 against the classic,
both voices renormalised above 200 Hz; the firing-family profile, how far
the firing family 5/10/15/.. stands over every other half order -- the
classic's own margin is +12 dB --, and the bands above 800 Hz), together
with tools/v2_gate.py and the drive's lift.
  Exhaust
    * primary 40 mm bore [38-45 mm: the usual primary rules for a 480 cm3
      cylinder breathing to 8700 rpm]; mean length 0.50 m [0.35-0.60 m;
      the tuned-length rule for an 8700 rpm power peak gives ~0.5 m].
      0.55 and 0.60 m were tried: no better, and order 5's dip at
      3600-4500 rpm stays.
    * the sourced +-40 mm as a TAPER along each bank, -30/-15/0/+15/+30 mm
      from the front cylinder back (PRIMARY_OFFSETS x OFFSET_SCALE 0.75).
      Range: the largest deviation 30-40 mm (scale 0.75-1.0: "+-40 mm"
      read as the spread the developer achieved); which cylinder is long
      is not published.  CLASSIC-LIKE: the taper at 0.75 kept the firing
      family over every other half order at all 11 WOT points (the sourced
      JSAE result, and the classic's clean octave harmony), where the
      phase-1 assignment let non-firing half orders lead at 4500 rpm (the
      phase-1 audit's objection); also tried: the taper the other way,
      outer-long, outer-short, scales 0.5-1.
    * MERGE_K 0.80 dynamic heads at each primary's collector end: the
      primary's own quadratic losses lumped there, because the core's pipes
      carry no steady friction -- the merge (Borda-Carnot (1 - a_pri/
      a_col)^2 = 0.31 for 40 into 60 mm; converging-junction data 0.2-0.8)
      plus Darcy friction fL/D = 0.02 x 0.50 / 0.040 = 0.25 plus two smooth
      bends (0.1-0.25 each) [about 0.6-1.3, the sum of those parts;
      central ~0.86].  Phase 1 counted the
      Borda-Carnot term alone (0.31).  CLASSIC-LIKE inside the range: it
      damps the cylinders' backflow differences (the firing family stands
      +10.8 dB over the other half orders on the WOT sweep against +8.3
      with 0.31, all else equal; the classic +12.3) and the closed-throttle
      overrun's resonances, so the lift plays quieter than full throttle
      (the classic's lift is quieter only ear-weighted, -3.2 dB; raw it is
      2.8 dB louder than its pull): with 0.31 the drive's lift played as loud as
      the pull or louder (+0.4 / 0.0 dB raw / ear-weighted; phase 1's file
      +1.2 / +0.7 dB).
    * collector 0.20 m x 60 mm; dual pipes 60 mm [55-70 mm].
    * catalyst: a 0.12 m brick [0.08-0.15 m] at 3x the pipe's area; its
      flow resistance 2e4 Pa s/kg (Hagen-Poiseuille in the channels of a
      200 cpsi brick at 1000 K: 2.3e4; 400 cpsi 5.3e4) and its sound
      absorption 15 dB/m at 1 kHz [15-31 dB/m: Kirchhoff's visco-thermal
      loss in the channels of a 200-900 cpsi monolith at 1000-1150 K,
      hydraulic radius 0.8-0.39 mm].  Phase 1's 40 dB/m was outside that.
      CLASSIC-LIKE: 200 cpsi, the brightest end (the classic preset's own
      cell density); 400 cpsi (22 dB/m, 5.3e4) was tried.
    * cat exit to the silencer valve 2.4 m in all (tunnel pipe 1.155 m, the
      sub muffler 0.30 m, tunnel pipe 0.945 m) [1.9-2.9 m: the cat exits
      0.8-1.1 m behind the front axle, the valve 0.5-0.8 m ahead of the
      rear, 1.7-2.3 m apart, x 1.1-1.3 for the routing round the
      transaxle].  Phase 1's 3.2 m was outside that.  The middle of the
      range, and CLASSIC-LIKE as well: tried at merge 0.31, 1.9 and 2.15 m
      put the bands above 800 Hz 2-3 dB further from the classic, 2.65 and
      2.9 m let a non-firing half order lead at one or two speeds, and at
      1.9 and 2.9 m the drive's lift played 2.5-3.3 dB louder than the
      pull.
    * sub muffler: straight through (the gas stays in a perforated core
      tube at the pipe's bore), 0.30 m, packing 13 dB/m at 1 kHz [13-26
      dB/m: Sabine's 1.05 alpha^1.4 P/S with P/S = 66.7/m and alpha 0.3-0.5
      at 1 kHz for a 10-20 mm layer behind a perforate].  Phase 1's 4 dB/m
      was outside that (the phase-1 audit).  CLASSIC-LIKE: the brightest
      end; 20-26 dB/m (with 23-31 dB/m in the catalyst) put the bands above
      800 Hz 2-6 dB further from the classic.  Its internals are not
      published: straight through or a reflective box are both plausible;
      straight through is CLASSIC-LIKE (phase 1: a reflective box darkened
      the top end by 10-20 dB at 6750-8280 rpm).
    * bank path difference 20 mm on one side [10-30 mm].
    * main silencer, valve open: ONE resonance chamber of 6 l, 0.25 m long
      [4-10 l], entered with Borda-Carnot expansion losses, bare walls
      (0 dB/m) [0-6 dB/m: a resonance chamber is reflective by design];
      both banks meet in it (the 10-2-1 merge).  CLASSIC-LIKE: 0 dB/m, the
      brightest (phase 1: 4 dB/m).
    * main silencer, valve shut ('several chambers', banks separate): per
      bank a 6 l and a 4 l chamber (0.25 / 0.18 m) joined by 45 mm tubes,
      then an 8 l outlet chamber both banks share [6-12 l each], packing
      10 dB/m [4-18 dB/m: Sabine for a lined box of 6-8 l, P/S ~23/m, alpha
      0.3-0.8]; the lower tailpipe 0.80 m ('the longer lower pipe';
      0.6-1.1 m; the 2700 rpm part-load result depends on it -- at 1.1 m
      order 4 leads there, phase-1 audit).
    * the silencer valve: Network.butterfly, 0.4 dynamic heads open
      [0.2-0.6]; shut (x core_exhaust.SHUT) its leak passes a small wave
      34 dB down [20-40 dB, see core_exhaust SHUT_TL_DB].
    * tailpipes 60 mm, upper ones 0.28 m [0.15-0.40 m: they leave the
      silencer 'almost directly']; upper outlets +-50 mm off the centre line
      [40-80 mm], 0.38 m up [0.38-0.52 m]; lower outlet 0.28 m up [0.28-0.40
      m]; all straight back (core_exhaust.outlet measures each from the
      listener: by default the classic's chase camera, 6 m behind).
      CLASSIC-LIKE: the low ends of the height ranges (phase 1: 0.45 / 0.33
      m); the octave harmony a little cleaner.  Upper pipes of 0.15 m were
      tried: closer on the WOT sweep, but on the lift the manifold's
      zero-flow resonance (~174 Hz) then plays louder than the pull.
  Intake
    * runner (funnel mouth to valve) 0.28 m x 45 mm [0.20-0.35 m; 42-50
      mm], the throttle plate 0.08 m in from the funnel;
    * surge tank 7 l [4.8-9.6 l: 1-2 x the displacement], 0.50 m long (the
      length of a bank), drawn as five segments with the two runners of
      each pair of cylinders tapped at each node;
    * the two air connectors at the second and fourth node (their positions
      are not published, only that they were optimized);
    * air cleaners 5 l each [4-8 l], ducts 80 mm [70-90 mm]; the porous
      primary duct 10 dB/m [5-20 dB/m];
    * the inlet mouth 3.3 m ahead of the rear, 1.05 m up [3.0-3.6 m;
      0.95-1.15 m]: its place is not published.  Its angle is given
      side-on (90): the core's piston directivity holds only in front of an
      end, and the car body that shields it from a listener behind is not
      modelled.
  The block
    * its radiating centre 3.15 m ahead of the rear, 0.50 m up, on the
      centre line [about 2.9-3.25 m: the middle of an engine 0.6-0.7 m
      long whose front sits at or just behind the front axle, 3.565 m ahead
      of the rear; 0.35-0.55 m up].  Inside that range, and CLASSIC-LIKE as
      well (the margin is fragile: the firing family's lead at 2700 rpm part
      load is -2.3 dB at 2.95 m, +3.6 dB at 3.15 m): the block's
      structure band (0.5-3 kHz) still meets the exhaust's order 5 near 500
      Hz, so its place moves single lines by up to 5 dB; at 2.95 and 3.35 m
      a non-firing half order led at one speed (2700 rpm part load; 5850
      rpm WOT), at 3.15 m the firing family leads at every point of the
      sweep.  (The classic puts a front engine's body 3.5 m ahead of the
      exhaust, 0.5 m up, audio.py _tk_sources: outside a front-mid car.)
  Cylinders
    * charge spread 0.05 [0.02-0.05: real metering and breathing scatter].
      CLASSIC-LIKE: the top of the range (more of the orders below firing).
    * follow_flow 1: each cylinder's share of the tables' charge follows
      what it drew through its own runner and past its own primary (the
      core's physical mechanism; the half orders Toyota describes).
  Burn: the core_voice textbook trends (nothing car-specific is known).

NOT MODELLED (the core cannot): the titanium shell's own radiation, the
surge tank's radiating walls, the cabin sound channel, body shielding of
the intake mouth, shear-layer refraction at the tips.  Jet mixing noise
(Network.jet) is left off: at its literature constant it moved no gate row
by more than 1 dB here, and there is no LFA recording to check it against.

AGAINST THE CLASSIC (2026-11-16, chase camera; the core with the chase
listener, the placed block, Network.butterfly, the overrun fixes, entropy
waves; scratch D:/EngineSim/_claude_scratch/v2p2/lfa)
  tools/v2_gate.py lfax, worst band / worst main order (dB): phase 1's file
  35/43 (2700/0.25 8/15, 4500 35/43, 6750 30/36, 8280 33/33); this file
  40/42 (11/15, 39/42, 33/33, 40/40).  Without bands below 200 Hz and
  orders below 2: 3/14, 11/13, 7/4, 11/0 -> 4/14, 11/11, 3/2, 13/0.  At
  6750 rpm every band from 400 Hz up is within 3 dB of the classic.
  On the WOT sweep (11 speeds, 4050-8550 rpm) the firing family stands on
  average +9.7 dB over every other half order (min +3; +4 and +13 at
  2700/0.25 and 3600/0.22); phase 1's file +2.9 (min -3, and -2 at
  2700/0.25); the classic +12.3.
  The drive (tools/v2_render.py; levels.py, dBFS raw / ear-weighted): v2
  full -15.2 / -16.4, lift -17.7 / -19.7 (2.5 / 3.3 dB quieter; phase 1's
  file on this core played the lift 1.2 / 0.7 dB LOUDER).  The margin is
  thin beyond the drive's 2.5 s lift (phase-2 audit): stepped from WOT to
  a held 7000 rpm with the fuel cut, the overrun is quiet for 2 s, then
  builds to 102.3 dB SPL and settles at 97.0 against 95.3 at held WOT
  (order 5 leading: the core's low-MAP pumping, core-side); on a 6.5 s
  lift with the real drivetrain the physical level stays 10-15 dB under
  the pull, but playback compression brings the raw level back to the
  pull's after 2 s.  Idle sections
  of lines.py -72.4 and -66.3 dB.  cmp.py, light throttle: centroid 280
  Hz against the classic's 151 (phase 1's file on this core 487 Hz);
  full: 1338 against 592 Hz (1839), the bands from 800 Hz up within 2-5
  dB of the classic's.
  STILL UNLIKE THE CLASSIC, and why:
    * below 200 Hz.  At WOT v2's bands <100 / 100-200 Hz sit at -39..-43 /
      -26..-36 dB of the total against the classic's -2..-6 / -5..-9, orders
      0.5 / 1 at -30..-46 against -3..-16: these alone make the worst
      numbers.  The classic's are its voicing (a per-cylinder 'personality'
      15-20 x the real metering scatter, a +9 dB shelf at 110 Hz, +6 dB low
      EQ, a mostly in-duct perspective).  What physics offers inside its
      ranges (spread 5 %, follow_flow, the +-30 mm taper, the air
      connectors' places) moves them by under 5 dB; the cleaner, damped
      engine the overrun needs (merge loss, the smaller taper) puts the band
      below 100 Hz 3-7 dB under phase 1's file (worst band 35 -> 40).  This
      is not a claim that the real LFA has no low orders:
      Toyota Times quotes its sound lead asking for 1st-3rd order sounds
      and a muffler with deep bass at low rpm; an even-firing 10-2-1 V10
      just cannot make them as strong as the classic plays them.
    * order 5 dips at 3600-4500 rpm (4500 WOT: -18 dB of the total against
      the classic's -7; 3600 light: -19 against -3 re the energy above 200
      Hz), so 4500 rpm WOT is bright (order 25 leads; 1.6-6.4 kHz at -3 /
      -8 against -14 / -20).  No estimate in its range moves it (primary
      0.40-0.60 m, the tunnel, the chambers).
    * the octave harmony's own balance: v2's order 5 rules 6000-8500 rpm
      (400-800 Hz at -1..-2 dB of the total; the classic -4 at 6750, -15 at
      8280) where the classic's orders 10/15/20 come within 0-7 dB of it
      (its induction layer); firing-family profile 11.6 dB rms off.
    * the merge damping darkens the top against the classic's: bands above
      800 Hz relative to the energy above 400 Hz 10 dB rms off (phase 1's
      file 7 dB), though in the gate's own terms (dB of the total) they are
      closer (5.3 against 5.8 dB mean).
"""
from __future__ import annotations

from .. import core_exhaust
from ..core_exhaust import (CH_FREE, CH_THROTTLE, LOSS_NOISE, OPEN, ORIFICE, TAIL_NOISE,
                            VALVE, VALVE_NOISE, Network, _banks, circle, outlet)

# ---- exhaust estimates (see the docstring for the ranges)
PRIMARY_D = 0.040
PRIMARY_L = 0.50
# the sourced +-40 mm as a taper along each bank (front to back), and how
# much of it is used: the largest deviation 30 mm (range 30-40 mm)
PRIMARY_OFFSETS = (-0.04, -0.02, 0.00, +0.02, +0.04)
OFFSET_SCALE = 0.75
PIPE_D = 0.060
COLLECTOR_D = 0.060
# each primary's quadratic losses lumped at its collector end (the core's
# pipes carry no steady friction): the merge (Borda-Carnot 0.31 for 40 into
# 60 mm) + Darcy friction 0.25 + two bends -> about 0.6-1.3, central ~0.86
MERGE_K = 0.80
CAT_R, CAT_LOSS, CAT_L = 2.0e4, 15.0, 0.12
CAT_TO_VALVE = 2.4                       # m, cat exit to the silencer valve in all
SUB = "straight"
SUB_L, SUB_LITRES, SUB_LOSS = 0.30, 3.0, 13.0
TUNNEL_A = round(0.55 * (CAT_TO_VALVE - SUB_L), 3)     # 1.155 m: cat to the sub muffler
TUNNEL_B = round(0.45 * (CAT_TO_VALVE - SUB_L), 3)     # 0.945 m: sub muffler to the valve
BANK_DL = 0.020
RES_LITRES, RES_L, RES_LOSS = 6.0, 0.25, 0.0
MEANDER_CHAMBERS = ((0.25, 6.0), (0.18, 4.0))
OUTLET_BOX = (0.30, 8.0)
LOWER_L = 0.80
UPPER_L = 0.28
PACK_DB = 10.0
UPPER_X, UPPER_H, LOWER_H = 0.050, 0.38, 0.28
VALVE_K_OPEN = 0.4
VALVE_TL_DB = 34.0

# ---- intake estimates
RUNNER_L, RUNNER_D, PLATE_AT = 0.28, 0.045, 0.08
TANK_LITRES, TANK_L = 7.0, 0.50
CLEANER_LITRES, DUCT_D, POROUS_DB = 5.0, 0.080, 10.0
MOUTH_Y, MOUTH_H, MOUTH_D = 3.3, 1.05, 0.100

# ---- the block and the cylinders
BLOCK_Y, BLOCK_Z = 3.15, 0.50
SPREAD = 0.05
FOLLOW_FLOW = 1.0

CH_PORT2 = CH_FREE[0]           # the secondary intake port's valve
PORT2_RPM = 3000.0              # sourced (catalogue)
CH_EXVALVE = CH_FREE[1]         # the main silencer's valve
EXVALVE_RPM = 3000.0            # sourced (catalogue: shut at 3000 rpm and below)
SHUT = core_exhaust.SHUT        # a shut butterfly's channel multiplier


def _valve(n, x, area, heat, channel, name, tl_db=None):
    """A butterfly valve after node ``x`` on control ``channel`` (the one
    valve model, core_exhaust's Network.butterfly).  Returns the node
    behind it."""
    y = n.pipe(x, 0.10, area, heat, name=name)
    return n.butterfly(y, area, heat, k_open=VALVE_K_OPEN, channel=channel,
                       tl_db=VALVE_TL_DB if tl_db is None else tl_db, shut=SHUT)


def build_exhaust(eng, pri_l=PRIMARY_L, offsets=PRIMARY_OFFSETS, offset_scale=OFFSET_SCALE,
                  merge_k=MERGE_K, sub=SUB, sub_litres=SUB_LITRES, sub_loss=SUB_LOSS,
                  sub_l=SUB_L, bank_dl=BANK_DL, res_litres=RES_LITRES, res_loss=RES_LOSS,
                  pri_d=PRIMARY_D, pipe_d=PIPE_D, heights=True, jet=False, lower_l=LOWER_L,
                  upper_l=UPPER_L, pack_db=PACK_DB, cat_r=CAT_R, cat_loss=CAT_LOSS,
                  upper_h=UPPER_H, lower_h=LOWER_H, upper_x=UPPER_X, tunnel=(TUNNEL_A, TUNNEL_B),
                  valve_tl=VALVE_TL_DB, pitch=0.0, cat_l=CAT_L):
    """The exhaust; the keyword arguments are the estimates above (for
    sensitivity runs), the defaults the car's values."""
    import math
    n = Network(note="LFA: 10-2-1 from Lexus/Sango; dimensions estimated (v2cars/lfa.py)")
    # the silencer valve is driven by `operating` on its own channel
    n.flap_rpm = 0.0
    a_pri, a_pipe = circle(pri_d), circle(pipe_d)
    a_tube = circle(0.045)
    a_out_box = OUTLET_BOX[1] * 1e-3 / OUTLET_BOX[0]
    res_in = n.node()                               # the one resonance chamber
    quiet = n.node()                                # the meander path's outlet box
    tun_a, tun_b = tunnel
    for i, cyls in enumerate(_banks(eng)):
        col = n.node()
        for j, k in enumerate(cyls):
            L = pri_l + (offset_scale * offsets[j] if offsets else 0.0)
            v = n.node(VALVE, index=k)
            if merge_k > 0.0:
                y = n.pipe(v, L - 0.03, a_pri, 1.0, 4.0, name="primary %d" % (k + 1))
                n.loss(y, merge_k, a_pri, 1.0)
                n.join(y, col, 0.03, a_pri, 1.0, 4.0, name="merge %d" % (k + 1))
            else:
                n.join(v, col, L, a_pri, 1.0, 4.0, name="primary %d" % (k + 1))
        x = n.pipe(col, 0.20, a_pipe, 0.92, name="collector %d" % (i + 1))
        x = n.pipe(x, cat_l, 3.0 * a_pipe, 0.85, cat_loss, name="catalyst %d" % (i + 1))
        n.make(x, ORIFICE, r=cat_r)
        dl = bank_dl if i == 1 else 0.0
        x = n.pipe(x, tun_a + dl, a_pipe, 0.68, name="tunnel pipe %da" % (i + 1))
        if sub == "chamber":
            x = n.chamber(x, a_pipe, sub_l, sub_litres * 1e-3 / sub_l, 0.60, sub_loss,
                          name="sub muffler %d" % (i + 1))
            split = n.pipe(x, tun_b, a_pipe, 0.52, name="tunnel pipe %db" % (i + 1))
        elif sub:
            # straight through: the gas stays in the perforated core tube at
            # the pipe's bore; the packing round it absorbs
            x = n.pipe(x, sub_l, a_pipe, 0.60, sub_loss, name="sub muffler %d" % (i + 1))
            split = n.pipe(x, tun_b, a_pipe, 0.52, name="tunnel pipe %db" % (i + 1))
        else:
            split = n.pipe(x, tun_b + sub_l, a_pipe, 0.52, name="tunnel pipe %db" % (i + 1))
        # valve open: past the chambers into the resonance chamber
        y = _valve(n, split, a_pipe, 0.46, CH_EXVALVE, "valve in %d" % (i + 1), valve_tl)
        y = n.pipe(y, 0.10, a_pipe, 0.44, name="bypass %d" % (i + 1))
        a_res = res_litres * 1e-3 / RES_L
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
    a_res = res_litres * 1e-3 / RES_L
    res_out = n.pipe(res_in, RES_L, a_res, 0.42, res_loss, name="resonance chamber")
    axis = (0.0, -math.cos(math.radians(pitch)), math.sin(math.radians(pitch)))
    for j, x_off in enumerate((upper_x, -upper_x)):    # the two upper tailpipes
        y = n.pipe(res_out, 0.02, a_pipe, 0.41, name="upper exit %d" % (j + 1))
        n.loss(y, 0.5 * (1.0 - a_pipe / a_res), a_pipe, 0.41)
        y = n.pipe(y, upper_l, a_pipe, 0.40, name="upper tailpipe %d" % (j + 1))
        kw = outlet(x_off, upper_h, axis=axis)
        if not heights:
            kw = dict(distance=kw["distance"])
        n.make(y, OPEN, radius=0.5 * pipe_d, noise=TAIL_NOISE, **kw)
    y = n.pipe(quiet, lower_l, a_pipe, 0.36, name="lower tailpipe")
    kw = outlet(0.0, lower_h, axis=axis)
    if not heights:
        kw = dict(distance=kw["distance"])
    n.make(y, OPEN, radius=0.5 * pipe_d, noise=TAIL_NOISE, **kw)
    n.ear_height = core_exhaust.active_listener().z
    n.jet = bool(jet)
    return n


def build_intake(eng, runner_l=RUNNER_L, runner_d=RUNNER_D, tank_litres=TANK_LITRES,
                 connectors=(1, 3), heights=True, mouth=(MOUTH_Y, MOUTH_H), port2_tl=None):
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
    mouth_node = n.node()
    for c, (tap, porous) in enumerate(((connectors[0], True), (connectors[1], False))):
        x = n.pipe(nodes[tap], 0.15, a_duct, 0.0, name="port %d" % (c + 1))
        if c == 1:                                   # the secondary port's valve
            x = _valve(n, x, a_duct, 0.0, CH_PORT2, "port 2 valve", port2_tl)
        x = n.pipe(x, 0.30, a_duct, 0.0, POROUS_DB if porous else 0.0, name="inlet hose %d" % (c + 1))
        a_box = CLEANER_LITRES * 1e-3 / 0.25
        x = n.chamber(x, a_duct, 0.25, a_box, 0.0, 8.0, name="air cleaner %d" % (c + 1))
        n.join(x, mouth_node, 0.35, a_duct, 0.0, POROUS_DB if porous else 0.0, name="duct %d" % (c + 1))
    x = n.pipe(mouth_node, 0.20, circle(MOUTH_D), 0.0, name="inlet")
    kw = outlet(0.0, mouth[1], y=mouth[0])
    kw["angle_deg"] = 90.0
    if not heights:
        kw = dict(distance=kw["distance"])
    n.make(x, OPEN, radius=0.5 * MOUTH_D, noise=TAIL_NOISE, **kw)
    n.ear_height = core_exhaust.active_listener().z
    return n


def exhaust(eng):
    return build_exhaust(eng)


def intake(eng):
    return build_intake(eng)


def block(eng):
    """Where the block's radiating centre is on the car (see the docstring)."""
    return dict(y=BLOCK_Y, z=BLOCK_Z)


def cylinders(eng):
    return dict(spread=SPREAD, follow_flow=FOLLOW_FLOW)


def operating(sim, op):
    """The silencer valve opens above 3000 rpm and the secondary intake
    port at 3000 rpm (catalogue); shut, a valve's channel is x SHUT."""
    orf = list(op["orifice"])
    orf[CH_PORT2] = 1.0 if op["rpm"] >= PORT2_RPM else SHUT
    orf[CH_EXVALVE] = 1.0 if op["rpm"] > EXVALVE_RPM else SHUT
    op["orifice"] = orf
    return op
