"""The solution of tools/v2_tail.py written as returns, for v2/voice/src/tail.rs.

    python tools/v2_tail.py --out v2/target/s/tail_main.npz
    python tools/v2_tail.py --without saloon --out v2/target/s/tail_low.npz
    python tools/v2_tail.py --without hatch --out v2/target/s/tail_hatch.npz
    python tools/v2_tail_fit.py v2/target/s/tail_main.npz v2/target/s/tail_low.npz v2/target/s/tail_hatch.npz [--write]

The straight way and the hard road's mirror are taken off the solution (that the
real road's mirror fades from 900 Hz is the scene's business); the rest is matched, 70 Hz to 1.8 kHz, by
N returns of a 1.5 kHz one-pole, one by one the best, then all together (with a
small penalty on size, so that no two big ones fight each other).  The row is
the FIRST run's; the other runs are solved cars it has never seen.  Prints per
mouth, ear and car the error in third octaves: as it was before tail.rs, now, and
with a row of that car's own; and how far each car is from the mean of all, which is
the error nobody can go below who does not know the tail.

Fitting one row to three cars at once was tried and dropped: returns that do not
agree in phase cancel in the average, and the hole over the road comes back.
"""
import argparse
import os
import re

import numpy as np

C = 343.0
SR = 48000.0
N, ROUGH = 14, 1500.0
B = [80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600]


def green(f, a, b):
    r = np.linalg.norm(np.subtract(a, b))
    return np.exp(-2j * np.pi * f / C * r) / r


def pole(f, fc):
    a = 1 - np.exp(-2 * np.pi * fc / SR)
    return a / (1 - (1 - a) * np.exp(-2j * np.pi * f / SR))


def third(f, h, q):
    s = (f > q / 2 ** (1 / 6)) & (f < q * 2 ** (1 / 6))
    return 10 * np.log10((abs(h[s]) ** 2).mean())


def scene(f, a, e, before=False, hard=False):
    """What scene.rs has without tail.rs; `before`: with the one guessed image;
    `hard`: over the mirror the solution has for a road."""
    y = green(f, a, e) + (1.0 if hard else 0.95 * pole(f, 900)) * green(f, a * [1, 1, -1], e)
    if before:
        l = pole(f, 900)
        y = y + 0.45 * (l - l * pole(f, 340)) * green(f, [a[0], a[1], -(a[2] + 0.28)], e)
    return y


def load(path):
    """Pressure at the ear per unit strength at the mouth: {(mouth, ear): (f, H, a, e)}"""
    d = np.load(path)
    dt = float(d["dt"])
    n = 1 << 15
    f = np.fft.rfftfreq(n, dt)
    pulse = np.fft.rfft(d["pulse"], n)
    out = {}
    for k, e in enumerate("lr"):
        if "car_" + e not in d:
            continue
        car, road = (np.fft.rfft(d["%s_%s" % (t, e)], n, axis=1) / (pulse * 2j * np.pi * np.maximum(f, 1)) for t in ("car", "road"))
        for i, m in enumerate(d["names"]):
            a, ear = d["places"][i], d["ears"][k]
            ideal = green(f, a, ear) + green(f, a * [1, 1, -1], ear)
            # the scale: the empty road against the formula, one number
            s = (f > 200) & (f < 1500)
            g = (road[i][s] * np.conj(ideal[s])).sum() / (abs(ideal[s]) ** 2).sum()
            h = car[i] / g
            # at the bottom the outer walls are no longer far away: there the
            # ratio of the two runs, and under 55 Hz the step of a front 1.7 m
            # wide (3 dB at 115 / 1.7 Hz, 6 dB per octave)
            low = np.clip((150 - f) / 50, 0, 1)
            ratio = np.where(f > 0, car[i] / np.where(abs(road[i]) > 0, road[i], 1), 1) * ideal
            h = h * (1 - low) + ratio * low
            u = (f / 67.0) ** 2
            step = ideal * 10 ** (6 * u / (1 + u) / 20)
            h = np.where(f < 55, step, h)
            out[str(m), e] = (f, h, a, ear)
    return out


