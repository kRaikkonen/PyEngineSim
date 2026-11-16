"""Lamborghini Aventador LP 700-4 (L539, 6.5 litre 60 degree V12, port
injection, naturally aspirated) for the v2 core: the exhaust and the intake
as the car is built, every unknown dimension a labelled estimate.

Heard, like the classic voice, from its chase camera (core_exhaust.CHASE:
6 m behind the car, 0.5 m off the centre line, the camera 1.2 m up).  Every
open end is placed on the car and measured from the listener the networks
are built for (core_exhaust.outlet); the block sits where
core_exhaust.block_where puts a mid engine (1.3 m ahead of the rear
[1.0-1.8], 0.50 m up [0.40-0.60], the classic's own source map).  The ends
of that range (1.0 m / 0.40 m and 1.8 m / 0.60 m) move the gate's mean
errors by +0.3 / -0.3 dB and cost the real pass 0.6-0.8 dB, outside rule (1)
below at both ends, so this file does not set it.

FROM THE CAR
  * Engine: 60 degree V12, 6498 cc, bore 95 x stroke 76.4 mm, cylinder
    spacing 103.5 mm, CR 11.8, 700 hp at 8250 rpm, 690 Nm at 5500 rpm, dry
    sump; 665 mm tall including the intake, 848 mm wide including the
    exhaust manifolds.  [Lamborghini press release, Aventador LP 700-4
    (2011), ch. 4 and technical data,
    https://preview.thenewsmarket.com/Previews/lamb/DocumentAssets/200081.pdf]
  * Exhaust: "hydro-formed, thermally insulated three-into-one" manifolds;
    four pre-catalysts close to the engine (one per manifold); two main
    catalysts shortly before the muffler; the muffler casing holds two
    separate mufflers, one low-volume and one high-volume, switched by
    valves under engine-management control; one hexagonal tailpipe housing
    in the centre of the rear.  [press release (2011), exhaust section]
  * Four separate manifolds: left/right x front/rear (07M253171H, 07M253033H,
    07M253172H, 07M253034H).  [Eurospares parts catalogue 251.01.00]
  * The front and rear manifolds of each bank join in a Y-pipe that carries
    the catalyst section; aftermarket systems are 2 x 76 mm.  [Supersprint,
    Aventador LP 700-4 sport exhaust page]
  * Four tips side by side inside the central housing, pointing straight
    back.  [aftermarket listings ("4 central"); Akrapovic slip-on: four
    tips; photographs of the car]
  * WHERE THE TIPS ARE, in two photographs on Wikimedia Commons:
    File:Aventador_LP700-4_Rear_View.jpg (a straight rear view, scaled by
    the 520 mm EU number plate) and File:2015_Lamborghini_Aventador_LP700-4
    _Pirelli_Edition_6.5_Rear.jpg (three-quarter rear view: the housing's
    centre level with the rear hub, about 0.35 m up on its 335/30 ZR20
    tyre, 709 mm across).  The hexagonal housing sits in the black diffuser
    band below the bumper bar, about 0.41 m wide and 0.14 m tall (its top
    edge about 0.45 m up); the four tip centres stand 0.33-0.42 m above the
    road.  [read off the photographs by the independent audit of
    2026-11-16]
  * Two vacuum exhaust valves near the tips, shut until temperature and
    speed thresholds are met; the opening speed is not published.
    [lamborghini-talk owner threads; low-medium]  Placed here at the exits
    of the low-volume muffler, one per outer tip.
  * Firing order 1-12-4-9-2-11-6-7-3-10-5-8 (banks 1-6 / 7-12; kfz-tech, the
    engine plate).  Each bank fires its positions 1-4-2-6-3-5 every 120
    degrees, so each 3-into-1 group (1-3, 4-6, 7-9, 10-12) fires evenly every
    240 degrees and the front and rear groups of a bank alternate.  With
    equal paths they cancel at orders 1.5, 4.5, 7.5, 10.5; a path difference
    between the two legs of a bank's Y leaves those lines.
  * Valvetronic Designs (marketing): the OEM "front pipes" differ in length
    by roughly 5 inches (0.13 m), without saying which.  [elite-
    performance.com / ngpracing.com "free flow front pipes, equal length";
    low]  Not used as a number: FRONT_EXTRA_M is set by the selection rule
    below; that it lands on 0.13 m again is the 0.03 m grid, not the claim.
  * Intake: four individual throttle valves, two per side; inside the
    induction housing two flaps, several channels and one bypass choose the
    path by load and speed.  [press release (2011); Motor-Fan,
    https://motor-fan.jp/?p=1427547]  The air enters on the roof pillar
    behind the third side window, one on each side.  [press release, design]
  * Measured on Leo's phone recording of a real pass going away (the 6th at
    568-604 Hz, read as 5865 rpm; D:/EngineSim/_claude_scratch/real/
    aven_real.npy, reliable above 300 Hz only), dB re the 6th: 3 -33,
    3.5 -34, 4 -35, 4.5 -19, 5 -22, 5.5 -30, 6.5 -22, 7 -21, 7.5 -26, 8 -31,
    9 -28, 10.5 -22, 12 -14, 15 -30, 18 -24; bands re 400-800 Hz: 800-1.6k
    -8.4, 1.6-3.2k -13.5, 3.2-6.4k -20.9, 6.4-12.8k -40.6 (with the tyre and
    wind noise of the pass in them: an upper bound for the engine).

HOW THE VALUES WERE CHOSEN (refit 2026-11-16 after the independent audit;
scratch D:/EngineSim/_claude_scratch/v2p2/aventador/r4, harness ev4.py)
  * The real pass is scored with the listener where the recording was
    made: far behind the car (8 and 25 m, 2 m off the centre line; the real
    distance is not known), at 5700, 5865 and 6040 rpm (the 6th swept
    568-604 Hz), orders 3-18 re the 6th.  Two scores: the mean error per
    play (six plays) and the error of the window's power average (what a
    recording of the sweep measures).  The classic is scored at the gate's
    four points as tools/v2_gate.py scores it, against the mean of three
    classic runs (the classic varies 1-2 dB run to run; v2 does not).
  * Searched, every value inside its range: a 210-point grid of the three
    FIT lengths (PRIMARY_M 0.25-0.45 x REAR_LEG_M 0.15-0.45 x FRONT_EXTRA_M
    0-0.25 in steps of 0.05; tips 0.38 m, HEAT_TIP 0.78), 96 finer points
    (steps of 0.02-0.03) round its three best regions, the tip height and
    temperature over their ranges, one-at-a-time moves of every other
    estimate over its range, local refits round the best, and the drive's
    lift at four tip temperatures for the leading configurations -- about
    600 configurations (r4: fit1, fine1, th1, dr1, oat2, cmb1-2, loc1-2,
    rob1-4, fin_g).  Best real pass found: 6.13 dB per play, 4.61 dB window.
  * THE SELECTION RULE, in this order:
    (1) within 1.0 dB of both best real-pass scores (the real recording
        wins where it disagrees with the classic);
    (2) the drive's lift plays quieter than its full-load section, raw and
        ear-weighted, in levels.py's lift window (19.7-21.7 s) and in its
        late part (20.5-21.8 s), at HEAT_TIP 0.67, 0.72, 0.78 and 0.88 --
        so that the result does not hang on where the tip temperature sits
        in its range (the audit's objection to the rejected file);
    (3) of those, the lowest classic distance: the gate's mean band error
        plus its mean main-order error against the classic (its average
        over every band and main order it scores), dB.
    Four configurations passed (1) and (2); this file has the lowest
    classic distance of them (19.10 dB; the other three 19.6-19.8).  Rule
    (2) cost the most: the nine configurations tried with TO_BOX_M at
    0.35-0.40 m reached classic distances of 17.4-19.4 dB, but each let its
    lift play level with or over full load somewhere in the range of tip
    temperatures (smallest raw margins -0.5 to 0.0 dB): the hot pipes'
    overrun resonance (Core B: port-pressure-sensitive backflow into
    undamped zero-mean-flow resonances, a core limitation).  One
    configuration (75 mm tips on 0.32 / 0.20 / 0.16, classic distance 19.4)
    passed (2) and missed (1) by 0.01 dB (window 5.62 against 5.61).
  * CHOSEN: PRIMARY_M / REAR_LEG_M / FRONT_EXTRA_M = 0.32 / 0.23 / 0.13 m
    (FIT) with LV_LITRES 6 l, TIP_HEIGHT_M 0.42 m and HEAT_TIP 0.67: real
    pass 6.66 dB per play, 5.25 window.  The fit is resonant: one step of
    0.02-0.03 m in a length moves the scores by up to about 1 dB.
  * ORDER 7.5.  v2's front/rear 1.5-family rides the front leg's half-wave,
    c / 2 (REAR_LEG_M + FRONT_EXTRA_M): 734 Hz for the rejected file's
    0.43 m front leg at the legs' 1068 K, order 7.5 at 5870 rpm.  It stood
    at -4 dB re the 6th far behind the car (real -26) and, once the tips
    stood at their real height, as the strongest line at the gate's
    6375 rpm.  This file's 0.36 m front leg moves the half-wave to about
    880 Hz (order 7.5 at 7000 rpm): order 7.5 is -13 re the 6th far behind
    (real -26) and -8 dB of the total at 6375 rpm in the gate (classic -32)
    -- less, not gone.

ESTIMATED (no source gives them; plausible range in brackets; the constant
that holds each is named in capitals).  Every pipe's wall loss is the
core's own visco-thermal (Kirchhoff) law; the catalyst bricks add their
channels' loss and resistance, from their own cells; the mufflers are
unpacked.  The core's junctions are lossless: the collectors, the Ys and
the splits to the mufflers take nothing from the mean flow (a core
limitation).  Values marked CHOSEN TO RESEMBLE THE CLASSIC are inside their
ranges and listed, with what each does, in the section of that name below.
  Exhaust
  * Primaries PRIMARY_D = 38 mm bore [38-44] (CHOSEN TO RESEMBLE THE
    CLASSIC), PRIMARY_M = 0.32 m long (FIT, range [0.25-0.45] m); the three
    of a manifold differ by +-PRIMARY_SPREAD_M = 15 mm [0-30 mm]
    (hydro-formed pipes of slightly different routing).
  * Collector COLLECTOR_D = 55 mm [50-65] (0.6 of the three primaries'
    area), COLLECTOR_M = 0.06 m [0.04-0.10].
  * Pre-catalyst brick per manifold PRECAT_D = 95 mm [80-110] x PRECAT_M =
    0.10 m [0.075-0.13]; main catalyst per bank CAT_D = 130 mm [100-130]
    (CHOSEN TO RESEMBLE THE CLASSIC) x CAT_M = 0.12 m [0.10-0.15].
  * Both bricks have square cells, CELL_CPSI = 400 per square inch
    [300-600], walls CELL_WALL_MM = 0.17 mm [0.05 metal foil - 0.17
    ceramic]: channels 1.10 mm across.  THEIR FLOW RESISTANCE FOLLOWS FROM
    THESE (`_brick_kpa`: laminar flow in the channels with the
    developing-flow friction of Shah and London): 7.2 kPa across a pre-cat
    at a quarter of the rated air flow (1100 K gas), 7.3 kPa across a main
    cat at half of it (951 K).  Over 300-600 cpsi ceramic or metal
    substrates the bricks give 3.6-8.8 kPa (scratch catcalc.py).  It is a
    linear resistance, so it damps the manifold's resonances with or
    without mean flow -- on a closed-throttle lift too.
  * SO DOES THEIR ABSORPTION (`_brick_db`; CORRECTED 2026-11-16, audit):
    Zwikker and Kosten's visco-thermal solution for the channels
    (`_channel_np`: the circular-tube form at the square cell's hydraulic
    radius; pure Python, equal to scipy's Bessel functions to four
    decimals) gives 29.4 dB/m at 1 kHz in a pre-cat (shear wave number 3.8)
    and 27.0 in a main cat (4.3).  The lumped laminar resistance already
    takes 1.46 / 1.28 dB per brick at every frequency, so the brick pipe
    adds only the rest: 14.8 / 16.4 dB/m at 1 kHz, growing as sqrt(f).  The
    rejected file added a flat 25 dB/m on top of that resistance and so
    counted about 1.0 dB per brick at 1 kHz twice (scratch catloss.py).
  * Each brick is entered through a conical diffuser, which loses
    CONE_FACTOR = 0.5 [0.3-0.8] of the Borda-Carnot head of a sudden
    expansion (Idelchik, diffusers of 15-30 degrees total angle: kept
    shallow so that the flow spreads over the brick), and left through a
    conical nozzle of OUTLET_CONE_DEG = 60 degrees total angle [30-90]:
    Crane Technical Paper 410's contraction, 0.24 dynamic heads of the
    outlet flow at a pre-cat and 0.26 at a main cat (0.14-0.28 /
    0.15-0.31 over the range; 30 or 90 degrees moves the gate's mean
    errors by 0.1 dB).  ADDED 2026-11-16 (audit: the rejected file's
    outlets lost nothing although its docstring said contractions did).
    The muffler entries lose the full Borda-Carnot head, the muffler exits
    half of (1 - A_tip / A_box) (a sudden contraction).
  * Rear leg (pre-cat out -> Y) REAR_LEG_M = 0.23 m (FIT, [0.15-0.45] m);
    the front leg FRONT_EXTRA_M = 0.13 m longer (FIT, [0-0.31] m: 0 to three
    cylinder spacings).
  * Y -> main catalyst TO_CAT_M = 0.8 m [0.5-1.3] of PIPE_D = 68 mm [68-76]
    (the top is the 76 mm outer diameter of the aftermarket pipes, which
    rarely run smaller than the OEM's; 68 mm is kept by the selection rule,
    see CHOSEN TO RESEMBLE THE CLASSIC).
  * Main catalyst -> each muffler entry TO_BOX_M = 0.30 m [0.15-0.50]
    ("two main catalysts shortly before the muffler").
  * Mufflers: one single reflective chamber each, HV_LITRES = 20 l [12-30]
    and LV_LITRES = 6 l [4-12] (CHOSEN TO RESEMBLE THE CLASSIC), each
    BOX_L = 0.30 m end to end [0.25-0.45]; the volume in the network is
    exactly the stated one (box_litres() adds it up).  Reflective, so no
    packing: BOX_LINING_DB = 0 dB/m at 1 kHz on top of the wall law [0-20
    for a packed box].  The internals are not published; a single chamber
    is the simplest reading and was fixed before any comparison.  Stock
    rear silencer 28-30 kg.
  * Both banks feed both mufflers: two mufflers of different volume cannot
    be a left/right pair, so each must take both banks.  (Supersprint's
    replacement runs two streams; that is their design, not the OEM's.)
  * The high-volume muffler feeds the inner two tips; the low-volume one
    the outer two, each through a valve.  Valves open above FLAP_RPM =
    3500 [3000-4500] or FLAP_LOAD = 0.6 [0.5-0.8] of load; open, a valve
    costs FLAP_K = 0.4 dynamic heads [0.2-0.6] (a wide-open butterfly);
    shut, it passes sound SHUT_TL_DB = 30 dB down [20-40] (core_exhaust's
    butterfly, the one valve model).
  * Tails TAIL_M = 0.25 m [0.15-0.40] x TIP_D = 70 mm [60-80], tips at
    x = +-TIP_X = 0.05 / 0.15 m (four across the 0.41 m housing),
    TIP_HEIGHT_M = 0.42 m up [0.33-0.42] (CHOSEN TO RESEMBLE THE CLASSIC):
    the photographs' range (FROM THE CAR).  CORRECTED 2026-11-16 (audit):
    the rejected file stood its tips at 0.55 m, at the top of an
    unsupported range [0.35-0.55] -- inside the bumper -- where the chase
    camera's first ground notch (near 800 Hz) sat on v2's order 7.5 and hid
    it (the official gate 18 / 23 dB there, 22 / 25 dB at 0.40 m, same
    file).  At 0.42 m that notch is near 1050 Hz.
  * Gas temperature: the manifolds are insulated (press release), so the
    gas stays at port temperature to the pre-cat outlets, then cools
    linearly with path length to HEAT_TIP of the port's rise above ambient
    at the tips.  The network is built once, so HEAT_TIP is one number for
    every operating point.  A steady energy balance along this file's path
    (Dittus-Boelter inside, x1-2 for the pulsating flow; forced convection
    at 0-30 m/s and radiation outside; scratch D:/EngineSim/_claude_scratch/
    v2p2/aventador/heatcalc.py, reproduced by the audit) gives 0.77-0.88 at
    the rated flow (957-1048 K at the tips with an 1150 K port), 0.67-0.83
    at half of it, 0.55-0.76 at a quarter.  RANGE [0.67-0.88]: full-load
    running from half to the rated flow, which is what three of the four
    gate points, the real pass (about 0.78 of the rated flow) and the
    drive's pull are, and what a lift starts from (the core then slews the
    pipes' gas at 75 K/s).  NARROWED BY PHYSICS 2026-11-16 (audit): the
    rejected file's [0.55-0.88] reached down to the quarter-flow case, and
    its 0.60 put 720-800 K at the tips at the gate's full-load points --
    not the "about 810 K at full load" it said, and 150-250 K under this
    balance at the rated flow.
    HEAT_TIP = 0.67 (CHOSEN TO RESEMBLE THE CLASSIC) is the bottom of the
    range: the half-flow balance with strong cooling.  At the gate's
    full-load points that is 770 K (4250 rpm, where the balance gives
    770-880 K) to 860 K (7820 rpm, where it gives 940-1030 K: 80-170 K too
    cool there).  NOT FOLLOWED by a static profile: at light load (the
    2550 rpm / 0.25 gate point, about an eighth of the rated flow) the real
    tips run cooler, about 0.45-0.70.  Since the core radiates an open end
    by its volume velocity (x T / T_ambient), this is also a loudness fact:
    0.67 -> 0.88 is 834 -> 1003 K at an 1100 K port, +1.6 dB of source.
    What it does to the lift is stated in CHOSEN TO RESEMBLE THE CLASSIC.
  Intake
  * One plenum half per bank, PLENUM_LITRES = 3 l each [2-5], 0.62 m long
    (six cylinder spacings, sourced); runners RUNNER_M = 0.28 m [0.22-0.35]
    x RUNNER_D = 46 mm [42-50]: the middle of what the 665 mm engine height
    leaves between port and plenum, NOT tuned to anything.
  * Two THROTTLE_D = 60 mm throttles per half [55-70], wide open
    THROTTLE_K = 0.3 dynamic heads [0.2-0.5], ducts DUCT_M = 0.10 m to the
    plenum and 0.15 m to the airbox [0.05-0.30].
  * Each half fed from its own airbox AIRBOX_LITRES = 8 l [6-14] through a
    filter element of FILTER_KPA = 2 kPa at the rated flow of one side
    [1-3] (porous: a linear resistance), then a SNORKEL_D = 90 mm [80-110]
    x SNORKEL_M = 0.4 m [0.3-0.9] duct to its roof-pillar mouth.
  * The halves are joined at their runner ends by a flap (orifice channel 3)
    opening a short passage BALANCE_D = 80 mm [60-100] x BALANCE_L = 0.10 m
    [0.05-0.20] above BALANCE_RPM = 4500 [3500-5500]: this file's reading
    of "two flaps, several channels and one bypass".  Shut, it is a
    SHUT_TL_DB leak like the exhaust valves.  The internal topology is not
    published.
  * Mouths: MOUTH x = 0.9 m either side of the centre line [0.85-1.0],
    1.0 m up [0.9-1.05], 2.0 m ahead of the rear [1.6-2.4], opening facing
    forward and 45 degrees outward [0-60].  NOT MODELLED: the body's
    shielding of a roof-pillar mouth from a listener behind the car (my
    estimate 5-15 dB); the core radiates it as a free-field monopole (far
    behind the car v2's order 3, the mouths' line, is -16 re the 6th
    against the real -33; -31 without the intake).  Without the intake the
    gate's mean errors move by +0.3 dB and the real pass by +1.0 / +0.6 dB
    (its order 12 falls from -21 to -33, real -14).
  * The balance flap open costs FLAP_K like the exhaust valves (a
    butterfly too).  Each throttle's linear part is 0.02 of its turbulent
    one, as in core_exhaust.plenum_intake.  The airbox is 0.30 m long
    [0.2-0.4] with the filter across its middle.
  Construction (both networks): short connecting stubs of 0.05 m
  [0.03-0.10] where a loss needs a pipe on each side (cat outlets, box
  entries and exits, valve bodies).
  Cylinders and combustion
  * Cylinder charge spread CYL_SPREAD = 0.05 [0.02-0.05] (production
    engines differ 2-5 % in work; CHOSEN TO RESEMBLE THE CLASSIC); charge
    follows each cylinder's own breathing, FOLLOW_FLOW = 1 [0-1] (the
    core's physics fully on).
  * Cycle-to-cycle COV of IMEP at full load CCV_FULL = 0.03 [0.01-0.03]
    (Heywood ch. 9: 1-3 % for production SI engines at full load; CHOSEN TO
    RESEMBLE THE CLASSIC); the textbook rise at light load is
    core_voice.burn's.  With ccv > 0 the core's entropy waves scatter each
    cylinder's pulses.
  * Flow noise of the losses and ends: core_exhaust's starting values
    (VALVE_NOISE, LOSS_NOISE, TAIL_NOISE), not set per car.
  * Jet mixing noise (Network.jet) left OFF as negligible: Lighthill at the
    literature constant for four 70 mm tips at the rated flow (about
    70 m/s) is some 50 dB under the engine at the chase camera; switched
    on, it moves the gate's worst values by 0.1 dB and nothing else.
  * Cam phasing: both cams are variable on the car, but the ranges are not
    published; left at the core's fixed timing.

CHOSEN TO RESEMBLE THE CLASSIC (Leo, 2026-11-16: inside the physically
justified ranges, the value that makes v2 more like the classic).  Each
moved alone in the final file: gate worst band / worst main order, then
mean band / mean main-order error (dB, against the mean of three classic
runs); real pass per play / window (dB).  Final file: 22.6 / 26.4,
8.16 / 10.94 (classic distance 19.10); real pass 6.66 / 5.25.
  * TIP_HEIGHT_M 0.42 [0.33-0.42], the top of the photographs' range: at
    0.38 m 23.4 / 26.5, 8.70 / 11.23, real 6.59 / 5.19; at 0.33 m
    24.6 / 26.7, 9.89 / 11.69, real 6.54 / 5.15.
  * HEAT_TIP 0.67 [0.67-0.88], the bottom of its range: at 0.72
    22.5 / 26.1, 8.12 / 11.02, real 6.68 / 5.34; at 0.78 22.4 / 24.1,
    8.46 / 11.18, real 6.80 / 5.53; at 0.88 23.8 / 23.2, 8.85 / 11.10,
    real 7.02 / 5.59 (the worst values improve as it rises; the means and
    the real pass get worse).  THE LIFT, plainly: it plays quieter than
    full load at every value of the range (rule (2)), and the margin
    shrinks as the tips get hotter -- levels.py raw / ear-weighted, then
    the late lift raw / ear-weighted: 0.67 +3.7 / +3.6 (+2.4 / +2.2),
    0.72 +2.8 / +2.8 (+1.6 / +1.6), 0.78 +1.7 / +1.8 (+0.7 / +0.9),
    0.88 +0.7 / +0.9 (+0.2 / +0.4) dB.  So this choice widens the lift's
    margin; it does not create it.
  * LV_LITRES 6 [4-12]: at 8 l (the rejected file's) 22.2 / 23.7,
    8.51 / 11.32, real 6.84 / 5.22 -- better worst values, worse means.
  * CAT_D 0.130 [0.100-0.130]: at 0.112 24.3 / 26.6, 8.33 / 11.38, real
    6.99 / 5.77.
  * PRIMARY_D 0.038 [0.038-0.044]: at 0.040 22.3 / 26.3, 8.31 / 11.38,
    real 6.72 / 5.32.
  * CYL_SPREAD 0.05 [0.02-0.05]: at 0.04 24.2 / 27.6, 8.44 / 11.72 (real
    6.77 / 5.33); at 0.03 26.3 / 29.3, 8.78 / 12.72 (real 6.94 / 5.51).
  * CCV_FULL 0.03 [0.01-0.03]: at 0.02 no change at the gate's lines and
    bands (22.7 / 26.1, 8.18 / 10.93); the harmonic-to-noise ratio at
    6800 rpm full load falls from 29.7 dB (0.02) to 26.8 dB (classic 8.1;
    the real pass +6.2 with its tyre and wind noise).
  * The FIT point 0.32 / 0.23 / 0.13 (rule (3)); its neighbours moved
    alone, classic distance (real pass): PRIMARY_M 0.30 20.61 (7.14 /
    6.50), 0.34 19.91 (7.00 / 5.69), both outside rule (1); REAR_LEG_M
    0.20 18.68 (7.30 / 6.56, outside), 0.26 19.33 (6.63 / 5.35);
    FRONT_EXTRA_M 0.10 19.06 (6.62 / 5.72, outside by 0.11 dB), 0.16
    19.19 (6.45 / 5.11).
  Kept by the selection rule, not a classic choice: PIPE_D 0.068 (the
  rejected file's, chosen there to resemble the classic).  At 0.072
  22.7 / 24.2, 8.18 / 10.88 -- a classic distance 0.04 dB lower -- but its
  late lift plays 0.05 dB over full load (raw) at HEAT_TIP 0.88, so rule
  (2) keeps 0.068; real 6.83 / 5.41.

MEASURED (2026-11-16, the current core, chase camera, this file)
  * tools/v2_gate.py aven: worst band 22 dB, worst main order 25 dB (per
    point 8/25, 7/25, 21/21, 22/22).  The rejected file on this core:
    18 / 23 with its tips at the impossible 0.55 m, 22 / 25 at 0.40 m (the
    audit); its mean band / main-order errors 6.67 / 10.43 at 0.55 m and
    8.02 / 11.63 at 0.40 m, this file's 8.16 / 10.94.
  * Real pass: 6.66 dB per play, 5.25 window (best found inside the ranges
    6.13 / 4.61; the rejected file 6.62 / 5.75).  Window, v2 (real): 3 -16
    (-33), 3.5 -28 (-34), 4 -26 (-35), 4.5 -22 (-19), 5 -22 (-22), 5.5 -31
    (-30), 6.5 -27 (-22), 7 -21 (-21), 7.5 -13 (-26), 8 -29 (-31), 9 -27
    (-28), 10.5 -27 (-22), 12 -21 (-14), 15 -27 (-30), 18 -31 (-24).  Bands
    re 400-800 Hz: -15.3 / -25.4 / -39.7 / -56.4 (real -8.4 / -13.5 /
    -20.9 / -40.6): darker than the real car above 800 Hz.
  * Drive (tools/v2_render.py; levels.py): v2 idle / light / full / lift
    -19.6 / -14.2 / -12.9 / -16.7 dBFS raw and -35.3 / -19.8 / -14.6 /
    -18.2 ear-weighted -- the lift 3.8 dB (raw) and 3.6 dB (ear) under full
    load; its late part (20.5-21.8 s) 2.4 / 2.2 dB under, at -14.9 dBFS
    against the pull's -12.6 (the rejected file's late lift sat at the
    core's -12 dBFS RMS cap, level with the pull, on one line, order 1.5 at
    152 Hz; here its strongest lines are orders 6 and 7.5, and 152 Hz is
    6 dB under them).  Physically (the core's meter, ear-weighted): full
    load 105.9-107.8 dB SPL, the lift 96.6-101.8.  Held at one speed (full
    / 1.25 s after a lift / steady overrun, dB SPL ear-weighted): 5200 rpm
    91.9 / 91.7 / 94.5, 6000 102.8 / 97.6 / 92.2, 6400 104.3 / 100.5 /
    95.6, 7000 108.1 / 102.7 / 105.3, 7600 106.4 / 98.4 / 103.5 -- the
    steady overrun at 5200 rpm stands 2.6 dB over full load there (a dip
    in full load; Core B's leftover overrun resonance).  The classic plays
    its lift 0.7 dB over its full load raw (-9.8 / -10.5), 0.5 dB
    ear-weighted.
  * lines.py: start -49.4, idle -70.6 dB (the limit is -40); light -34.8
    (see STILL UNLIKE); the loaded sections -26.8 / -34.2 / -42.0 share
    their bins with the engine's harmonics (classic -31.8 / -30.6 / -43.6).
  * cmp.py centroids, v2 (classic): idle 107 (106) Hz, light 282 (118),
    full 752 (657).
  * golden.py check: REPRODUCIBLE (the classic untouched).

STILL UNLIKE THE CLASSIC (the official gate above; v2 against classic, dB
of the total)
  * The low-order body: orders 0.5 / 1 at 6375 rpm -30 / -19 (classic
    -9 / -7), at 7820 -29 / -25 (-7 / -4); order 2 at 4250 rpm -28 (-3) and
    at 2550 -15 (-3); below 100 Hz at 6375 / 7820 -30 / -29 (-8 / -7).
    These are the worst items.  The classic makes them with a per-cylinder
    'personality' of +-41 % from a random seed, a +9 dB shelf at 110 Hz,
    +6 dB of low EQ and an in-duct perspective; an even V12 has no real
    source for them, and the real cylinder spread is already at its top.
  * Order 3 at 2550 rpm / 0.25: -34 (classic -9): the classic's 9-degree
    bank offset, a voicing; the real pass has order 3 33 dB under the 6th.
  * 400-800 Hz carries v2 at full load (-2 of the total at 6375 and 7820
    rpm; classic -7 / -15): orders 6 and 7.5 (7.5 at 6375 rpm -8, classic
    -32: the front leg's half-wave, ORDER 7.5 above).
  * Above 3.2 kHz v2 is 14-18 dB darker at 6375 rpm (-27 / -36 against
    -13 / -18) and 8-10 dB at 7820: the classic's top is its crack, tanh
    and fizz layers.  Far behind, the real car is also brighter than v2
    above 800 Hz (bands above).
  * The light-throttle section centres at 282 Hz (classic 118): its order 6
    without the classic's low body.
  * Texture: harmonic-to-noise 26.8 dB at 6800 rpm (classic 8.1): no tyre,
    wind or mechanical noise in the core.
  * A core artefact, not this car: the light-throttle section of the drive
    carries the 1500 Hz control-block family at -34.8 dB, 6.4 dB over its
    neighbourhood (lines_peak.py).  Its level follows resonances near
    multiples of 1500 Hz rather than any one value: across the in-range
    scans it moved between about -30 and -54 dB with the tip temperature,
    the muffler length and the tails (the audit's reading: the open end's
    T / T_ambient factor and the pipes' delays stepping once per 32-sample
    block while the pipe temperatures slew).  The idle sections stay at
    -70.6 dB.

AUDIT OF 2026-11-16 (the rejected version) -- what was fixed
  * Tip height: 0.55 m (impossible) -> 0.42 m inside the photographed
    0.33-0.42 m; the order-7.5 resonance it hid is exposed and reduced by
    the refit (ORDER 7.5).
  * Tip temperature: range narrowed by the file's own balance to full-load
    running [0.67-0.88]; the stated temperatures corrected; the lift-quieter
    result no longer depends on where HEAT_TIP sits (rule (2)); the choice
    and its effect on the lift stated plainly above.
  * The raw lift margin: 3.8 dB (levels.py) and 2.4 dB in the late lift,
    off the RMS cap (MEASURED).
  * The selection: stated as a rule, (1)-(3), with what it cost.
  * Bookkeeping: the brick outlets lose their cone's contraction head; the
    bricks' absorption no longer counts the DC resistance twice.
"""
from __future__ import annotations

