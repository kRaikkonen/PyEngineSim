"""Measures engine sound: a WAV (or .npy), with or without the rpm log that
v2's renderer writes beside it.

    python tools/v2_measure.py car.wav [--log car.csv] [--png car.png]
    python tools/v2_measure.py a.wav b.wav            side by side
    python tools/v2_measure.py --selftest             the tool on known signals

Everything printed is defined in the function that computes it:
    orders()      level of each half engine order while the rpm moves
    bands()       1/3-octave levels (base 10, 25 Hz .. 16 kHz)
    shares()      energy below 200 / 500 Hz and above 2 / 5 kHz, centroid
    tone_noise()  energy on the half-order comb against energy between it
    cycles()      how far one engine cycle differs from the next
    rate_lines()  lines at multiples of any update rate a program may leave
    sections()    loudness per part of the drive (idle, full, overrun ...)
"""
import argparse
import csv
import os
import sys

import numpy as np
from scipy import signal
from scipy.io import wavfile


# ------------------------------------------------------------------ input
def load(path, sr=48000):
    """-> (mono float64, sr).  Integer WAVs are scaled to full scale = 1."""
    if path.endswith(".npy"):
        return np.load(path).astype(np.float64).reshape(-1), sr
    sr, x = wavfile.read(path)
    if x.dtype.kind == "i":
        x = x / float(np.iinfo(x.dtype).max)
    x = x.astype(np.float64)
    return (x.mean(1) if x.ndim > 1 else x), sr


