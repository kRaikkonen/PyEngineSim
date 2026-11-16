"""Ferrari 458 Italia (F136 FB, 4.5 litre flat-plane V8, direct injection,
naturally aspirated) for the v2 core.

HOW THE NUMBERS ARE SET.  Where a source says how the car is built, the
file follows it.  Every other number is a labelled ENGINEERING ESTIMATE
with a physically justified range.  Inside those ranges the values are
CHOSEN TO RESEMBLE THE CLASSIC voice (Leo, 2026-11-16: "keeping it real
enough, make these cars resemble the classic"); each such choice is marked
[CLASSIC] with its range and its measured effect.  No real recording of
this car exists, so the classic is the only reference inside the ranges.
No value is outside its range, and THE PIPES FIT THE CAR: `geometry()`
places every port, cat, tip, throttle, airbox and mouth on the car and
checks that each pipe is at least ROUTE_MIN times the straight line
between what it joins (THE LAYOUT).  There is no EQ, gain or extra layer:
all sound comes from the cylinders, pipes, losses, valves and open ends.
HISTORY.  Phase 1 first picked two lengths against the classic without
saying so, then withdrew that for mid-range values.  The next version
corrected the layout from the Fabspeed guide and chose inside the
corrected ranges, but an audit rejected it: its block stood 1.8 m ahead of
the rear on a rear overhang guessed at ~0.9 m (the owner's manual says
770 mm), its pipes were too short to reach from those ports to the tips
(rear port to outer tip 1.47 m of pipe for 1.66 m of straight line), its
intake ducts were shorter than their own straight lines, and its gain at
1.8 m was an interference between the block and the exhaust.  This
version takes the overhang from the manual, checks the whole layout in
code, narrows the left/right routing difference to production scatter,
and re-chooses every value inside the corrected ranges.

FROM THE CAR
  * F136 FB: 4497 cc, bore 94 x stroke 81 mm, CR 12.5, flat-plane crank,
    direct injection (200 bar, split injection), dry sump; 570 CV at
    9000 rpm, 540 Nm at 6000 rpm; three tailpipes in the centre of the tail.
    [https://en.wikipedia.org/wiki/Ferrari_F136_engine ; Ferrari press
    release reprint, automotiveaddicts.com/5830 ; press kit quoted by
    newatlas.com/ferrari-458-italia-debuts-at-frankfurt/12850 ; high]
    (The preset's injection='port' and 'F1-Trac VVT' label are wrong; they
    touch only the classic chain, not this file.)
  * The car: 4527 mm long, wheelbase 2650 mm [Wikipedia "Ferrari 458";
    high]; front overhang 1107 mm, REAR OVERHANG 770 mm [458 Italia
    owner's manual, dimensions and weights sheet (ManualsLib manual
    1540444, p. 42), read through search summaries -- the page itself is
    behind a bot check; 1107 + 2650 + 770 = 4527 exactly; medium-high].
    So the rear axle stands 0.77 m ahead of the rear of the car.
  * Firing order 1-8-3-6-4-5-2-7 (Ferrari numbering: 1-4 the right bank
    front to rear, 5-8 the left bank rear to front): each bank fires its
    positions 1-3-4-2 front to rear, 180 degrees apart, the banks
    alternating every 90 degrees.  The preset fires each bank in index
    order, so FIRING_POS maps firing slot -> position when the primaries
    get their own lengths.  [FerrariChat threads 644205, 248842; medium]
  * Exhaust manifold 4-into-1 per bank.  [FerrariChat post 140796876, a
    header maker; the same post reportedly calls the stock parts basic
    "log" style manifolds, i.e. NOT tuned equal-length headers; Fabspeed's
    page calls them "bulky factory headers" with "compromised mass
    production header tubing"; other owners say 4-2-1; low-medium]  No
    source gives the OEM primary length.  Fabspeed's header guide reaches
    each header from its rear wheel arch (wheel and fender liners off) and
    unbolts it at an 8-nut flange and the V-band to the cat [Fabspeed
    install guide "Ferrari 458 Italia Sport Headers", SKU FS.FER.458.SHDR,
    steps 2-11; high for the layout, no lengths].
  * Primary bore: the sources disagree.  A reseller's listing of
    Fabspeed's 458 header says its "1.875 in / 44.5 mm" primaries are
    larger than "the stock 1.5 in tubes" [search summaries; the Fabspeed
    page fetched 2026-11-15 gives no diameters]; capristo.de gives its own
    4-2-1 manifold's "connection diameter of the tubes" as 50 mm, "5 mm
    more than original".  Physics sets the range (PRI_D, CORRECTED RANGES).
  * Where the stock pipes meet, from the iPE 458 kit listing
    [cargym.com/products/ipe-ferrari-458-exhaust-kit, fetched 2026-11-16; a
    seller's listing; low-medium]: iPE's header, "Intake Diameter : 76mm",
    "Exhaust Diameter : 60.5mm", "Fits stock Cat Pipe"; its cat bypass
    pipe, "Intake Diameter : 76mm", "Exhaust Diameter : 63.5mm", "Fits
    stock headers and muffler"; its X-pipe with the valved muffler,
    "Intake Diameter : 63.5mm", "Fits stock Cat pipe".  So the stock header
    meets its cat in 60.5-76 mm tube (the two listings disagree), and the
    cat meets the silencer in 63.5 mm tube.
  * No pre-catalyst; one main catalyst per bank, joined to the central
    section by a flexible element.  [press kit via newatlas ; Eurospares
    diagram 0016, separate RH/LH cats; high / medium]
  * THE CAT IS CLAMPED TO THE HEADER AND SLIPS INTO THE SILENCER.
    Fabspeed's fitting guide for its 458 sport cats: "loosen v-band clamp
    securing the cat to the header"; "loosen the Accu-seal clamp securing
    the rear of the cat to the muffler inlet.  Wiggle the cat loose from
    the muffler"; the cats are reached from above once the airbox is out
    and the coolant reservoir slid aside; the rear O2 sensors sit "behind
    the factory catalytic converters".  [Fabspeed Motorsport install guide
    "Ferrari 458 Italia Sport Catalytic Converters", SKU FS.FER.458.SC,
    steps 13-22, fetched 2026-11-16; high for the layout, no lengths]  So
    no pipe of its own joins cat and silencer, and the header runs back to
    a cat at the rear of the engine bay.
  * TWO rear silencers, valved: RH 260103, LH 263065 (sold as the "OEM
    mufflers (valved)" pair); triple tips a separate part 261898.
    [Eurospares 260103 ; andysautosport.com ; listings for 261898; medium]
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
    newatlas; high (layout), no lengths]  Intake valve 37.8 mm, exhaust
    valve 31.0 mm (replacement valve listings, medium).  ONE AIRBOX at the
    rear of the engine bay, above the tips: the Fabspeed cat guide removes
    the two "air intake" tubes, "the air box" and its "air filter", the
    "intake elbow to either side of the air box", and reaches its vacuum
    bracket "through the bottom of the rear bumper, above the exhaust tips"
    [steps 2-14]; the 458 Speciale's text names one "air filter box"
    [supercars.net / Speciale brochure; medium].  Combustion air from
    intakes behind the side quarter windows [autozine; FerrariChat
    138855796; low-medium].

THE LAYOUT (m: x left of the centre line, y ahead of the rear of the car,
z up; ENGINEERING ESTIMATES [ranges] unless marked; the P key in capitals)
  * BLOCK_Y 1.28 = the middle of the bore pattern [1.22-1.67: the rear axle
    0.77 m ahead of the rear (owner's manual) plus 0.45-0.90 m forward to
    the middle of the engine -- half the ~0.6 m block, plus the clutch and
    the transaxle's input-to-differential run (0.15-0.60 m) between the
    block and the axle]; with this file's pipes the layout closes up to
    1.34 m and not at 1.37 m; BLOCK_Z 0.50 [0.40-0.60].  The block's sound
    is placed there (`block`).
  * Ports: BORE_S 0.104 apart [0.100-0.110: the 94 mm bore plus 6-16 mm of
    liner wall and water between bores]; one bank BANK_DY ahead of the
    other [0.018-0.025: the two rods of a pair share a crankpin, so one
    bank stands one big end's width ahead]; BANK_AHEAD +1, the left bank
    (+1 left, -1 right: not published, and Ferrari's numbering does not
    say); each port on the outer face of its head, PORT_X +-0.30
    [0.26-0.34], PORT_Z 0.43 up [0.35-0.48] (a dry-sump crank 0.22-0.30 m
    up, the ~0.22 m deck and the head at 45 degrees).  The mirror-image
    parts behind the ports meet a symmetric tip cluster, so the bank ahead
    runs BANK_DY further back to its cat (in its collector).
  * Cats: each V-band at CAT_X +-0.35 [0.25-0.45], CAT_Z 0.45 up
    [0.35-0.55], its y anywhere from CAT_Y_MIN 0.45 to CAT_Y_MAX 0.95 (the
    rear of the engine bay, behind the engine and ahead of the silencer:
    Fabspeed reaches the cats from above once the rear airbox is out).
  * Tips at the rear (y = 0): outer TIP_X, TIP_H (ESTIMATED); the centre
    tip CENTRE_H 0.07 m higher than the outer ones [0.05-0.10] (a triangle
    cluster).
  * Throttles at the rear end of each plenum: THR_DY 0.25 behind the
    block's middle [0.15-0.35], THR_X +-0.12 [0.08-0.16], THR_Z 0.75 up
    [0.65-0.85] (on top of the engine, under its cover).  The airbox above
    the tips: centre AIRBOX_Y 0.35 [0.25-0.50], AIRBOX_Z 0.65 up
    [0.55-0.75], AIRBOX_W 0.60 wide [0.50-0.70] (the flank ducts' elbows
    at its sides), AIRBOX_D 0.30 deep [0.25-0.40] (the throttles' tubes at
    its front).  The mouths behind the side quarter windows: MOUTH_X +-0.80
    [0.70-0.92: the 1937 mm body narrows above the rear haunches], MOUTH_Y
    1.70 [1.5-1.9: behind the doors], MOUTH_H 1.00 up [0.95-1.10: the
    beltline under the 1213 mm roof], facing out.
  * ROUTE_MIN 1.05 [1.03-1.10]: a pipe at least 5 % longer than its
    straight line, for its bends (leaving a port square to the head; a 90
    degree bend of R = 1.5 D adds ~0.57 R, 3-4 cm on a 60 mm pipe).
  `geometry()` puts each cat where its tightest path has the most to spare
  (y = 0.655 m left, 0.650 m right: 0.12 m behind the rear axle line,
  ahead of the airbox); then every pipe is 1.096 x its straight line or
  more, so the layout holds for ROUTE_MIN up to 1.096 of its 1.03-1.10
  (tightest: the left cat to its outer tip, 0.770 m of pipe for 0.703 m,
  and the right front port to its cat, 0.850 m for 0.775 m).  Equal-length primaries (PRI_DL 0-0.05)
  and PRI_LEN 0.25-0.40 do not close with this collector: the front
  primaries cannot reach the cat.

CORRECTED RANGES (by the sources and physics above -- never by the classic)
  * BLOCK_Y: was 1.3-1.8 m on a rear overhang guessed at ~0.9 m; now
    1.22-1.67 m from the manual's 770 mm; the pipes hold it under ~1.35 m.
  * Y_DL, the routing difference between the banks behind the bank
    offset: was 0-0.15 m, its top resting only on an unmeasured LH/RH
    routing difference; now -0.02..+0.02 m.  The LH and RH parts are a
    mirror pair and no source shows them routed differently (the
    Eurospares 458 Italia RHD diagram 0016 notes that a listed part
    replaces 260104 "and 1 more" -- likely the LH silencer 263065, which
    would make the original pair the consecutive 260103 / 260104; read
    through search summaries, which entry the note belongs to is not
    certain), so the routing is taken as mirror-image by design and what
    is left is production scatter -- the cat's slip joint into the
    silencer (insertion +-0.01 m), the flexible element (+-0.005-0.01 m),
    the bends (+-0.005 m).  The systematic part is the bank offset
    (BANK_DY, in the collector of the bank ahead): the net left-minus-
    right run to the merge is +-BANK_DY + Y_DL.  (The last version's
    'with equal paths it cancels at the merge (phase 1: -34 dB)' was wrong
    for this layout: with the two runs equal in length (BANK_DY 0.020,
    Y_DL -0.020) order 2 at 2700 rpm / 25 % is -7 dB -- the spread, the
    leak through the shut valves and the block keep it; this file -6,
    the classic -3.)
  * PRI_D, the primary bore, 38-45 mm, its floor restated: two exhaust
    throats of 0.85-0.90 x the 31.0 mm valve heads (common port design)
    have the area of a 37.3-39.5 mm bore, and a primary is not narrower
    than the port it is welded to (the reseller's "stock 1.5 in" is
    38.1 mm if it is the bore, ~35 mm inside if it is the outside -- the
    latter would choke the port by 12-30 % of its area); the top is
    Capristo's "5 mm more than original" for its 50 mm tubes.  At 570 CV /
    9000 rpm (0.056 kg/s per cylinder at ~1150 K) 38 / 45 mm carry the
    exhaust event at Mach ~0.65 / ~0.46: a cross-check, not the bound.
  * COL_D, the collector bore: was 55-63.5 mm (a Mach-number bound with no
    stated threshold); now 58-73 mm: the stock header meets its cat in
    60.5-76 mm tube (iPE, above) less a ~1.5 mm wall.
  * PIPE_D, the cat's outlet into the silencer, 60-63.5 mm: iPE's 63.5 mm
    tube fits the stock cat's outlet and the stock silencer's inlet.
  * DUCT_LEN, the flank duct: was 0.9-1.6 m, shorter than its own straight
    line; now 1.05-1.30 x the straight line from the airbox's side to the
    mouth (1.48 m), less the airbox's 0.05 m stub: 1.50-1.87 m; 1.65 here
    (1.15 x).
  * TUBE_LEN, throttle to airbox: was 0.4-0.9 m, and its 0.60 m could not
    reach from a block at 1.8 m; now 1.15 [1.05-1.30] x its straight line
    from the block's place (0.539 m), up to the next 0.05 m: 0.65 m.
  * Ranges for the dimensions that had none: BOX_OUT_D [45-60 mm] (each
    silencer's always-open outlet, which carries all the gas with the
    valves shut); TIP_D [63.5-76 mm] (the outer pipes after the valves,
    the larger ones: at least the 63.5 mm cat pipe); CENTRE_D [50-65 mm]
    (the centre tail after the Y: both banks' shut-valve flow); AIRBOX_LEN
    [0.20-0.45 m] (the air's path through the box from a side elbow to the
    front outlets); the places of THE LAYOUT.
  * Kept from the last version (Fabspeed guide): LINK_LEN, the cat's
    outlet into the silencer, 0.10-0.35 m (the silencer's inlet stub; no
    pipe of its own); COL_LEN 0.20-0.60 m (merge cone + the press kit's
    flexible element + the run back to the cat); BOX_LEN 0.25-0.45 m (a
    6-15 l box between a rear wheel and the gearbox).

ESTIMATED (no source; value [plausible range]; the P key in capitals).
[CLASSIC] = chosen inside its range to resemble the classic, by J: over
eleven held points (0.25/0.15, 0.30/0.25, 0.36/0.20 and full throttle at
0.40, 0.50, 0.58, 0.67, 0.75, 0.83, 0.92, 0.97 of the redline) the mean of
tools/v2_gate.py's per-point (worst band + worst main order) / 2, dB,
against the classic (the mean of two classic runs per point; the classic
is unseeded and varies 1-2 dB run to run).  The search (coordinate steps
over every estimate, each case checked by `geometry()`) moved a value
only where J fell by more than 0.1 dB; then BLOCK_Y and BOX_OUT_D, whose
J changed by less than 0.1 dB toward the middle of their ranges, were
set there (+0.13 dB together).  J is 7.65 for this file; 18.8 with every
estimate at the middle of its range (a layout that closes, the block at
its middle, 1.445 m); 8.11 for the values found at the start of this
round (an interrupted repair's, layout closing).  The J quoted at range
ends were measured one at a time around this file (scratch:
_claude_scratch/v2p2/f458/t4, oat4.py, oat_final.txt).  THE RESULT IS
SENSITIVE TO THE UNSOURCED LENGTHS: one step of PRI_LEN, COL_LEN, LINK_LEN
or Y_LEN moves J by 0.7-3.6 dB and single points by up to 19 dB (waves in
the pipes add or cancel), so a real car anywhere inside these ranges could
sit several dB further from the classic than this file.
  Manifold, one 4-1 per bank, the primaries on the real firing positions
  (in index order instead, J 11.2):
  * PRI_LEN 0.50 m mean [0.25-0.60]: the ~0.15 m drop from the port plus
    the run back to a merge behind the bank; 0.25 a compact log-type part,
    0.60 a header tuned near the 9000 rpm peak (Bell's rule, ~0.50 m
    there).  [CLASSIC] J 8.36 at 0.45, 9.15 at 0.55, 9.53 at 0.60 (0.25 and
    0.40 do not close the layout).
  * PRI_DL +-0.15 m, front longest, rear shortest [0-0.15]: 0 an
    equal-length part (production scatter +-0.01 m), 0.15 no equalising at
    all -- every primary straight back to the merge behind the rear port,
    the front one three bore spacings (~0.31 m) longer: the "log"-style
    manifold the header maker describes.  [CLASSIC] J 10.16 at 0.10 (0 and
    0.05 do not close the layout).  With PRI_LEN: primaries 0.35-0.65 m.
  * PRI_D 38 mm, the bottom of [38-45].  [CLASSIC] J 8.00 at 40, 8.49 at
    42, 9.36 at 45 mm.
  * COL_LEN 0.20 m, the bottom of [0.20-0.60]: the merge cone, the
    flexible element and the run back to the cat's V-band.  [CLASSIC] J
    9.33 at 0.30, 10.15 at 0.40, 11.28 at 0.60.
  * COL_D 60 mm [58-73].  [CLASSIC] J 7.71 at 58, 8.01 at 65, 8.73 at
    73 mm.
  Catalyst, silencer inlet, silencer:
  * Catalyst: brick CAT_LEN 0.12 m [0.10-0.16], 3x the pipe area (107 mm
    brick [100-120]), 2.5e4 Pa s/kg, 40 dB/m: project conventions from
    core_exhaust (a3_exhaust), not this car's.  J 8.17 at 0.10, 7.96 at
    0.16.
  * LINK_LEN 0.10 m, the bottom of [0.10-0.35] (the silencer's inlet
    stub).  [CLASSIC] J 8.62 at 0.20, 9.92 at 0.35.  PIPE_D 62 mm
    [60-63.5]: J 7.78 at 60, 7.64 at 63.5 mm.
  * Each rear silencer one lined chamber (older Ferrari silencers hold a
    perforated tube in fibre packing: FerrariChat 308/355/360 muffler
    thread; low) with two outlets: BOX_L 15 l, the top of [6-15]; BOX_LEN
    0.25 m, the bottom of [0.25-0.45]; BOX_DB 12 dB/m [6-20]; the valve on
    the second outlet; the always-open outlet toward the centre tip
    BOX_OUT_D 55 mm [45-60].  [CLASSIC] BOX_L: J 13.29 at 6 l, 8.75 at
    10 l, 7.90 at 12.5 l; [CLASSIC] BOX_LEN: J 8.91 at 0.35, 11.41 at 0.45;
    BOX_DB: J 7.99 at 6, 7.98 at 20; BOX_OUT_D: J 7.90 at 45, 7.74 at 50,
    7.60 at 60 mm (55, next to the middle, kept).
  Centre tip and tips:
  * The two silencers' centre outlets join in a Y and leave through one
    CENTRE_D 60 mm tail [50-65] (J 8.02 at 50, 7.57 at 65 mm).
    UNVERIFIED: one owner (seen only in a search summary) says the centre
    tip holds two separate pipes; Supersprint's "connecting pipe Y
    (central exit)" is aftermarket.  MERGE=0 builds the two-pipe version
    (J 8.07).  Y_LEN 0.20 m, the bottom of [0.2-0.5], from each silencer
    outlet to the merge.  [CLASSIC] J 9.07 at 0.35, 10.70 at 0.50.
  * THE LEFT/RIGHT ASYMMETRY (THE LAYOUT, CORRECTED RANGES): the left bank
    ahead (BANK_AHEAD +1), BANK_DY 0.025 m (the top of [0.018-0.025]),
    Y_DL -0.02 m (the right bank's run to the merge 0.02 m longer: the
    bottom of [-0.02, +0.02]).  The bank ahead's extra run lies in its hot
    collector and the other's in its cooler Y, so the two banks' pulses
    reach the merge within about a microsecond of each other.  [CLASSIC]
    Around this file: J 8.32 with the right bank ahead; 7.87 / 7.81 at
    BANK_DY 0.018 / 0.020; 7.79 / 7.95 / 8.09 / 8.00 at Y_DL -0.01 / 0 /
    +0.01 / +0.02.  All 30 combinations (both sides x BANK_DY 0.018 /
    0.020 / 0.025 x Y_DL in steps of 0.01; scan_asym.txt, at the search's
    earlier point): the left bank ahead J 8.16-9.01, the right bank ahead
    8.65-9.98, the middle (left ahead, 0.020, Y_DL 0) 8.77.
  * Outer tips: TIP_X +-0.10 m from the centre line, the bottom of
    [0.10-0.17]; TIP_H 0.50 m up, the top of [0.35-0.50] (under the
    airbox, which is reached "above the exhaust tips"), the centre tip
    0.07 m higher (CENTRE_H 0.57); exit radius TIP_R 45 mm [35-55]
    (OEM-replacement tip trims are 102-115 mm across), CENTRE_R 35 mm
    [25-45] (owners: the outer pipes are the larger); the outer pipes
    TIP_D 70 mm [63.5-76]; all point straight back.  Distance, angle and
    ground image come from core_exhaust.outlet, measured from the listener
    the network is built for (by default the chase camera: 6 m behind the
    rear, 0.5 m left of the centre line, ear 1.2 m).  [CLASSIC] TIP_X: J
    7.89 at 0.135, 7.99 at 0.17; [CLASSIC] TIP_H: J 8.34 at 0.35, 8.37 at
    0.40, 7.99 at 0.45.  TIP_R: J 7.77 at 35, 7.63 at 55 mm; CENTRE_R:
    7.70 at 25, 7.61 at 45 mm; TIP_D: 7.92 at 63.5, 7.59 at 76 mm.
  Valves:
  * Rule (FLAP_RPM 3500, FLAP_THROTTLE 0.25): open when rpm >= 3500 AND
    the throttle is strictly PAST a quarter (FLAP_OR 0).  Each source names
    one condition and neither says whether the other is needed; the
    reading that both are needed keeps the valves shut on a closed-throttle
    overrun above 3500 rpm and at full throttle below it (FLAP_OR 1, the
    reading that either suffices, opens them there).  CHOSEN for the lift
    (the overrun with the valves open meters level with the full pull);
    it changes no gate or J point (FLAP_OR 1: J 7.65, the same rows: no
    point has rpm >= 3500 at a quarter throttle or less, or full throttle
    under 3500 rpm).  Strict '>', because autozine says "passed" a
    quarter.  No hysteresis (none published).  CONSEQUENCE: the gate's
    part-load point (2700 rpm, throttle exactly 0.25) has the valves SHUT.
  * Each valve core_exhaust's butterfly (Network.butterfly): open VALVE_K
    0.4 heads [0.2-0.6] plus the box exit's half contraction; shut, a leak
    VALVE_TL 30 dB down [20-40].  J 7.54 / 7.76 at VALVE_K 0.2 / 0.6;
    7.61 / 7.87 at VALVE_TL 20 / 40.
  Cylinders, gas and the block:
  * SPREAD 0.05, the standard deviation of the cylinders' charge, the top
    of [0.02-0.05].  [CLASSIC] J 8.28 at 0.02, 8.05 at 0.03.  FOLLOW_FLOW
    1.0, the top of [0-1]: each cylinder's charge following what its own
    runner draws.  [CLASSIC] J 8.24 at 0, 7.87 at 0.5.
  * HEAT_DT +0.05 [-0.1..+0.1]: the heat fraction of every pipe after the
    primaries (project conventions, below) raised by 0.05 -- a hot system:
    the cats sit at the silencers, so the gas leaves its last exotherm with
    only the silencer left to cool in.  [CLASSIC, marginal] J 8.34 at
    -0.10, 7.74 at 0, 7.62 at +0.10.
  * The block: BLOCK_Y 1.28 m, the middle of the 1.22-1.34 m the pipes
    allow (THE LAYOUT), BLOCK_Z 0.50 m [0.40-0.60].  J 7.54 at 1.22 and
    1.25, 7.73 at 1.31, 7.76 at 1.34 (1.37 m does not close); 7.67 / 7.64
    at BLOCK_Z 0.40 / 0.60.  It changes smoothly, with no notch: not the
    block-against-exhaust interference the last version leaned on.  At
    2700 rpm / 25 % order 4 is -7 dB here (classic -6).
  Intake (the car's, kept: without it J would be 7.33):
  * RUN_LEN 0.20 m [0.15-0.25] ("short"; J 7.57 / 7.74 at 0.15 / 0.25),
    RUN_D 46 mm [42-50] (1.2 x the intake valve); PLENUM_L 4.5 l per bank
    [3-6] (J 7.63 / 7.61 at 3 / 6 l); one 80 mm throttle per plenum
    [70-90]; three balance passages 50 mm x 0.30 m [40-60 mm, 0.2-0.4 m],
    butterflies (the core_exhaust model, BAL_TL 30 dB shut [20-40])
    opening at BAL_RPM 3500 / 5500 / 7000 [each 3000-8000; Ferrari
    publishes no figure]; ONE airbox of AIRBOX_L 20 l, the top of [8-20],
    its body AIRBOX_LEN 0.30 m [0.20-0.45] with four 0.05 m stubs
    ([CLASSIC] J 7.93 at 8 l, 7.82 at 12 l); in it the paper filter,
    FILTER_DP 1500 Pa at the rated air flow [1000-2500: a clean element --
    Donaldson gives clean air cleaners 6-10 in H2O, 1.5-2.5 kPa; K&N's
    dyno sheets start at 3.5-4.7 in H2O, 0.9-1.2 kPa], laminar flow through
    the paper (Darcy), so a linear resistance between the clean and the
    dirty side (J 7.72 / 7.55 at 1000 / 2500 Pa); TUBE_LEN and DUCT_LEN
    (CORRECTED RANGES) at the throttle and mouth bores; the MOUTH_D 90 mm
    mouths [80-110] (J 7.59 / 7.73 at 80 / 110 mm) at the places of THE
    LAYOUT, facing sideways.
  Project conventions copied from core_exhaust, not car data: wall losses
    (primaries PRI_DB 4 dB/m, cat 40, silencer as BOX_DB), short connectors
    (BOX_IN 0.10 m, BOX_OUT 0.05 m, the tails TAIL_LEN / CENTRE_LEN 0.15 m
    [0.05-0.15]), heat fractions behind the primaries (collector 0.92,
    cat 0.86, silencer inlet 0.74 / 0.62, silencer 0.55, outlets 0.50, Y
    0.48, tails 0.48 / 0.45; all + HEAT_DT), loss coefficients
    (Borda-Carnot entry, 0.5 x contraction), flow-noise fractions
    (TAIL/LOSS/VALVE_NOISE).  Jet noise off: Lighthill's law at its
    constant, switched on, changes J by less than 0.01 dB (7.65 both; one
    point's worst band by 1 dB).

MEASURED with tools/v2_gate.py 4 (the chase listener, the ABI-7 core of
2026-11-16).  Band columns are octaves ENDING at the edge named; dB of the
total.  Worst band / worst main order (main = the classic's orders above
-15 dB), one classic run each:
  at the start of this round (an interrupted repair's values, layout
  closing): 2700/25 % 12/6, 4500 WOT 6/7, 6750 WOT 7/9, 8280 WOT 11/7
  ->  12 / 9
  the rejected file as audited (block 1.8 m, layout not closing): 11 / 9,
  11 / 13 on another classic run (audit)
  this file:   2700/25 % 10/3, 4500 WOT 6/11, 6750 WOT 8/15, 8280 WOT 10/6
  ->  10 / 15; a second run 10/3, 5/10, 8/15, 10/6  ->  10 / 15.
  The 15 is ONE line on the threshold: order 24 at 6750 rpm, the classic
  -15 on both runs (its two-run mean -15.4, which the J above leaves out),
  v2 -29.  Without it the worst main order is 11 (order 2 at 4500 rpm).
  Leading line, v2 vs classic: 2700/25 % order 2 (-6; 2.5 and 4 -7) vs 2
  (-3); 4500 orders 1.5 and 4 (-6) vs 1.5 (-3); 6750 order 2.5 (-6; 4 -7)
  vs 4 (-5); 8280 order 1.5 (-6; 4 -9, 0.5 and 1 -11) vs 0.5 (-4; 1 -5).
  Centroids v2 / classic: 154 / 117, 345 / 201, 580 / 622, 754 / 398 Hz.
  Drive (tools/v2_render.py 4; levels of _claude_scratch/v2p2/levels.py,
  dBFS raw / ear-weighted): idle -34.7 / -47.5, light -12.4 / -20.0, full
  -12.5 / -16.5, lift -22.8 / -24.8 -- the lift 10 / 8 dB under the full
  pull; over the lift's last 0.8 s (21.0-21.8 s) -19.4 / -21.4 against
  -12.0 / -15.9 over the full pull's last second.  The core meters the
  full pull at 90.9-95.9 dB SPL and the lift at 86.8 / 84.2 dB SPL at
  20.5 / 21.5 s.  lines.py: idle sections -56.0 and -57.3 dB (limit -40);
  the lift section reads -23.0 with 44 % of its energy above 800 Hz
  (-3.6 dB) -- broadband, not a line family.  cmp.py, v2 / classic centroid: idle 87 /
  114 Hz, light 212 / 125 Hz, full 567 / 931 Hz.

WHAT STAYS UNLIKE THE CLASSIC, AND WHY (the gate's points and the eleven
of J; v2 against the classic)
  * Order 24 at 6750 rpm: -29 against -15 (the gate's worst main order).
    The classic draws its firing harmonics with a resonator chord; v2's
    come from shocks in the pipes and fill the same band (1.6-3.2 kHz -9
    against -9) without gathering in that line: of 286 configurations
    measured inside the ranges none put it above -22.
  * The low body at full throttle: orders 0.5 / 1 4-9 dB under the classic
    from 6750 rpm (6750: -13 / -15 against -7 / -7; 8280: -11 / -11 against
    -4 / -5; 8730: -11 / -14 against -3 / -6), order 1.5 3-8 dB under at
    3600-6030 rpm (3600: -11 against -3), the band under 100 Hz 5-7 dB
    under from 6000 rpm.  A flat-plane V8 has no first-order force or
    couple, so these lines come only from cylinder-to-cylinder
    differences: here the log manifold's unequal primaries, the 5 %
    spread, follow_flow and the system's own modes; the classic's from a
    +-30-70 % per-cylinder personality, lumped pulses, a tanh drive and
    stacked low shelves (phase-1 diagnosis), not reproduced.
  * Order 2 at 4500 rpm WOT: -22 against -11 / -12.  With the valves open
    most gas leaves by the outer tips 0.2 m apart, whose antiphase order 2
    cancels at 6 m (the left bank's longer run all but equals the
    listener's extra ~0.017 m to the right tip).
  * Too bright at the top: at 8280-8730 rpm 800-1600 Hz is 8-11 dB over
    the classic (8280: -8 against -19), the centroid 1.6-1.9 x the
    classic's (754 against 398 Hz at 8280).
  * Part load, the valves shut: 200-800 Hz 7-13 dB over the classic
    (2700 rpm / 25 %: 200-400 Hz -8 against -18; 3240 rpm / 20 %:
    400-800 Hz -6 against -19), from the shut-valve path's resonance near
    430-450 Hz (order 12 at 2250 rpm -10 against -25, order 8 at 3240 rpm
    -9 against -20); orders 2.5 / 4 at 3240 rpm -14 / -13 against -5 / -5;
    centroids 154-272 against 116-148 Hz.  The classic's dark part load
    comes from its per-cylinder personality (+-70 % loudness with the
    valve shut) and its low shelves.
  * The drive: light throttle's centroid is 212 Hz against 125 (the
    phase-1 file: 454), idle 87 against 114 Hz; the idle plays 26 dB under
    the classic's (the core's playback after the start, not this file).
  * The overrun is the core's (Core B, 2026-11-16: port-side choked
    backflow driving lossless-junction resonances) and moves with the
    configuration: here the lift sits 10 / 8 dB under the full pull (raw /
    ear-weighted) and 7 / 6 dB under it over its last 0.8 s; the rejected
    configuration's lift played level with the full pull there.
"""
from __future__ import annotations