import cmath
import math

from engine_sim import core_exhaust as ce
from engine_sim.core_exhaust import CH_FLAP, CH_THROTTLE, OPEN, ORIFICE, TAIL_NOISE, Network, circle

# ---- exhaust (see the docstring for sources and ranges)
PRIMARY_D = 0.038                # CHOSEN TO RESEMBLE THE CLASSIC
PRIMARY_M = 0.32                 # FIT
PRIMARY_SPREAD_M = 0.015
COLLECTOR_D = 0.055
COLLECTOR_M = 0.06
PRECAT_D = 0.095
PRECAT_M = 0.10
PRECAT_KPA = None                # None: from its cells (_brick_kpa)
REAR_LEG_M = 0.23                # FIT
FRONT_EXTRA_M = 0.13             # FIT
TO_CAT_M = 0.80
PIPE_D = 0.068                   # kept by the selection rule (docstring)
CAT_D = 0.130                    # CHOSEN TO RESEMBLE THE CLASSIC
CAT_M = 0.12
CAT_KPA = None                   # None: from its cells (_brick_kpa)
CAT_LOSS_DB = None               # None: from its cells (_brick_db)
CELL_CPSI = 400.0
CELL_WALL_MM = 0.17
CONE_FACTOR = 0.5
OUTLET_CONE_DEG = 60.0
TO_BOX_M = 0.30
HV_LITRES = 20.0
LV_LITRES = 6.0                  # CHOSEN TO RESEMBLE THE CLASSIC
BOX_L = 0.30
BOX_LINING_DB = 0.0
FLAP_RPM = 3500.0
FLAP_LOAD = 0.6
FLAP_K = 0.4
SHUT_TL_DB = 30.0
TAIL_M = 0.25
TIP_D = 0.070
TIP_X = (0.05, 0.15)
TIP_HEIGHT_M = 0.42              # CHOSEN TO RESEMBLE THE CLASSIC
TIP_AXIS = (0.0, -1.0, 0.0)
HEAT_TIP = 0.67                  # CHOSEN TO RESEMBLE THE CLASSIC
# ---- intake
RUNNER_M = 0.28
RUNNER_D = 0.046
PLENUM_LITRES = 3.0
PLENUM_M = 6 * 0.1035
THROTTLE_D = 0.060
THROTTLE_K = 0.3
DUCT_M = (0.10, 0.15)
AIRBOX_LITRES = 8.0
FILTER_KPA = 2.0
SNORKEL_D = 0.090
SNORKEL_M = 0.40
BALANCE_D = 0.080
BALANCE_L = 0.10
BALANCE_RPM = 4500.0
MOUTH = dict(x=0.9, height=1.0, y=2.0, outward_deg=45.0)
CH_BALANCE = ce.CH_FREE[0]
# ---- cylinders
CYL_SPREAD = 0.05                # CHOSEN TO RESEMBLE THE CLASSIC
FOLLOW_FLOW = 1.0
CCV_FULL = 0.03                  # CHOSEN TO RESEMBLE THE CLASSIC
JET = False

