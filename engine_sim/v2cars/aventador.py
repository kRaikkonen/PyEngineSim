"""Lamborghini Aventador LP 700-4 (L539, 6.5 litre 60 degree V12, port
injection, naturally aspirated) for the v2 core: the exhaust and the intake
as the car is built, every unknown dimension a labelled estimate.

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
    low]  Not used as a number: FRONT_EXTRA_M below is set by the real pass.
  * Intake: four individual throttle valves, two per side; inside the
    induction housing two flaps, several channels and one bypass choose the
    path by load and speed.  [press release (2011); Motor-Fan,
    https://motor-fan.jp/?p=1427547]  The air enters on the roof pillar
    behind the third side window, one on each side.  [press release, design]
  * Measured on Leo's phone recording of a real pass going away (the 6th at
    568-604 Hz, read as 5865 rpm; D:/EngineSim/_claude_scratch/real/
    aven_real.npy, reliable above 300 Hz only), dB re the 6th: 3 -33,
    3.5 -34, 4 -35, 4.5 -19, 5 -22, 5.5 -30, 6.5 -22, 7 -21, 7.5 -26, 8 -31,
    9 -28, 10.5 -22, 12 -14, 15 -30, 18 -24.  The three exhaust lengths
    marked FIT below were chosen inside their ranges against these lines
    with the listener where the recording was made: FAR behind the car
    (8 and 25 m behind, 2 m off the centre line, because the real distance
    is not known), at 5700, 5865 and 6040 rpm (the 6th swept 568-604 Hz
    over the window), NOT at the 1 m listener of the gate, whose ground
    comb (peak near 530 Hz, dip near 790 Hz) biased the previous fit.
    A 150-point grid (scratch r3/scanw): PRIMARY_M 0.35, REAR_LEG_M 0.22,
    FRONT_EXTRA_M 0.13 had the lowest mean error per play (6.1 dB; 5.9 dB
    for the window's power average), and the same lengths also came first
    in a single-rpm far-field run.  The front/rear difference equals the
    "5 inches" claim above, but it was picked by the recording, not by that
    claim (FRONT_EXTRA_M 0 is next best at 6.4 dB).  The fit is shallow
    and resonant: 17 of the 150 grid points fall within 1 dB of it, and
    moving one length by one grid step (0.03-0.08 m) costs 0.6-4.3 dB.  Still off: 7.5 at -5 (resonance), 3 at -21
    (the unshielded intake mouths), 12 at -21.

ESTIMATED (no source gives them; plausible range in brackets; the constant
that holds each is named in capitals).  Every pipe's wall loss is the
core's own visco-thermal (Kirchhoff) law; only the catalyst bricks and the
muffler packing add to it.  Expansions and contractions lose the
Borda-Carnot head (core_exhaust.Network.chamber's rule).
  Exhaust
  * Primaries PRIMARY_D = 40 mm bore [38-44], PRIMARY_M = 0.35 m long (FIT,
    range [0.25-0.45] m); the three of a manifold differ by +-PRIMARY_SPREAD_M =
    15 mm [0-30 mm] (hydro-formed pipes of slightly different routing).
  * Collector COLLECTOR_D = 55 mm [50-65] (0.6 of the three primaries'
    area), COLLECTOR_M = 0.06 m [0.04-0.10].
  * Pre-catalyst brick per manifold PRECAT_D = 95 mm [80-110] x PRECAT_M =
    0.10 m [0.075-0.13], flow resistance PRECAT_KPA = 2 kPa at the rated
    flow of one manifold [1-4] (laminar channel flow: a linear resistance).
  * Rear leg (pre-cat out -> Y) REAR_LEG_M = 0.22 m (FIT, [0.15-0.45] m);
    the front leg FRONT_EXTRA_M = 0.13 m longer (FIT, [0-0.31] m: 0 to three
    cylinder spacings).  The FIT lengths sit on resonances, so they are a fit inside
    the ranges, not measurements.
  * Y -> main catalyst TO_CAT_M = 0.8 m [0.5-1.3] of PIPE_D = 72 mm [68-76]
    (the 76 mm outer diameter of the aftermarket pipes).
  * Main catalyst per bank CAT_D = 112 mm [100-130] x CAT_M = 0.12 m
    [0.10-0.15], CAT_KPA = 3 kPa at the rated flow of one bank [1.5-5].
  * Both catalysts absorb CAT_LOSS_DB = 25 dB/m at 1 kHz [15-40] on top of
    the core's wall law, growing as sqrt(f): Kirchhoff's attenuation of
    400 cpsi channels (hydraulic radius about 0.55 mm) in 900 K gas.
  * Each brick is entered through a conical diffuser, which loses
    CONE_FACTOR = 0.5 [0.3-0.8] of the Borda-Carnot head of a sudden
    expansion (Idelchik, diffusers of 15-30 degrees total angle).
  * Main catalyst -> each muffler entry TO_BOX_M = 0.30 m [0.15-0.50].
  * Mufflers: one single reflective chamber each, HV_LITRES = 20 l [12-30]
    and LV_LITRES = 8 l [4-12], each BOX_L = 0.30 m end to end [0.25-0.45];
    the volume in the network is exactly the stated one (box_litres() adds
    it up).  Reflective, so no packing: BOX_LINING_DB = 0 dB/m at 1 kHz on
    top of the wall law [0-20 for a packed box].  A chamber reverberates,
    so packing acts on every pass: 6 dB/m takes 8-12 dB off 1.6-6.4 kHz,
    which put v2 15-20 dB under the real pass's top end (itself an upper
    bound for the engine, as it holds tyre and wind noise).  The internals
    are not published; a single chamber is the simplest reading and was
    fixed before any comparison.  Stock rear silencer 28-30 kg.
  * Both banks feed both mufflers: two mufflers of different volume cannot
    be a left/right pair, so each must take both banks.  (Supersprint's
    replacement runs two streams; that is their design, not the OEM's.)
  * The high-volume muffler feeds the inner two tips; the low-volume one
    the outer two, each through a valve.  Valves open above FLAP_RPM =
    3500 [3000-4500] or FLAP_LOAD = 0.6 [0.5-0.8] of load; open, a valve
    costs FLAP_K = 0.4 dynamic heads [0.2-0.6] (a wide-open butterfly);
    shut, it passes sound SHUT_TL_DB = 30 dB down [20-40] (the leakage
    round a shut butterfly), as a large linear resistance so that it blocks
    small signals too.
  * Tails TAIL_M = 0.25 m [0.15-0.40] x TIP_D = 70 mm [60-80], tips at
    x = +-TIP_X = 0.05 / 0.15 m (four across a housing 0.35-0.5 m wide),
    TIP_HEIGHT_M = 0.45 m up [0.35-0.55].
  * Gas temperature: the manifolds are insulated (press release), so the
    gas stays at port temperature to the pre-cat outlets, then cools
    linearly with path length to HEAT_TIP = 0.45 of the port's rise above
    ambient at the tips (about 660 K [0.30-0.60: 540-780 K]).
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
    estimate 5-15 dB); the core radiates it as a free-field monopole, so
    the intake's lines (mainly orders 3 and 15) are too strong behind it.
  * The balance flap open costs FLAP_K like the exhaust valves (a
    butterfly too).  Each throttle's linear part is 0.02 of its turbulent
    one, as in core_exhaust.plenum_intake.  The airbox is 0.30 m long
    [0.2-0.4] with the filter across its middle.
  Construction (both networks): short connecting stubs of 0.05 m
  [0.03-0.10] where a loss needs a pipe on each side (cat outlets, box
  entries and exits, valve bodies).
  Cylinders and combustion
  * Cylinder charge spread CYL_SPREAD = 0.04 [0.02-0.05] (production
    engines differ 2-5 % in work); charge follows each cylinder's own
    breathing, FOLLOW_FLOW = 1 [0-1] (the core's physics fully on).
  * Cycle-to-cycle COV of IMEP at full load CCV_FULL = 0.02 [0.01-0.03]
    (Heywood ch. 9: 1-3 % for production SI engines at full load); the
    textbook rise at light load is core_voice.burn's.
  * Flow noise of the losses and ends: core_exhaust's starting values
    (VALVE_NOISE, LOSS_NOISE, TAIL_NOISE), not set per car.
  * Jet mixing noise (Network.jet) left OFF: unchecked against a real
    recording below 300 Hz.
  * Cam phasing: both cams are variable on the car, but the ranges are not
    published; left at the core's fixed timing.
"""
from __future__ import annotations

