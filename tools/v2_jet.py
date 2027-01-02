"""Sound out of a tail pipe through its own hot jet: Pierce's equation for a moving,
unevenly warm gas (J. Acoust. Soc. Am. 87, 1990) round an axis, in time, on a
grid (second order in space, Runge-Kutta 4).  Independent of the V2 code; the jet
factor in v2/voice/src/scene.rs is held against it.

    python tools/v2_jet.py [T_jet U_jet radius ...]
    python tools/v2_jet.py --table [--keep DIR]     the table `JET` in scene.rs, 10 min

Prints, by angle from the pipe's axis, what the jet changes in the directivity
(level re the mean over all directions, with jet less without).  Needs numpy, numba.

The jet: a core as long as 4 (rho_jet / rho_air)^0.28 diameters, a shear layer that
opens by 0.17 x (its full width), behind the core speed and warmth fall as 1/x.
Turbulence is left out: it scatters some of the sound back into the quiet cone, so
these numbers are the upper end of what a real jet does.

The table: three jets of a pipe of 50 mm radius on a grid of 2 mm, a mild, a middling
and a hard-driven one; their mean energy, because heat and speed swing with every
pulse.  Smoothed over angle (5 degrees wide) and a third of an octave.  In the quiet
cone 0.8 of the depth and no more than 12 dB of it, for the scattering left out.  The
solver loses a wave that runs back along the pipe, so beyond 90 degrees the cold pipe's
pattern stands (Levine and Schwinger's, as fitted in `mouth`, scene.rs).
"""
import os
import sys

import numpy as np
from numba import njit, prange

GP = 1.4 * 101325.0
T0 = 293.0


@njit(parallel=True, cache=True)
def rate(phi, p, dphi, dp, u, irho, rf_x, rf_r, geo, damp, dx, ia, iw):
    """d/dt of the potential and the pressure.  rf_x, rf_r: density on the faces."""
    nx, nr = phi.shape
    h = 1.0 / dx
    h2 = h * h
    for i in prange(2, nx - 2):
        for j in range(nr - 1):
            ux = u[i, j]
            gx = (8 * (phi[i + 1, j] - phi[i - 1, j]) - (phi[i + 2, j] - phi[i - 2, j])) * h / 12
            px = (8 * (p[i + 1, j] - p[i - 1, j]) - (p[i + 2, j] - p[i - 2, j])) * h / 12
            fx = rf_x[i, j] * (phi[i + 1, j] - phi[i, j]) - rf_x[i - 1, j] * (phi[i, j] - phi[i - 1, j])
            up = rf_r[i, j] * (phi[i, j + 1] - phi[i, j]) * geo[j, 1]
            dn = rf_r[i, j - 1] * (phi[i, j] - phi[i, j - 1]) * geo[j, 0] if j > 0 else 0.0
            # the pipe's wall, one face thin
            if i < iw:
                if j == ia - 1:
                    up = 0.0
                elif j == ia:
                    dn = 0.0
            dphi[i, j] = -ux * gx - p[i, j] * irho[i, j] - damp[i, j] * phi[i, j]
            dp[i, j] = -ux * px - GP * irho[i, j] * (fx + up - dn) * h2 - damp[i, j] * p[i, j]


@njit(parallel=True, cache=True)
def add(x, y, k, out):
    for i in prange(x.shape[0]):
        for j in range(x.shape[1]):
            out[i, j] = x[i, j] + k * y[i, j]


def field(tj, uj, a, dx, reach, jet):
    nx0 = int(0.35 / dx)
    nx = nx0 + int((reach + 0.35) / dx)
    nr = int((reach + 0.35) / dx)
    x = (np.arange(nx) - nx0 + 0.5) * dx
    r = (np.arange(nr) + 0.5) * dx
    X, Q = np.meshgrid(x, r, indexing="ij")
    d = 2 * a
    core = 4.0 * d * (T0 / tj) ** 0.28
    share = np.where((X < 0) & (Q < a), 1.0, 0.0)
    if jet:
        xs = np.maximum(X, 1e-6)
        width = 0.17 * xs + 2 * dx
        # centre of the shear layer moves in until the core is gone
        lip = a * np.maximum(1 - 0.35 * xs / core, 0.65)
        near = 0.5 * (1 - np.tanh((Q - lip) / (0.35 * width)))
        half = 0.65 * a + 0.085 * np.maximum(xs - core, 0)
        far = core / np.maximum(xs, core) * np.exp(-np.log(2) * (Q / half) ** 2)
        k = np.clip((xs - core) / core, 0, 1)
        share = np.where(X > 0, near * (1 - k) + far * k, share)
    T = T0 + (tj - T0) * share
    u = uj * share if jet else np.zeros_like(share)
    return x, r, nx0, T, u