# the core's multiplier on a shut valve's orifice (core_voice; CH_BALANCE
# uses the same here)
SHUT_MULT = ce.SHUT


def _where(x, height, y=0.0, axis=TIP_AXIS):
    """distance / height / angle of a source on the car, measured from the
    listener the networks are being built for (core_exhaust.listening; the
    chase camera by default)."""
    return ce.outlet(x, height, y=y, axis=axis)


def _valve(n, x, area, heat, name, channel, k_heads):
    """A butterfly valve after node ``x`` on control ``channel``: open it
    costs ``k_heads`` dynamic heads; shut (x SHUT_MULT) it is a series
    resistance passing SHUT_TL_DB less sound between two pipes of this area,
    R = 2 Z (1/T - 1), Z = c / A -- core_exhaust's butterfly, the one valve
    model (c there is the core's own gas law)."""
    y = n.pipe(x, 0.05, area, heat, name=name)
    return n.butterfly(y, area, heat, k_open=k_heads, channel=channel, tl_db=SHUT_TL_DB,
                       shut=SHUT_MULT)


def _brick_kpa(d, length, heat, q, t_ambient=293.0):
    """kPa across a catalyst brick of diameter ``d`` and ``length`` m
    carrying ``q`` kg/s of gas at ``heat`` of the rated port gas's rise:
    laminar flow in its square cells (CELL_CPSI, CELL_WALL_MM), with the
    apparent friction of the developing flow (Shah and London, Laminar Flow
    Forced Convection in Ducts, 1978: f Re -> 14.23 fully developed in a
    square duct, K(inf) = 1.43, C = 2.9e-4), Sutherland's viscosity, the gas
    at 1.05 atm."""
    t = t_ambient + heat * (ce.T_RATED - t_ambient)
    pitch = 25.4e-3 / math.sqrt(CELL_CPSI)
    w = pitch - CELL_WALL_MM * 1e-3
    mu = 1.458e-6 * t ** 1.5 / (t + 110.4)
    rho = 1.05 * 101325.0 / (287.0 * t)
    u = q / (rho * circle(d) * (w / pitch) ** 2)
    re = rho * u * w / mu
    xp = length / (w * re)
    s = 3.44 / math.sqrt(xp)
    f_app = s + (14.23 + 1.43 / (4.0 * xp) - s) / (1.0 + 2.9e-4 / (xp * xp))
    return 4.0 * f_app / re * (length / w) * 0.5 * rho * u * u * 1e-3


