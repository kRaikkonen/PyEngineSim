"""The way from a source on the car to the ears, in numbers: what comes when, how
fine the transfer function is structured, how alike the two ears are.

    python tools/v2_ways.py a3 aven --view chase --src tip0,pipe,block [--exe ways.exe] [--from hz]

Runs v2/target/release/examples/ways (a click on one source at a time).
  0-1 .. 20-50 ms   energy after the first arrival, dB re all of it
  fine              standard deviation (dB) of the level round its third-octave
                    mean, 200 Hz - 5 kHz
  peak              highest point over its own third, dB, same range
  ears              coherence of the two ears' transfer functions per octave
                    (250, 500, 1k, 2k, 4k), best common delay taken out
"""
import argparse
import json
import os
import subprocess
import sys

import numpy as np

H = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
THIRDS = [63, 125, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 3150, 5000, 8000]


def ways(exe, car, view, sr=48000, secs=0.4):
    r = subprocess.run([os.path.abspath(exe), car, view, str(sr), str(secs)], capture_output=True)
    if r.returncode:
        sys.exit(r.stderr.decode())
    head, body = r.stdout.split(b"\n", 1)
    h = json.loads(head)
    x = np.frombuffer(body, np.float32).astype(float).reshape(len(h["names"]), -1, 2)
    return h["sr"], dict(zip(h["names"], x))


def spectrum(y, sr):
    n = max(1 << 16, len(y))
    return np.fft.rfftfreq(n, 1 / sr), np.fft.rfft(y, n, axis=0)


def third(f, h, q):
    s = (f > q / 2 ** (1 / 6)) & (f < q * 2 ** (1 / 6))
    return 10 * np.log10((abs(h[s]) ** 2).mean() + 1e-30)


def fine(f, h, lo=200.0, hi=5000.0):
    """(sd, highest) of the level re its third-octave mean, dB, on a log axis."""
    g = np.geomspace(lo / 1.13, hi * 1.13, 1600)
    p = np.interp(g, f, abs(h) ** 2)
    k = int(round(np.log(2 ** (1 / 3)) / np.log(g[1] / g[0]))) | 1
    m = np.convolve(p, np.ones(k) / k, "same")
    s = (g > lo) & (g < hi)
    d = 10 * np.log10((p[s] + 1e-30) / (m[s] + 1e-30))
    return d.std(), d.max()


def shares(y, sr, edges=(0, 1, 5, 20, 50)):
    e = (y ** 2).sum(axis=1)
    i0 = int(np.argmax(e > 1e-3 * e.max()))
    all_ = e.sum()
    return [10 * np.log10(e[i0 + int(a * 1e-3 * sr):i0 + int(b * 1e-3 * sr)].sum() / all_ + 1e-9) for a, b in zip(edges, edges[1:])]


def alike(f, a, b, bands=(250, 500, 1000, 2000, 4000)):
    out = []
    for q in bands:
        s = (f > q / 2 ** 0.5) & (f < q * 2 ** 0.5)
        x = a[s] * np.conj(b[s])
        t = np.linspace(-1e-3, 1e-3, 161)
        best = abs(np.exp(2j * np.pi * np.outer(t, f[s])) @ x).max()
        out.append(best / np.sqrt((abs(a[s]) ** 2).sum() * (abs(b[s]) ** 2).sum()))
    return out


def main():
    a = argparse.ArgumentParser()
    a.add_argument("cars", nargs="+")
    a.add_argument("--view", default="chase")
    a.add_argument("--src", default="tip0,tips,pipe,gearbox,block,intake")
    a.add_argument("--exe", default=os.path.join(H, "v2/target/release/examples/ways.exe" if os.name == "nt" else "v2/target/release/examples/ways"))
    a.add_argument("--sr", type=int, default=48000)
    a.add_argument("--hedge", action="store_true", help="keep what comes after 12 ms (hedges and houses)")
    o = a.parse_args()
    print("%-7s%-8s ms 0-1   1-5  5-20 20-50 | fine peak | ears 250 500 1k 2k 4k   |" % ("car", "from") + "".join("%6g" % t for t in THIRDS))
    for car in o.cars:
        sr, x = ways(o.exe, car, o.view, o.sr)
        for s in o.src.split(","):
            y = x[s]
            if not np.any(y):
                continue
            sh = shares(y, sr)
            if not o.hedge:
                i0 = int(np.argmax((y ** 2).sum(axis=1) > 1e-3 * (y ** 2).sum(axis=1).max()))
                y = y[:i0 + int(0.012 * sr)]
            f, h = spectrum(y, sr)
            d = fine(f, h[:, 0])
            print("%-7s%-8s" % (car, s) + "".join("%6.1f" % q for q in sh) + " | %4.1f %4.1f | " % d
                  + " ".join("%.2f" % q for q in alike(f, h[:, 0], h[:, 1])) + "   |" + "".join("%6.1f" % third(f, h[:, 1], q) for q in THIRDS))


if __name__ == "__main__":
    main()