def run(tj, uj, a, jet, dx=0.004, reach=2.6):
    x, r, nx0, T, u = field(tj, uj, a, dx, reach, jet)
    ia = int(round(a / dx))
    rho = 101325.0 / (287.0 * T)
    irho = 1 / rho
    rfx = np.zeros_like(rho)
    rfx[:-1] = 2 / (irho[:-1] + irho[1:])
    rfr = np.zeros_like(rho)
    rfr[:, :-1] = 2 / (irho[:, :-1] + irho[:, 1:])
    j = np.arange(len(r))
    geo = np.stack([j / (j + 0.5), (j + 1) / (j + 0.5)], 1)
    edge = 0.3
    s = np.maximum(0, np.maximum((x[:, None] - (x[-1] - edge)) / edge, (r[None, :] - (r[-1] - edge)) / edge))
    s = np.maximum(s, np.maximum(0, (x[0] + 0.15 - x[:, None]) / 0.15))
    damp = 6000.0 * s ** 2
    dt = 0.55 * dx / (np.sqrt(GP * irho.max()) + u.max())
    steps = int((reach + 0.6) / 343.0 / dt + 0.0015 / dt)
    phi, p = np.zeros_like(T), np.zeros_like(T)
    src = nx0 - int(0.17 / dx)
    ang = np.radians(np.arange(6, 156, 4))
    R = reach - 0.15
    ii = np.round((R * np.cos(ang)) / dx + nx0 - 0.5).astype(int)
    jj = np.round(R * np.sin(ang) / dx - 0.5).astype(int)
    ok = ii > 80
    ang, ii, jj = ang[ok], ii[ok], jj[ok]
    out = np.zeros((steps, len(ang)))
    k = [np.zeros_like(T) for _ in range(8)]
    tp, tq = np.zeros_like(T), np.zeros_like(T)
    w = 0.045e-3
    for n in range(steps):
        t = n * dt
        q = (t - 5 * w) / w
        p[src, :ia] += np.exp(-0.5 * q * q) * -q * dt / w
        rate(phi, p, k[0], k[1], u, irho, rfx, rfr, geo, damp, dx, ia, nx0)
        for m, c in ((2, 0.5), (4, 0.5), (6, 1.0)):
            add(phi, k[m - 2], c * dt, tp)
            add(p, k[m - 1], c * dt, tq)
            rate(tp, tq, k[m], k[m + 1], u, irho, rfx, rfr, geo, damp, dx, ia, nx0)
        for v, o in ((phi, 0), (p, 1)):
            add(v, k[o], dt / 6, v)
            add(v, k[2 + o], dt / 3, v)
            add(v, k[4 + o], dt / 3, v)
            add(v, k[6 + o], dt / 6, v)
        out[n] = p[ii, jj]
    N = 8 * len(out)
    return ang, np.fft.rfftfreq(N, dt), np.abs(np.fft.rfft(out * np.r_[np.ones(steps - 200), np.linspace(1, 0, 200)][:, None], N, axis=0))


JETS = ((600, 40), (850, 110), (1000, 190))     # K, m/s
KA = (0.5, 0.71, 1.0, 1.41, 2.0, 2.83, 4.0, 5.66, 8.0, 11.3)
DEG = (0, 10, 15, 20, 25, 30, 40, 50, 60, 70, 80, 90, 110, 135, 180)


def mouth(ka, t):
    """Power at the angle t from a cold pipe's end, not scaled: `mouth` in scene.rs."""
    c, s = np.cos(t), np.sin(t)
    b = np.where(c >= 0, s + 0.645 * (1 - c) ** 2, 1.645 - 0.116 * (1 - s))
    return (1 + (ka * b / 3.365) ** 2) ** -3.943


def over_sphere(power, t):
    return np.sum(power * np.sin(t)) / np.sum(np.sin(t))


def solved(tj, uj, a, keep):
    """Angle, frequencies and spectra with and without the jet; from `keep` if there."""
    path = os.path.join(keep, "b_%d_%d_%d.npz" % (tj, uj, 1000 * a)) if keep else ""
    if not (path and os.path.exists(path)):
        cold, hot = (run(tj, uj, a, jet, dx=0.002, reach=2.2) for jet in (False, True))
        # (each has its own time step, and so its own frequencies)
        z = dict(ang=cold[0], f=cold[1], s0=cold[2], s1=hot[2], f1=hot[1])
        if not path:
            return z
        os.makedirs(keep, exist_ok=True)
        np.savez(path, **z)
    return np.load(path)


