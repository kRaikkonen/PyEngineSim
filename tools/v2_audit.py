"""v2 against v2/REFERENCE.md: one command, pass or miss per target, with the
number.

    python tools/v2_audit.py                         the CHECK cars
    python tools/v2_audit.py aven,a3,gt3             these
    python tools/v2_audit.py aven --all              every target, not only the misses
    python tools/v2_audit.py --real                  the recordings through the same tests
    python tools/v2_audit.py --selftest              the tests on known signals

Needs probe.exe ($V2_PROBE, or the newest one under v2/target*/release) and
runs $V2_JOBS of them at a time (default 6).  Behind every miss: which layers
make the sound in question.  Each car: idle, 35 / 65 / 95 %
of the redline at full load and closed throttle, a cruise, and the
neighbouring speeds 60 and 70 % for the identity test.  A four also gets the
rows "4: ..." at 2000, 3000, 4500 and 6000 rpm (REFERENCE.md section 4a), which
owe nothing to the recordings.

How each number is made is written at the function that makes it.  Limits marked
"rec" were set so that the recordings pass them (see REAL).
"""
import argparse
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from scipy import signal

H = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(H, "tools"))
import v2_measure as M  # noqa: E402

CHECK = "a3 rs3 2 gdb 2jzst gt3 audiv8 8 4 lfax aven veyron 7 sf25 rx7 merlin".split()
LAYERS = ("exhaust", "intake", "metal", "boost")
VIEWS = ("chase", "cabin", "bay")
P0 = 2e-5
SR = 48000


def probe_exe():
    own = os.environ.get("V2_PROBE")
    if own:
        return os.path.abspath(own)
    v2 = os.path.join(H, "v2")
    name = "probe.exe" if os.name == "nt" else "probe"
    there = [os.path.join(v2, d, "release", name) for d in os.listdir(v2) if d.startswith("target")]
    there = [p for p in there if os.path.exists(p)]
    if not there:
        sys.exit("no probe: cd v2 && cargo build --release")
    return max(there, key=os.path.getmtime)


# ------------------------------------------------------------------ one point
class Point:
    """What probe.exe says about one steady operating point."""

    def __init__(self, exe, car, rpm, pedal, secs=2.0, before=None):
        r = subprocess.run([exe, car, "--rpm", "%g" % rpm, "--pedal", "%g" % pedal, "--secs", "%g" % secs,
                            "--before", "%g" % (pedal if before is None else before),
                            "--gear", "0" if pedal == 0 and secs > 3 else "3"], capture_output=True)
        if r.returncode:
            raise RuntimeError("%s: %s" % (car, r.stderr.decode()))
        head, body = r.stdout.split(b"\n", 1)
        self.info = json.loads(head)
        names = self.info["names"]
        d = np.frombuffer(body, np.float32).reshape(-1, len(names)).astype(np.float64).T
        self.ch = dict(zip(names, d))
        self.rpm, self.pedal, self.sr = rpm, pedal, int(self.info["sr"])
        self.phase = np.unwrap(self.ch["phase"], period=1.0)
        self.bad = not np.isfinite(d).all()

    def ear(self, view="chase", layer=None, e="l"):
        if layer:
            return self.ch["%s_%s_%s" % (view, layer, e)]
        return sum(self.ch["%s_%s_%s" % (view, n, e)] for n in LAYERS)

    def dba(self, view="chase", layer=None):
        """dB(A) re 20 uPa, mean power of the two ears."""
        return M.db(np.mean([10 ** (level_a(self.ear(view, layer, e), self.sr) / 10) for e in "lr"])) - M.db(P0 ** 2)

    def loud(self, view="chase"):
        """Loudness (LUFS re 1 Pa = full scale, both ears summed)."""
        return lufs([self.ear(view, None, e) for e in "lr"], self.sr)


def level_a(x, sr):
    f, p = M.psd(x, sr, 8192)
    return M.db(np.sum(p * 10 ** (M.a_weight(f) / 10)) * f[1])


def k_weight(f):
    """BS.1770's two filters (the standard's own 48 kHz coefficients), dB."""
    z = np.exp(-2j * np.pi * np.minimum(f, 23999.0) / 48000)
    q = lambda b, a: (b[0] + b[1] * z + b[2] * z * z) / (1 + a[0] * z + a[1] * z * z)
    h = q((1.53512485958697, -2.69169618940638, 1.19839281085285), (-1.69065929318241, 0.73248077421585)) \
        * q((1.0, -2.0, 1.0), (-1.99004745483398, 0.99007225036621))
    return 20 * np.log10(np.maximum(np.abs(h), 1e-9))


def lufs(ears, sr):
    e = 0.0
    for x in ears:
        f, p = M.psd(x, sr, 16384)
        e += np.sum(p * 10 ** (k_weight(f) / 10)) * f[1]
    return -0.691 + M.db(e)


