"""Hear v2 without the app: renders cars to WAV files and measures them.

    python tools/v2_listen.py aven                    the built-in drive (~30 s)
    python tools/v2_listen.py aven gt3 --view cabin   several cars, the driver's seat
    python tools/v2_listen.py aven --stems            and each part alone
    python tools/v2_listen.py aven --mode steady --rpm 3000 --pedal 1 --secs 5
    python tools/v2_listen.py aven --app              through the app's own simulator
                                                      and Python door instead
Options: --view chase|cabin|bay|all   --out DIR (default v2/listen)   --png
         --no-measure   --play        --build (cargo build first)

For each car: v2_<car>_<mode>_<view>.wav, the drive's log beside it (.csv) and,
with --png, a spectrogram.
"""
import argparse
import os
import subprocess
import sys

import numpy as np

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
V2 = os.path.join(ROOT, "v2")
sys.path.insert(0, ROOT)
sys.path.insert(0, os.path.join(ROOT, "tools"))


def cargo():
    env = dict(os.environ)
    env["PATH"] = os.path.join(os.path.expanduser("~"), ".cargo", "bin") + os.pathsep + env.get("PATH", "")
    subprocess.run(["cargo", "build", "--release"], cwd=V2, env=env, check=True)


def renderer(build):
    """The render program; built when there is none."""
    name = "render.exe" if os.name == "nt" else "render"
    own = os.environ.get("V2_RENDER")
    if own:
        return own
    places = [os.path.join(V2, t, "release", name) for t in ("target", "target-voice")]
    if build or not any(map(os.path.exists, places)):
        cargo()
        return places[0]
    return max(filter(os.path.exists, places), key=os.path.getmtime)


def through_the_app(key, view, path, sr=48000, block=512):
    """The same path the app takes: Simulator at 60 Hz, Voice2.block()."""
    from scipy.io import wavfile
    from engine_sim import presets
    from engine_sim.simulator import Simulator
    from engine_sim.voice2 import Voice2
    sim = Simulator(presets.ALL[key]())
    voice = Voice2(sim, key, sr)
    voice.pov = view
    dt, red = sim.drivetrain, sim.engine.redline_rpm
    out, log, next_frame, t = [], ["t,rpm,pedal,gear,speed,part"], 0.0, 0.0
    while t < 24.0:
        part = ("start" if t < 1.5 else "idle" if t < 4 else "blip" if t < 6 else "full" if t < 17
                else "overrun" if t < 21 else "settle")
        while next_frame <= t:
            sim.starter_engaged = t < 1.2
            sim.throttle = {"full": 1.0, "blip": 0.7 * (0.3 < (t - 4) % 1.0 < 0.55)}.get(part, 0.0)
            if part in ("full", "overrun"):
                dt.auto = True
                dt.auto_control(sim.rpm, sim.throttle, red, 1 / 60)
            elif part == "settle":
                dt.gear = 0
            sim.step(1 / 60)
            log.append("%.4f,%.1f,%.3f,%d,%.2f,%s" % (t, sim.rpm, sim.throttle, dt.gear, dt.v, part))
            next_frame += 1 / 60
        out.append(voice.block(block))
        t += block / sr
    s = voice.status()
    voice.close()
    x = np.concatenate(out)
    wavfile.write(path, sr, np.round(x * 32767).astype(np.int16))
    with open(os.path.splitext(path)[0] + ".csv", "w", encoding="utf-8") as f:
        f.write("\n".join(log) + "\n")
    print("%s through the app's door: %.1f s, faults %d, trim %.1f dB -> %s" % (key, t, s.faults, s.trim_db, path))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("cars", nargs="+")
    p.add_argument("--mode", default="drive", choices=["drive", "steady", "sweep"])
    p.add_argument("--view", default="chase", choices=["chase", "cabin", "bay", "all"])
    p.add_argument("--out", default=os.path.join(V2, "listen"))
    p.add_argument("--sr", type=int, default=48000)
    for n in ("rpm", "rpm2", "pedal", "secs", "gear"):
        p.add_argument("--" + n)
    p.add_argument("--stems", action="store_true")
    p.add_argument("--png", action="store_true")
    p.add_argument("--app", action="store_true")
    p.add_argument("--play", action="store_true")
    p.add_argument("--build", action="store_true")
    p.add_argument("--no-measure", action="store_true")
    a = p.parse_args()
    os.makedirs(a.out, exist_ok=True)
    exe = None if a.app else renderer(a.build)
    import v2_measure
    for key in a.cars:
        for view in (["chase", "cabin", "bay"] if a.view == "all" else [a.view]):
            wav = os.path.join(a.out, "v2_%s_%s_%s.wav" % (key, "app" if a.app else a.mode, view))
            if a.app:
                through_the_app(key, view, wav, a.sr)
            else:
                cmd = [exe, key, "--mode", a.mode, "--view", view, "--out", wav, "--sr", str(a.sr),
                       "--fleet", os.path.join(ROOT, "docs", "presets.json")]
                for n in ("rpm", "rpm2", "pedal", "secs", "gear"):
                    if getattr(a, n) is not None:
                        cmd += ["--" + n, getattr(a, n)]
                if a.stems:
                    cmd.append("--stems")
                if subprocess.run(cmd).returncode:
                    sys.exit(1)
            log = v2_measure.load_log(os.path.splitext(wav)[0] + ".csv")
            if not a.no_measure:
                x, sr = v2_measure.report(wav, log)
                if a.png:
                    v2_measure.picture([(os.path.basename(wav), x, sr, log)], os.path.splitext(wav)[0] + ".png")
            if a.play:
                import sounddevice as sd
                from scipy.io import wavfile
                sr, x = wavfile.read(wav)
                sd.play(x, sr)
                sd.wait()


if __name__ == "__main__":
    main()