import math

from ..core_exhaust import (CH_FLAP, CH_FREE, CH_THROTTLE, LOSS_NOISE, OPEN, ORIFICE,
                            TAIL_NOISE, VALVE, VALVE_NOISE, Network, _banks,
                            active_listener, circle, outlet)

SHUT = 3000.0          # a shut butterfly: its loss x 3000 (core_exhaust.SHUT)

# The preset fires each bank's cylinders in index order, 180 degrees apart;
# the F136 fires each bank's positions 1-3-4-2 front to rear.  So the
# cylinder that fires in slot j of its bank stands at FIRING_POS[j]
# (0 = front).
FIRING_POS = (0, 2, 3, 1)

# Every number below is named and ranged in the module docstring (FROM THE
# CAR / THE LAYOUT / CORRECTED RANGES / ESTIMATED; [CLASSIC] marks the ones
# chosen inside their ranges to resemble the classic).  pos_map=0
# (primaries in index order), merge=0 (two centre pipes), flap_or=1,
# tip_tilt, jet and intake_on=0 are switches for the sensitivity runs.
P = dict(
    # manifold
    pri_d=0.038, pri_len=0.50, pri_dl=0.15, pri_db=4.0, pos_map=1,
    col_d=0.060, col_len=0.20,
    # catalyst, the silencer's inlet stub ("link")
    cat_len=0.12, cat_area_x=3.0, cat_r=2.5e4, cat_db=40.0,
    link_len=0.10, pipe_d=0.062,
    # rear silencer (one per bank) and tips
    box_l=15.0, box_len=0.25, box_db=12.0, box_out_d=0.055, y_len=0.20, y_dl=-0.02,
    tail_len=0.15, tip_d=0.070, centre_len=0.15, centre_d=0.060, merge=1,
    tip_x=0.10, tip_h=0.50, centre_h=0.57, tip_r=0.045, centre_r=0.035, jet=0,
    # bypass valves
    flap_rpm=3500.0, flap_throttle=0.25, flap_or=0, valve_k=0.4, valve_tl=30.0,
    tip_tilt=0.0, heat_dt=0.05,
    # cylinders
    spread=0.05, follow_flow=1.0,
    # the block: the middle of the bore pattern (`block`, `geometry`)
    block_y=1.28, block_z=0.50,
    # intake
    run_len=0.20, run_d=0.046, plenum_l=4.5, throttle_d=0.080,
    bal_len=0.30, bal_d=0.050, bal_rpm=(3500.0, 5500.0, 7000.0), bal_tl=30.0,
    airbox_l=20.0, airbox_len=0.30, tube_len=0.65, mouth_d=0.090, duct_len=1.65, filter_dp=1500.0,
    mouth_x=0.80, mouth_y=1.70, mouth_h=1.00, intake_on=1,
    # the layout the pipes must reach across (`geometry`): no sound of its own,
    # except BANK_DY on the bank BANK_AHEAD names, which lengthens its collector
    bore_s=0.104, bank_dy=0.025, bank_ahead=1, port_x=0.30, port_z=0.43,
    cat_x=0.35, cat_z=0.45, cat_y_min=0.45, cat_y_max=0.95,
    thr_dy=0.25, thr_x=0.12, thr_z=0.75,
    airbox_y=0.35, airbox_z=0.65, airbox_w=0.60, airbox_d=0.30,
)
STUB = 0.05            # m: the airbox's entry and exit stubs (part of its volume)
BOX_IN = 0.10          # m: the silencer's inlet pipe after the cat's slip joint
BOX_OUT = 0.05         # m: each silencer outlet stub (centre outlet; valve body)
# kg/s of air at 570 CV / 9000 rpm: 4.497 l x 75 cycles/s x 1.18 kg/m^3 x VE ~1.05
Q_RATED = 4.497e-3 * 9000.0 / 120.0 * 1.18 * 1.05


