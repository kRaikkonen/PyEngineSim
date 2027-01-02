"""
Engine / cylinder definitions and derived geometry.

This is the data model: an :class:`Engine` is a flywheel inertia plus a list of
:class:`Cylinder` objects.  Each cylinder owns its bore/stroke/rod geometry and a
*cycle offset* — the crank angle (within the 720 deg four-stroke cycle) at which
its own power stroke begins relative to the global crankshaft angle.  Evenly
spacing those offsets is what makes an engine "even-firing".

All physical quantities are SI (metres, kilograms, pascals, radians).
"""

from __future__ import annotations

import math
from typing import Optional
from dataclasses import dataclass, field

import numpy as np

P_ATM = 101325.0  # Pa, ambient pressure


@dataclass
class Cylinder:
    """A single combustion cylinder and its slider-crank geometry."""

    bore: float            # m, cylinder diameter
    stroke: float          # m, full piston travel (= 2 * crank radius)
    rod_length: float      # m, connecting-rod length (centre to centre)
    compression_ratio: float
    cycle_offset_deg: float = 0.0  # where this cylinder sits in the 720 deg cycle
    bank_angle_deg: float = 0.0    # cylinder axis tilt from vertical (V engines)

    # --- derived geometry (filled in __post_init__) -------------------------
    crank_radius: float = field(init=False)
    piston_area: float = field(init=False)
    displacement: float = field(init=False)     # swept volume, m^3
    clearance_volume: float = field(init=False)  # volume at TDC, m^3

    def __post_init__(self) -> None:
        self.crank_radius = self.stroke / 2.0
        self.piston_area = math.pi * (self.bore / 2.0) ** 2
        self.displacement = self.piston_area * self.stroke
        # V_bdc / V_tdc = CR  ->  V_tdc = V_disp / (CR - 1)
        self.clearance_volume = self.displacement / (self.compression_ratio - 1.0)

    # --- kinematics ---------------------------------------------------------
    # theta is measured from this cylinder's TDC, in radians.

    def piston_displacement(self, theta):
        """Distance of the piston below TDC (m). 0 at TDC, `stroke` at BDC.

        Uses scalar ``math`` (not numpy) — this is called thousands of times per
        frame in the integrator, and numpy scalar calls are far slower.
        """
        r, l = self.crank_radius, self.rod_length
        s = math.sin(theta)
        root = math.sqrt(l * l - (r * s) ** 2)
        return (r + l) - (r * math.cos(theta) + root)

    def d_displacement_d_theta(self, theta):
        """d(piston_displacement)/d(theta) — the crank-slider torque arm."""
        r, l = self.crank_radius, self.rod_length
        s = math.sin(theta)
        root = math.sqrt(l * l - (r * s) ** 2)
        return r * s * (1.0 + (r * math.cos(theta)) / root)

    def volume(self, theta):
        """Instantaneous cylinder volume (m^3) at crank angle theta from TDC."""
        return self.clearance_volume + self.piston_area * self.piston_displacement(theta)


