"""The v2 voice in the desktop studio: the simulator's operating point goes
into the compiled core (core/, Rust), and what comes back is the sound.

    simulator  --(rpm, manifold pressure, charge, mixture, exhaust gas,
                  fuel cut)-->  core: cylinders -> exhaust network -> open end

Nothing of the old sound chain (audio.py) runs while this voice is on: no
drawn pulse, no reverb, no AGC.  What the phone will play is this same
library given the same record (docs/REDESIGN_V2.md s.4, s.6).

What speaks: the exhaust, the intake mouth (where a car has an intake
written), the block's combustion noise, and all of it once more off the
ground.  NOT yet: mechanical noise, a turbo whistle, the cabin.

Where it is heard from: by default the classic voice's chase camera, 6 m
behind the car with the camera 1.2 m up, half a metre off the centre line
(core_exhaust.CHASE).  Every source is placed on the car and measured from
there: each open end (core_exhaust.outlet), and the block -- by the
preset's engine layout (core_exhaust.block_where), 1 / distance, its own
delay on the time base of the open ends, its own image in the road.  A
single-seater can be heard from its onboard camera instead
(``CoreVoice(..., listener="onboard")``; tools/v2_gate.py --listener).

A car module (engine_sim/v2cars) may also define, beyond exhaust / intake /
burn:

    cylinders(eng) -> dict       how its cylinders differ, any of
        spread          standard deviation of their charge (default 0.03)
        charge_trim     [multiplier of each cylinder's charge], 0.85-1.15
        burn_shift_deg  [degrees each one's burn runs late], -5..5
        block_weights   [each one's path to the block's surfaces], 0.25-4
        follow_flow     0-1, how far each one's share of the charge follows
                        what it drew through its own runner
    operating(sim, op) -> op     the operating point (a dict of
        corelib.control() arguments) after the defaults: may set
        ``spread`` (now), ``length_scale`` (variable runners) and the free
        orifice channels 3-5 of ``orifice`` (its own valves; a shut one x
        core_exhaust.SHUT, built with Network.butterfly); any other
        corelib.control() argument passes straight through, e.g.
        ``intake_phase_deg`` / ``exhaust_phase_deg`` (cam phasing, as the
        R8 uses at part load)
    block(eng) -> dict           where its block's radiating centre is on
        the car: ``y`` m ahead of the rear, ``z`` m above the road, ``x`` m
        left of the centre line (default 0).  Without it: by layout
    listener(eng) -> Listener    the car's own default listener (without
        it: core_exhaust.CHASE)
    onboard(eng) -> Listener     its onboard camera, when one is asked for
        (without it, for a single-seater: core_exhaust.ONBOARD)

and its networks may give each open end ``height`` / ``angle_deg`` (from
core_exhaust.outlet, which measures from the listener being built for),
each pipe a length ``channel``, the network ``jet``.  The networks' ear
height is the listener's (set here).
"""
from __future__ import annotations

import os

import numpy as np

from . import core_exhaust, core_spec, corelib

P_ATM = corelib.P_ATM
RHO_REF = 1.184           # kg/m^3: what the breathing tables count a full charge in
_TURBO = ("turbo", "twin_scroll", "twincharge", "eturbo", "sequential")