import math

from engine_sim import core_exhaust as ce
from engine_sim.core_exhaust import CH_FLAP, CH_THROTTLE, OPEN, ORIFICE, TAIL_NOISE, Network, circle

# ---- exhaust (see the docstring for sources and ranges)
PRIMARY_D = 0.040
PRIMARY_M = 0.35                 # FIT
PRIMARY_SPREAD_M = 0.015
COLLECTOR_D = 0.055
COLLECTOR_M = 0.06
PRECAT_D = 0.095
PRECAT_M = 0.10
PRECAT_KPA = 2.0
REAR_LEG_M = 0.22                # FIT
FRONT_EXTRA_M = 0.13             # FIT
TO_CAT_M = 0.80
PIPE_D = 0.072
CAT_D = 0.112
CAT_M = 0.12
CAT_KPA = 3.0
CAT_LOSS_DB = 25.0
CONE_FACTOR = 0.5
TO_BOX_M = 0.30
HV_LITRES = 20.0
LV_LITRES = 8.0
BOX_L = 0.30
BOX_LINING_DB = 0.0
FLAP_RPM = 3500.0
FLAP_LOAD = 0.6
FLAP_K = 0.4
SHUT_TL_DB = 30.0
TAIL_M = 0.25
TIP_D = 0.070
TIP_X = (0.05, 0.15)
TIP_HEIGHT_M = 0.45
TIP_AXIS = (0.0, -1.0, 0.0)
HEAT_TIP = 0.45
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
CYL_SPREAD = 0.04
FOLLOW_FLOW = 1.0
CCV_FULL = 0.02
JET = False

