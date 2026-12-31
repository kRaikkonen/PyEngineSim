"""The noise test every homologated car had to pass, as an independent check of
the whole model's level: ISO 362 (EU 70/157/EEC as amended by 92/97/EEC and
2007/34/EC; Japan's acceleration test is the same drive).

    python tools/v2_passby.py ek9,a3,aven          [V2_PROBE picks the binary]

The drive: 50 km/h at line AA, full throttle for the 20 m to BB, highest level
at a microphone 7.5 m from the middle of the lane and 1.2 m high, hard ground.
More than four gears: mean of 2nd and 3rd gear; above 140 kW and 75 kW/t: 3rd
only.  Limit 74 dB(A) from 1995 (75 above those figures), 77 before; Japan 76.

It is made of steady points at the speeds met on those 20 m, so a turbo is on
full boost although a second is not enough to reach it: an upper bound there.
Tyres are not in it (a 1990s set makes 68-71 dB(A) at 50-60 km/h): the car's own
sources have to stay about 2 dB under the limit.  A flap is where the ecu has
it at full load; many cars shut it for this very test.

Second figure: the stationary test (ISO 5130; Japan 96 dB(A), 100 with the
engine in the back, 103 before 1998).  Microphone 0.5 m from the tail pipe, 45
degrees off, 75 % of the speed of rated power, then the throttle snaps shut:
here the closed throttle at that speed.  Only the exhaust is counted.
"""
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np

H = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(H, "tools"))
import v2_audit as A  # noqa: E402
import v2_measure as M  # noqa: E402

SOURCES = {"tips": 0.33, "screamer": 0.5, "intake": 0.6, "at_intake": 0.6, "casing": 0.55, "block": 0.55,
           "header_shell": 0.5, "intake_shell": 0.7, "pipe_shell": 0.25, "gearbox": 0.45}


def ground(f, h, r=7.0, mic=1.2):
    """Power gain re 1 m, free field, of a source h above asphalt."""
    a, b = np.hypot(r, mic - h), np.hypot(r, mic + h)
    k = 2 * np.pi * f / 343.0
    return np.abs(np.exp(-1j * k * a) / a + 0.95 * np.exp(-1j * k * b) / b) ** 2


def drive(c):
    """[(gear, [rpm at 0, 10, 20 m])]"""
    vd = c["_derived"]["total_displacement_L"] * 1e-3
    if c.get("is_rotary"):
        vd *= 2
    kw = 1.18 * (1 + 0.75 * c["boost_bar"]) * vd * 0.5 * c["redline_rpm"] / 60 * 0.95 / 1.05e-3
    if c.get("power_limit_kw"):
        kw = min(kw, c["power_limit_kw"])
    g = c["gear_ratios"]
    fast = kw > 140 and kw / (c["vehicle_mass"] * 1e-3) > 75
    out = []
    for i in ((2,) if fast else (1, 2)):
        i = min(i, len(g) - 1)
        n = g[i] * c["final_drive"] / c["wheel_radius"]
        a = min(11e5 * (1 + c["boost_bar"]) * vd / (4 * np.pi) * n / (c["vehicle_mass"] + 150), 6.0)
        rpm = [min(np.sqrt((50 / 3.6) ** 2 + 2 * a * x) * n * 30 / np.pi, c["redline_rpm"]) for x in (0, 10, 20)]
        out.append((i + 1, rpm))
    return out, kw, fast


def near(p):
    """dB(A) of the exhaust 0.5 m from the mouth."""
    f, q = M.psd(p.ch["src_tips"], p.sr, 8192)
    return M.db(np.sum(q * 10 ** (M.a_weight(f) / 10)) * f[1] * 4) - M.db(4e-10)


def level(p):
    f = None
    tot, per = 0.0, {}
    for s, h in SOURCES.items():
        x = p.ch["src_" + s]
        f, q = M.psd(x, p.sr, 8192)
        e = np.sum(q * 10 ** (M.a_weight(f) / 10) * ground(f, h)) * f[1]
        per[s] = e
        tot += e
    return M.db(tot) - M.db(4e-10), {s: M.db(e + 1e-30) - M.db(4e-10) for s, e in per.items()}


def main():
    exe = A.probe_exe()
    fleet = json.load(open(os.path.join(H, "docs", "presets.json"), encoding="utf-8"))
    cars = (sys.argv[1] if len(sys.argv) > 1 else "ek9,ep3,a3,2,gdb,fk8").split(",")
    with ThreadPoolExecutor(int(os.environ.get("V2_JOBS", "6"))) as ex:
        jobs = {}
        for c in cars:
            d, kw, fast = drive(fleet[c])
            shut = ex.submit(A.Point, exe, c, round(0.75 * 0.95 * fleet[c]["redline_rpm"]), 0.0, 1.0)
            jobs[c] = (kw, fast, shut, [(g, [(r, ex.submit(A.Point, exe, c, r, 1.0, 1.0)) for r in rs]) for g, rs in d])
        for c, (kw, fast, shut, gears) in jobs.items():
            best, words = [], []
            for g, pts in gears:
                r, (l, per) = max(((r, level(p.result())) for r, p in pts), key=lambda a: a[1][0])
                top = sorted(per.items(), key=lambda a: -a[1])[:3]
                best.append(l)
                words.append("gear %d %d-%d rpm: %.1f at %d (%s)" % (g, pts[0][0], pts[-1][0], l, r, ", ".join("%s %.0f" % t for t in top)))
            lim = 75 if fast else 74
            print("%-7s %4.0f kW  %5.1f dB(A), limit %d, over by %5.1f | lift, 0.5 m: %5.1f | %s" % (c, kw, np.mean(best), lim, np.mean(best) - (lim - 2), near(shut.result()), "; ".join(words)), flush=True)


if __name__ == "__main__":
    main()