# PLAYBACK DYNAMICS -- a playback choice matched to the classic voice, NOT
# physics.  The core meters the real sound pressure at the listener (its
# level meter and its limiter stay physical); what is played is
#     reference x (level / reference)^PLAYBACK_DYNAMICS
# (the core's loudness curve, Control.dynamics), never lifting a sound read
# below PLAYBACK_FLOOR of the reference any further.  Outside a car idle is
# 30-50 dB under full load; the classic voice holds its level nearly
# constant (its AGC).  On the drive of tools/v2_render.py, ear-weighted
# (levels of D:/EngineSim/_claude_scratch/v2p2/levels.py, 2026-11-16), the
# classic's full load stands 5.4-9.5 dB over its idle and 3.6-5.7 dB over
# light throttle (six cars: 6 aven 7 lfax audiv8 4); v2 played the real
# range (dynamics 1) at 29-53 and 11-36 dB, and at 0.5 still 20-25 dB under
# full at light throttle -- weak and empty beside the classic.  A least-
# squares match of the twelve spans gives 0.17: light throttle then plays
# 2.1-7.1 dB under full (the classic 3.6-5.7; mean 4.5 against 4.5).  Idle
# stays further down (6.8 dB for the F2004, 20-27 dB for the others in the
# drive's idle window, 1.5-2.9 s): the core's peak limiter still holds the
# starting flare's peak for its second of hold, and that limiter stays
# physical.  The floor goes down with the dynamics: at -30 dB (the core's
# default) no idle 45-53 dB under full could be lifted by more than
# 25 dB.  Order is kept: a quieter sound always plays quieter.
PLAYBACK_DYNAMICS = 0.17
PLAYBACK_FLOOR = 0.001    # -60 dB of the reference: under every idle of the six cars


def available():
    """Is the core built?"""
    return os.path.exists(corelib.library_path())


def operating_point(sim, net=None, intake=None):
    """The simulator's state as the core's record: a dict of
    corelib.control() arguments.

    Taken from the tables the torque comes from, so sound and torque carry
    the same charge: manifold pressure and volumetric efficiency (-> the air
    trapped per cylinder), the mixture, the exhaust gas temperature, the
    turbine's back-pressure (-> how far its vanes are shut), the cut mask.

    The burn itself (where its middle falls, how long it lasts, how much it
    varies from cycle to cycle) is not in the simulator; it follows the
    textbook trends with load and speed -- see `burn()`.

    On the overrun the ECU cuts the fuel (`overrun_cut`, DFCO): every
    cylinder pumps air, as a real coasting engine does, though the
    simulator itself keeps firing.
    """
    eng = sim.engine
    rpm = max(float(sim.rpm), 0.0)
    p_man = float(sim._manifold_pressure())
    mapf = p_man / P_ATM
    ve = float(sim._volumetric_efficiency(mapf))
    cyl = eng.cylinders[0]
    swept = cyl.piston_area * cyl.stroke
    charge = max(ve, 0.05) * mapf * RHO_REF * swept
    afr = float(sim.afr(min(mapf, 1.0)))
    load = float(sim._charge_rel(mapf))
    from . import v2cars
    m = v2cars.module(getattr(sim, "v2_key", None))
    ca50, burn_deg, ccv = (m.burn if (m is not None and hasattr(m, "burn")) else burn)(eng, rpm, load)
    t_ex = float(sim.exhaust_gas_temp())

    n = len(eng.cylinders)
    cut = 0
    if (not sim.ignition_on) or getattr(sim, "_shift_cut", False) or overrun_cut(sim, rpm):
        cut = (1 << n) - 1
    elif getattr(sim, "_fuel_cut", False):
        for i, c in enumerate(sim._cut_mask):
            if c:
                cut |= 1 << i

    orifice = [1.0] * corelib.ORIFICE_CHANNELS
    if net is not None and net.turbine_k > 0.0 and rpm > 50.0:
        # the turbine's vanes (or its gate) sit where the turbo machine says
        # the turbine inlet pressure is: its orifice takes that drop at the
        # flow of this moment
        back = float(sim.exhaust_back_pressure(rpm, mapf))          # atm
        lines = max(sum(1 for nd in net.nodes
                        if nd.kind == core_exhaust.ORIFICE
                        and nd.index == core_exhaust.CH_TURBINE), 1)
        q = n * charge * (1.0 + 1.0 / afr) * rpm / 120.0 / lines
        dp = max(back - 1.0, 0.0) * P_ATM * 0.85     # the rest is cat and pipe
        want = dp / max(q * q, 1.0e-9) / net.turbine_k
        orifice[core_exhaust.CH_TURBINE] = min(max(want, 0.3), 30.0)
    if intake is not None and intake.throttle_k > 0.0 and rpm > 50.0:
        # the throttle plate stands where it holds the manifold at the
        # pressure the simulator has: that drop at the air flow of this moment
        q_air = n * charge * rpm / 120.0
        want = max(P_ATM - p_man, 0.0) / max(q_air * q_air, 1.0e-9) / intake.throttle_k
        orifice[core_exhaust.CH_THROTTLE] = min(max(want, 1.0), 1.0e6)
    if net is not None and net.flap_rpm > 0.0:
        # a shut bypass valve: its channel x SHUT, which makes a butterfly
        # built with Network.butterfly its leak (SHUT_TL_DB down)
        is_open = rpm >= net.flap_rpm or load >= net.flap_load
        orifice[core_exhaust.CH_FLAP] = 1.0 if is_open else core_exhaust.SHUT
    op = dict(rpm=rpm, p_intake=p_man, t_intake=315.0, p_exhaust=P_ATM,
              t_exhaust=min(max(t_ex, 400.0), 1400.0), charge=charge,
              lam=afr / 14.7, ca50_deg=ca50, burn_deg=burn_deg,
              fuel_cut=cut, orifice=orifice, ccv=ccv)
    if m is not None and hasattr(m, "operating"):
        op = m.operating(sim, op)
    return op