# The listener: core_exhaust's standard one (1 m behind, 0.5 m off the
# centre line, ear 1.2 m).  Experiments may move it (behind, offset).
LISTENER = dict(behind=ce.LISTENER_BEHIND, offset=ce.LISTENER_OFFSET)
EAR = ce.EAR_HEIGHT
# the core's multiplier on a shut valve's orifice (core_voice; CH_BALANCE
# uses the same here)
SHUT_MULT = 3000.0


def _where(x, height, y=0.0, axis=TIP_AXIS):
    return ce.outlet(x, height, y=y, axis=axis, ear=EAR, **LISTENER)


def _c(heat, t_port=1100.0, t_amb=293.0):
    return math.sqrt(1.4 * 287.0 * (t_amb + heat * (t_port - t_amb)))


def _valve(n, x, area, heat, name, channel, k_heads):
    """A butterfly valve after node ``x`` on control ``channel``: open it
    costs ``k_heads`` dynamic heads; its linear part is chosen so that shut
    (x SHUT_MULT) it is a series resistance passing SHUT_TL_DB less sound
    between two pipes of this area: R = 2 Z (1/T - 1), Z = c / A."""
    y = n.pipe(x, 0.05, area, heat, name=name)
    n.loss(y, k_heads, area, heat)
    t = 10.0 ** (-SHUT_TL_DB / 20.0)
    r_shut = 2.0 * _c(heat) / area * (1.0 / t - 1.0)
    n.nodes[y].r = r_shut / SHUT_MULT
    n.nodes[y].index = channel
    return y


def box_litres(n, tag):
    """Litres of the pipes of muffler ``tag`` in network ``n``."""
    return 1e3 * sum(p.area * p.length for p in n.pipes if p.name.startswith(tag + " box"))


def exhaust(eng):
    n = Network(note="Aventador LP 700-4: layout from the car, lengths estimated")
    n.flap_rpm, n.flap_load = FLAP_RPM, FLAP_LOAD
    n.ear_height = EAR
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
            x = n.pipe(x, PRECAT_M, a_pc, 1.0, CAT_LOSS_DB, name="pre-cat %d%d" % (b + 1, g))
            # the brick's laminar resistance and the contraction out of it
            n.make(x, ORIFICE, r=PRECAT_KPA * 1e3 / (0.25 * q_rated))
            leg = REAR_LEG_M + (FRONT_EXTRA_M if g == 0 else 0.0)
            n.join(x, y, leg, a_col, heat(hot + 0.5 * leg), name="leg %d%s" % (b + 1, "fr"[g]))
        s = hot + REAR_LEG_M + 0.5 * FRONT_EXTRA_M
        x = n.pipe(y, TO_CAT_M, a_pipe, heat(s + 0.5 * TO_CAT_M), name="pipe %d" % (b + 1))
        s += TO_CAT_M
        x = n.loss(x, CONE_FACTOR * (1.0 - a_pipe / a_cat) ** 2, a_pipe, heat(s))
        x = n.pipe(x, CAT_M, a_cat, heat(s + 0.5 * CAT_M), CAT_LOSS_DB, name="main cat %d" % (b + 1))
        s += CAT_M
        n.make(x, ORIFICE, r=CAT_KPA * 1e3 / (0.5 * q_rated))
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
    n.ear_height = EAR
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
    # the balance passage between the halves, behind its flap
    a_bal = circle(BALANCE_D)
    x = n.pipe(halves[0], 0.5 * BALANCE_L, a_bal, 0.0, name="balance a")
    k_bal = FLAP_K / (2.0 * 1.18 * a_bal * a_bal)
    t = 10.0 ** (-SHUT_TL_DB / 20.0)
    r_bal = 2.0 * _c(0.0) / a_bal * (1.0 / t - 1.0) / SHUT_MULT
    n.make(x, ORIFICE, k=k_bal, r=r_bal, index=CH_BALANCE, throat=a_bal, noise=ce.LOSS_NOISE)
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
