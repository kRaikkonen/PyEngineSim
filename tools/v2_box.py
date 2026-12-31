"""Cross modes of a silencer chamber (v2/gas/src/shell.rs) against solutions made
another way.

    python tools/v2_box.py          transmission loss of off-centre chambers: the
                                    Rust node, with its cross modes and without,
                                    beside a finite-difference solution of the wave
                                    equation in three dimensions (round tubes, no
                                    modes in it anywhere)
    python tools/v2_box.py --oval   pitches of an ellipse's cross modes against the
                                    rectangle's that stands in for it

The finite differences: a staggered grid of pressure and velocity in still, lossless
gas (Yee 1966 for sound), rigid walls in steps, tubes that end in a plane-wave
absorber (Mur 1981).  Checked on the plain formula for a concentric chamber at low
frequency, below.  $V2_BOX names another box.exe.
"""
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np

H = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.environ.get("V2_BOX", os.path.join(H, "v2", "target", "release", "examples", "box.exe"))
TMP = os.path.join(H, "v2", "target", "s")
SR = 48000.0
T = 750.0
C = float(np.sqrt((1.21 + 0.19 / (1 + (T - 300) / 1100)) * 287 * T))
N = 1 << 15


def grid(a, b, L, r1, r2, y1, z1, y2, z2, dx, oval=False, box=True, seconds=0.03):
    """-> (dt, sound in tube 2): a chamber between two tubes, a pulse into tube 1."""
    ny, nz, nl = (int(round(v / dx)) for v in (a, b, L))
    nt = int(0.10 / dx)
    Y, Z = np.meshgrid((np.arange(ny) + 0.5) * a / ny - a / 2, (np.arange(nz) + 0.5) * b / nz - b / 2, indexing="ij")

    def tube(r, y, z):
        # the cells nearest to the middle, as many as make up the area
        d = (Y - y) ** 2 + (Z - z) ** 2
        n = int(round(np.pi * r * r / (a / ny * b / nz)))
        m = np.zeros(ny * nz, bool)
        m[np.argsort(d, axis=None, kind="stable")[:n]] = True
        return m.reshape(ny, nz)

    t1, t2 = tube(r1, y1, z1), tube(r2, y2, z2)
    shell = (2 * Y / a) ** 2 + (2 * Z / b) ** 2 <= 1 if oval else np.ones((ny, nz), bool)
    if not box:
        t2 = shell = t1
    gas = np.concatenate([np.repeat(m[None], n, 0) for m, n in ((t1, nt), (shell, nl), (t2, nt))])
    ox, oy, oz = gas[1:] & gas[:-1], gas[:, 1:] & gas[:, :-1], gas[:, :, 1:] & gas[:, :, :-1]
    h = (L / nl, a / ny, b / nz)
    dt = 0.95 / (C * np.sqrt(sum(1 / v ** 2 for v in h)))
    f = [np.float32(C * dt / v) for v in h]
    ox, oy, oz = (o.astype(np.float32) * k for o, k in zip((ox, oy, oz), f))
    p = np.zeros(gas.shape, np.float32)
    u, v, w = np.zeros_like(ox), np.zeros_like(oy), np.zeros_like(oz)
    mur = (C * dt - h[0]) / (C * dt + h[0])
    out = []
    n1 = t1.sum()
    n2 = t2.sum()
    s0 = 2.5e-5
    for i in range(int(seconds / dt)):
        e0, e1, b0, b1 = p[0].copy(), p[1].copy(), p[-1].copy(), p[-2].copy()
        u -= ox * (p[1:] - p[:-1])
        v -= oy * (p[:, 1:] - p[:, :-1])
        w -= oz * (p[:, :, 1:] - p[:, :, :-1])
        p[1:-1] -= f[0] * (u[1:] - u[:-1])
        p[:, 0] -= f[1] * v[:, 0]
        p[:, -1] += f[1] * v[:, -1]
        p[:, 1:-1] -= f[1] * (v[:, 1:] - v[:, :-1])
        p[:, :, 0] -= f[2] * w[:, :, 0]
        p[:, :, -1] += f[2] * w[:, :, -1]
        p[:, :, 1:-1] -= f[2] * (w[:, :, 1:] - w[:, :, :-1])
        x = (i * dt - 5 * s0) / s0
        p[nt // 2][t1] += np.float32(-x * np.exp(-x * x / 2))
        p[0] = e1 + mur * (p[1] - e0)
        p[-1] = b1 + mur * (p[-2] - b0)
        out.append(p[-nt // 2].sum() / n2)
    return dt, np.array(out)


def spectrum(dt, x, f):
    k = np.arange(len(x)) * dt
    return np.array([np.sum(x * np.exp(-2j * np.pi * q * k)) for q in f])


def reference(g, f, dx=0.003, oval=False):
    dt, x = grid(*g, dx, oval)
    dt, y = grid(*g, dx, oval, box=False, seconds=0.004)
    # power: equal pressure in tubes of different area carries different power
    return -20 * np.log10(np.abs(spectrum(dt, x, f)) / np.abs(spectrum(dt, y, f)) * g[4] / g[3])


def rust(g, f, kind):
    o = os.path.join(TMP, "box_%d_%s_%d.bin" % (os.getpid(), kind, abs(hash(g))))
    subprocess.run([EXE, "tl", *map(str, g), str(T), "0", kind, o], check=True, stderr=None if kind == "modes" else subprocess.DEVNULL)
    x = np.fromfile(o, np.float32)
    os.remove(o)
    return -20 * np.log10(np.abs(spectrum(1 / SR, x, f)) * g[4] / g[3])


def chambers():
    def place(a, b, r, s):
        return s[0] * (a / 2 - r), s[1] * (b / 2 - r)
    out = {}
    # the R35's rear box, chamber 1 and 2 (sizes.rs, shell.rs), and a wide one
    for name, S, L, r1, r2, p1, p2 in (
            ("r35, 1st", 0.0147, 0.082, 0.0371, 0.0378, (-0.60, 0.30), (0.60, -0.30)),
            ("r35, 2nd", 0.0147, 0.113, 0.0378, 0.0371, (0.60, -0.30), (-0.35, 0.45)),
            ("a wide box, thin tubes", 0.0300, 0.200, 0.0250, 0.0250, (-0.60, 0.30), (0.60, -0.30)),
            ("tubes in the middle", 0.0300, 0.200, 0.0250, 0.0250, (0, 0), (0, 0))):
        a, b = np.sqrt(1.6 * S), np.sqrt(S / 1.6)
        out[name] = (a, b, L, r1, r2, *place(a, b, r1, p1), *place(a, b, r2, p2))
    return out


def smooth(tl, f, width=1 / 6):
    """mean transmitted power over a band"""
    p = 10 ** (-tl / 10)
    return np.array([-10 * np.log10(p[np.abs(np.log2(f / q)) < width / 2].mean()) for q in f])


def main():
    f = np.arange(200.0, 7001.0, 20.0)
    cases = chambers()
    with ThreadPoolExecutor(8) as ex:
        ref = {k: ex.submit(reference, g, f) for k, g in cases.items()}
        fine = ex.submit(reference, cases["r35, 1st"], f, 0.0024)
        oval = ex.submit(reference, cases["r35, 1st"], f, 0.003, True)
        ref = {k: v.result() for k, v in ref.items()}
        fine, oval = fine.result(), oval.result()
    a, b, L, r = cases["tubes in the middle"][:4]
    m = a * b / (np.pi * r * r)
    # (its rims lengthen nothing at 200-500 Hz worth 0.5 dB)
    k = f < 500
    th = 10 * np.log10(1 + 0.25 * (m - 1 / m) ** 2 * np.sin(2 * np.pi * f / C * L) ** 2)
    print("grid against the formula for a concentric chamber, 200-500 Hz: %.2f dB at most" % np.abs(ref["tubes in the middle"] - th)[k].max())
    print("\ntransmission loss, 1/6 octave (dB): finite differences | cross modes (error) | rims only, as before (error)")
    at = np.array([500, 1000, 1500, 2000, 2500, 3000, 3500, 4000, 5000, 6000])
    ix = [int(np.argmin(np.abs(f - q))) for q in at]
    for n, g in cases.items():
        R, M, K = (smooth(x, f) for x in (ref[n], rust(g, f, "modes"), rust(g, f, "rims")))
        print(n)
        print("  Hz    " + "".join("%7d" % q for q in at))
        for lab, x in (("fd", R), ("modes", M), ("rims", K)):
            print("  %-6s" % lab + "".join("%7.1f" % x[i] for i in ix))
        s = (f > 300) & (f < 6500)
        for lab, x in (("modes", M), ("rims", K)):
            e = x - R
            print("  %-6s rms error %.1f dB below 1.5 kHz, %.1f dB 1.5-4 kHz, %.1f dB 4-6.5 kHz" % (lab, *(np.sqrt(np.mean(e[s & (f >= p) & (f < q)] ** 2)) for p, q in ((0, 1500), (1500, 4000), (4000, 6500)))))
    R = smooth(ref["r35, 1st"], f)
    for lab, x in (("a finer grid (2.4 for 3 mm)", fine), ("an ellipse of the same area and proportion", oval)):
        e = smooth(x, f) - R
        print("r35, 1st: %s changes the reference by %.1f dB rms, 1.5-6.5 kHz" % (lab, np.sqrt(np.mean(e[(f > 1500) & (f < 6500)] ** 2))))


def ovals():
    from scipy.sparse import lil_matrix
    from scipy.sparse.linalg import eigsh
    a, b = np.sqrt(1.6), np.sqrt(1 / 1.6)
    n = 150
    k = 2 / np.sqrt(np.pi)          # semi-axes of an ellipse of area 1: k a / 2, k b / 2
    y, z = (np.arange(n) + 0.5) / n * 2 - 1, (np.arange(n) + 0.5) / n * 2 - 1
    Y, Z = np.meshgrid(y, z, indexing="ij")
    g = Y ** 2 + Z ** 2 <= 1
    idx = -np.ones((n, n), int)
    idx[g] = np.arange(g.sum())
    A = lil_matrix((g.sum(),) * 2)
    hy, hz = k * a / n, k * b / n
    for i, j in zip(*np.nonzero(g)):
        p = idx[i, j]
        for q, w in (((i + 1, j), hy), ((i - 1, j), hy), ((i, j + 1), hz), ((i, j - 1), hz)):
            if 0 <= q[0] < n and 0 <= q[1] < n and g[q]:
                A[p, p] += 1 / w ** 2
                A[p, idx[q]] -= 1 / w ** 2
    e = np.sqrt(np.sort(eigsh(A.tocsc(), 9, sigma=-0.1)[0])[1:])
    r = np.sort([np.hypot(m * np.pi / a, q * np.pi / b) for m in range(9) for q in range(9)])[1:9]
    print("wave number x sqrt(section), first eight cross modes, proportion 1.6")
    for lab, x in (("ellipse", e), ("rectangle", r), ("ratio", r / e)):
        print("  %-10s" % lab + "".join("%7.2f" % v for v in x))


if __name__ == "__main__":
    ovals() if "--oval" in sys.argv else main()