# Overrun fuel cut-off (deceleration fuel cut-off), as an engine management
# system applies it: with the throttle shut and the engine turning faster
# than a threshold, no fuel is injected; injection resumes when the speed
# falls below a resume speed.  Robert Bosch GmbH, US 4,572,126 A
# ("Apparatus for controlling the overrun mode of operation of an internal
# combustion engine": overrun is detected from 'throttle valve closed' and
# the engine speed; cut-off above a resume-speed characteristic, resumption
# below it) and US 4,644,922 A (the thresholds a function of engine
# temperature).  Neither publishes the speeds.  The threshold here is the
# simulator's own coasting rule (Simulator.step, `_dfco`: effective
# throttle below 0.04 and above twice the idle speed), which keeps its own
# combustion for its torque (lift-off decel is the same with or without a
# cut, simulator.py) -- the sound follows what the ECU does.  Not modelled:
# the temperature condition and the resume speed's hysteresis.
DFCO = True
DFCO_THROTTLE = 0.04
DFCO_IDLE_FACTOR = 2.0


def overrun_cut(sim, rpm):
    """Is the ECU cutting the fuel on the overrun (see DFCO)?"""
    if not DFCO:
        return False
    eff = sim._effective_throttle() if hasattr(sim, "_effective_throttle") else sim.throttle
    return eff < DFCO_THROTTLE and rpm > DFCO_IDLE_FACTOR * float(sim.engine.idle_rpm)


def burn(eng, rpm, load):
    """(50 % point in degrees after TDC, 10-90 % duration in degrees,
    cycle-to-cycle variation) at a speed and a relative load 0..1.

    Trends (Heywood ch. 9): best timing puts the 50 % point 8 degrees after
    TDC; a boosted engine at low speed and full charge is knock-limited and
    burns later; a thin charge burns slower (more residual, less
    turbulence) and scatters more -- 1-2 % at full load, 6-10 % idling.
    """
    turbo = getattr(eng, "induction", "na") in _TURBO
    knock = max(load - 0.7, 0.0) / 0.3 * max(1.0 - rpm / (0.6 * eng.redline_rpm), 0.0)
    ca50 = 8.0 + (10.0 if turbo else 4.0) * knock
    burn_deg = 20.0 + 12.0 * (1.0 - load) + 4.0 * min(rpm / eng.redline_rpm, 1.2)
    ccv = 0.012 + 0.09 * (1.0 - load) ** 2
    return ca50, burn_deg, ccv