def _h(heat):
    """A pipe's heat fraction behind the primaries, raised by HEAT_DT."""
    return min(max(heat + P["heat_dt"], 0.0), 1.0)


def _primary_lengths(n):
    """Primary length of each firing slot of a bank: the front position
    longest, the rear shortest (merge behind the rear), +-pri_dl, placed on
    the real firing positions."""
    L, d = P["pri_len"], P["pri_dl"]
    pos = FIRING_POS if P["pos_map"] else tuple(range(n))
    return [L + d * (1.0 - 2.0 * pos[j] / (n - 1)) for j in range(n)]


def _dist(a, b):
    return math.sqrt(sum((u - v) ** 2 for u, v in zip(a, b)))


def _ahead(i):
    """The extra run of bank ``i`` (0 = left, 1 = right) from its ports to its
    cat: BANK_DY on the bank that stands ahead (BANK_AHEAD +1 left, -1
    right), whose ports are that much further from the mirror-image parts
    behind them."""
    return P["bank_dy"] if (i == 0) == (P["bank_ahead"] > 0) else 0.0


def _ydl(i):
    """The extra run of bank ``i`` from its silencer to the centre merge:
    Y_DL > 0 lengthens the left bank's, Y_DL < 0 the right bank's."""
    return max(P["y_dl"], 0.0) if i == 0 else max(-P["y_dl"], 0.0)


