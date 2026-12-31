"""Reflection of a plane wave at the open end of a pipe that blows a jet:
Munt's exact solution (J. Fluid Mech. 83, 1977; J. Sound Vib. 142, 1990) --
an unflanged pipe of thin wall, uniform flow, a vortex sheet from the lip, the
Kutta condition -- by the Wiener-Hopf method.  Independent of the V2 code; it
is what the mouth in v2/gas/src/nodes.rs is held against.

    python tools/v2_munt.py

e^(-i w t), lengths in pipe radii, c outside = 1, density outside = 1.
Kernel  K(s) = q1 (1 - U s/w)^2 J0(k1)/(k1 J1(k1)) - H0(k2)/(k2 H1(k2)),
k1^2 = (w/c1 - M s)^2 - s^2, k2^2 = w^2 - s^2.  With the plane waves' poles
s+, s- and the jet's instability s0, s0* divided out, K~ = Ku Kl and
R = -Ku(s-) / Ku(s+).
"""
import numpy as np
from scipy import special as sp


def ratio_j(z):
    """J0(z) / (z J1(z)), even in z, safe for large Im z"""
    return sp.jve(0, z) / (z * sp.jve(1, z))


def ratio_h(z):
    return sp.hankel1e(0, z) / (z * sp.hankel1e(1, z))


def reflect(ka, mach, t=1.0, eps=2e-4):
    """p-/p+ (static pressure) at ka = w a / c_inside; t = T_in / T_out"""
    c1 = np.sqrt(t)
    w = ka * c1 * (1 + 1j * eps)
    q1 = 1 / t
    k = w / c1
    U = mach * c1

    def kernel(s):
        a = np.sqrt((k - mach * s) ** 2 - s * s + 0j)
        b = np.sqrt(w * w - s * s + 0j)
        b = np.where(b.imag < 0, -b, b)
        return q1 * (1 - U * s / w) ** 2 * ratio_j(a) - ratio_h(b)

    sp_, sm = k / (1 + mach), -k / (1 - mach)
    zeros = []
    if mach > 0:
        for sign in (1, -1):
            u = 1 + sign * 1j * 0.7
            for _ in range(200):  # quasi-incompressible start
                y = abs(w * u / U)
                g = sp.kve(0, y) * sp.ive(1, y) / (sp.kve(1, y) * sp.ive(0, y)) / q1
                u = 0.5 * u + 0.5 * (1 + sign * 1j * np.sqrt(g))
            s = w * u / U
            for _ in range(60):
                h = 1e-6 * s
                d = kernel(s) / ((kernel(s + h) - kernel(s - h)) / (2 * h))
                s = s - d * min(1, 0.3 * abs(s) / abs(d))
            assert abs(kernel(s)) < 1e-8, (ka, mach, s, kernel(s))
            zeros.append(s)

    def tilde(s):
        v = kernel(s) * (s - sp_) * (s - sm)
        for z in zeros:
            v = v / (s - z)
        if not zeros:
            v = v / (s * s + 1)  # symmetric, factor known: see below
        return v

    # nodes crowded round every special point of the axis
    pts = sorted({float(x.real) for x in (sp_, sm, w, -w)} | {0.0})
    grid = [0.0]
    r = np.concatenate([np.geomspace(1e-7, 1e7, 900)])
    for p in pts:
        grid += list(p + r) + list(p - r)
    for z in zeros:
        grid += list(z.real + abs(z.imag) * np.linspace(-8, 8, 400))
    grid = np.unique(np.array(grid))
    x, wt = np.polynomial.legendre.leggauss(6)
    mid, half = 0.5 * (grid[1:] + grid[:-1]), 0.5 * np.diff(grid)
    s = (mid[:, None] + half[:, None] * x).ravel()
    ww = (half[:, None] * wt).ravel()
    v = tilde(s + 0j)
    lg = np.log(np.abs(v)) + 1j * np.unwrap(np.angle(v))
    j = lg[-1] - lg[0]
    assert abs(j.imag) < 0.1, ("index", ka, mach, j)
    lg = lg - 0.5 * (lg[0] + lg[-1])
    # both points lie a hair off the axis: s+ above it, s- below.  Ku there
    # is the integral, plus the kernel itself for the one below.
    f = lg * (1 / (s - sm) - 1 / (s - sp_))
    i = np.sum(ww * f) / (2j * np.pi)
    at = np.interp(sm.real, s, lg.real) + 1j * np.interp(sm.real, s, lg.imag)
    i += at
    rat = np.exp(i)
    if not zeros:
        rat *= (sm + 1j) / (sp_ + 1j)
    return -rat


def excess(ka, mach, t):
    """Resistance the jet adds, re rho c M (1 = the whole dynamic pressure is
    lost, quasi-steady), in the variables of v2: total pressure and mass flow."""
    z = lambda r: (1 + r) / (1 - r)
    re = reflect(ka, mach, t) * (1 - mach) / (1 + mach)
    return (z(re).real - z(reflect(ka, 0.0, t)).real) / mach


if __name__ == "__main__":
    print("no flow, cold, against Levine & Schwinger's |R| (0.980 0.925 0.845 0.68 0.48) and end correction 0.613 -> 0.57 (ka 0.5) -> 0.52 (1)")
    for ka in (0.02, 0.2, 0.4, 0.6, 1.0, 1.5):
        r = reflect(ka, 0.0, 1.0)
        print("  ka %.2f |R| %.4f  l/a %.3f" % (ka, abs(r), np.angle(-r) / (2 * ka)))
    print("with flow, |R| of static pressure: 1 at w a/U -> 0, (1+M)/(1-M) at small ka and large w a/U")
    for m in (0.01, 0.05, 0.1, 0.2, 0.3):
        print("  M %.2f limit %.3f:" % (m, (1 + m) / (1 - m)), " ".join("%.3f" % abs(reflect(st * m, m, 1.0)) for st in (0.05, 0.1, 0.3, 0.6, 1, 2, 3, 5)))
    for t in (1.0, 3.0):
        print("share of the quasi-steady jet loss left, T_in/T_out = %.0f, at w a/U =" % t)
        sts = (0.05, 0.1, 0.2, 0.4, 0.7, 1, 1.5, 2, 3, 4, 6, 10)
        print("          " + " ".join("%6.2f" % s for s in sts))
        for m in (0.02, 0.05, 0.1, 0.15, 0.2, 0.3):
            print("  M %.2f  " % m + " ".join("%6.3f" % excess(st * m, m, t) if st * m < 1.2 else "     -" for st in sts))
