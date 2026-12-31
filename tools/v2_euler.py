"""Gas in one pipe on a fine grid: the quasi-one-dimensional Euler equations with
heat given to the wall (MUSCL, HLLC, two-stage Runge-Kutta), independent of the
V2 code.  It answers what a change of gas temperature along a pipe does to the
sound in it; v2/gas (net.rs, line.rs) is held against it.

    python tools/v2_euler.py gradient        a pulse through a pipe whose gas cools
    python tools/v2_euler.py slug onepipe.exe a.bin ...
                                             recorded valve flow through a pipe, against V2's lines
                                             (v2/gas/examples/valve.rs, onepipe.rs)

Needs numpy and numba.
"""
import sys

import numpy as np
from numba import njit

G, R, P0 = 1.33, 287.0, 101325.0


@njit(cache=True)
def limit(a, b):
    # van Leer
    return 0.0 if a * b <= 0 else 2 * a * b / (a + b)


@njit(cache=True)
def hllc(rl, ul, pl, rr, ur, pr):
    al, ar = np.sqrt(G * pl / rl), np.sqrt(G * pr / rr)
    rho, a = 0.5 * (rl + rr), 0.5 * (al + ar)
    ps = max(0.5 * (pl + pr) - 0.5 * (ur - ul) * rho * a, 1.0)
    ql = 1.0 if ps <= pl else np.sqrt(1 + (G + 1) / (2 * G) * (ps / pl - 1))
    qr = 1.0 if ps <= pr else np.sqrt(1 + (G + 1) / (2 * G) * (ps / pr - 1))
    sl, sr = ul - al * ql, ur + ar * qr
    sm = (pr - pl + rl * ul * (sl - ul) - rr * ur * (sr - ur)) / (rl * (sl - ul) - rr * (sr - ur))
    el = pl / (G - 1) + 0.5 * rl * ul * ul
    er = pr / (G - 1) + 0.5 * rr * ur * ur
    if sl >= 0:
        return rl * ul, rl * ul * ul + pl, ul * (el + pl)
    if sr <= 0:
        return rr * ur, rr * ur * ur + pr, ur * (er + pr)
    if sm >= 0:
        k = rl * (sl - ul) / (sl - sm)
        e = k * (el / rl + (sm - ul) * (sm + pl / (rl * (sl - ul))))
        return rl * ul + sl * (k - rl), rl * ul * ul + pl + sl * (k * sm - rl * ul), ul * (el + pl) + sl * (e - el)
    k = rr * (sr - ur) / (sr - sm)
    e = k * (er / rr + (sm - ur) * (sm + pr / (rr * (sr - ur))))
    return rr * ur + sr * (k - rr), rr * ur * ur + pr + sr * (k * sm - rr * ur), ur * (er + pr) + sr * (e - er)