# A pipe is at least this much longer than the straight line between what
# it joins: the bends it needs (leaving a port square to the head, a 90
# degree bend of R = 1.5 D adds ~0.57 R, 3-4 cm on a 60 mm pipe: 4-5 % of
# a 0.7-0.9 m run).  ENGINEERING ESTIMATE [1.03-1.10].
ROUTE_MIN = 1.05


def geometry():
    """THE FILE'S OWN LAYOUT CHECK.  Places on the car (m; x left of the
    centre line, y ahead of the rear, z up): each exhaust port from the
    block (BLOCK_Y the middle of the bore pattern, BORE_S apart, the bank
    named by BANK_AHEAD BANK_DY ahead of the other), each tip, each cat's
    V-band (CAT_X, CAT_Z, its y free between CAT_Y_MIN and CAT_Y_MAX: the
    rear of the engine bay), each throttle (THR_DY behind the block), the
    airbox above the tips, each flank mouth.  Every pipe must be ROUTE_MIN
    x the straight line between what it joins, or longer.

    Each bank's cat is put where the tightest of its paths (every port to
    it through primary + collector; it to both tips through what follows)
    has the most to spare.  Returns a dict: ``cat_y`` per bank, ``paths``:
    name -> (pipe length, straight line, ratio), ``min_ratio`` and ``ok``
    (every ratio >= ROUTE_MIN)."""
    post = P["cat_len"] + P["link_len"] + BOX_IN + P["box_len"] + BOX_OUT
    post_outer = post + P["tail_len"]
    lengths = [P["pri_len"] + P["pri_dl"] * (1.0 - 2.0 * pos / 3.0) for pos in range(4)]
    paths, cats = {}, []
    for i in range(2):
        side = 1.0 if i == 0 else -1.0
        bank = "LR"[i]
        dy = 0.5 * P["bank_dy"] * (1.0 if _ahead(i) > 0.0 else -1.0)
        ports = [(side * P["port_x"], P["block_y"] + (1.5 - pos) * P["bore_s"] + dy, P["port_z"])
                 for pos in range(4)]
        tip = (side * P["tip_x"], 0.0, P["tip_h"])
        centre = (0.0, 0.0, P["centre_h"])
        post_centre = post + P["y_len"] + P["centre_len"] + _ydl(i)
        col = P["col_len"] + _ahead(i)
        need = [("%s port %d -> cat" % (bank, pos + 1), q, L + col)
                for pos, (q, L) in enumerate(zip(ports, lengths))]
        need += [("%s cat -> outer tip" % bank, tip, post_outer),
                 ("%s cat -> centre tip" % bank, centre, post_centre)]
        best = None
        n_step = int(round((P["cat_y_max"] - P["cat_y_min"]) / 0.005))
        for j in range(n_step + 1):
            cat = (side * P["cat_x"], P["cat_y_min"] + 0.005 * j, P["cat_z"])
            worst = min(L / _dist(q, cat) for _, q, L in need)
            if best is None or worst > best[0]:
                best = (worst, cat)
        cat = best[1]
        cats.append(cat[1])
        for name, q, L in need:
            paths[name] = (L, _dist(q, cat))
        for pos, (q, L) in enumerate(zip(ports, lengths)):
            paths["%s port %d -> outer tip" % (bank, pos + 1)] = \
                (L + col + post_outer, _dist(q, tip))
        thr = (side * P["thr_x"], P["block_y"] - P["thr_dy"], P["thr_z"])
        box_front = (side * P["thr_x"], P["airbox_y"] + 0.5 * P["airbox_d"], P["airbox_z"])
        paths["%s throttle -> airbox" % bank] = (P["tube_len"], _dist(thr, box_front))
        box_side = (side * 0.5 * P["airbox_w"], P["airbox_y"], P["airbox_z"])
        mouth = (side * P["mouth_x"], P["mouth_y"], P["mouth_h"])
        paths["%s airbox -> mouth" % bank] = (STUB + P["duct_len"], _dist(box_side, mouth))
    out = {k: (L, d, L / d) for k, (L, d) in paths.items()}
    min_ratio = min(r for _, _, r in out.values())
    return dict(cat_y=cats, paths=out, min_ratio=min_ratio, ok=min_ratio >= ROUTE_MIN)