def _bessel_j(order, z):
    """J_order(z) for a complex z of modest size (power series)."""
    half = 0.5 * z
    term = half ** order / math.factorial(order)
    total = term
    k = 0
    while k < 120 and abs(term) > 1e-17 * max(abs(total), 1e-300):
        k += 1
        term *= -half * half / (k * (k + order))
        total += term
    return total


def _channel_np(f, t, radius, p=1.05 * 101325.0):
    """Nepers per metre of a plane wave of ``f`` Hz in a narrow channel of
    ``radius`` m, gas at ``t`` K: Zwikker and Kosten's visco-thermal
    solution (Stinson, JASA 89 (1991) 550, circular tube), viscosity by
    Sutherland, gamma by the core's gas law, Prandtl 0.7."""
    w = 2.0 * math.pi * f
    rho = p / (287.0 * t)
    g = 1.375 - 6.99e-5 * t
    mu = 1.458e-6 * t ** 1.5 / (t + 110.4)

    def bl(x):
        k = x * cmath.sqrt(-1j)
        return 2.0 * _bessel_j(1, k) / (k * _bessel_j(0, k))
    s = radius * math.sqrt(w * rho / mu)
    rho_e = rho / (1.0 - bl(s))
    c_e = (1.0 + (g - 1.0) * bl(s * math.sqrt(0.7))) / (g * p)
    return abs((w * cmath.sqrt(rho_e * c_e)).imag)