def fit(f, h, a, e, lam=0.01):
    g = np.geomspace(25, 1800, 560)
    ways = np.arange(0.0, 4.2, 0.01)
    r0 = np.linalg.norm(a - e)
    t = (h - scene(f, a, e, hard=True)) * np.exp(2j * np.pi * f / C * r0) * r0
    t = np.interp(g, f, t.real) + 1j * np.interp(g, f, t.imag)
    w = 1 / np.array([10 ** (third(f, h, max(q, 40)) / 20) * r0 for q in g])
    w[g < 55] *= 0.5
    m = np.exp(-2j * np.pi * np.outer(g, ways) / C) * (pole(g, ROUGH) * w)[:, None]
    m, b = np.vstack([m.real, m.imag]), np.concatenate([(t * w).real, (t * w).imag])
    lam = lam * len(g)

    def solve(sel):
        q = m[:, sel]
        x = np.linalg.solve(q.T @ q + lam * np.eye(len(sel)), q.T @ b)
        r = b - q @ x
        return x, r, r @ r + lam * (x @ x)

    sel, r, size = [], b, np.sqrt((m ** 2).sum(0))
    for _ in range(N):
        s = abs(m.T @ r) / size
        for q in sel:
            s[abs(ways - ways[q]) < 0.05] = 0
        sel.append(int(np.argmax(s)))
        r = solve(sel)[1]
    for _ in range(4):
        for i in range(N):
            tries = []
            for c in range(max(sel[i] - 3, 0), min(sel[i] + 4, len(ways))):
                if min(abs(ways[c] - ways[z]) for j, z in enumerate(sel) if j != i) >= 0.045:
                    q = sel[:i] + [c] + sel[i + 1:]
                    tries.append((solve(q)[2], c))
            if tries:
                sel[i] = min(tries)[1]
    sel.sort()
    return ways[sel], solve(sel)[0]


def model(f, a, e, row, hard=False):
    r0 = np.linalg.norm(a - e)
    return scene(f, a, e, hard=hard) + pole(f, ROUGH) / r0 * sum(g * np.exp(-2j * np.pi * f / C * (r0 + w)) for w, g in zip(*row))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("runs", nargs="+")
    p.add_argument("--write", action="store_true")
    o = p.parse_args()
    cars = [load(r) for r in o.runs]
    keys = [(m, e) for m in ("mouth R", "mouth L") for e in "lr"]
    rows = {k: fit(*cars[0][k]) for k in keys}
    for k in keys:
        print(*k, "  thirds, dB       rms |" + "".join("%6d" % q for q in B))
        level = lambda f, y: np.array([third(f, y, q) for q in B])
        show = lambda x: "%4.1f |" % np.sqrt((x ** 2).mean()) + "".join("%6.1f" % v for v in x)
        mean = np.mean([level(c[k][0], c[k][1]) for c in cars], 0)
        for i, c in enumerate(cars):
            f, h, a, e = c[k]
            want = level(f, h)
            print("   %-24s" % os.path.basename(o.runs[i]), "    |" + "".join("%6.1f" % v for v in want))
            print("      before                 " + show(level(f, scene(f, a, e, True)) - want))
            print("      now                    " + show(level(f, model(f, a, e, rows[k])) - want))
            if i:
                print("      a row of its own       " + show(level(f, model(f, a, e, fit(f, h, a, e))) - want))
            print("      the cars' mean         " + show(mean - want))
        print("   " + " ".join("%.2f:%+.2f" % q for q in zip(*rows[k])))
    if o.write:
        text = "/// mouth right / left; left / right ear\nstatic RETURNS: [[Row; 2]; 2] = [\n"
        for m in ("mouth R", "mouth L"):
            text += "    [\n"
            for e in "lr":
                v = ["(%.2f, %.3f)" % q for q in zip(*rows[m, e])]
                text += "        [\n" + "".join("            " + ", ".join(v[j:j + 7]) + ",\n" for j in range(0, N, 7)) + "        ],\n"
            text += "    ],\n"
        text += "];\n"
        path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "v2/voice/src/tail.rs")
        src = open(path, encoding="utf8").read()
        src = re.sub(r"(// @table[^\n]*\n).*?(// @end)", lambda q: q.group(1) + text + q.group(2), src, flags=re.S)
        open(path, "w", encoding="utf8", newline="\n").write(src)


if __name__ == "__main__":
    main()