def exhaust(eng):
    n = Network(note="458 Italia: 4-1 per bank to a cat at the rear, the cat into a valved "
                     "silencer per bank, Y to the centre tip (parts lists, Fabspeed guide); "
                     "lengths estimated")
    n.flap_rpm, n.flap_load = P["flap_rpm"], 2.0     # `operating` sets the valves
    n.ear_height = active_listener().z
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
        # the merge, the flexible element and the run back to the cat's V-band;
        # the left bank's ports stand BANK_DY ahead of the right's, and the
        # mirror-image parts behind them meet symmetric tips: its run is longer
        x = n.pipe(col, P["col_len"] + _ahead(i), a_col, _h(0.92),
                   name="collector %d" % (i + 1))
        x = n.pipe(x, P["cat_len"], P["cat_area_x"] * a_pipe, _h(0.86), P["cat_db"],
                   name="catalyst %d" % (i + 1))
        n.make(x, ORIFICE, r=P["cat_r"])
        # the cat's rear slips into the silencer's inlet
        x = n.pipe(x, P["link_len"], a_pipe, _h(0.74), name="link %d" % (i + 1))
        # the rear silencer of this bank: one lined chamber with two outlets
        x = n.pipe(x, BOX_IN, a_pipe, _h(0.62), name="box in %d" % (i + 1))
        n.loss(x, (1.0 - a_pipe / a_box) ** 2, a_pipe, _h(0.62))
        box = n.pipe(x, P["box_len"], a_box, _h(0.55), P["box_db"], name="silencer %d" % (i + 1))
        # outlet 1, always open: toward the centre tip
        y = n.pipe(box, BOX_OUT, a_y, _h(0.50), name="box out %d" % (i + 1))
        n.loss(y, 0.5 * (1.0 - a_y / a_box), a_y, _h(0.50))
        if P["merge"]:
            n.join(y, centre, P["y_len"] + _ydl(i), a_y, _h(0.48), name="Y %d" % (i + 1))
        else:
            y = n.pipe(y, P["y_len"] + P["centre_len"] + _ydl(i),
                       a_y, _h(0.46), name="centre pipe %d" % (i + 1))
            n.make(y, OPEN, radius=0.5 * P["box_out_d"], noise=TAIL_NOISE,
                   **outlet(side * 0.025, P["centre_h"]))
        # outlet 2, through the valve (core_exhaust's butterfly, its open
        # loss with the box's exit): this bank's outer tailpipe
        y = n.pipe(box, BOX_OUT, a_tail, _h(0.50), name="valve %d" % (i + 1))
        n.butterfly(y, a_tail, _h(0.50), k_open=P["valve_k"] + 0.5 * (1.0 - a_tail / a_box),
                    channel=CH_FLAP, tl_db=P["valve_tl"], shut=SHUT)
        y = n.pipe(y, P["tail_len"], a_tail, _h(0.48), name="outer tail %d" % (i + 1))
        tilt = math.radians(P["tip_tilt"])
        n.make(y, OPEN, radius=P["tip_r"], noise=TAIL_NOISE,
               **outlet(side * P["tip_x"], P["tip_h"],
                        axis=(0.0, -math.cos(tilt), -math.sin(tilt))))
    if P["merge"]:
        y = n.pipe(centre, P["centre_len"], circle(P["centre_d"]), _h(0.45), name="centre tail")
        n.make(y, OPEN, radius=P["centre_r"], noise=TAIL_NOISE,
               **outlet(0.0, P["centre_h"]))
    return n