def _brick_db(d, length, heat, r, a_after, t_ambient=293.0):
    """dB per metre at 1 kHz that a catalyst brick's pipe adds to the core's
    wall law: the exact loss of its channels (`_channel_np` at the square
    cell's hydraulic radius) less what its lumped laminar resistance ``r``
    already takes at that frequency, 20 log10(1 + r / (Z1 + Z2)) between
    the brick (Z1 = c / A) and the pipe after it (Z2) -- so the DC
    resistance and the frequency-dependent loss are not counted twice."""
    if CAT_LOSS_DB is not None:
        return CAT_LOSS_DB
    t = t_ambient + heat * (ce.T_RATED - t_ambient)
    pitch = 25.4e-3 / math.sqrt(CELL_CPSI)
    w = pitch - CELL_WALL_MM * 1e-3
    c = ce.gas_speed(t)
    tl_r = 20.0 * math.log10(1.0 + r / (c / circle(d) + c / a_after))
    return max(8.686 * _channel_np(1000.0, t, 0.5 * w) - tl_r / length, 0.0)


def _contraction_k(a_small, a_big, cone_deg):
    """Dynamic heads (of the flow in the small pipe) lost in a conical
    contraction of total angle ``cone_deg``: Crane Technical Paper 410,
    K1 = 0.8 sin(t/2) (1 - b^2) up to 45 degrees, 0.5 (1 - b^2)
    sqrt(sin(t/2)) above (180 degrees: the sudden contraction's
    0.5 (1 - b^2)); b^2 the area ratio."""
    b2 = a_small / a_big
    th = math.radians(cone_deg)
    if cone_deg <= 45.0:
        return 0.8 * math.sin(0.5 * th) * (1.0 - b2)
    return 0.5 * (1.0 - b2) * math.sqrt(math.sin(0.5 * th))


