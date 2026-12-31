"""How long the exhaust pipes ring, and what stops them.

    python tools/v2_pipe_ring.py aven,7 load,lift [frozen|run]     decay times
    python tools/v2_pipe_ring.py aven load frozen --where          where the energy goes

Uses v2/target/release/examples/pipe_ring ($V2_RING), which strikes one port and
returns the difference of two deterministic runs.  Decay: Schroeder's backward
integral of the octave band (filtered backwards in time, so that the filter's
own ringing does not count), -5 to -25 dB, extrapolated to 60; EDT: 0 to -10 dB.
"""
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from scipy import signal

H = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.environ.get("V2_RING", os.path.join(H, "v2", "target", "release", "examples", "pipe_ring.exe"))
TMP = os.path.join(H, "v2", "target", "s")
SR = 48000.0
BANDS = [125, 250, 500, 1000, 2000, 4000, 8000]
CARS = "aven 7 5 audiv8 4 8 rs3 2jzst".split()


class Ring:
    def __init__(self, car, point, mode="frozen", port=0, strikes=None):
        f = os.path.join(TMP, "ring_%s_%s_%s_%d_%d.bin" % (car, point, mode, port, os.getpid()))
        strikes = strikes or (1 if mode == "frozen" else 6)
        subprocess.run([EXE, car, point, mode, f, str(port), str(strikes)], check=True)
        with open(f, "rb") as g:
            self.j = json.loads(g.readline())
            d = np.frombuffer(g.read(), np.float32)
        os.remove(f)
        n = 2 * len(self.j["lines"])
        m = len(self.j["mouths"])
        d = d.reshape(strikes, self.j["span"], 2 * n + m)
        # a constant left over (temperatures, flows that moved) is not sound
        self.inc, self.out, self.dm = d[:, :, :n], d[:, :, n:2 * n], d[:, :, 2 * n:]
        self.n = n
        self.tips = self.dm[:, :, self.j["tips"]].sum(2)
        a = 2 * self.j["lead"][0]
        self.header = self.inc[:, :, a] + self.out[:, :, a]
        self.y = np.repeat([l["y"] for l in self.j["lines"]], 2)


def band(x, fc):
    sos = signal.butter(3, [fc / 2 ** 0.5, min(fc * 2 ** 0.5, 0.49 * SR)], "bandpass", fs=SR, output="sos")
    return signal.sosfilt(sos, x[..., ::-1], axis=-1)[..., ::-1]