def apply_cylinders(spec, d):
    """A car module's ``cylinders(eng)`` dict onto a CoreSpec."""
    d = dict(d or {})
    known = {"spread": "cylinder_spread", "charge_trim": "charge_trim",
             "burn_shift_deg": "burn_shift_deg", "block_weights": "block_weights",
             "follow_flow": "follow_flow"}
    for k, v in d.items():
        if k not in known:
            raise KeyError("cylinders(): unknown key %r" % (k,))
        setattr(spec, known[k], list(v) if isinstance(v, (list, tuple)) else float(v))
    return spec


class CoreVoice:
    """One car playing through the core.

    ``listener``: where it is heard from -- None (the car module's own, else
    the chase camera), "chase", "onboard" (a single-seater's roll-hoop
    camera) or a core_exhaust.Listener."""

    def __init__(self, sim, key, rate, listener=None):
        self.sim = sim
        self.key = key
        self.rate = float(rate)
        eng = sim.engine
        self.spec = core_spec.spec_from_engine(eng)
        from . import v2cars
        m = v2cars.module(key)
        if m is not None and hasattr(m, "cylinders"):
            apply_cylinders(self.spec, m.cylinders(eng))
        sim.v2_key = key
        self.listener = core_exhaust.listener_for(m, eng, listener)
        # every source measured from the listener: the open ends as the
        # networks are built, the block where the car carries it
        with core_exhaust.listening(self.listener):
            self.net = core_exhaust.exhaust_for(key, eng)
            self.intake = core_exhaust.intake_for(key, eng)
        for n in (self.net, self.intake):
            if n is not None:
                n.ear_height = self.listener.z
        self.core = corelib.Core(self.spec, self.rate)
        self.core.attach_exhaust(self.net)
        if self.intake is not None:
            self.core.attach_intake(self.intake)
        self.block_at = core_exhaust.block_where(eng, m)
        self.block_distance = self.listener.distance_to(*self.block_at)
        self.core.place_block(self.block_distance, self.block_at[2], self.listener.z)
        # how much of the real dynamic range is played (s.6.6): 1 = idle is
        # 30-50 dB below full load, as outside the car; 0 = constant level.
        # A PLAYBACK CHOICE, not physics (see PLAYBACK_DYNAMICS)
        self.dynamics = PLAYBACK_DYNAMICS
        self.level_floor = PLAYBACK_FLOOR
        self.volume = 1.0
        self.level_ref = self._reference_level()
        self._left = np.zeros(4096, dtype=np.float32)
        self._right = np.zeros(4096, dtype=np.float32)
        # run in at idle (a stopped crank would take for ever to turn six cycles)
        c = self._control()
        c.rpm = max(c.rpm, float(eng.idle_rpm))
        self.core.prime(c, 6.0)

    def _reference_level(self):
        """Pa rms at the listener (ear-weighted, as the core meters it) at
        the rated point -- full charge, 85 % of the redline: the level that
        plays at the reference loudness."""
        eng = self.sim.engine
        rpm = 0.85 * eng.redline_rpm
        boost = max(getattr(eng, "boost_bar", 0.0), 0.0) \
            if getattr(eng, "induction", "na") != "na" else 0.0
        c = corelib.control(rpm, (1.0 + boost) * P_ATM, t_exhaust=1150.0,
                            lam=0.88, ca50_deg=10.0, burn_deg=24.0, ccv=0.015)
        # long enough for the level meter (0.25 s) to settle
        self.core.prime(c, 1.5 * rpm / 120.0)
        return float(max(self.core.level, 1.0e-3))

    def _control(self):
        kw = operating_point(self.sim, self.net, self.intake)
        return corelib.control(level_ref=self.level_ref, dynamics=self.dynamics,
                               volume=self.volume, level_floor=self.level_floor, **kw)

    def block(self, frames):
        """Render ``frames`` samples at the simulator's state now (the audio
        thread calls this; the core releases the GIL while it works)."""
        if frames > len(self._left):
            self._left = np.zeros(frames, dtype=np.float32)
            self._right = np.zeros(frames, dtype=np.float32)
        self.core.control(self._control())
        self.core.render_into(self._left, self._right, frames)
        return self._left[:frames].astype(np.float64)

    def close(self):
        self.core.close()