def _brick_outlet(n, x, r, a_out, a_brick, heat):
    """Node ``x``, a brick's downstream face, becomes its laminar resistance
    ``r`` and the outlet cone into the pipe of area ``a_out``."""
    n.loss(x, _contraction_k(a_out, a_brick, OUTLET_CONE_DEG), a_out, heat)
    n.nodes[x].r = r
    return x


def box_litres(n, tag):
    """Litres of the pipes of muffler ``tag`` in network ``n``."""
    return 1e3 * sum(p.area * p.length for p in n.pipes if p.name.startswith(tag + " box"))


def exhaust(eng):
    n = Network(note="Aventador LP 700-4: layout from the car, lengths estimated")
    n.flap_rpm, n.flap_load = FLAP_RPM, FLAP_LOAD
    n.ear_height = ce.active_listener().z
    n.jet = JET
    a_pri, a_col, a_pc = circle(PRIMARY_D), circle(COLLECTOR_D), circle(PRECAT_D)
    a_pipe, a_cat, a_tip = circle(PIPE_D), circle(CAT_D), circle(TIP_D)
    q_rated = ce.rated_air_flow(eng)
    # path length from the pre-cat outlet to the tips (the cooling stretch)
    hot = PRIMARY_M + COLLECTOR_M + PRECAT_M
    span = REAR_LEG_M + 0.5 * FRONT_EXTRA_M + TO_CAT_M + CAT_M + TO_BOX_M + BOX_L + TAIL_M

    def heat(s):
        """Heat fraction at path length ``s`` from the port."""
        return 1.0 - (1.0 - HEAT_TIP) * min(max(s - hot, 0.0) / span, 1.0)

    hv_in, lv_in = [], []
    for b, cyls in enumerate(ce._banks(eng)):
        y = n.node()
        for g, grp in enumerate((cyls[0:3], cyls[3:6])):
            col = n.node()
            for j, k in enumerate(grp):
                dl = PRIMARY_SPREAD_M * (j - 1)
                n.join(n.node(ce.VALVE, index=k), col, PRIMARY_M + dl, a_pri, 1.0,
                       name="primary %d" % (k + 1))
            x = n.pipe(col, COLLECTOR_M, a_col, 1.0, name="collector %d%d" % (b + 1, g))
            x = n.loss(x, CONE_FACTOR * (1.0 - a_col / a_pc) ** 2, a_col, 1.0)
            # the brick's laminar resistance (a linear one: it damps with or
            # without mean flow), from its own cells unless given; its
            # channels' absorption less what that resistance already takes
            kpa = PRECAT_KPA if PRECAT_KPA is not None else \
                _brick_kpa(PRECAT_D, PRECAT_M, 1.0, 0.25 * q_rated)
            r_pc = kpa * 1e3 / (0.25 * q_rated)
            x = n.pipe(x, PRECAT_M, a_pc, 1.0, _brick_db(PRECAT_D, PRECAT_M, 1.0, r_pc, a_col),
                       name="pre-cat %d%d" % (b + 1, g))
            _brick_outlet(n, x, r_pc, a_col, a_pc, 1.0)
            leg = REAR_LEG_M + (FRONT_EXTRA_M if g == 0 else 0.0)
            n.join(x, y, leg, a_col, heat(hot + 0.5 * leg), name="leg %d%s" % (b + 1, "fr"[g]))
        s = hot + REAR_LEG_M + 0.5 * FRONT_EXTRA_M
        x = n.pipe(y, TO_CAT_M, a_pipe, heat(s + 0.5 * TO_CAT_M), name="pipe %d" % (b + 1))
        s += TO_CAT_M
        x = n.loss(x, CONE_FACTOR * (1.0 - a_pipe / a_cat) ** 2, a_pipe, heat(s))
        h_cat = heat(s + 0.5 * CAT_M)
        kpa = CAT_KPA if CAT_KPA is not None else _brick_kpa(CAT_D, CAT_M, h_cat, 0.5 * q_rated)
        r_cat = kpa * 1e3 / (0.5 * q_rated)
        x = n.pipe(x, CAT_M, a_cat, h_cat, _brick_db(CAT_D, CAT_M, h_cat, r_cat, a_pipe),
                   name="main cat %d" % (b + 1))
        s += CAT_M
        _brick_outlet(n, x, r_cat, a_pipe, a_cat, heat(s))
        split = n.pipe(x, 0.05, a_pipe, heat(s), name="cat out %d" % (b + 1))
        hv_in.append(n.pipe(split, TO_BOX_M, a_pipe, heat(s + 0.5 * TO_BOX_M), name="to hv %d" % (b + 1)))
        lv_in.append(n.pipe(split, TO_BOX_M, a_pipe, heat(s + 0.5 * TO_BOX_M), name="to lv %d" % (b + 1)))
    s_box = hot + REAR_LEG_M + 0.5 * FRONT_EXTRA_M + TO_CAT_M + CAT_M + TO_BOX_M
    h_box = heat(s_box + 0.5 * BOX_L)
    h_tail = heat(s_box + BOX_L + 0.5 * TAIL_M)
    stub = 0.05
    for ins, vol, tag, off, valved in ((hv_in, HV_LITRES, "hv", TIP_X[0], False),
                                       (lv_in, LV_LITRES, "lv", TIP_X[1], True)):
        # one chamber: two inlet stubs, the body, two outlet stubs; the
        # area makes the pipes' total volume exactly ``vol``
        body = BOX_L - 2.0 * stub
        a_box = vol * 1e-3 / (body + 4.0 * stub)
        front, rear = n.node(), n.node()
        for i, x in enumerate(ins):
            n.loss(x, (1.0 - a_pipe / a_box) ** 2, a_pipe, h_box)
            n.join(x, front, stub, a_box, h_box, BOX_LINING_DB, name="%s box in %d" % (tag, i + 1))
        n.join(front, rear, body, a_box, h_box, BOX_LINING_DB, name="%s box body" % tag)
        for side in (0, 1):
            x = n.pipe(rear, stub, a_box, h_box, BOX_LINING_DB, name="%s box out %d" % (tag, side))
            n.loss(x, 0.5 * (1.0 - a_tip / a_box), a_tip, h_box)
            x = n.pipe(x, 0.05, a_tip, h_tail, name="%s exit %d" % (tag, side))
            if valved:
                x = _valve(n, x, a_tip, h_tail, "valve %d" % side, CH_FLAP, FLAP_K)
            x = n.pipe(x, TAIL_M, a_tip, h_tail, name="%s tail %d" % (tag, side))
            n.make(x, OPEN, radius=0.5 * TIP_D, noise=TAIL_NOISE,
                   **_where(off if side == 0 else -off, TIP_HEIGHT_M))
    return n


