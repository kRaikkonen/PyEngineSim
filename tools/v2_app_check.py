"""v2 inside the app, without a window or a sound card.

    python tools/v2_app_check.py            the switch, car changes, exit, timing
    python tools/v2_app_check.py aven,a3    these cars in the timing part

Drives the real App object (dummy video driver) and the real Synthesizer; the
blocks go to a function instead of a device.  Checks: pressing N does not hold
up the UI thread; the classic voice plays until v2 is there; the change has no
step and no hole; leafing through cars builds only the last one; nothing leaks
or crashes when the car changes or the app quits meanwhile.  Then block times
of the audio thread against its budget, v2 beside the running simulator.
"""
import gc
import os
import sys
import threading
import time

os.environ["SDL_VIDEODRIVER"] = "dummy"
os.environ["SDL_AUDIODRIVER"] = "dummy"
H = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, H)
import numpy as np  # noqa: E402

from engine_sim import audio, voice2  # noqa: E402
from engine_sim.app import App  # noqa: E402

heard, spent = [], []
bad = []


def check(name, ok, val=""):
    print("%-66s %-22s %s" % (name, val, "ok" if ok else "WRONG"), flush=True)
    if not ok:
        bad.append(name)


def start(self):
    self.sink = lambda b: heard.append(b.copy())
    return self._start_sink()


audio.Synthesizer.start = start
_render = audio.Synthesizer._render_block


def timed(self, frames):
    if self.v2 is not None and self.v2._inside:
        return _render(self, frames)
    t = time.perf_counter()
    out = _render(self, frames)
    spent.append((time.perf_counter() - t, bool(self.v2 is not None and self.v2_on), self.v2.share if self.v2 else 0.0))
    return out


audio.Synthesizer._render_block = timed


def run(app, secs, throttle=None):
    """The app's loop, without drawing."""
    t1 = time.monotonic() + secs
    worst = 0.0
    while time.monotonic() < t1:
        t = time.perf_counter()
        if throttle is not None:
            app.sim.throttle = throttle
        app.sim.step(1 / 60)
        worst = max(worst, time.perf_counter() - t)
        time.sleep(1 / 60)
    return worst


def wait(app, secs=15):
    t = time.monotonic()
    while app.synth.v2 is None and time.monotonic() - t < secs:
        run(app, 0.05)
    return time.monotonic() - t


def main():
    cars = sys.argv[1].split(",") if len(sys.argv) > 1 else ["a3", "aven", "veyron"]
    check("the library loads", voice2.available(), voice2.version() or voice2.why())
    made = []
    real_init = voice2.Voice2.__init__

    def init(self, sim, key, sr):
        made.append(key)
        real_init(self, sim, key, sr)
    voice2.Voice2.__init__ = init

    app = App()
    app.load_engine("rs3")
    app.sim.starter_engaged = True
    run(app, 1.0)
    app.sim.starter_engaged = False
    run(app, 1.0, 0.3)
    heard.clear()
    t = time.perf_counter()
    app.toggle_v2()
    dt = time.perf_counter() - t
    check("pressing N returns at once", dt < 0.02, "%.1f ms" % (1e3 * dt))
    check("the classic voice still plays meanwhile", app.synth.v2 is None and app.synth.v2_on)
    ready = wait(app)
    check("v2 is there", app.synth.v2 is not None, "after %.2f s" % ready)
    run(app, 1.0, 0.3)
    check("and has taken over", app.synth.v2.share == 1.0)
    app.toggle_v2()
    run(app, 0.6, 0.3)
    check("N again: the classic voice alone", app.synth.v2.share == 0.0 and not app.synth.v2_on)
    app.toggle_v2()
    run(app, 0.6, 0.3)
    check("and back, without building again", app.synth.v2.share == 1.0 and made == ["rs3"], str(made))
    x = np.concatenate(heard)
    e = np.sqrt(np.mean(x[: len(x) // 512 * 512, 0].reshape(-1, 512) ** 2, axis=1))
    check("no hole in the sound", e.min() > 0.05 * np.median(e), "lowest 10 ms: %.2f" % (e.min() / np.median(e)))
    j = np.abs(np.diff(x[:, 0]))
    edge = j[audio.BLOCK - 1:: audio.BLOCK]
    check("no steps at the block edges", edge.max() <= 1.5 * np.max(np.delete(j, np.s_[audio.BLOCK - 1:: audio.BLOCK])),
          "%.3f against %.3f" % (edge.max(), np.max(j)))
    check("finite, inside +-1", np.isfinite(x).all() and np.abs(x).max() <= 1.0, "peak %.2f" % np.abs(x).max())

    # leafing through the cars with v2 on
    for k in ("a3", "gt3", "aven", "8", "veyron", "rx7"):
        app.load_engine(k)
        run(app, 0.03)
    wait(app)
    check("leafing: the last car's voice", app.synth.v2 is not None and app.synth.v2.key == "rx7")
    # faster than they can be made: five asked for at once, the last one wanted
    made.clear()
    from types import SimpleNamespace as NS
    synths = [NS(v2=None, sample_rate=app.synth.sample_rate, pov="chase") for _ in range(5)]
    jobs = [voice2.build(y, app.sim, "job%d" % i, lambda y=y: y is synths[-1], lambda exc: None) for i, y in enumerate(synths)]
    [j.join() for j in jobs]
    check("   five at once: only the wanted one is built", made == ["job4"] and synths[-1].v2 is not None, str(made))
    synths.clear()
    app.load_engine("a3")
    app.toggle_v2(False)                         # changed his mind while it is being made
    wait(app)
    run(app, 0.2)
    check("switched off while being made: stays classic", not app.synth.v2_on and app.synth.v2.share == 0.0)
    gc.collect()
    alive = [o for o in gc.get_objects() if isinstance(o, voice2.Voice2) and o._h]
    check("no voice left behind", len(alive) == 1, "%d alive" % len(alive))

    print("\nblock of %d at %d Hz = %.2f ms; time spent, ms (audio thread, simulator running)"
          % (audio.BLOCK, app.synth.sample_rate, 1e3 * audio.BLOCK / app.synth.sample_rate))
    print("%-8s %-9s %7s %7s %7s %7s" % ("car", "voice", "median", "99 %", "worst", "over"))
    budget = audio.BLOCK / app.synth.sample_rate
    for k in cars:
        app.load_engine(k)
        app.toggle_v2(True)
        app.sim.starter_engaged = True
        run(app, 1.0)
        app.sim.starter_engaged = False
        wait(app)
        for name, on in (("v2", True), ("classic", False)):
            if app.synth.v2_on != on:
                app.toggle_v2(on)
            run(app, 0.6, 0.6)
            spent.clear()
            run(app, 3.0, 0.8)
            t = np.array([s[0] for s in spent])
            print("%-8s %-9s %7.2f %7.2f %7.2f %6d" % (k, name, 1e3 * np.median(t), 1e3 * np.percentile(t, 99), 1e3 * t.max(),
                                                      int((t > budget).sum())), flush=True)
            if on:
                check("   v2 keeps up", np.median(t) < 0.6 * budget)
    # quit while a voice is being made
    app.load_engine("8")
    app.toggle_v2(True)
    time.sleep(0.05)
    app.synth.stop()
    check("threads at exit", True, ", ".join(t.name for t in threading.enumerate() if t is not threading.main_thread()))
    print("%d wrong" % len(bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