def decay(x, fc):
    """-> (EDT, T20) in ms: power of all strikes together, less the floor that
    two runs of a turbulent pipe keep between them (its level at the end)."""
    y = band(np.atleast_2d(np.pad(x, [(0, 0)] * (np.ndim(x) - 1) + [(2000, 0)])).astype(float), fc) ** 2
    y = y.sum(0)
    n = len(y)
    floor = y[int(0.8 * n):int(0.97 * n)].mean()
    # stop where the power, in 5 ms steps, has come down to twice the floor
    p = y[: n // 240 * 240].reshape(-1, 240).mean(1)
    top = int(np.argmax(p))
    low = np.nonzero(p[top:] < 2.5 * floor)[0]
    end = (top + low[0]) * 240 if len(low) else n
    e = np.maximum(y[:end] - floor, 0)[::-1].cumsum()[::-1]
    db = 10 * np.log10(np.maximum(e, 1e-300) / e[0])
    t = lambda q: np.argmax(db <= q) / SR
    if p[top] < 1e3 * floor:
        return (6e3 * (t(-10) - np.argmax(db <= -0.1) / SR) if p[top] > 40 * floor else np.nan), np.nan
    s = slice(np.argmax(db <= -5), np.argmax(db <= -25) + 1)
    k = np.polyfit(np.arange(len(db))[s] / SR, db[s], 1)[0] if s.stop - s.start > 2 else -1e9
    o = np.argmax(db <= -0.1) / SR
    return 6e3 * (t(-10) - o), -6e4 / k


def nu(l):
    return 1.85e-5 * (l["t"] / 298.0) ** 0.7 / l["rho"]


def sound(t):
    return np.sqrt((1.21 + 0.19 / (1 + max(t - 300.0, -100.0) / 1100.0)) * 287.0 * t)


def shelf(l):
    """line.rs's wall filter, one pass."""
    a = np.sqrt(np.pi * 6000 * nu(l)) / (l["rw"] * sound(l["t"])) * 1.45
    h = 1
    for fc, depth in ((53.0, 0.191), (1900.0, 1.007)):
        k = 1 - np.exp(-a * depth * l["l"] * l["rough"])
        p = np.exp(-2 * np.pi * fc / SR)
        h = h * (1 - k * (1 - (1 - p) / (1 - p * np.exp(-2j * np.pi * F / SR))))
    return h


def spec(x):
    return np.fft.rfft(x, 65536, axis=0)


F = np.fft.rfftfreq(65536, 1 / SR)


def where(r, s=0):
    """Share of the pulse's energy each kind of thing takes, per octave."""
    I, O = spec(r.inc[s]), spec(r.out[s])
    O[:, r.j["strike"]] += r.j["kick"]  # what the strike adds after the node
    # ... it is written after the row's `out` was, so it is not in the data
    y = r.y
    pw = y * (np.abs(I) ** 2 - np.abs(O) ** 2)   # into the node
    kinds = {}
    add = lambda k, v: kinds.__setitem__(k, kinds.get(k, 0) + v)
    for i, l in enumerate(r.j["lines"]):
        v = y[2 * i] * (np.abs(O[:, 2 * i]) ** 2 + np.abs(O[:, 2 * i + 1]) ** 2 - np.abs(I[:, 2 * i]) ** 2 - np.abs(I[:, 2 * i + 1]) ** 2)
        if l["rw"] < 2e-3:
            add("cat channels", v)
            continue
        # the wall's shelf as line.rs has it; the rest is interpolation and
        # the upwind scheme of the steepener
        g2 = np.abs(shelf(l)) ** 2
        w = y[2 * i] * (np.abs(I[:, 2 * i]) ** 2 + np.abs(I[:, 2 * i + 1]) ** 2) * (1 / g2 - 1)
        add("wall", w)
        add("numerics+steepening", v - w)
    for n in r.j["junctions"]:
        e = [k["end"] for k in n["ends"]]
        v = pw[:, e].sum(1)
        ks = sum(k["ks"] for k in n["ends"])
        if "branch" in n:
            add("packing" if n["branch"][0] == 0 else "helmholtz", v)
        elif ks > 0:
            # edges and friction in proportion to their resistances
            le = lf = 0
            for k in n["ends"]:
                dm = np.abs(y[k["end"]] * (I[:, k["end"]] - O[:, k["end"]])) ** 2
                c, f = k["k"][k["m"] < 0] * abs(k["m"]), k["ks"] * abs(k["m"])
                w = 1 / (1 + (F / 300.0) ** 2)
                le, lf = le + dm * 2 * c, lf + dm * (2 * f * w + 1e-9) + 1e-30
            add("merge edges", v * le / (le + lf))
            add("friction+bends", v * lf / (le + lf))
        else:
            add("joints", v)
    for n in r.j["losses"]:
        v = pw[:, [n["a"], n["b"]]].sum(1)
        dm = 1.0
        q, m = n["q"], abs(n["m"])
        ed, fr = 2 * q * m * n["k"][n["m"] < 0], 2 * q * m * n["ks"] / (1 + (F / 300.0) ** 2) + n["r1"]
        add("edges (boxes, joints)", v * ed / (ed + fr + 1e-9))
        add("friction+bends" if n["r1"] < 5000 else "cat faces", v * fr / (ed + fr + 1e-9))
    for n in r.j["gates"]:
        e = [n["a"], n["b"]] + ([n["vent"]] if n["vent"] >= 0 else [])
        add("turbine", pw[:, e].sum(1))
    for n in r.j["mouths"]:
        e = n["end"]
        dm = y[e] * (I[:, e] - O[:, e])
        om = 2 * np.pi * F
        thin = np.clip(1.185 / r.j["lines"][e // 2]["rho"], 1, 4)
        la = 0.337 + 0.276 * thin
        l = la / (np.pi * n["r"])
        R = la * la / (0.25 * thin ** 1.5) / y[e]
        zr = (1j * om * l * R / (R + 1j * om * l)).real
        rad = np.abs(dm) ** 2 * zr
        add("mouth radiation", rad)
        add("mouth jet", pw[:, e] - rad)
    for e in r.j["port_end"]:
        # the kick itself, and what the valves (open, in `run`) swallow
        if e == r.j["strike"]:
            own = pw[:, e] + y[e] * np.abs(O[:, e]) ** 2 - y[e] * np.abs(O[:, e] - r.j["kick"]) ** 2
            add("port", pw[:, e] - own)
            add("valves", own)
        else:
            add("valves", pw[:, e])
    out = {}
    port = kinds.pop("port")
    tot = [-port[(F >= f / 2 ** 0.5) & (F < f * 2 ** 0.5)].sum() for f in BANDS]
    for k, v in kinds.items():
        out[k] = [100 * v[(F >= f / 2 ** 0.5) & (F < f * 2 ** 0.5)].sum() / t for f, t in zip(BANDS, tot)]
    return out


def job(a):
    return Ring(*a)


def main():
    cars = sys.argv[1].split(",") if sys.argv[1] != "all" else CARS
    points = sys.argv[2].split(",")
    mode = sys.argv[3] if len(sys.argv) > 3 and not sys.argv[3].startswith("-") else "frozen"
    jobs = [(c, p, mode) for c in cars for p in points]
    if "--where" not in sys.argv:
        print("%-7s %-5s %-7s" % ("car", "point", "at") + "".join("%14d" % f for f in BANDS) + "   EDT/T60 ms")
    with ThreadPoolExecutor(4) as ex:
        for (c, p, _), r in zip(jobs, ex.map(job, jobs)):
            if "--where" in sys.argv:
                print(c, p, "".join("%8d" % f for f in BANDS))
                w = [where(r, k) for k in range(len(r.inc))]
                w = {k: np.mean([x[k] for x in w], 0) for k in w[0]}
                for k, v in w.items():
                    print("  %-24s" % k, "".join("%8.1f" % x for x in v))
                print("  %-24s" % "sum", "".join("%8.1f" % x for x in np.sum(list(w.values()), 0)))
                continue
            for name, x in (("mouth", r.tips), ("header", r.header)):
                print("%-7s %-5s %-7s" % (c, p, name) + "".join("%8.0f/%5.0f" % decay(x, f) for f in BANDS))


if __name__ == "__main__":
    main()