# ----------------------------------------------------------------- the tests
def orders(x, sr, phase, top=12.0, span=8):
    """Level (dB re the strongest) of every half order, from the crank's own
    angle; `span` cycles a window."""
    y = M.resample_cycles(signal.sosfiltfilt(signal.butter(4, 0.4, output="sos"), x), phase, 512)
    n = max(len(y) // span, 1)
    span = min(span, len(y))
    z = y[: n * span].reshape(n, -1)
    w = signal.windows.hann(z.shape[1], sym=False)
    s = (np.abs(np.fft.rfft(z * w, axis=1)) ** 2).mean(0)
    k = np.arange(1, int(2 * top) + 1)
    p = s[k * span] + s[k * span - 1] + s[k * span + 1]
    return k / 2.0, M.db(p / p.max())


def hiss(x, sr, noise_share=1.0):
    """How loud the STANDING noise of the band 2-8 kHz is: the A-weighted
    power of that band in 2 ms steps (the ear's own resolution), its lowest
    tenth, times the share of it that is not tone, re the whole sound's
    A-weighted power, dB.  Noise that comes and goes with the pulses drops
    between them and scores low; a vacuum cleaner scores its full level."""
    f = np.fft.rfftfreq(len(x), 1 / sr)
    X = np.fft.rfft(x) * 10 ** (M.a_weight(f) / 20)
    whole = np.fft.irfft(X, len(x))
    band = np.fft.irfft(X * ((f >= 2000) & (f <= 8000)), len(x))
    k = signal.windows.hann(int(0.004 * sr))
    e = signal.fftconvolve(band ** 2, k / k.sum(), "valid")[:: int(0.001 * sr)]
    lo, hi = np.percentile(np.maximum(e, 1e-30), [10, 90])
    return M.db(lo * noise_share / np.mean(whole ** 2)), M.db(hi / lo)


def prominence(x, sr, spacing=0.0, lo=1000.0, hi=10000.0):
    """The most prominent narrow line between lo and hi, after ECMA-74's
    prominence ratio: power of the critical band around it over the mean of
    the two bands beside it.  Where the engine's own firing comb is coarser
    than a critical band the band is widened to one tooth (`spacing`), so that
    an engine that is all orders is not blamed for having them.  Only lines
    whose band is within 35 dB (A) of the whole count: what nobody can hear is
    no whistle.  -> (dB, Hz)"""
    f, p = M.psd(x, sr, 16384)
    pa = p * 10 ** (M.a_weight(f) / 10)
    total, cum, cua = pa.sum(), np.r_[0, np.cumsum(p)], np.r_[0, np.cumsum(pa)]
    best = (-99.0, 0.0)
    for c in np.exp(np.arange(np.log(lo), np.log(min(hi, 0.4 * sr)), 0.006)):
        w = max(25 + 75 * (1 + 1.4e-6 * c * c) ** 0.69, spacing)
        at = lambda q: np.interp(q, f - f[1] / 2, cum[:-1])
        mid = at(c + w / 2) - at(c - w / 2)
        side = 0.5 * (at(c - w / 2) - at(c - 1.5 * w) + at(c + 1.5 * w) - at(c + w / 2))
        aud = np.interp(c + w / 2, f, cua[:-1]) - np.interp(c - w / 2, f, cua[:-1])
        if aud > total * 10 ** -3.5 and c - 1.5 * w > 100:
            r = float(M.db(mid / max(side, 1e-30)))
            if r > best[0]:
                best = (r, float(c))
    return best


def tone_noise(x, sr, phase, lo, hi, span=16):
    """As v2_measure.tone_noise, on the crank's own angle.  -> dB"""
    y = M.resample_cycles(x, phase, 2048)
    span = min(span, max(len(y), 8))
    n = len(y) // span
    if n == 0:
        return np.nan
    z = y[: n * span].reshape(n, -1)
    s = (np.abs(np.fft.rfft(z * signal.windows.hann(z.shape[1], sym=False), axis=1)) ** 2).mean(0)
    hz = np.arange(len(s)) / span * (phase[-1] - phase[0]) / (len(x) / sr)
    use = (hz >= max(lo, 1e-9)) & (hz < min(hi, 0.4 * sr))
    k = np.arange(len(s)) % span
    tooth, gap = (k <= 1) | (k == span - 1), (k >= 3) & (k <= span - 3)
    a, b = s[use & tooth].sum(), s[use & gap].sum()
    per = gap[:span].sum()
    return max(float(M.db(max(a - b * 3 / per, 1e-30) / max(b * span / per, 1e-30))), -30.0)


def variation(x, sr, phase):
    """rms of (cycle - mean of its 8 neighbours) over the rms of that mean,
    20 Hz-1.5 kHz: 0 = an organ."""
    y = M.resample_cycles(signal.sosfiltfilt(signal.butter(2, 1500 / (sr / 2), output="sos"), x), phase)
    if len(y) < 10:
        return np.nan
    k = np.ones(9) / 8
    k[4] = 0
    m = np.apply_along_axis(lambda c: np.convolve(c, k, "valid"), 0, y)
    return float(np.sqrt(((y[4:-4] - m) ** 2).mean() / (m ** 2).mean() * 8 / 9))


def kind(info):
    if info["body"] == "Formula":
        return "f1"
    if info["body"] == "Aircraft":
        return "aero"
    return "v" if info["cylinders"] >= 8 else "road"


# limits per kind of car; None = no target.  (lo, hi)
LIMITS = {
    #                          road          v (8+)        f1            aero
    "load over lift, dB(A)":   ((8, None),   (8, None),    (8, None),    (8, None)),
    "cabin: load over lift":   ((5, None),   (5, None),    (5, None),    (5, None)),
    "played: load over lift":  ((6, None),   (6, None),    (6, None),    (6, None)),
    "idle under full, dB(A)":  ((25, 40),    (28, 42),     (15, 32),     (15, 45)),
    "played: idle under full": ((15, 28),    (15, 28),     (12, 28),     (12, 28)),
    "energy < 500 Hz, %":      ((60, 95),    (30, 85),     (5, 40),      (40, 98)),
    "energy > 2 kHz, %":       ((0.3, 3),    (0.5, 10),    (3, 18),      (0.1, 6)),
    "thirds 2-4 kHz, dB":      ((-30, -17),  (-27, -10),   (-18, -8),    (-32, -14)),
    "thirds 8-10 kHz, dB":     ((None, -18), (None, -28),  (None, -18),  (None, -25)),
    "2nd multiple, dB":        ((-14, 0),    (-18, 0),     (-18, 0),     (-20, 0)),
    "half orders, dB":         ((-36, -12),  (-40, -12),   (-26, -4),    (-40, -4)),
    "half orders (uneven), dB": ((-22, 0),   (-22, 0),     (-22, 0),     (-22, 0)),
    "tone/noise, dB":          ((3.5, None), (5, None),    (9.5, None),  (4, None)),
    "tone/noise 2-8 kHz, dB":  ((-21, 14),   (-19, 14),    (0, None),    (-21, 14)),
    "standing hiss, dB":       ((None, -16), (None, -20),  (None, -16),  (None, -16)),
    "narrow line > 1 kHz, dB": ((None, 9),   (None, 9),    (None, 9),    (None, 9)),
    "update-rate lines, dB":   ((None, 3),   (None, 3),    (None, 3),    (None, 3)),
    "envelope 20-120 Hz":      ((0.05, 0.35), (0.05, 0.30), (0.02, 0.15), (0.05, 0.45)),
    "crest, dB":               ((8, 15),     (8, 14.5),    (8, 13),      (8, 17)),
    "cycles differ, load":     ((0.03, 0.7), (0.03, 0.6),  (0.02, 0.5),  (0.03, 0.7)),
    "cycles differ, idle":     ((0.06, 0.9), (0.06, 0.9),  (0.03, 0.9),  (0.05, 0.9)),
    "timbre, load to lift, dB": ((3, None),  (3, None),    (3, None),    (3, None)),
    "7.5 m full load, dB(A)":  ((66, 80),    (76, 95),     (100, 130),   None),
    "cabin full load, dB(A)":  ((70, 86),    (76, 95),     (108, 140),   None),
    "cabin idle, dB(A)":       ((36, 52),    (42, 60),     None,         None),
}
KINDS = ("road", "v", "f1", "aero")
# The recorded pulls all run in the upper half of the range.  At 35 % of the
# redline the same engine is darker (every order an octave lower, a softer
# blow-down): there the lower limits of brightness are relaxed by 8 dB.
DARKER = {"energy < 500 Hz, %": (0, 7), "energy > 2 kHz, %": ("*", 0.16), "thirds 2-4 kHz, dB": (-8, 0)}


def quality(x, sr, phase, cyl, uneven, crank_hz):
    """The tests that need nothing but the sound and the crank."""
    out = {}
    s = M.shares(x, sr)
    out["energy < 500 Hz, %"] = 100 * s["below_500"]
    out["energy > 2 kHz, %"] = 100 * s["above_2k"]
    b = M.bands(x, sr)
    b = b - np.nanmax(b)
    c = M.CENTRES
    mean = lambda a, z: float(M.db(np.mean(10 ** (b[(c > a) & (c < z)] / 10))))
    out["thirds 2-4 kHz, dB"] = mean(1900, 4200)
    out["thirds 8-10 kHz, dB"] = mean(7700, 10500)
    fire = cyl / 2.0
    o, v = orders(x, sr, phase, top=max(12.0, 2 * fire))
    at = dict(zip(o, v))
    lead = float(o[int(np.argmax(v))])
    out["leading order"] = lead
    out["2nd multiple, dB"] = at.get(2 * lead, np.nan)
    between = [q for q in o if q <= 2 * fire and abs(q / (fire / 2) - round(q / (fire / 2))) > 1e-6]
    if between:
        k = "half orders (uneven), dB" if uneven else "half orders, dB"
        out[k] = max(at[q] for q in between)
    t = tone_noise(x, sr, phase, 2000, 8000)
    out["tone/noise, dB"] = tone_noise(x, sr, phase, 60, 8000)
    out["tone/noise 2-8 kHz, dB"] = t
    out["standing hiss, dB"], out["_breathes"] = hiss(x, sr, 1 / (1 + 10 ** (t / 10)))
    out["narrow line > 1 kHz, dB"], out["_line at"] = prominence(x, sr, fire * crank_hz)
    out["envelope 20-120 Hz"] = M.fast_wobble(x, sr)
    out["crest, dB"] = M.levels(x, sr)[2]
    out["_orders"] = (o, v)
    return out


# ------------------------------------------------------------------ one car
def points(cfg):
    red, idle = cfg["redline_rpm"], cfg["idle_rpm"]
    p = {"idle": (idle, 0.0, 4.0), "cruise": (0.35 * red, 0.22, 1.5)}
    for f in (35, 65, 95):
        for ped in (1, 0):
            # closed throttle as it is met on the road: right after full load
            p["%d%s" % (f, "LO"[1 - ped])] = (f / 100 * red, float(ped), 2.0, 1.0)
    p["60L"], p["70L"] = (0.6 * red, 1.0, 1.5), (0.7 * red, 1.0, 1.5)
    return p


def makers(p, view, lo, hi):
    """Which layers make up the band lo..hi Hz at that place, A-weighted."""
    e = {}
    for l in LAYERS:
        f, q = M.psd(p.ear(view, l), p.sr, 8192)
        q = q * 10 ** (M.a_weight(f) / 10)
        e[l] = q[(f >= lo - f[1]) & (f <= hi + f[1])].sum()
    t = sum(e.values()) or 1e-30
    return ", ".join("%s %.0f %%" % (l, 100 * v / t) for l, v in sorted(e.items(), key=lambda a: -a[1]) if v > 0.1 * t)


def blame(row, got, q):
    """For a missed target: the layers that make the sound in question."""
    name, where, val, lo, hi, ok = row
    if name.startswith("4:"):
        return ""
    at = where.split(" ")[0]
    if name in ("load over lift, dB(A)", "played: load over lift", "cabin: load over lift"):
        v = "cabin" if name.startswith("cabin") else "chase"
        return "on lift " + makers(got[at + "O"], v, 20, 20000) + "; loaded " + makers(got[at + "L"], v, 20, 20000)
    if name.startswith("cabin"):
        return makers(got["idle" if "idle" in name else at + "L"], "cabin", 20, 20000)
    if name.startswith("7.5"):
        return makers(got["65L"], "chase", 20, 20000)
    if name.startswith("idle under"):
        return "idle " + makers(got["idle"], "chase", 20, 20000)
    if at not in q:
        return ""
    p, high = got[at], hi is not None and val > hi
    turn = p.rpm / 60
    if name.startswith("energy <"):
        return makers(p, "chase", *((20, 500) if high else (500, 20000)))
    if name.startswith("energy >") or name.startswith("thirds"):
        return makers(p, "chase", *((2000, 10000) if high else (20, 2000)))
    if name.startswith("narrow"):
        f = q[at]["_line at"]
        return "%.0f Hz: " % f + makers(p, "chase", 0.95 * f, 1.05 * f)
    if name.startswith("leading"):
        return makers(p, "chase", (val - 0.2) * turn, (val + 0.2) * turn)
    if name.startswith("half orders"):
        fire = p.info["cylinders"] / 2.0
        o, v = q[at]["_orders"]
        a = max((x for x in zip(v, o) if x[1] <= 2 * fire and abs(x[1] / (fire / 2) - round(x[1] / (fire / 2))) > 1e-6))
        return "order %g: " % a[1] + makers(p, "chase", (a[1] - 0.2) * turn, (a[1] + 0.2) * turn)
    return makers(p, "chase", 20, 20000)


def audit(car, got, gains):
    """-> (rows [(target, where, value, lo, hi, ok)], facts)"""
    info = got["65L"].info
    k = kind(info)
    rows = []

    def row(name, where, val, limit=None):
        lim = limit or LIMITS[name][KINDS.index(k)]
        if lim is None or val is None or val != val:
            return
        ok = (lim[0] is None or val >= lim[0]) and (lim[1] is None or val <= lim[1])
        rows.append((name, where, float(val), lim[0], lim[1], ok))

    A = {n: p.dba() for n, p in got.items()}
    cab = {n: p.dba("cabin") for n, p in got.items()}
    play = {n: p.loud() + gains[n][0] for n, p in got.items()}
    playc = {n: p.loud("cabin") + gains[n][1] for n, p in got.items()}
    full = max(A["35L"], A["65L"], A["95L"])
    for f in ("35", "65", "95"):
        row("load over lift, dB(A)", f + " %", A[f + "L"] - A[f + "O"])
        row("cabin: load over lift", f + " %", cab[f + "L"] - cab[f + "O"])
        row("played: load over lift", f + " %", play[f + "L"] - play[f + "O"])
    row("idle under full, dB(A)", "", full - A["idle"])
    row("played: idle under full", "", max(play[f + "L"] for f in ("35", "65", "95")) - play["idle"])
    unequal = info["uneven"] or info["header_unequal_m"] > 0
    q = {}
    for n in ("35L", "65L", "95L"):
        p = got[n]
        q[n] = quality(p.ear(), p.sr, p.phase, info["cylinders"], unequal, p.rpm / 60)
        for name, val in q[n].items():
            if name == "leading order":
                fire = info["cylinders"] / 2.0
                near = min((fire, fire / 2), key=lambda a: abs(a - val))
                row(name, n, val, (near, near))
            elif not name.startswith("_"):
                lim = LIMITS[name][KINDS.index(k)]
                if n == "35L" and name in DARKER and lim:
                    a, b = DARKER[name]
                    lim = (lim[0] * b, lim[1]) if a == "*" else (lim[0] + a, min(lim[1] + b, 99.7))
                row(name, n, val, lim)
        row("cycles differ, load", n, variation(p.ear(), p.sr, p.phase))
        # known: whatever the crank makes; its half orders are not our lines
        # (a rate with a couple of multiples left beside them proves nothing)
        r = [a for a in M.rate_lines(p.ear(), p.sr, known=(p.rpm / 120.0,)) if a[2] >= 5]
        if r:
            row("update-rate lines, dB", n + " %g Hz" % r[0][0], r[0][1])
    row("cycles differ, idle", "", variation(got["idle"].ear(), SR, got["idle"].phase))
    for f in ("35", "65"):
        a, b = (M.bands(got[f + e].ear(), SR)[2:26] for e in "LO")
        w = np.maximum(a - np.max(a), b - np.max(b)) > -40
        d = (a - np.mean(a[w])) - (b - np.mean(b[w]))
        row("timbre, load to lift, dB", f + " %", np.sqrt(np.mean(d[w] ** 2)))
    # from the chase ear, 3 m behind the tail, out to 7.5 m
    row("7.5 m full load, dB(A)", "65 %", A["65L"] - 7.8 if k != "f1" else A["65L"] - 7.0)
    row("cabin full load, dB(A)", "65 %", cab["65L"])
    row("cabin full load, dB(A)", "95 %", cab["95L"])
    row("cabin idle, dB(A)", "", cab["idle"])
    if any(p.bad for p in got.values()):
        rows.append(("finite samples", "", 0.0, 1, 1, False))
    facts = dict(kind=k, A=A, cab=cab, play=play, playc=playc, q=q, info=info, got=got,
                 layers={n: {l: p.dba("chase", l) for l in LAYERS} for n, p in got.items()},
                 order={n: orders(p.ear(), p.sr, p.phase)[1] for n, p in got.items() if n in ("60L", "65L", "70L")})
    return rows, facts


# ------------------------------------------------------------- four cylinders
# Published figures for cars with four cylinders, none from our recordings:
# REFERENCE.md section 4a, letters as there.  value(rpm) for 2000 / 3000 /
# 4500 / 6000 rpm at full load; (lo, hi) is the room allowed round it.
FOUR_RPM = (2000, 3000, 4500, 6000)
FOURS = {
    "4: tail pipe at 0.5 m, dB(A)": ((87, 92, 99.5, 107), -12, 6),       # A: ceilings of a family car
    "4: intake at 0.1 m, dB(A)": ((95, 100, 107.5, 115), -15, 8),        # A
    "4: cabin, dB(A)": ((62, 67.5, 74, 80), -6, 8),                      # between A and B; a hot hatch peaks at 88 (C)
    "4: cabin, load over lift": ((10, 10, 10, 10), -5, 6),               # A
    "4: engine at 1 m re Ricardo": ((0, 0, 0, 0), -6, 6),                # REFERENCE section 3
    "4: tail, dB per 1000 rpm": (5, -2.5, 3),                            # A 5, E 5.4
    "4: intake, dB per 1000 rpm": (5, -2.5, 3),                          # A 5, E 5.4
    "4: cabin, dB per 1000 rpm": (4.4, -1.9, 2.6),                       # A 5, B 3.75
    "4: cabin order 2 re all, dB(A)": (-5, None, 2),                     # A under -3, B under -5 but for the boom
    "4: cabin order 2, 2000 to 6000": (40, -25, None),                   # D: +37..40 dB on one car
    "4: cabin, intake re exhaust": (0, -12, None),                       # B: the intake is a main source
    "4: cabin idle, dB(A)": (41, -5, 5),                                 # C: 38-45
}


def four_points():
    return {"%d%s" % (n, "LO"[1 - ped]): (n, float(ped), 1.5, 1.0) for n in FOUR_RPM for ped in (1, 0)}


def order_level(x, sr, phase, o=2.0):
    """Level of one order in dB(A) re 20 uPa, at the crank's own angle."""
    z = np.mean((x - x.mean()) * np.exp(-4j * np.pi * o * phase))
    hz = o * 2 * (phase[-1] - phase[0]) * sr / len(x)
    return M.db(2 * abs(z) ** 2 / P0 ** 2) + float(M.a_weight(np.array([hz]))[0])


def fours(got, idle):
    """`got`: four_points() of a four; -> rows as audit()."""
    rows = []
    level = lambda x: level_a(x, SR) - M.db(P0 ** 2)

    def row(name, where, val, i=None):
        mid, lo, hi = FOURS[name]
        mid = mid if i is None else mid[i]
        lo, hi = (None if e is None else mid + e for e in (lo, hi))
        rows.append((name, where, float(val), lo, hi, (lo is None or val >= lo) and (hi is None or val <= hi)))

    L = [got["%dL" % n] for n in FOUR_RPM]
    tail = [level(p.ch["src_tips"]) + 6.0 for p in L]
    mouth = [level(p.ch["src_intake"] + p.ch["src_at_intake"]) + 20.0 for p in L]
    cab = [p.dba("cabin") for p in L]
    two = [order_level(p.ear("cabin"), p.sr, p.phase) for p in L]
    for i, (n, p) in enumerate(zip(FOUR_RPM, L)):
        row("4: tail pipe at 0.5 m, dB(A)", "%d" % n, tail[i], i)
        row("4: intake at 0.1 m, dB(A)", "%d" % n, mouth[i], i)
        row("4: cabin, dB(A)", "%d" % n, cab[i], i)
        row("4: cabin, load over lift", "%d" % n, cab[i] - got["%dO" % n].dba("cabin"), i)
        parts = [level(p.ch["src_" + c]) for c in ("block", "header_shell", "intake_shell", "pipe_shell", "gearbox")]
        bore = p.info.get("bore_mm")
        if bore:
            want = 50 * np.log10(n / 60) + 60 * np.log10(bore) - 116.5
            row("4: engine at 1 m re Ricardo", "%d" % n, M.db(sum(10 ** (np.array(parts) / 10))) - want, i)
    slope = lambda y: np.polyfit(np.array(FOUR_RPM) / 1000.0, y, 1)[0]
    row("4: tail, dB per 1000 rpm", "", slope(tail))
    row("4: intake, dB per 1000 rpm", "", slope(mouth))
    row("4: cabin, dB per 1000 rpm", "", slope(cab))
    row("4: cabin order 2 re all, dB(A)", "mean", np.mean(np.array(two) - cab))
    row("4: cabin order 2, 2000 to 6000", "", two[-1] - two[0])
    row("4: cabin, intake re exhaust", "mean",
        np.mean([M.db(10 ** (p.dba("cabin", "intake") / 10) + 10 ** (p.dba("cabin", "boost") / 10)) - p.dba("cabin", "exhaust") for p in L]))
    row("4: cabin idle, dB(A)", "", idle)
    return rows


def text(rows, every, why=lambda row: ""):
    lines = []
    for row in rows:
        name, where, val, lo, hi, ok = row
        if every or not ok:
            want = ("%g .. %g" % (lo, hi)) if None not in (lo, hi) else ("over %g" % lo if hi is None else "under %g" % hi)
            lines.append(("   %-5s %-31s %-13s %8.2f   want %-14s %s" % (
                "ok" if ok else "MISS", name, where, val, want, "" if ok else why(row))).rstrip())
    return lines


# --------------------------------------------------------------- recordings
R = "D:/EngineSim/_claude_scratch/"
# file, seconds, cylinders, rpm range for the comb search, kind, tests that the
# recording itself rules out (and why)
LOWCUT = {"energy < 500 Hz, %", "energy > 2 kHz, %"}   # the microphone's low cut moves every share
REAL = [
    ("aventador, next gear", R + "real/aven_real.npy", 4.0, 9.5, 12, (5000, 6500), "v", LOWCUT),
    ("F2004 onboard, pull", R + "real/f2004_onboard.npy", 5.9, 8.6, 10, (15000, 18800), "f1", set()),
    ("F2004 onboard, held", R + "real/f2004_onboard.npy", 8.95, 10.0, 10, (15000, 18800), "f1", set()),
    ("2JZ pull 1", R + "real2jz/real2jz.npy", 8.5, 11.3, 6, (3300, 6600), "road", set()),
    ("2JZ pull 2", R + "real2jz/real2jz.npy", 12.8, 15.0, 6, (3300, 6600), "road", set()),
    ("2JZ pull 3", R + "real2jz/real2jz.npy", 15.8, 18.3, 6, (3300, 6600), "road", set()),
]


def real(every=True):
    for name, path, t0, t1, cyl, span, k, skip in REAL:
        x, sr = M.load(path)
        x = x[int(t0 * sr): int(t1 * sr)]
        t, rpm, on = M.find_rpm(x, sr, span[0], span[1], cyl / 2)
        ph = M.cycle_phase(len(x), sr, t, rpm)
        q = quality(x, sr, ph, cyl, False, np.mean(rpm) / 60)
        q["cycles differ, load"] = variation(x, sr, ph)
        r = M.rate_lines(x, sr)
        q["update-rate lines, dB"] = r[0][1]
        rows = []
        for n, v in q.items():
            if n.startswith("_") or v != v or n in skip:
                continue
            lim = (cyl / 2, cyl / 2) if n == "leading order" and v == cyl / 2 else (cyl / 4, cyl / 4) if n == "leading order" else LIMITS[n][KINDS.index(k)]
            ok = (lim[0] is None or v >= lim[0]) and (lim[1] is None or v <= lim[1])
            rows.append((n, "", v, lim[0], lim[1], ok))
        print("== %s: %.0f-%.0f rpm (comb %.0f dB), noise breathes %.1f dB, line at %.0f Hz" % (
            name, rpm.min(), rpm.max(), on, q["_breathes"], q["_line at"]))
        print("\n".join(text(rows, every)) or "   all pass")


# ---------------------------------------------------------------- self test
def selftest():
    bad = []

    def check(name, ok, val):
        print("%-60s %8.2f %s" % (name, val, "ok" if ok else "WRONG"))
        if not ok:
            bad.append(name)

    n = 2 * SR
    t = np.arange(n) / SR
    rng = np.random.default_rng(2)
    cyc = 25.0                                  # 3000 rpm
    ph = cyc * t
    pulses = np.exp(-((ph * 4) % 1.0) * 6.0) - 0.166
    body = signal.sosfilt(signal.butter(2, 400 / (SR / 2), output="sos"), pulses)
    noise = signal.sosfilt(signal.butter(4, [2000 / (SR / 2), 8000 / (SR / 2)], "band", output="sos"), rng.standard_normal(n))
    steady = body / body.std() + 0.05 * noise / noise.std()
    gate = np.exp(-((ph * 4) % 1.0) * 14.0)
    breath = noise * gate
    puls = body / body.std() + 0.05 * breath / breath.std()
    a, b = hiss(steady, SR)[0], hiss(puls, SR)[0]
    check("standing noise scores higher than pulsed noise of equal power", a > b + 8, a - b)
    check("order 2 leads a four", orders(steady, SR, ph)[0][np.argmax(orders(steady, SR, ph)[1])] == 2.0, 2.0)
    comb = sum(np.cos(2 * np.pi * 50 * k * t + k * k) / k for k in range(1, 160))
    p0 = prominence(comb, SR, 50)[0]
    p1, at = prominence(comb + 0.2 * np.sin(2 * np.pi * 3170 * t), SR, 50)
    check("a plain comb has no prominent line", p0 < 4, p0)
    check("a whistle on it has", p1 > 9 and abs(at - 3170) < 300, p1)
    check("an organ does not vary", variation(body, SR, ph) < 0.01, variation(body, SR, ph))
    amp = 1 + 0.1 * rng.standard_normal(60)
    v = variation(body * amp[ph.astype(int)], SR, ph)
    check("10 % scatter reads as 0.1", abs(v - 0.1) < 0.03, v)
    v = order_level(P0 * np.sqrt(2) * np.sin(2 * np.pi * 50 * t), SR, ph, 1.0)
    check("order level of 0 dB at 50 Hz is its A weight", abs(v + 30.2) < 0.3, v)
    check("LUFS of a full-scale 1 kHz sine on one ear: -3.0", abs(lufs([np.sin(2 * np.pi * 997 * t)], SR) + 3.01) < 0.35,
          lufs([np.sin(2 * np.pi * 997 * t)], SR))
    print("%d wrong" % len(bad))
    return not bad


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("cars", nargs="?", default=",".join(CHECK))
    a.add_argument("--all", action="store_true", help="print the passes too")
    a.add_argument("--real", action="store_true")
    a.add_argument("--selftest", action="store_true")
    a = a.parse_args()
    if a.selftest:
        sys.exit(0 if selftest() else 1)
    if a.real:
        return real()
    exe = probe_exe()
    fleet = json.load(open(os.path.join(H, "docs", "presets.json"), encoding="utf-8"))
    cars = a.cars.split(",")
    facts, count = {}, {}
    with ThreadPoolExecutor(int(os.environ.get("V2_JOBS", "6"))) as ex:
        jobs = {}
        for c in cars:
            p = points(fleet[c])
            jobs[c] = ({n: ex.submit(Point, exe, c, *v) for n, v in p.items()},
                       {n: ex.submit(Point, exe, c, *v) for n, v in four_points().items()}
                       if len(fleet[c]["cylinders"]) == 4 and not fleet[c]["is_rotary"] else {},
                       ex.submit(subprocess.run, [exe, c, "--gains", ",".join("%g" % v[0] for v in p.values())],
                                 capture_output=True, text=True))
        for c in cars:
            pts, extra, g = jobs.pop(c)
            try:
                got = {n: f.result() for n, f in pts.items()}
                g = json.loads(g.result().stdout)["gains"]
            except Exception as exc:
                print("== %s FAILED: %s" % (c, exc))
                continue
            rows, fx = audit(c, got, dict(zip(got, g)))
            if extra:
                for p in extra.values():
                    p.result().info["bore_mm"] = fleet[c]["cylinders"][0]["bore"] * 1000
                rows += fours({n: p.result() for n, p in extra.items()}, fx["cab"]["idle"])
            miss = [r for r in rows if not r[-1]]
            for r in rows:
                n = count.setdefault(r[0], [0, 0, []])
                n[0] += r[-1]
                n[1] += 1
                if not r[-1]:
                    n[2].append("%s %s%.3g" % (c, r[1].split(" ")[0] + ":" if r[1] else "", r[2]))
            print("== %s (%s, %s): %d of %d pass" % (c, fleet[c]["name"], fx["kind"], len(rows) - len(miss), len(rows)))
            pts = ("idle", "cruise", "35L", "35O", "65L", "65O", "95L", "95O")
            print("   %-22s" % "" + "".join("%8s" % n for n in pts))
            for t, d in (("chase dB(A)", fx["A"]), ("cabin dB(A)", fx["cab"]), ("played LUFS, chase", fx["play"]),
                         ("played LUFS, cabin", fx["playc"])):
                print("   %-22s" % t + "".join("%8.1f" % d[n] for n in pts))
            for l in LAYERS:
                print("   %-22s" % ("chase " + l) + "".join("%8.1f" % fx["layers"][n][l] for n in pts))
            print("   modules' share of real time: %.0f %%; noise 2-8 kHz breathes %s dB; strongest narrow line at %s Hz" % (
                100 * max(p.info["cpu"] for p in got.values()),
                "/".join("%.0f" % fx["q"][n]["_breathes"] for n in ("35L", "65L", "95L")),
                "/".join("%.0f" % fx["q"][n]["_line at"] for n in ("35L", "65L", "95L"))))
            print("\n".join(text(rows, a.all, lambda r: blame(r, got, fx["q"]))), flush=True)
            facts[c] = np.array([np.maximum(fx["order"][n], -35.0) for n in ("60L", "65L", "70L")])
    if len(facts) > 1:
        print("== told apart by their order spectra (rms dB over 24 half orders, each re its strongest)")
        rms = lambda d: float(np.sqrt(np.mean(d ** 2)))
        for c, f in facts.items():
            own = np.mean([rms(x - f.mean(0)) for x in f])
            other = min((np.mean([rms(x - g.mean(0)) for x in f]), k) for k, g in facts.items() if k != c)
            print("   %-5s %-8s its spectra at 60, 65, 70 %% lie %4.1f from their mean, %4.1f from the nearest other car's (%s)" % (
                "ok" if other[0] > own else "MISS", c, own, other[0], other[1]))
    print("== per target: pass / all, and the misses")
    for n, (p, t, m) in count.items():
        print("   %-31s %3d / %-3d %s" % (n, p, t, ", ".join(m)))
    print("   %-31s %3d / %d" % ("all", sum(v[0] for v in count.values()), sum(v[1] for v in count.values())))


if __name__ == "__main__":
    main()