def intake(eng):
    if not P["intake_on"]:
        return None
    n = Network(note="458 Italia: two plenums, three valved balance passages, one airbox "
                     "at the rear, flank intakes (press kit, Fabspeed guide); sizes estimated",
                valve_noise=VALVE_NOISE)
    n.ear_height = active_listener().z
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
        n.butterfly(y, a_bal, 0.0, k_open=0.4, channel=ch, tl_db=P["bal_tl"], shut=SHUT)
        n.join(y, plenums[1], 0.5 * P["bal_len"], a_bal, 0.0, name="balance %db" % (j + 1))
    # ONE airbox for both plenums, at the rear of the engine bay above the
    # tips: the two throttles' intake tubes arrive at its front, the two
    # flank ducts leave its sides (soft elbows).  A chamber is a fat pipe:
    # entry stubs -> body -> exit stubs, all at the box's section, the
    # Borda-Carnot entry and half-contraction exit losses on the small pipes.
    a_mouth = circle(P["mouth_d"])
    a_box = P["airbox_l"] * 1.0e-3 / (P["airbox_len"] + 4.0 * STUB)
    box_in, box_out = n.node(), n.node()
    # the air filter, between the clean side (the throttles' tubes) and the
    # dirty side (the flank ducts' elbows): a paper element, laminar (Darcy),
    # a linear resistance that drops FILTER_DP at the rated air flow
    mid = n.pipe(box_in, 0.5 * P["airbox_len"], a_box, 0.0, 8.0, name="airbox clean")
    if P["filter_dp"] > 0.0:
        n.make(mid, ORIFICE, r=P["filter_dp"] / Q_RATED)
    n.join(mid, box_out, 0.5 * P["airbox_len"], a_box, 0.0, 8.0, name="airbox dirty")
    for i, pl in enumerate(plenums):
        x = n.pipe(pl, 0.30, P["plenum_l"] * 1.0e-3 / 0.30, 0.0, 2.0, name="plenum %d" % (i + 1))
        n.make(x, ORIFICE, k=4.0 * n.throttle_k, r=0.02 * 4.0 * n.throttle_k,
               index=CH_THROTTLE, throat=a_thr, noise=LOSS_NOISE)
        x = n.pipe(x, P["tube_len"], a_thr, 0.0, name="intake tube %d" % (i + 1))
        n.loss(x, (1.0 - a_thr / a_box) ** 2, a_thr, 0.0)
        n.join(x, box_in, STUB, a_box, 0.0, name="airbox in %d" % (i + 1))
    for i in range(2):
        side = 1.0 if i == 0 else -1.0
        x = n.pipe(box_out, STUB, a_box, 0.0, name="airbox out %d" % (i + 1))
        n.loss(x, 0.5 * (1.0 - a_mouth / a_box), a_mouth, 0.0)
        x = n.pipe(x, P["duct_len"], a_mouth, 0.0, name="flank duct %d" % (i + 1))
        n.make(x, OPEN, radius=0.5 * P["mouth_d"], noise=TAIL_NOISE,
               **outlet(side * P["mouth_x"], P["mouth_h"], y=P["mouth_y"],
                        axis=(side, 0.0, 0.0)))
    return n


def cylinders(eng):
    return dict(spread=P["spread"], follow_flow=P["follow_flow"])


def block(eng):
    """Where the block's radiating centre is on the car: the middle of the
    bore pattern, BLOCK_Y ahead of the rear, BLOCK_Z up (the same place the
    ports are measured from in `geometry`)."""
    return dict(y=P["block_y"], z=P["block_z"])


def valves_open(rpm, throttle):
    """The bypass valves: open from FLAP_RPM AND once the throttle is PAST a
    quarter of its travel (strictly more than 0.25); FLAP_OR 1 reads the two
    sources as either condition sufficing."""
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
