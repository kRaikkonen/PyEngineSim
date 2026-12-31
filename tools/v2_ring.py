"""How much a sound rings: "dry" against "reverberant", by numbers, for a
recording or a render whose gain and microphone nobody knows.

    python tools/v2_ring.py --selftest
    python tools/v2_ring.py car.wav --from 4 --to 9.5 --cyl 12 --rpm 5000,6500

Four measures, each checked on signals of known decay by --selftest:

  sweep_echo()  While the speed climbs, every engine order is a slow chirp.
                What arrives late arrives at the pitch the engine had THEN: an
                echo of lag T stands beside its line, on the side the pitch
                came from, k r' T away.  Correlating the sound with the order
                as it was T ago gives the energy at each lag, just as a sweep
                measurement of a room does.  Uneven combustion, gain riding,
                clipping and unsteady speed put equal energy on BOTH sides, and
                noise does so too; so the other side ("negative lag") is the
                error of the measure, and is taken off.  Blind to microphone
                colour and to gain.  Needs a pull that sweeps an
                order by some 100 Hz and a speed that climbs smoothly: when the
                error side is not 10 dB under the direct, it says nothing.
  falls()       The steepest falls of level.  A place that rings holds the
                level up.  Over 60 ms a noisy sound falls by chance as well: a
                stop in a room of T60 0.15 / 0.3 / 0.8 s reads 0.13 / 0.23 /
                0.30 s.  Good for comparing two sounds, not for naming a room.
  gap_depth()   How far the band envelope sinks between pulses.  Noise fills
                gaps as reverberation does: only a lower bound of dryness.
  fixed_lags()  Echo lags that stay put in ms while the engine's own period
                moves (cepstrum of the smoothed long-term spectrum).
"""
import argparse
import os
import sys

import numpy as np
from scipy import signal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import v2_measure as M  # noqa: E402

BINS = [(20, 50), (50, 100), (100, 200)]                       # ms
BANDS = [(200, 500), (500, 1000), (1000, 2000), (2000, 4000)]  # Hz


def db(p):
    return 10 * np.log10(np.maximum(p, 1e-12))