@njit(cache=True)
def run(r, u, p, area, tw, ntu_m, dx, dt, steps, kind, src_a, src_b, every, taps, lag):
    """r, u, p: cells.  kind 0: an incoming pressure wave src_a (Pa) at the left on
    the starting state, nothing comes back at the right.  kind 1: mass flow
    src_a / temperature src_b let in at the left, a wide space at the right.
    tw, ntu_m: wall temperature and Stanton number x 4 / d (1/m), per cell.
    lag, per cell: rate (1/m, times the speed) at which the turbulence that carries the
    heat follows the flow; 0 = at once.
    Returns p, u, rho at the tapped cells and the right edge's u."""
    n = len(r)
    g = 2
    q = np.zeros((3, n + 2 * g))
    A = np.zeros(n + 2 * g)
    A[g:-g] = area
    A[:g] = area[0]
    A[-g:] = area[-1]
    face = 0.5 * (A[1:] + A[:-1])
    q[0, g:-g], q[1, g:-g], q[2, g:-g] = r, u, p
    r0, u0, p0 = r[0], u[0], p[0]
    re, ue, pe = r[-1], u[-1], p[-1]
    out = np.zeros((steps // every, 3 * len(taps) + 1))
    s = np.zeros((3, n + 2 * g))
    f = np.zeros((3, n + 2 * g - 1))
    c = np.zeros((3, n))
    stir = np.abs(r * u)
    calm = np.abs(u) * lag
    for it in range(steps):
        c0 = np.empty((3, n))
        for i in range(n):
            now = abs(q[0, i + g] * q[1, i + g])
            stir[i] = now if lag[i] == 0 else stir[i] + (now - stir[i]) * dt * calm[i]
        for i in range(n):
            ri, ui, pi = q[0, i + g], q[1, i + g], q[2, i + g]
            c0[0, i], c0[1, i], c0[2, i] = ri, ri * ui, pi / (G - 1) + 0.5 * ri * ui * ui
        for stage in range(2):
            # left end
            ri, ui, pi = q[0, g], q[1, g], q[2, g]
            if kind == 0:
                a = np.sqrt(G * p0 / r0)
                back = 0.5 * ((pi - p0) - r0 * a * (ui - u0))
                pg = p0 + src_a[it] + back
                ug = u0 + (src_a[it] - back) / (r0 * a)
                rg = r0 * (1 + (pg - p0) / (G * p0))
            else:
                pg = pi
                tg = src_b[it]
                rg = pg / (R * tg)
                ug = src_a[it] / (area[0] * rg)
            for k in range(g):
                q[0, k], q[1, k], q[2, k] = rg, ug, pg
            # right end
            ri, ui, pi = q[0, n + g - 1], q[1, n + g - 1], q[2, n + g - 1]
            if kind == 0:
                a = np.sqrt(G * pe / re)
                on = 0.5 * ((pi - pe) + re * a * (ui - ue))
                pg, ug, rg = pe + on, ue + on / (re * a), ri
            else:
                a = np.sqrt(G * pi / ri)
                pg = P0
                ug = ui + (pi - P0) / (ri * a)
                rg = ri * (1 + (P0 - pi) / (G * pi)) if ug > 0 else P0 / (R * 500.0)
            for k in range(g):
                q[0, n + g + k], q[1, n + g + k], q[2, n + g + k] = rg, ug, pg
            for v in range(3):
                for i in range(1, n + 2 * g - 1):
                    s[v, i] = 0.5 * limit(q[v, i] - q[v, i - 1], q[v, i + 1] - q[v, i])
            for i in range(g - 1, n + g):
                x = hllc(q[0, i] + s[0, i], q[1, i] + s[1, i], q[2, i] + s[2, i],
                         q[0, i + 1] - s[0, i + 1], q[1, i + 1] - s[1, i + 1], q[2, i + 1] - s[2, i + 1])
                f[0, i], f[1, i], f[2, i] = x
            for i in range(n):
                k = i + g
                ri, ui, pi = q[0, k], q[1, k], q[2, k]
                al, ar, ai = face[k - 1], face[k], A[k]
                h = -ntu_m[i] * stir[i] * G * R / (G - 1) * (pi / (ri * R) - tw[i])
                w = dt / (dx * ai)
                x0 = ri - w * (ar * f[0, k] - al * f[0, k - 1])
                x1 = ri * ui - w * (ar * f[1, k] - al * f[1, k - 1] - pi * (ar - al))
                x2 = pi / (G - 1) + 0.5 * ri * ui * ui - w * (ar * f[2, k] - al * f[2, k - 1]) + dt * h
                if stage == 1:
                    x0, x1, x2 = 0.5 * (c0[0, i] + x0), 0.5 * (c0[1, i] + x1), 0.5 * (c0[2, i] + x2)
                c[0, i], c[1, i], c[2, i] = x0, x1, x2
            for i in range(n):
                k = i + g
                q[0, k] = c[0, i]
                q[1, k] = c[1, i] / c[0, i]
                q[2, k] = (G - 1) * (c[2, i] - 0.5 * c[1, i] * q[1, k])
        if it % every == 0 and it // every < len(out):
            for j, t in enumerate(taps):
                out[it // every, 3 * j] = q[2, t + g]
                out[it // every, 3 * j + 1] = q[1, t + g]
                out[it // every, 3 * j + 2] = q[0, t + g]
            out[it // every, -1] = q[1, n + g - 1]
    return out, q[0, g:-g].copy(), q[1, g:-g].copy(), q[2, g:-g].copy()


def db(x):
    return 20 * np.log10(np.abs(x))


def gradient():
    """The wave that leaves a cooling pipe over the one that went in."""
    L, n = 3.0, 1200
    dx = L / n
    x = (np.arange(n) + 0.5) * dx
    for t_in, tw, m0, k, lag in [(1100.0, 550.0, 0.20, 1.0, 0.0), (1100.0, 550.0, 0.20, 1.0, 0.5 / 0.06), (1000.0, 400.0, 0.02, 1.0, 0.5 / 0.06)]:
        area = one = np.full(n, 1.0)
        T = tw + (t_in - tw) * np.exp(-k * x)
        a = np.sqrt(G * R * t_in)
        rho_in = P0 / (R * t_in)
        flux = rho_in * m0 * a
        r = P0 / (R * T)
        u = flux / r
        # settle on the discrete steady state
        p = P0 + flux * (u[-1] - u)
        r = p / (R * T)
        dt = 0.4 * dx / (a * 1.4)
        steps = int(0.16 / dt)
        zero = np.zeros(steps)
        _, r, u, p = run(r, u, p, area, one * tw, one * k, dx, dt, steps, 0, zero, zero, 64, np.array([0]), one * lag)
        T = p / (r * R)
        every = 8
        steps = int(0.03 / dt) // every * every
        t = np.arange(steps) * dt
        w = 0.12e-3
        # one that drives no mean: a pulse and its tail
        pulse = 50.0 * np.exp(-0.5 * ((t - 1e-3) / w) ** 2)
        taps = np.array([20, n - 20])
        base, *_ = run(r.copy(), u.copy(), p.copy(), area, one * tw, one * k, dx, dt, steps, 0, np.zeros(steps), np.zeros(steps), every, taps, one * lag)
        got, *_ = run(r.copy(), u.copy(), p.copy(), area, one * tw, one * k, dx, dt, steps, 0, pulse, np.zeros(steps), every, taps, one * lag)
        d = got - base
        fs = 1 / (dt * every)
        fr = np.fft.rfftfreq(len(d) * 4, 1 / fs)
        spec = lambda j: np.fft.rfft(d[:, j], len(d) * 4)
        a0, a1 = np.sqrt(G * p[20] / r[20]), np.sqrt(G * p[-20] / r[-20])
        # travelling waves at the two taps
        on = 0.5 * (spec(0) + r[20] * a0 * spec(1))
        back = 0.5 * (spec(0) - r[20] * a0 * spec(1))
        out = 0.5 * (spec(3) + r[-20] * a1 * spec(4))
        m1, m2 = u[20] / a0, u[-20] / a1
        ratio = T[-20] / T[20]
        # wave action: (1 + M)^2 p^2 A / (rho c) is kept by a slow change
        rays = -5 * np.log10(ratio) + 20 * np.log10((1 + m1) / (1 + m2))
        print("T %.0f -> %.0f K, M %.3f -> %.3f, heat follows the flow %s" % (
            T[20], T[-20], m1, m2, "at once" if lag == 0 else "from %.0f Hz down" % (lag * u[n // 2] / 2 / np.pi)))
        print("  slow change of density, volume passed on: %+.2f dB;  mass passed on instead: %+.2f dB" % (
            rays, 5 * np.log10(ratio) + 20 * np.log10((1 + m1) / (1 + m2))))
        for f in (15, 30, 60, 120, 250, 500, 1000, 2000):
            i = np.argmin(abs(fr - f))
            print("  %5d Hz: through %+.2f dB, thrown back %.1f dB" % (f, db(out[i] / on[i]), db(back[i] / on[i])))


def slug(files):
    """A recorded valve flow through a header pipe and 1.2 m of pipe behind it:
    the fine grid with the gas as hot as it came, the same volume of evenly warm
    gas, and the lines of V2 (`onepipe`, counting volume or mass)."""
    import os
    import subprocess
    import tempfile
    exe = os.path.abspath(files[0])
    for name in files[1:]:
        with open(name, "rb") as h:
            head = np.frombuffer(h.read(6 * 8), np.float64)
            d = np.frombuffer(h.read(), np.float64).reshape(-1, 2)
        l1, a1, l2, a2, sr, rpm = head
        cyc = int(round(sr * 120 / rpm))
        lines = {}
        for way in ("volume", "mass"):
            f = os.path.join(tempfile.gettempdir(), "onepipe_%d_%s" % (os.getpid(), way))
            say = subprocess.run([exe, name, f, way], check=True, capture_output=True, text=True).stdout.strip()
            v = np.fromfile(f)
            os.remove(f)
            lines[way] = v[2:]
            if way == "volume":
                walls, said = v[:2], say
        m, T = np.maximum(d[:cyc, 0], 0), d[:cyc, 1].copy()
        T = np.where(m > 1e-5, T, np.nan)
        # hold the last gas while the valve is shut
        good = np.isfinite(T)
        T = T[np.maximum.accumulate(np.where(good, np.arange(cyc), np.argmax(good)))]
        tm = np.sum(m * T) / np.sum(m)
        spread = np.sqrt(np.sum(m * (T - tm) ** 2) / np.sum(m))
        dx = 0.003
        n1, n2 = int(l1 / dx), int(l2 / dx)
        n = n1 + n2
        step = lambda a, b: np.convolve(np.pad(np.r_[np.full(n1, a), np.full(n2, b)], 4, "edge"), np.hanning(9) / np.hanning(9).sum(), "valid")
        area, tw = step(a1, a2), step(walls[0], walls[1])
        bore = 2 * np.sqrt(area / np.pi)
        dt = 0.35 * dx / 1500
        every = max(1, int(1 / (dt * 96000)))
        cycles = 9
        steps = int(cycles * cyc / sr / dt)
        tt = (np.arange(steps) * dt * sr) % cyc
        i = tt.astype(int)
        fr = tt - i
        at = lambda v: v[i] * (1 - fr) + v[(i + 1) % cyc] * fr
        res = []
        for TT, mm in ((T, m), (np.full(cyc, tm), m * T / tm)):
            p = np.full(n, P0)
            o, *_ = run(p / (R * tm), np.full(n, 1.0), p, area, tw, 4 * 0.0045 / bore, dx, dt, steps, 1, at(mm), at(TT), every,
                        np.array([n1 // 2, n1 - 3]), 0.5 / bore)
            res.append(o[-int(2 * cyc / sr / dt / every):])
        fs = 1 / (dt * every)

        def octaves(u, fs):
            # the last cycle, harmonic by harmonic
            k = np.arange(8192) / 8192 * cyc / sr * fs + len(u) - 1 - cyc / sr * fs
            x = np.interp(k, np.arange(len(u)), u)
            h = np.arange(1, 4096)
            s = (np.abs(np.fft.rfft(x))[1:4096] / 8192 * h) ** 2
            f = h * rpm / 120
            c = 1000 * 2.0 ** (np.arange(-8, 7) / 2)
            c = c[c > rpm / 120 * 1.5]
            return c, np.array([10 * np.log10(s[(f >= k / 2 ** 0.5) & (f < k * 2 ** 0.5)].sum()) for k in c]), 10 * np.log10(s[f < 10000].sum())

        c, real, tot = octaves(res[0][:, -1] * a2, fs)
        rows = [("even gas", octaves(res[1][:, -1] * a2, fs))] + [("V2 " + w, octaves(lines[w], sr)) for w in lines]
        temp = res[0][:, 3] / (R * res[0][:, 5])
        print("%s: %.0f rpm, valve gas %.0f K +- %.0f; at the merge %.0f..%.0f K, u up to %.0f m/s; V2: %s" % (
            name, rpm, tm, spread, temp.min(), temp.max(), res[0][:, 4].max(), said))
        on = real > real.max() - 60
        print("   re the fine grid, dB:  all | " + " ".join("%5d" % k for k in c[on]))
        for w, (_, b, t) in rows:
            print("   %-20s %+5.1f | " % (w, t - tot) + " ".join("%+5.1f" % k for k in (b - real)[on]))


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "slug":
        slug(sys.argv[2:])
    else:
        gradient()