def table(keep="", a=0.05):
    """dB re the mean over all directions: a row per k a, a column per angle."""
    fine = [k * 2 ** (j / 6) for k in KA for j in (-1, 0, 1)]
    ball = np.radians(np.arange(1, 180, 2.0))
    d = np.arange(6, 91, 4.0)
    ang, got = np.radians(d), []
    for tj, uj in JETS:
        z = solved(tj, uj, a, keep)
        t, f = z["ang"], z["f"]
        # the jet run's step is shorter by the speed of its fastest wave
        c = np.sqrt(1.4 * 287.0 * tj)
        fj = z["f1"] if "f1" in z else np.linspace(0, f[-1] * (c + uj) / c, len(z["s1"]))
        rows = []
        for ka in fine:
            at = ka * 343.0 / (2 * np.pi * a)
            e = (z["s1"][(fj > at / 1.12) & (fj < at * 1.12)] ** 2).mean(0)
            # what of a cold pipe's power goes where the solver has microphones
            front = np.sum(mouth(ka, t) * np.sin(t)) * 4 / (np.sum(mouth(ka, ball) * np.sin(ball)) * 2)
            mean = over_sphere(e, t) * np.sum(np.sin(t)) * 4 / (np.sum(np.sin(ball)) * 2) / front
            rows.append(np.interp(d, np.degrees(t), e / mean))
        got.append(rows)
    out = []
    for i, ka in enumerate(KA):
        e = np.mean([g[3 * i + j] for g in got for j in range(3)], axis=0)
        cold = mouth(ka, np.radians(DEG)) / over_sphere(mouth(ka, ball), ball)
        # a wave much longer than the jet is wide does not see it
        u = np.clip(np.log2(ka / 0.5) / np.log2(1.41 / 0.5), 0, 1)
        u = u * u * (3 - 2 * u)
        v = 10 * np.log10(cold)
        for k, t in enumerate(DEG):
            if t <= 90:
                w = np.exp(-0.5 * ((d - max(t, 6)) / 5.0) ** 2) * (np.sin(ang) if t > 20 else 1)
                v[k] = 10 * np.log10(np.sum(w * e) / np.sum(w))
                v[k] = u * (max(0.8 * v[k], -12.0) if t < 50 and v[k] < 0 else v[k])
        whole = np.interp(np.degrees(ball), DEG, v)
        out.append(v - 10 * np.log10(over_sphere(10 ** (whole / 10), ball)))
    return out


def main():
    if "--table" in sys.argv:
        rows = table(sys.argv[sys.argv.index("--keep") + 1] if "--keep" in sys.argv else "")
        for v in rows:
            print("    [" + ", ".join("%.1f" % (x if abs(x) > 0.05 else 0) for x in v) + "],")
        return
    v = [float(s) for s in sys.argv[1:]]
    cases = [tuple(v[i:i + 3]) for i in range(0, len(v), 3)] or [(950.0, 130.0, 0.04), (830.0, 45.0, 0.04), (550.0, 6.0, 0.04)]
    for tj, uj, a in cases:
        res = [run(tj, uj, a, jet) for jet in (False, True)]
        ang = res[0][0]
        print("jet %.0f K, %.0f m/s, pipe radius %.0f mm: with jet less without, dB re the mean of all directions" % (tj, uj, 1000 * a))
        show = [np.argmin(abs(np.degrees(ang) - q)) for q in (6, 14, 22, 30, 38, 46, 58, 74, 90)]
        print("     Hz  k0 a | " + " ".join("%4.0f\u00b0" % np.degrees(ang[q]) for q in show) + " | radiated power")
        for f in (250, 500, 707, 1000, 1414, 2000, 2828, 4000):
            lev, power = [], []
            for _, fr, s in res:
                b = (fr > f / 1.12) & (fr < f * 1.12)
                e = (s[b] ** 2).mean(0)
                mean = np.sum(e * np.sin(ang)) / np.sum(np.sin(ang))
                lev.append(10 * np.log10(e / mean))
                power.append(10 * np.log10(mean))
            d = lev[1] - lev[0]
            print("  %5d %5.2f | " % (f, 2 * np.pi * f * a / 343.0) + " ".join("%+5.1f" % d[q] for q in show) + " | %+.1f" % (power[1] - power[0]))


if __name__ == "__main__":
    main()
