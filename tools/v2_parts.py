"""Single parts of the exhaust on a stand without reflections: transmission loss
and own noise, octave by octave.

    python tools/v2_parts.py a3 [--flow 0.55] [--throat 3 --gate 1] [--sr 48000]

Runs the ignored unit test `exhaust::stand::parts` of v2/gas (exhaust_stand.rs).
--flow: share of the rated flow; --throat, --gate: turbine and open wastegate, cm^2.
"""
import argparse
import os
import subprocess
import tempfile

import numpy as np

H = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BANDS = ((88, 177), (177, 354), (354, 707), (707, 1414), (1414, 2828), (2828, 5657), (5657, 11314))
PARTS = "turbine turbine_gate cat gpf pipe box1 box2".split()


def psd(x, sr, n=4096):
    w = np.hanning(n)
    f = np.lib.stride_tricks.sliding_window_view(x, n)[::n // 2]
    return np.fft.rfftfreq(n, 1 / sr), np.fft.rfft((f - f.mean(1, keepdims=True)) * w)


def main():
    a = argparse.ArgumentParser()
    a.add_argument("car", nargs="?", default="a3")
    a.add_argument("--flow", default="0.55")
    a.add_argument("--throat", default="3")
    a.add_argument("--gate", default="1")
    a.add_argument("--sr", default="48000")
    a = a.parse_args()
    d = tempfile.mkdtemp(prefix="v2parts", dir=os.path.join(H, "v2", "target"))
    env = dict(os.environ, V2_PARTS=d, V2_CAR=a.car, V2_FLOW=a.flow, V2_THROAT=a.throat, V2_GATE=a.gate, V2_SR=a.sr)
    r = subprocess.run("cargo test --release -q -p v2-gas --lib parts -- --ignored".split(), cwd=os.path.join(H, "v2"), env=env, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(r.stdout + r.stderr)
    print("%s, %s of rated flow, %s Hz" % (a.car, a.flow, a.sr))
    print("%-14s %-16s" % ("octave, Hz", ""), " ".join("%6d" % round((lo * hi) ** .5) for lo, hi in BANDS))
    for p in PARTS:
        name = os.path.join(d, "%s_%s_%s.bin")
        if not os.path.exists(name % (a.car, p, "loss")):
            continue
        x = np.fromfile(name % (a.car, p, "loss"))
        sr, t, flow, area, ya, yb = x[:6]
        s, g = np.split(x[8:], 2)
        f, S = psd(s, sr, int(4096 * sr / 48000))
        _, G = psd(g, sr, int(4096 * sr / 48000))
        h = np.abs((G * S.conj()).mean(0) / (np.abs(S) ** 2).mean(0)) ** 2 * yb / ya
        c = np.sqrt(1.33 * 287 * t)
        u = flow * 287 * t / 1.05e5 / area
        print("%-14s TL dB  u %3.0f m/s " % (p, u), " ".join("%6.1f" % (-10 * np.log10(h[(f >= lo) & (f < hi)].mean())) for lo, hi in BANDS))
        x = np.fromfile(name % (a.car, p, "noise"))
        g = np.split(x[8:], 2)[1]
        f, G = psd(g, sr, int(4096 * sr / 48000))
        w = np.hanning(int(4096 * sr / 48000))
        q = (np.abs(G) ** 2).mean(0) * 2 / (len(w) * (w ** 2).sum())
        rho_c = 1.05e5 / (287 * t) * c
        print("%-14s own noise, dB(W)" % "", " ".join("%6.1f" % (10 * np.log10(q[(f >= lo) & (f < hi)].sum() * area / rho_c * 1e12 + 1e-9)) for lo, hi in BANDS))
        for k in ("loss", "noise"):
            os.remove(name % (a.car, p, k))
    os.rmdir(d)


if __name__ == "__main__":
    main()