# --------------------------------------------------------- the crank's angle
def _line(x, sr, turns, k, wide, fs=400):
    """Order k brought down to 0 Hz and thinned out to `fs`; samples stand at
    0, q, 2q .. (q = sr / fs)."""
    q = int(sr // fs)
    half = 3 * q
    h = signal.firwin(2 * half + 1, 0.36 * fs, fs=sr)
    y = signal.upfirdn(h, x * np.exp(-2j * np.pi * k * turns), 1, q)[half // q:]
    y = y[: (len(x) + q - 1) // q]
    if wide < 0.36 * fs:
        g = signal.firwin(int(4 * fs / wide) | 1, wide, fs=fs)
        y = signal.fftconvolve(y, g, "same") if len(y) >= len(g) else signal.fftconvolve(y, g)[len(g) // 2:][: len(y)]
    return y


def follow(x, sr, t, rpm, orders, knot=0.30, rounds=5):
    """Turns of the crank at every sample, from a rough rpm track, by the phase
    of the given (strong) orders.  A smooth curve with a knot every `knot` s:
    it must not follow an echo's beating."""
    n = len(x)
    tt = np.arange(n) / sr
    turns = np.cumsum(np.interp(tt, t, rpm)) / 60 / sr
    knots = max(int(tt[-1] / knot), 2)
    from scipy.interpolate import LSQUnivariateSpline as Spline
    for r in range(rounds):
        use = orders[: max(1, int(np.ceil(len(orders) * (r + 1) / rounds)))]
        num = den = 0
        for k in use:
            y = _line(x, sr, turns, k, [14, 9, 6, 5, 5][min(r, 4)])
            y = y / (np.sqrt(np.mean(np.abs(y) ** 2)) + 1e-30)
            # rotation from sample to sample, so that a lost turn does no harm
            d = y[1:] * np.conj(y[:-1])
            s = signal.windows.hann(41 if r < 2 else 81)
            d = np.convolve(d, s / s.sum(), "same")
            g = np.abs(d)
            num = num + np.angle(d) / (2 * np.pi * k) * g * k * k
            den = den + g * k * k
        slip = np.r_[0, np.cumsum(num / np.maximum(den, 1e-12))]
        td = np.arange(len(slip)) * (sr // 400) / sr
        w = np.sqrt(np.r_[den[:1], den])
        c = np.linspace(td[0], td[-1], knots + 1)[1:-1]
        turns = turns + Spline(td, slip, c, w=w / w.max(), k=3)(tt)
    return turns


# --------------------------------------------------------- echo of a sweep
def sweep_echo(x, sr, turns, orders, lag=0.25, lobe=0.02):
    """Energy per lag of every order, re its own direct sound.
    -> lags (s), {order: (energy at each lag, mean Hz, swept Hz)}."""
    n = len(x)
    tau = np.arange(-lag, lag + 1e-9, 0.001)
    q = int(sr // 400)
    at = np.arange(0, n, q)
    w = signal.windows.hann(len(at))
    grid = np.arange(n)
    rate = np.gradient(turns) * sr
    # by how many turns the engine was behind, `lag` ago.  Before the window it
    # did not exist: the angle is carried on with the speed it had
    p = at[None, :] - tau[:, None] * sr
    then = np.interp(p, grid, turns)
    then = np.where(p < 0, turns[0] + p * rate[0] / sr, then)
    then = np.where(p > n - 1, turns[-1] + (p - n + 1) * rate[-1] / sr, then)
    behind = turns[at][None, :] - then
    climb = np.mean(rate) / np.mean(np.gradient(rate) * sr)
    out = {}
    # half orders in turn: the phasor of one is that of the last, turned on
    half = np.exp(1j * np.pi * behind).astype(np.complex64)
    now, was = np.ones_like(half), 0
    for k in sorted(orders):
        while was < round(2 * k):
            now, was = now * half, was + 1
        f = k * rate
        swept = abs(f[int(.9 * n)] - f[int(.1 * n)])
        # the direct sound's own width in lag must fit into the lobe
        if swept * lobe < 1.6 or f.max() > 0.4 * sr:
            continue
        y = _line(x, sr, turns, k, 150)[: len(at)] * w
        e = np.abs(now @ y.astype(np.complex64)).astype(float) ** 2
        # up to where the neighbour half order comes in
        out[k] = (e / e[np.abs(tau) <= lobe].sum(), float(f.mean()), float(swept), 0.5 / k * abs(climb))
    return tau, out


ALL = (200, 4000)


def late(tau, lines, bins=BINS, bands=BANDS + [ALL]):
    """Late energy re direct (dB) per lag range and band, the mirror side
    taken off -> rows (band, bin, dB, error side dB, lines used).  `dB` is nan
    when the late side does not stand over the error by twice the scatter."""
    rows = []
    for a, b in bands:
        for lo, hi in bins:
            p, m = [], []
            for k, (e, f, _, reach) in lines.items():
                if a <= f < b and reach > hi / 1000 * 1.25:
                    p.append(e[(tau >= lo / 1e3) & (tau < hi / 1e3)].sum())
                    m.append(e[(tau <= -lo / 1e3) & (tau > -hi / 1e3)].sum())
            if len(p) < 2:
                rows.append(((a, b), (lo, hi), np.nan, np.nan, np.nan, len(p)))
                continue
            p, m = np.array(p), np.array(m)
            # speckle: a line's scatter grows with what stands beside it, so weak
            # lines, which sit in noise, count for little
            w = 1 / (m + 0.01) ** 2
            d = np.sum(w * (p - m)) / w.sum()
            se = np.sqrt(np.sum(w ** 2 * (p - m - d) ** 2)) / w.sum()
            rows.append(((a, b), (lo, hi), db(d) if d > 2 * se else np.nan, db(np.sum(w * m) / w.sum()),
                         db(max(d, 0) + 2 * se), len(p)))
    return rows


# ------------------------------------------------------------------- falls
def envelope(x, sr, band, step=0.002, span=0.010):
    """Band level (dB) every `step` s, over `span`."""
    s = signal.butter(4, band, "band", fs=sr, output="sos")
    y = signal.sosfiltfilt(s, x) ** 2
    n = int(span * sr)
    c = np.r_[0, np.cumsum(y)]
    i = np.arange(0, len(y) - n, int(step * sr))
    return (i + n / 2) / sr, db((c[i + n] - c[i]) / n)


def falls(x, sr, band, over=0.06):
    """The steepest falls -> (median T60 of the three steepest in s, their
    times, drop in dB).  Regression over `over` s, at least 6 dB down."""
    t, e = envelope(x, sr, band)
    n = int(over / 0.002)
    u = np.arange(n) * 0.002
    u = u - u.mean()
    slope = np.convolve(e, u[::-1], "valid") / np.sum(u ** 2)
    got = []
    s = slope.copy()
    for _ in range(3):
        i = int(np.argmin(s))
        got.append((-60 / min(s[i], -1e-3), t[i] + over / 2, e[i] - e[i + n - 1]))
        s[max(0, i - int(.3 / .002)): i + int(.3 / .002)] = 0
    return got


# --------------------------------------------------------------------- gaps
def gap_depth(x, sr, band, smooth=0.0004):
    """Peaks over valleys of the band envelope: 90th less 10th percentile, dB,
    inside windows of 60 ms (the median window)."""
    s = signal.butter(4, band, "band", fs=sr, output="sos")
    e = np.abs(signal.hilbert(signal.sosfiltfilt(s, x))) ** 2
    n = max(int(smooth * sr), 1)
    e = np.convolve(e, np.ones(n) / n, "same")
    h = int(0.06 * sr)
    e = e[: len(e) // h * h].reshape(-1, h)
    return float(np.median(db(np.percentile(e, 90, 1)) - db(np.percentile(e, 10, 1))))


# --------------------------------------------------------------- fixed lags
def fixed_lags(x, sr, lo=300, hi=6000, first=1.0, last=60.0):
    """Echoes that keep their lag while the engine moves: the mean log
    spectrum over the section, transformed again.  -> lag (ms), height."""
    n = 16384
    f, t, s = signal.stft(x, sr, "hann", n, n * 7 // 8)
    L = np.log(np.abs(s) ** 2 + 1e-16)
    use = (f >= lo) & (f < hi)
    m = L[use].mean(1)
    m = signal.detrend(m) * signal.windows.hann(use.sum())
    pad = 1 << 16
    c = np.abs(np.fft.rfft(m, pad))
    q = np.fft.rfftfreq(pad, f[1]) * 1000
    i = (q >= first) & (q < last)
    return q[i], c[i] / np.median(c[i])


def analyse(x, sr, cyl, span, top=4000, lead=None, turns=None):
    """All of it for one section of a pull."""
    if turns is None:
        t, rpm, _ = M.find_rpm(x, sr, span[0], span[1], cyl / 2)
        r = np.polyval(np.polyfit(t, rpm, 3), t)
        lead = lead or cyl / 2
        turns = follow(x, sr, t, r, [lead, 2 * lead, 3 * lead, 4 * lead])
    f = np.gradient(turns) * sr
    ks = np.arange(1, int(2 * top / f.mean()) + 1) / 2
    tau, lines = sweep_echo(x, sr, turns, ks)
    return dict(turns=turns, rpm=(60 * f[int(.05 * len(f))], 60 * f[int(.95 * len(f))]), tau=tau, lines=lines,
                late=late(tau, lines), falls={b: falls(x, sr, b) for b in BANDS + [ALL]},
                gap={b: gap_depth(x, sr, b) for b in BANDS + [(4000, 8000), ALL]}, lags=fixed_lags(x, sr))


def show(name, a, out=print):
    out("== %s: %.0f -> %.0f rpm, %d lines" % ((name,) + a["rpm"] + (len(a["lines"]),)))
    for b in BANDS + [ALL]:
        r = [v for v in a["late"] if v[0] == b]
        out("  %4d-%-4d Hz late energy re direct: " % b + "  ".join(
            "%d-%d ms %s (under %.0f; error side %.0f, %d lines)" % (
                v[1] + ("%5.1f" % v[2] if v[2] == v[2] else "  -  ", v[4], v[3], v[5])) for v in r)
            + " | steepest fall T60 < %.2f s | gaps %.1f dB" % (min(q[0] for q in a["falls"][b]), a["gap"][b]))
    q, c = a["lags"]
    pk = signal.find_peaks(c, distance=20)[0]
    pk = pk[np.argsort(-c[pk])][:5]
    out("  lags that keep their ms: " + ", ".join("%.1f ms (%.1f)" % (q[i], c[i]) for i in pk))


# --------------------------------------------------------------- known sounds
def engine(sr, secs, r0, r1, cyl, seed=1, scatter=0.12, jitter=0.0005, noise=0.05):
    """A pull of exponentially decaying noise-free pulses, cylinders unequal,
    cycles scattering, speed trembling, wind on top."""
    rng = np.random.default_rng(seed)
    n = int(secs * sr)
    t = np.arange(n) / sr
    r = r0 + (r1 - r0) * t / secs
    b = signal.butter(2, [2, 25], "band", fs=sr, output="sos")
    j = signal.sosfilt(b, rng.standard_normal(n))
    r = r * (1 + jitter * j / j.std())
    ph = np.cumsum(r) / 60 / sr * cyl / 2
    x = np.zeros(n + 1000)
    own = 1 + 0.15 * rng.standard_normal(cyl)
    m = signal.lfilter(*signal.butter(2, 60, fs=2000), rng.standard_normal(int(ph[-1]) + 2))
    for i in range(1, int(ph[-1])):
        s = np.searchsorted(ph, i)
        fr = (i - ph[s - 1]) / (ph[s] - ph[s - 1])
        a = own[i % cyl] * (1 + scatter * rng.standard_normal())
        # band-limited step: a decaying burst of 0.5 ms
        u = (np.arange(200) - fr) / sr
        x[s: s + 200] += a * np.where(u > 0, np.exp(-u / 0.0004), 0)
    x = signal.sosfiltfilt(signal.butter(2, [80, 9000], "band", fs=sr, output="sos"), x[:n])
    return x + noise * x.std() * rng.standard_normal(n), t, r


def tail(sr, t60, level, start=0.0, seed=5):
    """Direct sound and a diffuse exponential tail whose energy is `level` dB."""
    rng = np.random.default_rng(seed)
    n = int(1.2 * t60 * sr)
    h = rng.standard_normal(n) * 10 ** (-3 * np.arange(n) / sr / t60)
    h[: int(start * sr)] = 0
    h *= np.sqrt(10 ** (level / 10) / np.sum(h ** 2))
    h[0] += 1
    return h


def selftest():
    sr, bad = 48000, 0

    def check(what, ok, text):
        nonlocal bad
        bad += not ok
        print("%-72s %s\n      %s" % (what, "ok" if ok else "WRONG", text), flush=True)

    for name, r0, r1, secs, cyl in (("six, quick pull", 3900, 6100, 2.5, 6), ("V12, slow pull", 5700, 6040, 5.5, 12),
                                    ("V10, F1", 17000, 18200, 2.7, 10)):
        dry, t, r = engine(sr, secs, r0, r1, cyl)
        span = (0.8 * r0, 1.2 * r1)
        for t60, lev in ((None, None), (0.15, -10), (0.5, -6), (0.5, -16), (1.0, -10)):
            h = np.ones(1) if t60 is None else tail(sr, t60, lev)
            x = signal.fftconvolve(dry, h)[: len(dry)]
            # a riding gain and a microphone's colour change nothing
            x = x * (1 + 0.3 * np.sin(2 * np.pi * 1.3 * t))
            x = signal.lfilter([1, -0.6], [1, -0.2], x)
            a = analyse(x, sr, cyl, span)
            got = []
            for b, bn, v, m, up, k in a["late"]:
                if t60 is None:
                    want = -99
                else:
                    d = lambda z: 10 ** (-6 * z / 1000 / t60)
                    want = lev + db(d(bn[0]) - d(bn[1]))
                got.append((b, bn, v, want, m, up, k))
            line = "  ".join("%s/%d:%s(%.0f)<%.0f" % (b[0], bn[0], "%.0f" % v if v == v else "-", w, up)
                             for b, bn, v, w, m, up, k in got if k > 1)
            if t60 is None:
                # what this pull shows without any echo: nothing under it counts
                floor = {(b, bn): up for b, bn, _, _, _, up, _ in got}
                ok = all(up < -14 for *_, up, k in got if k > 1)
            else:
                e = [v - w for b, bn, v, w, _, _, _ in got if v == v and w > floor[b, bn]]
                ok = len(e) == 0 or abs(np.median(e)) < 3
            check("%s, T60 %s s, %s dB: measured (true)" % (name, t60, lev), ok, line)
    # a sound that stops in a room dies at the room's rate, and no faster
    rng = np.random.default_rng(3)
    z = rng.standard_normal(2 * sr) * (np.arange(2 * sr) < sr)
    hiss = 0.01 * rng.standard_normal(2 * sr)
    for t60 in (0.15, 0.3, 0.8):
        got = min(q[0] for q in falls(signal.fftconvolve(z, tail(sr, t60, 20))[: 2 * sr] + hiss, sr, (500, 1000)))
        check("steepest fall in a room of T60 %.2f s, s" % t60, 0.35 < got / t60 < 1.1, "%.2f" % got)
    # gaps fill up with the late energy
    dry, t, r = engine(sr, 2.0, 5000, 5000, 6, noise=0.003)
    g = [gap_depth(signal.fftconvolve(dry, h)[: len(dry)], sr, (2000, 4000))
         for h in (np.ones(1), tail(sr, .5, -20), tail(sr, .5, -14), tail(sr, .5, -8))]
    check("gaps at 2-4 kHz: dry, and with -20, -14, -8 dB of tail, dB", bool(np.all(np.diff(g) < -0.5)), " ".join("%.1f" % v for v in g))
    # an echo that keeps its ms is told from the engine's own periods
    dry, t, r = engine(sr, 2.5, 3900, 6100, 6)
    h = np.zeros(400)
    h[0], h[350] = 1, 0.4
    q, c = fixed_lags(signal.fftconvolve(dry, h)[: len(dry)], sr)
    q0, c0 = fixed_lags(dry, sr)
    i = np.argmax(c * (q > 3))
    check("echo at 7.29 ms: found lag, its height, height without it", abs(q[i] - 7.29) < 0.1 and c[i] > 3 * c0[i],
          "%.2f ms, %.1f, %.1f" % (q[i], c[i], c0[i]))
    print("%d wrong" % bad)
    return bad


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("files", nargs="*")
    p.add_argument("--selftest", action="store_true")
    p.add_argument("--from", dest="t0", type=float, default=0.0)
    p.add_argument("--to", dest="t1", type=float, default=1e9)
    p.add_argument("--cyl", type=int, default=12)
    p.add_argument("--rpm", default="2000,8000")
    a = p.parse_args()
    if a.selftest:
        sys.exit(1 if selftest() else 0)
    for f in a.files:
        x, sr = M.load(f)
        x = x[int(a.t0 * sr): int(min(a.t1, len(x) / sr) * sr)]
        show(os.path.basename(f), analyse(x, sr, a.cyl, [float(v) for v in a.rpm.split(",")]))


if __name__ == "__main__":
    main()