def intake(eng):
    n = Network(note="Aventador LP 700-4 intake: counts from the car, topology estimated",
                valve_noise=ce.VALVE_NOISE)
    n.ear_height = ce.active_listener().z
    n.jet = JET
    a_run, a_thr, a_sn = circle(RUNNER_D), circle(THROTTLE_D), circle(SNORKEL_D)
    k_each = THROTTLE_K / (2.0 * 1.18 * a_thr * a_thr)
    a_box = AIRBOX_LITRES * 1e-3 / 0.30
    q_side = 0.5 * ce.rated_air_flow(eng)
    out = math.radians(MOUTH["outward_deg"])
    halves = []
    for b, cyls in enumerate(ce._banks(eng)):
        pl = n.node()
        for k in cyls:
            n.join(n.node(ce.VALVE, index=k), pl, RUNNER_M, a_run, 0.0,
                   name="runner %d" % (k + 1))
        halves.append(pl)
        pl = n.pipe(pl, PLENUM_M, PLENUM_LITRES * 1e-3 / PLENUM_M, 0.0, name="plenum %d" % b)
        box = n.node()
        for t in range(2):
            x = n.pipe(pl, DUCT_M[0], a_thr, 0.0, name="to throttle %d%d" % (b, t))
            n.make(x, ORIFICE, k=k_each, r=0.02 * k_each, index=CH_THROTTLE, throat=a_thr,
                   noise=ce.LOSS_NOISE)
            n.join(x, box, DUCT_M[1], a_thr, 0.0, name="throttle duct %d%d" % (b, t))
        # the airbox, 0.30 m long, the filter element across its middle
        x = n.pipe(box, 0.15, a_box, 0.0, name="airbox clean %d" % b)
        n.make(x, ORIFICE, r=FILTER_KPA * 1e3 / q_side, throat=a_box)
        x = n.pipe(x, 0.15, a_box, 0.0, name="airbox dirty %d" % b)
        x = n.loss(x, 0.5 * (1.0 - a_sn / a_box), a_sn, 0.0)
        x = n.pipe(x, SNORKEL_M, a_sn, 0.0, name="snorkel %d" % b)
        sgn = 1.0 if b == 0 else -1.0
        where = _where(sgn * MOUTH["x"], MOUTH["height"], y=MOUTH["y"],
                       axis=(sgn * math.sin(out), math.cos(out), 0.0))
        n.make(x, OPEN, radius=0.5 * SNORKEL_D, noise=TAIL_NOISE, **where)
    # the balance passage between the halves, behind its flap (core_exhaust's
    # butterfly, as the exhaust valves)
    a_bal = circle(BALANCE_D)
    x = n.pipe(halves[0], 0.5 * BALANCE_L, a_bal, 0.0, name="balance a")
    n.butterfly(x, a_bal, 0.0, k_open=FLAP_K, channel=CH_BALANCE, tl_db=SHUT_TL_DB,
                shut=SHUT_MULT)
    n.join(x, halves[1], 0.5 * BALANCE_L, a_bal, 0.0, name="balance b")
    # four throttles in parallel, each a quarter of the flow
    n.throttle_k = k_each / 16.0
    return n


def cylinders(eng):
    return dict(spread=CYL_SPREAD, follow_flow=FOLLOW_FLOW)


def operating(sim, op):
    ori = list(op["orifice"])
    ori[CH_BALANCE] = 1.0 if op["rpm"] >= BALANCE_RPM else SHUT_MULT
    op["orifice"] = ori
    return op


def burn(eng, rpm, load):
    from engine_sim import core_voice
    ca50, burn_deg, ccv = core_voice.burn(eng, rpm, load)
    # core_voice.burn's full-load COV is 1.2 %; this car's estimate replaces it
    return ca50, burn_deg, ccv - 0.012 + CCV_FULL