def load_log(path):
    """The renderer's csv -> dict of arrays."""
    with open(path, encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    out = {k: np.array([float(r[k]) for r in rows]) for k in rows[0] if k != "part"}
    out["part"] = np.array([r["part"] for r in rows])
    return out


def db(p):
    return 10.0 * np.log10(np.maximum(p, 1e-30))


# --------------------------------------------------------------- spectrum
def psd(x, sr, n=8192):
    """Welch, one-sided, power per Hz (mean square = its integral)."""
    n = min(n, len(x))
    return signal.welch(x, sr, "hann", n, n // 2, detrend=False)


CENTRES = 1000.0 * 10.0 ** (np.arange(-16, 13) / 10.0)


def bands(x, sr):
    """1/3-octave mean-square levels, dB.  Bands above 0.45 sr are nan."""
    f, p = psd(x, sr, 32768)
    df = f[1]
    out = np.full(len(CENTRES), np.nan)
    for i, c in enumerate(CENTRES):
        a, b = c * 10 ** -0.05, c * 10 ** 0.05
        if b > 0.45 * sr:
            break
        # bins shared out by overlap, so that narrow low bands are not lumpy
        w = np.clip(np.minimum(f + df / 2, b) - np.maximum(f - df / 2, a), 0, df)
        out[i] = db(np.sum(p * w))
    return out


def shares(x, sr):
    """Shares of energy (20 Hz up), and the spectral centroid in Hz."""
    f, p = psd(x, sr)
    ok = f >= 20.0
    f, p = f[ok], p[ok]
    e = p.sum() or 1e-30
    return {
        "below_200": p[f < 200].sum() / e, "below_500": p[f < 500].sum() / e,
        "above_2k": p[f >= 2000].sum() / e, "above_5k": p[f >= 5000].sum() / e,
        "centroid": (f * p).sum() / e,
    }


def a_weight(f):
    f2 = np.maximum(f, 1e-3) ** 2
    r = 12194.0 ** 2 * f2 ** 2 / ((f2 + 20.6 ** 2) * np.sqrt((f2 + 107.7 ** 2) * (f2 + 737.9 ** 2)) * (f2 + 12194.0 ** 2))
    return 20 * np.log10(np.maximum(r, 1e-12)) + 2.0


def levels(x, sr):
    """(plain, A-weighted) rms level in dB re 1, and the crest factor in dB."""
    f, p = psd(x, sr)
    pa = p * 10 ** (a_weight(f) / 10)
    rms = np.mean(x ** 2)
    return db(rms), db(pa.sum() * f[1]), db(np.max(np.abs(x)) ** 2 / max(rms, 1e-30))


# ------------------------------------------------------- the engine's clock
def cycle_phase(n, sr, t, rpm, delay=0.0):
    """Engine cycles turned (720 deg each) at every sample, from the log."""
    r = np.interp(np.arange(n) / sr - delay, t, rpm)
    return np.cumsum(r) / 60.0 / 2.0 / sr


def resample_cycles(x, ph, per=1024):
    """x at `per` evenly spaced angles per engine cycle, low-passed first so
    that nothing folds: -> array (cycles, per)."""
    lo, hi = int(np.ceil(ph[0])), int(np.floor(ph[-1]))
    if hi - lo < 2:
        return np.zeros((0, per))
    grid = np.arange((hi - lo) * per) / per + lo
    at = np.interp(grid, ph, np.arange(len(x)))
    i = np.clip(at.astype(int), 1, len(x) - 3)
    u = at - i
    a, b, c, d = x[i - 1], x[i], x[i + 1], x[i + 2]
    y = b + u * (0.5 * (c - a) + u * (a - 2.5 * b + 2 * c - 0.5 * d + u * (1.5 * (b - c) + 0.5 * (d - a))))
    return y.reshape(-1, per)


def orders(x, sr, t, rpm, top=12.0, span=8):
    """Mean level (dB) of every half order up to `top` (orders are per crank
    turn) following the rpm; each value from windows of `span` cycles."""
    ph = cycle_phase(len(x), sr, t, rpm)
    # order `top` must stay well under half the angular sampling
    y = resample_cycles(signal.sosfiltfilt(signal.butter(4, 0.4, output="sos"), x), ph, 512)
    n = len(y) // span
    if n == 0:
        return np.zeros(0), np.zeros(0)
    z = y[: n * span].reshape(n, -1)
    w = signal.windows.hann(z.shape[1], sym=False)
    s = np.abs(np.fft.rfft(z * w, axis=1)) ** 2 * 2 / (w.sum() ** 2)
    k = np.arange(1, int(2 * top) + 1)          # half orders
    p = s[:, k * span] + s[:, k * span - 1] + s[:, k * span + 1]
    return k / 2.0, db(p.mean(0) / 1.5)          # hann spreads a line 1:1/4:1/4


def tone_noise(x, sr, t, rpm, lo=0.0, hi=1e9, span=16):
    """Energy on the half-order comb over the energy between its teeth, dB, in
    a frequency band.  `span` cycles per window: teeth are 3 bins wide, 16
    bins apart; the gaps are scaled up to the full width."""
    ph = cycle_phase(len(x), sr, t, rpm)
    per = 2048
    y = resample_cycles(x, ph, per)
    n = len(y) // span
    if n == 0:
        return np.nan
    z = y[: n * span].reshape(n, -1)
    w = signal.windows.hann(z.shape[1], sym=False)
    s = np.abs(np.fft.rfft(z * w, axis=1)) ** 2
    hz = np.arange(s.shape[1]) / span * np.mean(np.interp(np.arange(len(x)) / sr, t, rpm)) / 120.0
    use = (hz >= max(lo, 1e-9)) & (hz < min(hi, 0.4 * sr))
    k = np.arange(s.shape[1]) % span
    tooth = (k <= 1) | (k == span - 1)
    gap = (k >= 3) & (k <= span - 3)
    p = s.mean(0)
    a, b = p[use & tooth].sum(), p[use & gap].sum()
    noise_in_teeth = b * tooth[:span].sum() / gap[:span].sum()
    total_noise = b * span / gap[:span].sum()
    return db(max(a - noise_in_teeth, 1e-30) / max(total_noise, 1e-30))


def cycles(x, sr, t, rpm):
    """Cycle-to-cycle variation: rms of (cycle - mean of its 8 neighbours)
    over the rms of that mean, and the spread (std/mean) of the cycles' own
    rms.  0 = an organ."""
    y = resample_cycles(signal.sosfiltfilt(signal.butter(2, min(1500 / (sr / 2), 0.9), output="sos"), x),
                        cycle_phase(len(x), sr, t, rpm))
    if len(y) < 10:
        return np.nan, np.nan
    k = np.ones(9) / 8
    k[4] = 0
    m = np.apply_along_axis(lambda c: np.convolve(c, k, "valid"), 0, y)
    d = y[4:-4] - m
    r = np.sqrt((y ** 2).mean(1))
    return float(np.sqrt((d ** 2).mean() / (m ** 2).mean()) * np.sqrt(8 / 9)), float(r.std() / r.mean())


# -------------------------------------------------------- update-rate lines
def rate_lines(x, sr, rates=None, known=(), top=12000.0):
    """Lines standing at multiples of a program's own update rates.

    For each candidate rate: the median, over its first multiples up to `top`,
    of the line's height over the floor beside it.  A rate is suspicious when
    MOST of its multiples stand out, not when one does.  `known`: a frequency
    comb that belongs there (the half-order spacing in Hz); multiples within
    0.6 % of it are not counted.  -> [(rate, median dB, multiples counted)],
    worst first."""
    if rates is None:
        blocks = [16, 32, 64, 128, 256, 480, 512, 1024, 2048]
        rates = sorted({round(sr / b, 4) for b in blocks} | {60.0, 94.0, 100.0, 120.0, 200.0, 250.0, 500.0, 1000.0})
    n = min(len(x), int(8 * sr))
    f, p = signal.welch(x, sr, "blackmanharris", n, 0 if n == len(x) else n // 2)
    L, df = db(p), f[1]
    out = []
    for r in rates:
        h = []
        for k in range(1, int(min(top, 0.45 * sr) / r) + 1):
            if k > 40:
                break
            c = k * r
            if c < 30:
                continue
            if any(abs(c - round(c / g) * g) < max(0.006 * c, 6 * df) for g in known):
                continue
            i = int(round(c / df))
            near = np.r_[L[max(i - 40, 0): i - 6], L[i + 7: i + 41]]
            if len(near) > 10:
                h.append(L[i - 2: i + 3].max() - np.percentile(near, 90))
        if len(h) >= 2:
            out.append((r, float(np.median(h)), len(h)))
    return sorted(out, key=lambda v: -v[1])


def fast_wobble(x, sr, lo=20.0, hi=120.0):
    """Depth (rms, relative) of the envelope's movement between lo and hi Hz:
    roughness, buzz -- or a block rate heard as a flutter."""
    e = np.abs(signal.hilbert(x))
    e = signal.sosfiltfilt(signal.butter(2, 400 / (sr / 2), output="sos"), e)
    b = signal.sosfiltfilt(signal.butter(2, [lo / (sr / 2), hi / (sr / 2)], "band", output="sos"), e)
    return float(b.std() / max(e.mean(), 1e-30))


# ------------------------------------------------------------------ parts
def sections(x, sr, log):
    """Level of each part of the drive: {part: (dB, dB(A), crest, seconds)}."""
    out = {}
    names = log["part"][np.clip(np.searchsorted(log["t"], np.arange(len(x)) / sr, "right") - 1, 0, None)]
    for p in dict.fromkeys(log["part"]):
        y = x[names == p]
        if len(y) > 0.1 * sr:
            out[p] = (*levels(y, sr), len(y) / sr)
    return out


def find_rpm(x, sr, lo, hi, per_turn, frame=0.17, hop=0.085):
    """rpm track of a recording that has no log: the comb of the firing order
    `per_turn` (firings per crank turn) and its first harmonics, smoothed by a
    Viterbi path (up to 12 % per hop).  -> (t, rpm, how far the comb stands
    over a random one, dB)."""
    n, h = int(frame * sr), int(hop * sr)
    nfft = 1 << int(np.ceil(np.log2(4 * n)))
    grid = np.exp(np.arange(np.log(lo), np.log(hi), 0.004))
    w = signal.windows.hann(n)
    score, t = [], []
    for i in range(0, len(x) - n, h):
        s = np.abs(np.fft.rfft(x[i: i + n] * w, nfft))
        s = np.log(s + 1e-3 * s.max() + 1e-12)
        # whitened, so that a loud body resonance does not pull the comb
        s -= signal.fftconvolve(s, np.ones(401) / 401, "same")
        fs = grid / 60 * per_turn
        k = np.outer([0.5, 1, 1.5, 2, 3, 4], fs) * nfft / sr
        v = np.interp(k, np.arange(len(s)), s)
        score.append(1.0 * v[1] + 0.8 * v[3] + 0.5 * v[4] + 0.4 * v[5] + 0.3 * v[0] + 0.2 * v[2])
        t.append((i + n / 2) / sr)
    S = np.array(score)
    if len(S) == 0:
        return np.zeros(0), np.zeros(0), 0.0
    reach = 30
    pen = 0.02 * np.abs(np.arange(-reach, reach + 1))
    best, back = S[0].copy(), []
    for row in S[1:]:
        pad = np.pad(best, reach, constant_values=-1e9)
        c = np.lib.stride_tricks.sliding_window_view(pad, 2 * reach + 1) - pen
        j = c.argmax(1)
        back.append(j - reach + np.arange(len(best)))
        best = c[np.arange(len(best)), j] + row
    path = [int(best.argmax())]
    for b in reversed(back):
        path.append(int(np.clip(b[path[-1]], 0, len(grid) - 1)))
    path = np.array(path[::-1])
    on = S[np.arange(len(S)), path].mean() - S.mean()
    return np.array(t), grid[path], float(8.686 * on / 3.2)


# ----------------------------------------------------------------- report
def report(path, log=None, sr=48000, out=print, t0=0.0, t1=1e9):
    """Prints the measurements of the file between t0 and t1 seconds; returns
    (samples, rate) of that part.  `log` is on the file's own clock."""
    x, sr = load(path, sr)
    x = x[int(t0 * sr):int(min(t1, len(x) / sr) * sr)]
    if log is not None and (t0 > 0 or t1 < 1e9):
        log = part_of(log, t0, t1)
    out("== %s  %.1f s at %d Hz" % (os.path.basename(path), len(x) / sr, sr))
    L, A, cr = levels(x, sr)
    s = shares(x, sr)
    out("level %.1f dB  A-weighted %.1f dB  crest %.1f dB" % (L, A, cr))
    out("energy <200 Hz %.0f %%  <500 Hz %.0f %%  >2 kHz %.1f %%  >5 kHz %.2f %%  centroid %.0f Hz"
        % (100 * s["below_200"], 100 * s["below_500"], 100 * s["above_2k"], 100 * s["above_5k"], s["centroid"]))
    b = bands(x, sr)
    out("1/3 oct re loudest: " + " ".join("%d:%.0f" % (round(c), v - np.nanmax(b)) for c, v in zip(CENTRES, b) if v == v))
    out("envelope 20-120 Hz: %.2f" % fast_wobble(x, sr))
    if log is None:
        r = rate_lines(x, sr)
    else:
        for p, v in sections(x, sr, log).items():
            out("  %-10s %6.1f dB %6.1f dB(A) crest %4.1f  %.1f s" % ((p,) + v))
        for p in dict.fromkeys(log["part"]):
            m = log["part"] == p
            if p in ("off", "stop", "shift", "start") or m.sum() < 60:
                continue
            i = np.flatnonzero(m)
            # the longest unbroken stretch of this part
            i = max(np.split(i, np.flatnonzero(np.diff(i) > 1) + 1), key=len)
            t0, t1 = log["t"][i[0]], log["t"][i[-1]]
            y = x[int(t0 * sr): int(t1 * sr)]
            t, rpm = log["t"][i] - t0, log["rpm"][i]
            if len(y) < 0.5 * sr or rpm.min() < 100:
                continue
            o, v = orders(y, sr, t, rpm)
            if len(o):
                v = v - v.max()
                out("  %-10s orders " % p + " ".join("%g:%.0f" % (a, c) for a, c in zip(o, v) if c > -40))
            out("  %-10s tone/noise %.1f dB (<500 Hz %.1f, 500-2k %.1f, >2k %.1f)  cycle variation %.2f, level %.2f"
                % ((p,) + tuple(tone_noise(y, sr, t, rpm, a, z) for a, z in ((0, 1e9), (0, 500), (500, 2000), (2000, 1e9)))
                   + cycles(y, sr, t, rpm)))
        steady = np.ptp(log["rpm"]) < 0.01 * log["rpm"].mean()
        r = rate_lines(x, sr, known=(log["rpm"].mean() / 120.0,) if steady else ())
    out("update-rate lines (median height over the floor): " + ", ".join("%g Hz %.1f dB" % (a, b) for a, b, _ in r[:3]))
    return x, sr


def picture(items, png):
    """Spectrograms over 1/3-octave curves."""
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    n = len(items)
    fig, ax = plt.subplots(2, n, figsize=(9 * n, 9), squeeze=False)
    for i, (name, x, sr, log) in enumerate(items):
        f, t, s = signal.spectrogram(x, sr, "hann", 4096, 3072)
        L = db(s)
        top = np.percentile(L, 99.8)
        ax[0][i].pcolormesh(t, f, L, vmin=top - 75, vmax=top, cmap="magma", shading="auto", rasterized=True)
        ax[0][i].set(yscale="symlog", ylim=(20, min(16000, sr / 2)), title=name, xlabel="s", ylabel="Hz")
        if log is not None:
            for o, c in ((0.5, "w"), (1, "c")):
                ax[0][i].plot(log["t"], log["rpm"] / 60 * o, c, lw=0.4, alpha=0.6)
        b = bands(x, sr)
        ax[1][0].semilogx(CENTRES, b - np.nanmax(b), marker=".", label=name)
    ax[1][0].set(xlabel="Hz", ylabel="1/3 octave, dB re loudest", ylim=(-60, 3))
    ax[1][0].grid(alpha=0.3, which="both")
    ax[1][0].legend()
    for a in ax[1][1:]:
        a.axis("off")
    fig.tight_layout()
    fig.savefig(png, dpi=80)
    plt.close(fig)


# --------------------------------------------------------------- self test
def selftest():
    sr = 48000
    n = 6 * sr
    t = np.arange(n) / sr
    rng = np.random.default_rng(1)
    bad = []

    def check(name, got, want, tol):
        ok = abs(got - want) <= tol
        print("%-46s %9.3f  want %9.3f +- %g  %s" % (name, got, want, tol, "ok" if ok else "WRONG"))
        if not ok:
            bad.append(name)

    # orders of a climb: 2nd at 0 dB, 4th at -10, 2.5th at -20
    tl = np.arange(0, 6.01, 0.01)
    rl = 2000 + 700 * tl
    ph = 2 * np.pi * (2000 * t + 350 * t ** 2) / 60
    x = np.sin(2 * ph) + 10 ** -0.5 * np.sin(4 * ph) + 0.1 * np.sin(2.5 * ph)
    o, v = orders(x, sr, tl, rl)
    at = dict(zip(o, v))
    check("order 2, dB", at[2.0], db(0.5), 0.3)
    check("order 4 re 2, dB", at[4.0] - at[2.0], -10, 0.4)
    check("order 2.5 re 2, dB", at[2.5] - at[2.0], -20, 0.6)
    check("order 3 (absent) under -45", max(at[3.0] - at[2.0], -45), -45, 0.01)

    # tone to noise: a tone at 0 dB, white noise 10 dB under
    z = rng.standard_normal(n)
    y = np.sqrt(2) * np.sin(2 * ph) + z * 10 ** -0.5
    # white to 24 kHz, of which the measure sees 0.4 sr = 19.2 kHz
    check("tone/noise, dB", tone_noise(y, sr, tl, rl), 10 - db(0.8), 0.7)
    check("tone/noise of plain noise under -8", max(tone_noise(z, sr, tl, rl), -8), -8, 0.01)

    # bands: white noise rises 1 dB per 1/3 octave; level is preserved
    b = bands(z, sr)
    check("white: 4 kHz re 1 kHz band, dB", b[22] - b[16], 6.02, 0.5)
    check("1 kHz tone lands in its band, dB", bands(np.sin(2 * np.pi * 1000 * t), sr)[16], db(0.5), 0.1)
    s = shares(np.sin(2 * np.pi * 100 * t) + 0.5 * np.sin(2 * np.pi * 3000 * t), sr)
    check("share below 200 Hz", s["below_200"], 0.8, 0.005)
    check("share above 2 kHz", s["above_2k"], 0.2, 0.005)
    check("centroid, Hz", s["centroid"], 0.8 * 100 + 0.2 * 3000, 8)
    check("A-weighting at 100 Hz, dB", levels(np.sin(2 * np.pi * 100 * t), sr)[1] - db(0.5), -19.1, 0.2)
    check("crest of a sine, dB", levels(np.sin(2 * np.pi * 100 * t), sr)[2], 3.01, 0.05)

    # cycle variation: pulses with a known 10 % scatter
    r = np.full_like(tl, 3000.0)
    k = np.floor(t * 25).astype(int)
    a = 1 + 0.1 * rng.standard_normal(k.max() + 2)
    pulse = np.sin(2 * np.pi * 4 * 25 * t) * a[k]
    d, e = cycles(pulse, sr, tl, r)
    check("spread of cycle levels", e, 0.1, 0.02)
    check("cycle to cycle difference", d, 0.1, 0.02)
    check("an organ has none", cycles(np.sin(2 * np.pi * 100 * t), sr, tl, r)[0], 0, 2e-3)

    # a gain that steps every 128 samples leaves lines at 375 Hz and up
    tone = np.sin(2 * np.pi * 100.3 * t) + 0.02 * z
    step = np.repeat(1 + 0.05 * rng.standard_normal(n // 128 + 1), 128)[:n]
    saw = tone + 0.04 * ((np.arange(n) % 128) / 128 - 0.5)
    worst = rate_lines(saw, sr)[0]
    check("finds the 375 Hz comb: height > 6 dB", worst[1] > 6, 1, 0)
    check("   and names a rate that divides it", (375.0 % worst[0]) in (0.0,) or (worst[0] % 375.0) == 0.0, 1, 0)
    check("clean sound: worst rate under 4 dB", max(rate_lines(tone, sr)[0][1], 4), 4, 0.01)
    check("stepped gain: envelope wobble larger", fast_wobble(tone * step, sr) > 1.5 * fast_wobble(tone, sr), 1, 0)

    # rpm of an unlogged recording
    tr, rr, on = find_rpm(x + 0.3 * z, sr, 1500, 8000, 2.0)
    err = 100 * np.abs(rr / np.interp(tr, tl, rl) - 1)
    check("found rpm, median error %", np.median(err), 0, 0.7)
    check("found rpm, worst error %", err.max(), 0, 4)
    check("comb stands out, dB > 6", max(on, 6) == on, 1, 0)
    print("%d wrong" % len(bad))
    return not bad


def part_of(log, t0, t1):
    """The rows of a log between t0 and t1, with the clock starting at t0."""
    t = np.asarray(log["t"])
    keep = (t >= t0) & (t <= t1)
    out = {k: np.asarray(v)[keep] for k, v in log.items()}
    out["t"] = out["t"] - t0
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("files", nargs="*")
    p.add_argument("--log")
    p.add_argument("--png")
    p.add_argument("--from", dest="t0", type=float, default=0.0, help="seconds")
    p.add_argument("--to", dest="t1", type=float, default=1e9, help="seconds")
    p.add_argument("--selftest", action="store_true")
    a = p.parse_args()
    if a.selftest:
        sys.exit(0 if selftest() else 1)
    if not a.files:
        p.error("which file?")
    items = []
    for i, f in enumerate(a.files):
        lp = a.log if (a.log and i == 0) else os.path.splitext(f)[0] + ".csv"
        log = load_log(lp) if os.path.exists(lp) else None
        x, sr = report(f, log, t0=a.t0, t1=a.t1)
        items.append((os.path.basename(f), x, sr, part_of(log, a.t0, a.t1) if log else None))
    if len(items) == 2:
        (na, xa, sa, _), (nb, xb, sb, _) = items
        d = (bands(xb, sb) - levels(xb, sb)[0]) - (bands(xa, sa) - levels(xa, sa)[0])
        print("1/3 octave, %s minus %s (each re its own level): " % (nb, na)
              + " ".join("%d:%+.0f" % (round(c), v) for c, v in zip(CENTRES, d) if v == v))
    if a.png:
        picture(items, a.png)
        print("wrote", a.png)


if __name__ == "__main__":
    main()
