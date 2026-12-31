"""What the way from a source to the ear does to a sound, two builds side by side.

    python tools/v2_paths.py <paths.exe before> <paths.exe after> car,car [--sources block,header] [--views chase]

paths.exe: cargo build --release -p v2-voice --example paths.  Per car, view,
source: level (A-weighted, for a source falling 4 dB/octave above 250 Hz), octave
levels, energy 0-1, 1-5, 5-20, 20-50 ms after the first arrival (dB re all),
fine structure (standard deviation in dB of the response round its 1/3-octave
mean, 200 Hz-5 kHz, seen through 1/24 octave), the highest peak over its third,
coherence of the ears per octave (over 1/3-octave windows of the response), the
strongest regular echo (autocorrelation of the whitened response, 0.5-20 ms).
The street is left out by looking at the first 35 ms only.
"""
import os
import subprocess
import sys

import numpy as np

SR, N = 48000, 16384
VIEWS = ("chase", "cabin", "bay")


def aw(f):
    f = np.maximum(f, 1.0)
    return 20 * np.log10(12194**2 * f**4 / ((f * f + 20.6**2) * np.sqrt((f * f + 107.7**2) * (f * f + 737.9**2)) * (f * f + 12194**2))) + 2


def load(exe, car):
    o = subprocess.run([os.path.abspath(exe), car], capture_output=True, check=True).stdout
    i = o.index(b"\n")
    names = o[:i].decode().split()
    return names, np.frombuffer(o[i + 1:], np.float32).reshape(3, len(names), N, 2).astype(float)


def look(h):
    e = (h**2).sum(1)
    t0 = int(np.argmax(e > 1e-3 * e.max()))
    h = h[t0:t0 + int(0.035 * SR)] if t0 + 1700 < N else h[t0:]
    e = (h**2).sum(1)
    ms = lambda a, b: 10 * np.log10(e[int(a * 48):int(b * 48)].sum() / e.sum() + 1e-9)
    n = 1 << 16
    H = np.fft.rfft(h, n, axis=0)
    f = np.fft.rfftfreq(n, 1 / SR)
    P = np.abs(H) ** 2
    src = 10 ** ((aw(f) - 4 * np.maximum(np.log2(np.maximum(f, 1) / 250), 0)) / 10) / np.maximum(f, 20)
    # constant power per third below 250, falling above
    lev = 10 * np.log10((P.mean(1) * src)[(f > 40) & (f < 10000)].sum() / src[(f > 40) & (f < 10000)].sum())
    band = lambda a, b: P[(f >= a) & (f < b)].mean(0)
    octs = [10 * np.log10(band(c / 2**.5, c * 2**.5).mean() + 1e-20) for c in (63, 125, 250, 500, 1000, 2000, 4000, 8000)]
    c24 = 200 * 2 ** (np.arange(0, 24 * np.log2(25) + 1) / 24)
    fine = np.array([band(c * 2 ** (-1 / 48), c * 2 ** (1 / 48))[0] for c in c24])
    third = np.array([band(c * 2 ** (-1 / 6), c * 2 ** (1 / 6))[0] for c in c24])
    d = 10 * np.log10(fine / third)
    coh = []
    for c in (250, 500, 1000, 2000, 4000):
        q = (f >= c / 2**.5) & (f < c * 2**.5)
        # the lag between the ears is no loss of likeness: best over +-1 ms
        X = H[q, 0] * np.conj(H[q, 1])
        w = max(abs((X * np.exp(2j * np.pi * f[q] * l / SR)).sum()) for l in range(-48, 49, 1))
        coh.append(w / np.sqrt(P[q, 0].sum() * P[q, 1].sum()))
    # regular echoes: autocorrelation of the response with its colour taken out
    sm = np.interp(f, c24, third)
    q = (f > 300) & (f < 6000)
    r = np.fft.irfft(np.where(q, P[:, 0] / sm, 0.0))
    r = np.abs(r[: SR // 50]) / r[0]
    k = 24 + int(np.argmax(r[24:]))
    return lev, octs, [ms(0, 1), ms(1, 5), ms(5, 20), ms(20, 35)], d.std(), d.max(), coh, (r[k], k / 48)


def main():
    a = sys.argv[1:]
    opt = lambda n, d: a[a.index(n) + 1].split(",") if n in a else d
    src, views = opt("--sources", ["block"]), opt("--views", VIEWS)
    for car in a[2].split(","):
        L = [load(x, car) for x in a[:2]]
        for v in views:
            for s in src:
                for tag, (names, x) in zip(("before", "after "), L):
                    h = x[VIEWS.index(v), names.index(s)]
                    if not h.any():
                        continue
                    lev, o, e, sd, pk, coh, (rr, lag) = look(h)
                    print("%-6s%-6s%-9s%s %6.1f | %s | ms %s | sd %4.1f pk %4.1f | coh %s | echo %.2f at %4.1f"
                          % (car, v, s, tag, lev, " ".join("%5.1f" % q for q in o), " ".join("%5.1f" % q for q in e), sd, pk, " ".join("%.2f" % q for q in coh), rr, lag))


if __name__ == "__main__":
    main()
