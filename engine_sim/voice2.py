"""The door to v2, the engine voice written from scratch (v2/, Rust).

    voice = Voice2(sim, key, sample_rate)   # 0.3-1 s: any thread but the UI's
    out = voice.block(frames)          # (frames, 2) float32, -1 .. 1
    build(synth, sim, key, ...)        # the same in a worker, for the app

It is given two things: the car's cfg, once, and the running simulator's state,
each block (rpm, pedal, gear, speed, clutch, ignition, shift cut, coolant).
Everything heard is computed from those in the compiled library.

The library is looked for in this order:
    $V2_VOICE_DLL                      a file, for trying out a build
    engine_sim/bin/                    where a package would carry it
    v2/target/release/, v2/target-voice/release/     the newest build in the tree
Build it with:  cd v2 && cargo build --release
"""
from __future__ import annotations

import ctypes as C
import json
import math
import os
import sys
import threading

import numpy as np

ABI = 5
VIEWS = {"chase": 0, "cabin": 1, "cockpit": 1, "bay": 2}
LAYERS = ("exhaust", "intake", "metal", "boost")
FADE = 0.25                             # s, from the classic voice and back

_HERE = os.path.dirname(os.path.abspath(__file__))
_lib = None
_why = ""


class Status(C.Structure):
    """V2Status in v2/voice/src/abi.rs."""
    _fields_ = [("rpm", C.c_float), ("boost_bar", C.c_float), ("plenum_bar", C.c_float),
                ("shaft_rpm", C.c_float * 4), ("afterfire", C.c_float), ("throttle", C.c_float),
                ("exhaust_valve", C.c_float), ("gain_db", C.c_float), ("trim_db", C.c_float),
                ("spl_db", C.c_float), ("faults", C.c_float), ("crank_deg", C.c_float),
                ("mouths", C.c_float), ("cam_profile", C.c_float),
                ("intake_advance_deg", C.c_float), ("exhaust_retard_deg", C.c_float),
                ("limiting", C.c_float), ("cranking", C.c_float)]


def _candidates():
    name = {"win32": "v2_voice.dll", "darwin": "libv2_voice.dylib"}.get(sys.platform, "libv2_voice.so")
    own = os.environ.get("V2_VOICE_DLL")
    if own:
        return [own]                    # asked for this one: no silent stand-in
    root = os.path.join(_HERE, "..", "v2")
    built = [os.path.join(root, t, "release", name) for t in ("target", "target-voice")]
    built.sort(key=lambda p: -os.path.getmtime(p) if os.path.exists(p) else 0)
    return [os.path.join(_HERE, "bin", name)] + built


def _load():
    """The library, loaded once; None (and the reason in why()) without it."""
    global _lib, _why
    if _lib is not None:
        return _lib
    tried = []
    for p in _candidates():
        p = os.path.abspath(p)
        if not os.path.exists(p):
            tried.append(p + ": not there")
            continue
        try:
            lib = C.CDLL(p)
            lib.v2_abi.restype = C.c_int
            if lib.v2_abi() != ABI:
                tried.append("%s: speaks ABI %d, %d wanted -- rebuild it" % (p, lib.v2_abi(), ABI))
                continue
        except (OSError, AttributeError) as exc:
            tried.append("%s: %s" % (p, exc))
            continue
        f, i, h = C.c_float, C.c_int, C.c_void_p
        for name, res, args in (
                ("v2_version", C.c_char_p, []),
                ("v2_last_error", C.c_char_p, []),
                ("v2_create", h, [C.c_char_p, f]),
                ("v2_destroy", None, [h]),
                ("v2_set_drive", None, [h, f, f, i, f, f, i, i, f]),
                ("v2_set_view", None, [h, i]),
                ("v2_set_place", None, [h, i]),
                ("v2_scope", i, [h, h, i]),
                ("v2_set_layer_gain", None, [h, i, f]),
                ("v2_set_tone", None, [h, f]),
                ("v2_set_volume", None, [h, f]),
                ("v2_set_open", None, [h, i]),
                ("v2_reset", None, [h]),
                ("v2_render", i, [h, h, i]),
                ("v2_render_stems", i, [h, h, i]),
                ("v2_status", i, [h, C.POINTER(Status)])):
            fn = getattr(lib, name)
            fn.restype, fn.argtypes = res, args
        _lib = lib
        return lib
    _why = "; ".join(tried)
    return None


def available() -> bool:
    return _load() is not None


def why() -> str:
    """Why the library could not be loaded."""
    return _why


def version() -> str:
    lib = _load()
    return lib.v2_version().decode() if lib else ""


