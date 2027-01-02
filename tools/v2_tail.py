"""What a car's tail, floor, wheels and the road do to the sound of its exhaust:
the wave equation in three dimensions, in time, round a car made of boxes.
Independent of the V2 code; v2/voice/src/tail.rs is held against it.

    python tools/v2_tail.py [--dx 0.02] [--az 45] [--out field.npz]

By reciprocity: the source stands at the EAR, and the pressure is recorded at every
place on the car a sound could start from.  Ear and place change parts without
changing the answer, so one run per ear gives the way from every mouth, silencer
and pipe at once.  A third run without the car (road only) gives the reference.

Staggered grid, second order (the pulse is band limited to 8 points a wave, 2.1 kHz
at 20 mm), spongy outer walls.  The car and the road are hard; the floor of a real
car is partly lined and dirty, which is stood in for by a loss in the slit
(estimate).  Needs numpy, numba.
"""
import argparse
import sys

import numpy as np
from numba import njit, prange, set_num_threads

C, RHO = 343.0, 1.2
# x right, y forward, z up, as the V2 layout has it (metres)
X0, X1, Y0, Y1, Z1 = -2.0, 3.5, -5.6, 3.1, 2.5
SPONGE = 0.65


@njit(parallel=True, fastmath=True, cache=True)
def run(solid, damp, src, pulse, probes, steps, k):
    nx, ny, nz = solid.shape
    p = np.zeros((nx, ny, nz), np.float32)
    u = np.zeros((nx, ny, nz), np.float32)
    v = np.zeros((nx, ny, nz), np.float32)
    w = np.zeros((nx, ny, nz), np.float32)
    out = np.zeros((len(probes), steps), np.float32)
    for n in range(steps):
        for i in prange(nx - 1):
            for j in range(ny - 1):
                for m in range(nz - 1):
                    if solid[i, j, m]:
                        continue
                    d = damp[i, j, m]
                    q = p[i, j, m]
                    u[i, j, m] = 0.0 if solid[i + 1, j, m] else d * (u[i, j, m] - k * (p[i + 1, j, m] - q))
                    v[i, j, m] = 0.0 if solid[i, j + 1, m] else d * (v[i, j, m] - k * (p[i, j + 1, m] - q))
                    w[i, j, m] = 0.0 if solid[i, j, m + 1] else d * (w[i, j, m] - k * (p[i, j, m + 1] - q))
        for i in prange(1, nx - 1):
            for j in range(1, ny - 1):
                for m in range(nz - 1):
                    if solid[i, j, m]:
                        continue
                    below = w[i, j, m - 1] if m > 0 else 0.0  # the road
                    div = u[i, j, m] - u[i - 1, j, m] + v[i, j, m] - v[i, j - 1, m] + w[i, j, m] - below
                    p[i, j, m] = damp[i, j, m] * (p[i, j, m] - k * div)
        p[src[0], src[1], src[2]] += pulse[n]
        for a in range(len(probes)):
            out[a, n] = p[probes[a, 0], probes[a, 1], probes[a, 2]]
    return out


