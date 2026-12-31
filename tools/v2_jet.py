"""Sound out of a tail pipe through its own hot jet: Pierce's equation for a moving,
unevenly warm gas (J. Acoust. Soc. Am. 87, 1990) round an axis, in time, on a
grid (second order in space, Runge-Kutta 4).  Independent of the V2 code; the jet
factor in v2/voice/src/scene.rs is held against it.

    python tools/v2_jet.py [T_jet U_jet radius ...]

Prints, by angle from the pipe's axis, what the jet changes in the directivity
(level re the mean over all directions, with jet less without).  Needs numpy, numba.

The jet: a core as long as 4 (rho_jet / rho_air)^0.28 diameters, a shear layer that
opens by 0.17 x (its full width), behind the core speed and warmth fall as 1/x.
Turbulence is left out: it scatters some of the sound back into the quiet cone, so
these numbers are the upper end of what a real jet does.
"""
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


def main():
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