class Voice2:
    """One car's voice.  Made on any thread; block() / play() are called by the
    audio thread alone; close() may come from anywhere at any time."""

    def __init__(self, sim, key, sample_rate):
        lib = _load()
        if lib is None:
            raise RuntimeError("v2 library: " + _why)
        from .config import engine_to_dict
        self.sim, self.key, self.sample_rate = sim, key, int(sample_rate)
        self.synth = None               # whose .pov to follow (see block)
        self.pov = "chase"
        self.volume = 1.0
        self.share = 0.0                # 0 = the classic voice alone .. 1 = this one
        self._inside = False            # the classic is being rendered for a fade
        self._lock = threading.Lock()   # only ever contended by close()
        text = json.dumps(engine_to_dict(sim.engine))
        self._lib = lib
        self._h = lib.v2_create(text.encode("utf-8"), float(sample_rate))
        if not self._h:
            raise RuntimeError("v2: " + lib.v2_last_error().decode("utf-8", "replace"))

    # ------------------------------------------------------------- the car
    def _drive(self):
        sim, dt = self.sim, self.sim.drivetrain
        rpm = sim.omega * 60.0 / (2.0 * math.pi)
        # the driver's foot, or the rev-match blip where it asks for more.
        # The simulator's own idle-air trim is NOT passed on: v2's ecu holds
        # its idle air itself.
        pedal = max(sim.throttle, getattr(sim, "_blip", 0.0))
        self._lib.v2_set_drive(self._h, max(rpm, 0.0), pedal, int(dt.gear), max(dt.v, 0.0), dt.clutch,
                               int(bool(sim.ignition_on)), int(bool(getattr(sim, "_shift_cut", False))),
                               float(getattr(sim, "coolant_c", 88.0)))
        pov = getattr(self.synth, "pov", None) or self.pov
        # v2 has no stand beside the track: that view hears the chase camera
        self._lib.v2_set_view(self._h, VIEWS.get(pov, 0))
        self._lib.v2_set_volume(self._h, float(self.volume))

    def block(self, frames):
        """The next `frames` samples, (frames, 2) float32 in -1 .. 1."""
        out = np.zeros((int(frames), 2), np.float32)
        with self._lock:
            if self._h:
                self._drive()
                self._lib.v2_render(self._h, out.ctypes.data, int(frames))
        return out

    # ------------------------------------------------- beside the classic voice
    def wanted(self, on):
        """Is there anything to play from here: switched on, or fading out?"""
        return not self._inside and (on or self.share > 0.0)

    def play(self, synth, frames):
        """One block for Synthesizer._render_block: leaves the stereo pair in
        synth._stereo and returns (mono, True if the classic voice ran too).
        While `synth.v2_on` has just changed, both voices are rendered and
        crossfaded at equal power."""
        on = bool(synth.v2_on)
        self.volume = synth.volume * synth.params["master"] / 0.6
        if self._h:
            # coming back after a rest: the first (still inaudible) block shuts
            # its door, the next opens it, and opening takes the rpm as it is
            # now instead of gliding from where it was left
            self._lib.v2_set_open(self._h, int(self.share > 0.0))
        out = self.block(frames)
        if on and self.share >= 1.0:
            synth._stereo = (out[:, 0], out[:, 1])
            return out.mean(axis=1), False
        self._inside = True
        try:
            mono = synth._render_block(frames)
        finally:
            self._inside = False
        old = synth._stereo
        if old is None or len(old[0]) != frames:      # as Synthesizer._callback pans it
            ang = synth.params["spatial_x"] * (math.pi * 0.5)
            old = (mono * math.cos(ang), mono * math.sin(ang))
        step = 1.0 / (FADE * self.sample_rate)
        ramp = np.clip(self.share + (step if on else -step) * np.arange(1, frames + 1), 0.0, 1.0)
        self.share = float(ramp[-1])
        a, b = np.sin(ramp * (math.pi / 2)), np.cos(ramp * (math.pi / 2))
        synth._stereo = (a * out[:, 0] + b * old[0], a * out[:, 1] + b * old[1])
        return a * out.mean(axis=1) + b * mono, True

    def stems(self, frames):
        """(mix, {part: (frames, 2)}) -- the parts at their level in the mix."""
        out = np.zeros((int(frames), 2 + 2 * len(LAYERS)), np.float32)
        with self._lock:
            if self._h:
                self._lib.v2_set_open(self._h, 1)
                self._drive()
                self._lib.v2_render_stems(self._h, out.ctypes.data, int(frames))
        return out[:, :2], {n: out[:, 2 + 2 * i: 4 + 2 * i] for i, n in enumerate(LAYERS)}

    # ------------------------------------------------------------ controls
    def set_layer(self, name, db):
        """One part louder or softer; 0 = as physics has it, -90 = off."""
        if self._h:
            self._lib.v2_set_layer_gain(self._h, LAYERS.index(name), float(db))

    def reset(self):
        if self._h:
            self._lib.v2_reset(self._h)

    def status(self):
        s = Status()
        if self._h:
            self._lib.v2_status(self._h, C.byref(s))
        return s

    def close(self):
        """Frees the voice; waits for a block that is being rendered."""
        with self._lock:
            h, self._h = self._h, None
            if h:
                self._lib.v2_destroy(h)

    def __del__(self):
        if getattr(self, "_h", None):
            self.close()


_building = threading.Lock()


def build(synth, sim, key, current, done):
    """Makes the voice of `sim`'s car in a worker and hands it to `synth` (its
    .v2); the classic voice plays on meanwhile.

    current()    False once the synth has been replaced (another car, another
                 device): the work is then dropped
    done(exc)    called from the worker when the voice is in place (None) or
                 has failed
    One voice is made at a time, and a request that has gone stale while it
    waited is not made at all: leafing through the cars builds only the last.
    """
    def work():
        with _building:
            if not current() or synth.v2 is not None:
                return
            try:
                voice = Voice2(sim, key, synth.sample_rate)
            except Exception as exc:              # a refused cfg, an old library
                if current():
                    done(exc)
                return
            voice.synth = synth                   # it follows the chosen view
            if current():
                synth.v2 = voice
                done(None)
            else:
                voice.close()
    t = threading.Thread(target=work, name="v2-build", daemon=True)
    t.start()
    return t