def car(shape, at, slit_loss, without=""):
    """Boxes of an ordinary saloon or coupe with the engine in front."""
    s = np.zeros(shape, bool)
    x, y, z = at

    def box(x0, x1, y0, y1, z0, z1):
        s[np.ix_((x >= x0) & (x < x1), (y >= y0) & (y < y1), (z >= z0) & (z < z1))] = True

    if "saloon" in without:                       # another car: lower, wider, engine behind
        box(-0.94, 0.94, -1.95, 2.0, 0.13, 0.75)
        box(-0.94, 0.94, -2.3, -1.95, 0.30, 0.75)
        box(-0.90, 0.90, -2.3, 1.0, 0.75, 1.05)
        box(-0.65, 0.65, -1.0, 0.6, 1.05, 1.2)
        for yw in (-1.3, 1.3):
            for a, b in ((-0.94, -0.62), (0.66, 0.94)):
                disc = (y[None, :, None] - yw) ** 2 + (z[None, None, :] - 0.33) ** 2 < 0.33 ** 2
                s[(x[:, None, None] >= a) & (x[:, None, None] < b) & disc] = True
        for xt in (-0.5, 0.5):
            s[np.ix_(np.abs(x - xt) < 0.09, (y >= -2.32) & (y < -2.15), (z >= 0.2) & (z < 0.42))] = False
        lossy = np.zeros(shape, np.float32)
        lossy[np.ix_(np.abs(x) < 0.94, (y > -2.3) & (y < 2.0), z < 0.30)] = slit_loss
        return s, lossy
    if "hatch" in without:                        # tall and short, deep tank, no cut-out: pipe under the skin
        box(-0.89, 0.89, -1.6, 1.9, 0.22, 0.8)
        box(-0.89, 0.89, -2.05, -1.6, 0.42, 0.8)
        box(-0.89, 0.89, -2.15, -2.05, 0.37, 0.8)
        box(-0.80, 0.80, -2.1, 1.0, 0.8, 1.45)
        box(-0.65, 0.05, -2.0, -1.65, 0.23, 0.40)
        box(-0.55, 0.55, -1.30, -1.15, 0.16, 0.28)
        box(-0.45, 0.45, 1.0, 1.6, 0.15, 0.28)
        for yw in (-1.2, 1.3):
            for a, b in ((-0.88, -0.66), (0.66, 0.88)):
                disc = (y[None, :, None] - yw) ** 2 + (z[None, None, :] - 0.32) ** 2 < 0.32 ** 2
                s[(x[:, None, None] >= a) & (x[:, None, None] < b) & disc] = True
        lossy = np.zeros(shape, np.float32)
        lossy[np.ix_(np.abs(x) < 0.89, (y > -2.1) & (y < 1.9), z < 0.42)] = slit_loss
        return s, lossy
    box(-0.86, 0.86, -1.75, 2.1, 0.19, 0.75)      # floor pan and body sides
    box(-0.86, 0.86, -2.2, -1.75, 0.38, 0.75)     # boot floor, higher: room for the silencer
    box(-0.86, 0.86, -2.27, -2.2, 0.30, 0.75)     # bumper skin, hanging lower
    box(-0.80, 0.80, -2.2, 1.0, 0.75, 1.0)        # boot, scuttle
    box(-0.70, 0.70, -1.3, 0.6, 1.0, 1.4)         # glasshouse
    box(-0.15, 0.55, -2.05, -1.8, 0.21, 0.36)     # silencer
    if "axles" not in without:
        box(-0.55, 0.55, -1.42, -1.28, 0.13, 0.25)    # rear axle, subframe
        box(-0.45, 0.45, 1.1, 1.7, 0.13, 0.25)        # sump, front subframe
    for yw in (() if "wheels" in without else (-1.35, 1.35)):
        for a, b in ((-0.85, -0.63), (0.63, 0.85)):
            disc = (y[None, :, None] - yw) ** 2 + (z[None, None, :] - 0.31) ** 2 < 0.31 ** 2
            s[(x[:, None, None] >= a) & (x[:, None, None] < b) & disc] = True
    # cut-outs for the mouths: 12 cm wide, open below
    for xt in (-0.5, 0.5):
        cut = np.ix_(np.abs(x - xt) < 0.07, (y >= -2.28) & (y < -2.1), (z >= 0.2) & (z < 0.42))
        s[cut] = False
    lossy = np.zeros(shape, np.float32)
    lossy[np.ix_(np.abs(x) < 0.86, (y > -2.2) & (y < 2.1), z < 0.38)] = slit_loss
    return s, lossy


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--dx", type=float, default=0.02)
    a.add_argument("--ms", type=float, default=40.0)
    a.add_argument("--loss", type=float, default=60.0, help="1/s in the slit, estimate 30-150")
    a.add_argument("--out", default="v2/target/s/tail.npz")
    a.add_argument("--threads", type=int, default=7)
    a.add_argument("--without", default="", help="leave out: wheels, axles (a list); saloon: a low wide mid-engined car instead; hatch: a tall short one instead")
    a.add_argument("--one", action="store_true", help="right ear only")
    a.add_argument("--az", type=float, default=45.0, help="where the listener stands: degrees to the right of straight behind, 3 m from the tail's middle, 1.5 m up")
    o = a.parse_args()
    set_num_threads(o.threads)
    dx = o.dx
    dt = 0.98 * dx / (C * 3 ** 0.5)
    k = np.float32(C * dt / dx)
    x, y, z = (np.arange(lo + dx / 2, hi, dx) for lo, hi in ((X0, X1), (Y0, Y1), (0, Z1)))
    shape = (len(x), len(y), len(z))
    ramp = lambda q, lo, hi: np.clip(np.maximum(lo + SPONGE - q, q - hi + SPONGE) / SPONGE, 0, 1) ** 3
    edge = np.maximum(np.maximum(ramp(x, X0, X1)[:, None, None], ramp(y, Y0, Y1)[None, :, None]),
                      np.clip((z - Z1 + SPONGE) / SPONGE, 0, 1)[None, None, :] ** 3).astype(np.float32)
    outer = 12000.0 * edge  # there and back -50 dB (matched: it takes from p and v alike)
    solid, slit = car(shape, (x, y, z), o.loss, o.without)
    steps = int(o.ms * 1e-3 / dt)
    fc = C / dx / 8.0
    t = np.arange(steps) * dt - 3.0 / fc
    s = 0.35 / fc
    pulse = np.exp(-0.5 * (t / s) ** 2).astype(np.float32)
    pulse = np.gradient(pulse).astype(np.float32)
    cell = lambda q: [int(np.argmin(abs(x - q[0]))), int(np.argmin(abs(y - q[1]))), int(np.argmin(abs(z - q[2])))]
    places = {"mouth R": (0.5, -2.21, 0.33), "mouth L": (-0.5, -2.21, 0.33), "mouth mid": (0.3, -2.29, 0.33),
              "box rear": (0.2, -2.08, 0.28), "box below": (0.2, -1.92, 0.19), "pipe rear": (0.0, -0.9, 0.15),
              "pipe mid": (0.0, 0.0, 0.15), "pipe front": (0.0, 0.9, 0.15)}
    probes = np.array([cell(q) for q in places.values()])
    s, c = np.sin(np.radians(o.az)), np.cos(np.radians(o.az))
    mid, side = np.array([3.0 * s, -2.25 - 3.0 * c, 1.5]), np.array([c, s, 0.0])   # facing the tail
    ears = {"l": tuple(mid - 0.0875 * side), "r": tuple(mid + 0.0875 * side)}
    res = dict(dt=dt, fc=fc, pulse=pulse, names=list(places), places=np.array(list(places.values())), ears=np.array(list(ears.values())))
    none = np.zeros(shape, bool)
    for e, q in ears.items():
        if o.one and e == "l":
            continue
        for tag, body, loss in (("car", solid, slit), ("road", none, 0 * slit)):
            damp = np.exp(-(outer + loss) * dt * 0.5).astype(np.float32)
            res["%s_%s" % (tag, e)] = run(body, damp, np.array(cell(q)), pulse, probes, steps, k)
            print(tag, e, "done", file=sys.stderr, flush=True)
    np.savez(o.out, **res)


if __name__ == "__main__":
    main()