@dataclass
class Engine:
    """A complete engine: a flywheel plus an ordered list of cylinders."""

    name: str
    cylinders: list
    flywheel_inertia: float = 0.35   # kg*m^2, lumped rotating inertia
    redline_rpm: float = 7500.0
    idle_rpm: float = 850.0          # target the idle governor holds, foot off
    idle_throttle: float = 0.0       # minimum air floor (governor supplies more)
    idle_air_base: float = 0.14      # governor starting trim (cranking air)
    idle_gain: float = 8.0e-4        # idle-governor integral gain
    closed_map_fraction: float = 0.16  # manifold pressure (xP_atm) at closed throttle

    # volumetric efficiency (gives the torque curve its mid-range hump) --------
    ve_max: float = 1.0              # peak volumetric efficiency
    ve_floor: float = 0.55           # VE far from the peak rpm
    ve_peak_frac: float = 0.5        # rpm of peak VE, as a fraction of redline
    ve_width_frac: float = 0.5       # width of the VE curve, fraction of redline

    # combustion / loss tuning ------------------------------------------------
    heat_release_k: float = 3.0      # peak combustion pressure multiplier scale
    # Finite burn (Wiebe): the charge releases heat over a real crank-angle
    # window instead of an instantaneous jump at TDC.  Spark fires BEFORE TDC so
    # peak pressure lands ~15 deg after it — real pressure traces, and spark
    # timing becomes a live, physical parameter.
    spark_advance_deg: float = 22.0  # ignition before combustion TDC (deg)
    burn_duration_deg: float = 55.0  # 10-90% heat release window (deg)
    # DEPRECATED / unused — kept only so old saved configs still load.  This was a
    # boost-blended torque fudge; it is superseded by the physical ECU limiter
    # (torque_limit_nm + power_limit_kw) and is no longer read anywhere.
    torque_scale: float = 1.0
    # Physical ECU TORQUE/POWER LIMITER (0 = none).  A rated engine whose combustion
    # could make more is electronically held to an ENVELOPE: a flat MEAN-torque cap
    # at low rpm (driveline protection — a modern AMG/Aston TT is pinned to ~1000 N*m
    # regardless of what the turbos want) that rolls into a constant RATED-POWER cap
    # up top (torque falls as rpm rises).  Effective mean-crank cap =
    # min(torque_limit_nm, power_limit_kw*1000 / omega).  The limiter clamps the
    # mean-torque TARGET the burn is solved to, so the engine ACTUALLY produces the
    # plateau + rated-power roll-off (and the dyno shows it) — the physical
    # replacement for the old boost-blended torque_scale, reproducing BOTH the peak
    # torque and the peak power on the spec sheet.
    torque_limit_nm: float = 0.0
    power_limit_kw: float = 0.0
    friction_static: float = 5.0     # N*m constant drag
    friction_linear: float = 0.012   # N*m per (rad/s)
    friction_quad: float = 9.0e-5    # N*m per (rad/s)^2 (windage/pumping at revs)
    engine_brake_k: float = 0.16     # closed-throttle vacuum braking, N*m per (rad/s above idle)
    starter_torque: float = 90.0     # N*m the starter motor can apply
    starter_speed_rpm: float = 280.0 # starter spins up to about this rpm
    exhaust_tone: float = 0.0        # Hz pop pitch; 0 = derive from cylinder size

    # drivetrain / vehicle (so each preset carries its real gearbox) ----------
    gear_ratios: list = field(default_factory=lambda: [3.45, 2.10, 1.42, 1.03, 0.82])
    final_drive: float = 3.90
    vehicle_mass: float = 1250.0     # kg
    wheel_radius: float = 0.31       # m
    clutch_capacity: float = 340.0   # N*m the clutch can transmit
    tire_mu: float = 1.05            # driven-tyre friction coefficient (traction cap)
    drag_cda: float = 0.0            # aero drag area Cd*A, m^2 (0 = the fleet's road car, 0.31 x 2.2)
    # transmission type sets the *shift feel*:
    #   "dct"    dual-clutch  -> fast, seamless, rev-matched (no kick)
    #   "single" single-clutch automated manual (Aventador ISR, F1 'box) ->
    #            one clutch must open & slam shut, hard torque interruption + KICK
    #   "at"     torque-converter automatic -> soft, slushy, overlapping, no kick
    #   "manual" H-pattern (drives like single-clutch in auto mode)
    gearbox_type: str = "dct"

    # exhaust acoustics -> physically-tuned pipe resonance (audio) -------------
    # The exhaust note's pitch is set by the pipe length and the HOT-gas speed
    # of sound, not by ear.  See audio.ExhaustWaveguide.
    exhaust_primary_m: float = 0.50  # header primary runner length (m) -> high resonance
    exhaust_total_m: float = 1.6     # full system length (m) -> low resonance
    exhaust_radius_m: float = 0.022  # pipe inner radius (open-end correction/loss)
    exhaust_channels: int = 1        # 1 = merged; 2 = separate banks (cross-plane V8)
    hot_v: bool = False              # "hot vee": exhaust + turbos INSIDE the V valley
                                     #   -> short, equal-length, centrally-merged
                                     #   pulses straight into the turbo -> a deeper,
                                     #   more uniform, turbo-muffled note (AMG/BMW
                                     #   M-TT, Ferrari F154 ...).  audio: merge banks,
                                     #   damp the header rasp / standing-wave whine.
    exhaust_openness: float = 0.85   # 0 packed muffler .. 1 open header (sets g & loop fc)
    muffler_volume_m3: float = 0.003 # Helmholtz chamber volume (m^3)
    muffler_neck_area_m2: float = 0.0020
    muffler_neck_len_m: float = 0.08
    # muffler construction: "reflective" = chambered/baffled (comb notches, drone),
    # "absorptive" = straight-through packed (broadband HF soak, smooth, less comb)
    muffler_type: str = "reflective"
    # tail-pipe TIP mouth size relative to the pipe: >1 big bore (brighter, more
    # open), <1 small bore (darker + a whistle, more restrictive)
    tip_scale: float = 1.0
    flex_pipe: bool = False           # corrugated flex section -> a buzzy mid resonance
    # MEGAPHONE / exit-horn flare (0 = straight pipe .. 1 = full race megaphone cone).
    # A diverging cone impedance-matches the pipe to open air: it radiates a
    # POWERFUL mid 'bark' around its horn cutoff and projects the upper-mid,
    # while reflecting less low end.  The open, upswept, large-bore exits of an
    # F1 / MotoGP / classic racer act like one — this is what makes them sound
    # high AND massive (澎湃有力), not a thin whistle.
    megaphone: float = 0.0
    # WASTEGATE plumbing (turbo only): "internal" recirculates quietly (just the
    # turbine-bypass rasp); "external" dumps to atmosphere through a screamer pipe
    # -> a hard metallic chatter/screech when the gate cracks open at full boost.
    wastegate: str = "internal"

    # forced induction -------------------------------------------------------
    # "na" naturally aspirated | "roots" positive-displacement supercharger
    # (Hellcat whine) | "centrifugal" supercharger | "turbo" turbocharger
    induction: str = "na"
    induction_subtype: str = ""      # turbo plumbing flavour (display + audio):
                                     #   ""            single turbo
                                     #   "twin_scroll" divided-housing single turbo ->
                                     #                 tighter, cleaner whistle, less lag
                                     #   "sequential"  small turbo spools first, big one
                                     #                 hands over up top -> a mid surge
                                     #   "twincharge"  supercharger + turbo compound ->
                                     #                 blower whine low, turbo whistle top
    boost_bar: float = 0.0           # peak boost above atmospheric (bar)
    # intercooler effectiveness (0 none .. ~0.9 great): fraction of the compressor's
    # heat-of-compression pulled back out before the charge enters the cylinder.  A
    # HOT charge is less dense -> less mass -> less power than its pressure implies
    # (the hot-vs-cold air effect).  0.7 = a typical intercooled road setup.
    intercooler_eff: float = 0.7
    # Cabin noise reduction (dB) for the COCKPIT listener perspective: the
    # measured whole-body isolation between the engine/exhaust field outside and
    # the driver's ear.  0 = auto (13 dB thin-shelled sports car; 6 dB if the
    # shell is stripped/open race).  Set ~20+ for a sealed luxury saloon.
    cabin_nr_db: float = 0.0
    # SOUND CHANNEL (Lexus LFA, Yamaha): the intake surge tank is built as a
    # soundboard (a ribbed resin shell) and ducted INTO the cabin -- Lexus: a
    # main channel from the tank to below the dashboard, two more to the upper
    # cowl and to a reflector low at the front.  Its band, as Lexus gives it:
    # the tank emits ~300 Hz up to 4000 rpm, 400-500 Hz at 6000, 600 Hz near
    # 9000.  0 = none (the cabin hears the intake through the firewall only).
    sound_channel_lo_hz: float = 0.0
    sound_channel_hi_hz: float = 0.0
    sound_channel_ducts: int = 3     # outlets (the LFA: dash, cowl, footwell)
    sound_channel_d_mm: float = 50.0 # each duct's bore (not published: a
                                     #   dash-vent-sized duct)
    sound_channel_len_m: float = 1.0 # tank -> outlet, through the bulkhead
    sound_channel_ear_m: float = 0.6 # outlet -> the driver's ear
    # VALVED SILENCER (the LFA's titanium box, Sango): shut below this rpm (the
    # multi-chamber path), open above it (the bypass).  0 = the fleet's generic
    # flap that eases open with rpm and pedal.
    muffler_valve_rpm: float = 0.0
    # TWO-PORT INTAKE (the LFA): one inlet port at low / medium speed, both
    # above this rpm -- the mouth's area doubles.  0 = one fixed mouth.
    intake_port2_rpm: float = 0.0
    blower_ratio: float = 0.0        # whine pitch per engine-rev (SC types)
    turbo_lag: float = 0.6           # spool time constant (s) -- only the legacy
                                     #   boost lag reads it; the turbo MACHINE's lag
                                     #   is its rotor inertia (turbo.py)
    turbo_spool_frac: float = 0.12   # rpm frac where boost starts (F40: high = laggy)
    turbo_spool_width: float = 0.5   # rpm frac over which boost ramps to full; the
                                     #   machine's turbine is sized so full boost
                                     #   arrives at (frac + width) x redline
                                     #   (turbo_full_rpm overrides)
    anti_lag: bool = False           # bangs/crackle + whoosh on overrun
    bov_flutter: bool = False        # lift-off = compressor surge 'stututu' (no/closed
                                     #   dump valve) instead of a clean 'pshhh' BOV
    electric_turbo: bool = False     # e-turbo / e-compressor: near-instant spool, no lag
    # the turbocharger AS A MACHINE (engine_sim/turbo.py) -------------------------
    turbo_layout: str = ""           # "single" | "twin" (parallel, one per bank)
                                     #   | "quad" | "sequential" ("" -> from
                                     #   induction_subtype: "twin"/"sequential")
    turbo_full_rpm: float = 0.0      # WOT full boost arrives here (the turbine is
                                     #   sized for it); 0 -> the spool_frac/width
    seq_rpm_on: float = 0.0          # sequential: the secondary's pre-spool starts
    seq_rpm_full: float = 0.0        #   ...and it joins (0 -> 50 % / 57 % redline)
    bov: str = ""                    # blow-off valve: "recirc" | "atmo" | "none"
                                     #   ("" -> "none" if bov_flutter, else recirc)
    turbo_ball_bearing: bool = False # ball-bearing cartridge: half the friction
    turbo_size: float = 1.0          # scale on the stock turbo: <1 smaller (quick,
                                     #   chokes up top), >1 bigger (lag, top end)
    turbo_d2_mm: float = 0.0         # a NAMED turbo: its compressor's published
                                     #   exducer (mm) IS the wheel (turbo_size
                                     #   ignored); the hot side is still solved
                                     #   for turbo_full_rpm
    charge_air_l: float = 0.0        # the charge pipes + intercooler (litres):
                                     #   the surge's plenum; 0 -> 2 x displacement
    prechamber_ignition: bool = False  # turbulent JET ignition (F1 since 2014):
                                     #   the pre-chamber's jets burn the end gas
                                     #   before it can auto-ignite -- no knock-
                                     #   limited retard at high CR and boost
    pod_pipe_m: float = 0.0          # a pod filter's pipe, throttle / compressor
                                     #   to the cone (m); 0 -> 0.25 m
    intake_filter: str = "airbox"    # the inlet the engine (or its compressor)
                                     #   breathes through: "airbox" (OEM box +
                                     #   duct: a Helmholtz low-pass, quiet) |
                                     #   "pod" (a cone filter on a short pipe:
                                     #   the honk, and a ringing surge)

    # hybrid electric drive ----------------------------------------------------
    # An electric motor that adds torque (instant, low-end-strong) on top of the
    # combustion engine, with constant torque below hybrid_base_rpm and constant
    # power above it.  Set hybrid_kw > 0 to make the car a hybrid (e.g. 918).
    hybrid_kw: float = 0.0           # MGU-K / e-motor peak DEPLOY power (kW)
    hybrid_base_rpm: float = 2200.0  # rpm below which the motor gives constant torque
    mgu_whine: float = 0.0           # F1-style power unit: prominent MGU-H (turbo)
                                     #   + MGU-K electric whine.  0 = ordinary hybrid
    # ERS / hybrid energy store (white-box) --------------------------------------
    regen_kw: float = 0.0            # MGU-K peak HARVEST power (regen braking); 0 -> = hybrid_kw
    mgu_h: bool = False              # MGU-H on the turbo shaft: recovers exhaust energy
                                     #   (charges the store) AND spins the compressor
                                     #   electrically -> lag-free instant boost (F1 PU)
    ers_capacity_mj: float = 0.0     # usable battery energy (MJ); 0 -> auto (F1 ~4, road big)
    upshift_rpm: float = 0.0         # auto upshift point (0 = 0.93*redline); F1 cars
                                     #   short-shift well below the redline

    # head / valvetrain / engine type ----------------------------------------
    # Unequal-length exhaust headers delay one bank's pulses, creating the
    # classic Subaru boxer rumble (even firing, uneven *sound*).
    header_unequal_deg: float = 0.0  # extra crank-deg delay on one bank
    header_unequal_m: float = 0.0    # the REAL extra runner length (m) of the
                                     # long bank (unequal-length headers): a
                                     # time delay L/c for the physical voice
    exhaust_grouping: str = "bank"   # which cylinders share a collector:
                                     # "bank" -- each bank its own; "firing" --
                                     # a cross-bank manifold (BMW S63 hot-V):
                                     # alternate firings share one, so each
                                     # sees evenly spaced pulses
    open_cockpit: bool = False       # single-seater: the cockpit view is an
                                     # onboard camera in open air
    engine_layout: str = "front"     # "front" | "mid" | "rear": where the
                                     # engine (and its intake) sits -- places
                                     # each radiator on the car for the fly-by
    phys_voice: bool = False         # open on the PHYSICAL voice (solver pulse,
                                     # no synthesizer layers); F11 flips it
    header_unequal_phys_deg: float = -1.0  # measured value for the physical
                                           # voice (-1 = same as above)
    # Exhaust merge topology — which cylinders share a (secondary) collector:
    #   "auto" -> 4-1 for equal-length race headers, 4-2-1 otherwise
    #   "4-1"  -> every runner on a bank merges at one collector (raw, top-end)
    #   "4-2-1"/"tri-y" -> runners pair up first (paired cylinders share a pipe),
    #                      then merge -> a secondary resonance, smoother mid-range
    #   "log"  -> a shared cast log manifold (cylinders strongly coupled, muffled)
    header_type: str = "auto"
    # Runner-length equality, GRADUATED: 0.0 = very uneven (cast log) .. 1.0 =
    # perfectly equal (e.g. a tuned 6-into-1 equal-length header).  -1 = auto
    # (binary classify from redline / straight-cut).  A "61 等长 / partial-equal"
    # header is a middle value (~0.7-0.9), not just the equal/unequal extremes.
    header_equality: float = -1.0
    valvetrain: str = "dohc"         # dohc | sohc | ohv -> breathing + tick
    valves_per_cyl: int = 4          # 4 = breathes high, 2 = low-end / muted
    variable_valve: str = ""         # "VTEC"/"VANOS"/"VVT-i"/... "" = none (display only)
    # --- extra detail models (audio); all default NEUTRAL (no change) -----------
    # Fuel injection: "port" (MPI, soft), "direct" (GDI injector tick/clatter),
    # "dual" (port+direct), "piezo" (sharp high-pressure click), "carb" (none),
    # "mech" (old mechanical race injection, none), "diesel" (common-rail clatter).
    injection: str = "port"
    # Individual throttle bodies / velocity stacks (ITB): one throttle + trumpet
    # PER cylinder instead of a single plenum.  Each intake stroke sucks a sharp
    # tuned pulse straight past the driver's ear -> the raw, hard INDUCTION HOWL
    # of an RB26, an S2000 F20C, a DTM/F1 engine or a classic Weber-carb V12,
    # completely unlike the smooth muffled roar of a single-plenum intake.  This
    # is a big part of why two otherwise-similar engines (RB26 vs 2JZ) sound
    # nothing alike.  Audio-only.
    individual_throttle: bool = False
    # Per-cylinder throttle / trumpet bore (mm) of a RACE ITB tract that is open
    # to a ram airbox (F1).  0 = the fleet's lumped road intake (filter, snorkel,
    # one plate), whose WOT loss map_model.K_BALANCE carries.  Set, the tract's
    # open area n * pi/4 * d^2 replaces it (map_model.wot_area_for).
    throttle_bore_mm: float = 0.0
    # MEASURED tonal signature: {engine order: dB re the loudest}, read off a
    # real recording of this very engine.  Where set, the engine's tonal layer
    # (its trumpets' howl) carries these lines instead of a generic harmonic
    # set -- for the lines no pulse model here derives (the F2004's 1.5th and
    # 4.5th, the 'chord' round its 2.5th).  None: modelled.
    order_profile: Optional[dict] = None
    # MEASURED fixed resonance at the intake mouth, (Hz, dB, Q), read off a
    # real recording of this engine: the peak its lines pass through at every
    # rpm (the F2007's 1.6 kHz -- its 5.5th order at 18k, its 6th at 16k).
    # None: none.
    mouth_formant: Optional[tuple] = None
    # The trumpets' flow noise re their howl (audio._ITB_FLOW, set on the
    # F2004's onboard floor) where a real recording of this engine sets its
    # own floor.  None: _ITB_FLOW.
    itb_flow: Optional[float] = None
    # The airbox mouth hears each trumpet from its own place along the V (a
    # bank is ~3 bore pitches long, ~0.3 m, ~0.9 ms of path): the measured
    # lines then arrive in the phases those paths give them, not all at one
    # instant of the cycle (a sum of sines started together buzzes once per
    # cycle -- the 'small motor', Leo 2026-09-29).  False: all in phase.
    trumpet_paths: bool = False
    # The trumpets' flow noise over its own broad band, (lo, hi) Hz, where a
    # recording of this engine measured it: turbulent flow noise is pink --
    # equal energy per octave -- from the airbox's low roar to the edges' hiss
    # (the F2007 onboard's floor runs flat per third-octave 60 Hz - 5 kHz,
    # and follows the engine: -25 dB at every cut).  None: the white
    # 300-5000 Hz band the F2004 was voiced with.  An optional third number
    # lifts the top by that many dB above ~5 kHz (a first-order shelf): the
    # trumpets' lips add their edge noise there, over the airbox's roar.
    itb_flow_band: Optional[tuple] = None
    # Compression-ignition engine.  None = the old rule (CR >= 14.5); an Otto
    # engine above it (the 2014+ F1 PUs run the FIA's 18:1 cap on jet ignition)
    # says False.
    diesel: Optional[bool] = None
    balance_shaft: bool = False      # cancels the secondary shake of an I4 / 90deg-V6
    # Valve LIFT mechanism: "fixed", "two-stage" (VTEC/AVS-style switch -> a step),
    # "continuous" (Valvetronic/MultiAir -> throttleless, extra-smooth).  Derived
    # from variable_valve in _annotate.
    valve_lift: str = "fixed"
    vtec_rpm: float = 0.0            # two-stage cam crossover rpm (0 -> auto 0.62*redline):
                                     #   the VE/torque STEP and the audio brightness jump
    # --- valve gear and headers as they really are: read by V2 ONLY ----------
    # (the classic voice keeps reading the labels above, right or wrong, and
    # stays bit-identical).  Numbers and sources: presets._VALVE_GEAR and
    # presets._HEADERS; the rules for what is not given: v2/base/src/cfg.rs
    # and v2/gas/src/cams.rs.
    cam_switch: str = ""             # which valves change lobes: "in" | "ex" |
                                     #   "both" | "none"; "" = go by valve_lift
    cam_switch_rpm: float = 0.0      # speed of the change (0 = rule).  With only
    cam_switch_load: float = 0.0     #   a load (plenum pressure re ambient) given,
                                     #   the small lobe is an economy lobe
    cam_in_phase_deg: float = -1.0   # range of the cam phasers in CRANK degrees
    cam_ex_phase_deg: float = -1.0   #   (0 = none, -1 = not known)
    cam_in_lift_mm: float = 0.0      # working (or only) lobes: peak valve lift,
    cam_ex_lift_mm: float = 0.0      #   0 = by cam_profile
    cam_in_dur_deg: float = 0.0      # duration at 1 mm of valve lift, crank deg
    cam_ex_dur_deg: float = 0.0
    cam_in_centre_deg: float = 0.0   # lobe centre from gas-exchange TDC, with a
    cam_ex_centre_deg: float = 0.0   #   phaser at half travel
    cam_in_low_lift_mm: float = 0.0  # the low-speed (or economy) lobes
    cam_ex_low_lift_mm: float = 0.0
    cam_in_low_dur_deg: float = 0.0
    cam_ex_low_dur_deg: float = 0.0
    header_layout: str = ""          # "4-1" | "4-2-1" | "log" | "integrated";
                                     #   "" = go by header_type
    header_equal: float = -1.0       # 0..1 like header_equality, -1 = go by it
    # What is in the silencers (presets._SILENCERS; v2/gas/src/sizes.rs).  One
    # word is the main silencer, two are front + main: "packed" (perforated tube
    # in wool) | "chambered" (plates and tubes) | "none"; "" = by muffler_type
    silencer_layout: str = ""
    bank_joint: str = ""             # "y" = both banks run into ONE pipe that
                                     #   feeds the tips of both sides; "" = by
                                     #   exhaust_channels
    # The real car's figure where the field of that name, which the classic
    # reads, is missing or says something else (presets._AS_BUILT); 0 = same.
    real_power_kw: float = 0.0       # what it really makes (power_limit_kw)
    real_ball_bearing: bool = False  # turbo_ball_bearing
    real_no_balance: bool = False    # it has none, whatever balance_shaft says
    real_balance: bool = False       # it has one (or a weight on a timing gear)
    real_flap: bool = False          # a flap past the silencer that the rule does not
    real_no_flap: bool = False       #   know of; or none where the rule thinks there is
    real_no_cat: bool = False        # a car for the road from before catalysts
    real_plenum: bool = False        # a plenum behind its plate, whatever
                                     #   individual_throttle says
    real_sound_channel_lo_hz: float = 0.0
    real_sound_channel_hi_hz: float = 0.0
    real_muffler_valve_rpm: float = 0.0
    real_intake_port2_rpm: float = 0.0
    # More of the real car that only V2 reads; 0 / "" = not known, go by the rule.
    header_spread_mm: float = 0.0    # "equal" primaries differ by up to this
    bank_offset_m: float = 0.0       # one bank's way to where both meet, longer by
    manifold_offset_m: float = -1.0  # six in a row: the front three's way to where
                                     #   they meet the rear three, longer by; -1 = rule
    whine_lines: str = ""            # gears or chains that sing at a fixed
                                     #   order of crank speed: "19.5 22:-8" = order
                                     #   and dB re the loudest
    gearbox_place: str = ""          # "ahead" = between the seats of a mid-engine
                                     #   car, in front of the engine
    heard_like: str = ""             # recordings this car is balanced by
                                     #   (v2/voice/src/tone.rs)
    integrated_manifold: bool = False  # exhaust manifold cast into the head (modern
    #                                    turbos): short, hot, tighter & more muffled
    # Cam profile: "mild" (smooth idle), "stock", "hot" (lopey idle + rasp),
    # "race" (very lumpy idle, big overlap, strong top-end).
    cam_profile: str = "stock"
    rotation: str = "CW"             # crank rotation viewed from front: CW | CCW (display)
    crank_plane: str = ""            # crankpin phase (display): "flat" (single-plane,
                                     #   pins at 0/180 -> the high flat-plane scream)
                                     #   | "cross" (two-plane, pins at 0/90/180/270 ->
                                     #   the burbling cross-plane rumble) | "" none
    is_rotary: bool = False          # Wankel rotary (no pistons; bright 'brap')
    is_w: bool = False               # W engine (two narrow-vee banks) -> draw 4 rows
    is_radial: bool = False          # aircraft radial -> draw cylinders in a star
    has_gpf: bool = False            # came with a gasoline particulate filter
    has_cat: bool = True             # came with a catalytic converter
    straight_cut: bool = False       # straight-cut (dog-box) gearbox -> whine on by default
    wall_material: str = "steel"     # exhaust pipe material: titanium / steel /
                                     #   aluminium / iron -> wall-resonance pitch
    wall_thickness_mm: float = 0.0   # its gauge (mm); 0 = the material's usual
                                     #   (audio._GAUGE_MM: steel 1.6, Ti 1.0 ...)
    # STRUCTURE-BORNE radiation: the combustion is sealed in the block+head, so
    # what the listener hears is radiated THROUGH the casting — CONTAINED by its
    # mass (mass-law low-pass) and rung at its structural resonances (~sqrt(E/rho),
    # a bigger casting rings lower).  This is what stops the note sounding like
    # combustion in the open air.  aluminium = light, rings bright/longer (modern
    # alloy blocks, the metallic 'clatter'); cast_iron = heavy & damped, dull &
    # contained (muscle/diesel/vintage); cgi/magnesium in between.
    block_material: str = "aluminium"
    piston_material: str = "aluminium"  # forged/aluminium slap edge (cold knock)
    cat_cells_cpsi: int = 400        # catalytic cell density (cells/in^2): higher =
                                     #   denser honeycomb = more high-frequency damping
    intake_runner_m: float = 0.30    # intake runner length (m) -> per-cylinder
                                     #   breathing (+/-3%) variation in the voicing model
    backpressure_coupling: float = 0.5  # 0..1: how strongly each exhaust pulse loads the
                                     #   next cylinder to fire (cyl-to-cyl strong/weak beat)
    gear_grain: float = 0.0          # gear-driven valvetrain/timing-gear whir: a fine,
                                     #   dense 'grind-like' grain (Ferrari V12 etc.), 0=off

    def __post_init__(self) -> None:
        # Physically derive the exhaust 'pop' resonance pitch from the MEAN
        # CYLINDER SIZE instead of hand-tuning it: a small cylinder empties a
        # short, sharp pulse (high pitch); a big lazy cylinder a long, low one.
        # The per-car *character* still comes from the (physical) pipe geometry —
        # length / radius / openness / muffler — so same-engine cars (Diablo vs
        # Murcielago) still differ through their exhaust SYSTEMS, not a fudge.
        # Set exhaust_tone explicitly (> 0) only to force a value.
        if self.exhaust_tone <= 0.0:
            cyl_litres = (self.total_displacement * 1000.0) / max(self.num_cylinders, 1)
            tone = 36.0 / max(cyl_litres, 0.12) ** 0.92
            if self.is_rotary:
                tone *= 1.7              # no valves, peripheral ports -> bright brap
            self.exhaust_tone = float(min(max(tone, 44.0), 185.0))

    @property
    def total_displacement(self) -> float:
        return sum(c.displacement for c in self.cylinders)

    def is_diesel(self) -> bool:
        if self.diesel is not None:
            return bool(self.diesel)
        return self.cylinders[0].compression_ratio >= 14.5

    @property
    def firing_order(self) -> list:
        """Cylinder numbers (1-based) in the order they fire — derived from the
        cycle offsets, so it always matches the physics."""
        order = sorted(range(self.num_cylinders),
                       key=lambda i: self.cylinders[i].cycle_offset_deg)
        return [i + 1 for i in order]

    @property
    def num_cylinders(self) -> int:
        return len(self.cylinders)
