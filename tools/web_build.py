"""Builds the web page into web/dist: the voice as WebAssembly, the cars, the files.

    python tools/web_build.py            # all of it
    python tools/web_build.py --files    # only copy html, css, js again

Then tools/web_deploy.sh puts web/dist on Cloudflare Pages.
"""
import json
import os
import re
import shutil
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
WEB, DIST, V2 = (os.path.join(ROOT, p) for p in ("web", os.path.join("web", "dist"), "v2"))
CARGO = shutil.which("cargo") or os.path.expanduser("~/.cargo/bin/cargo")
POINTS = 25
TARGET = os.path.join(V2, os.environ.get("V2_TARGET", "target"))  # another one leaves running tools alone
BRANDS = ["Aston Martin", "Alfa Romeo", "Formula Drift", "Hot Wheels", "RJ Anderson", "Mercedes-Benz", "Mercedes-AMG", "Hoonigan", "Supermarine"]


def curve(key):
    from engine_sim import presets
    from engine_sim.simulator import Simulator
    eng = presets.ALL[key]()
    top = eng.redline_rpm
    rpm = [top * (0.1 + 0.95 * i / (POINTS - 1)) for i in range(POINTS)]
    nm, _ = Simulator(eng).dyno_curve(rpm, include_electric=True)
    return key, [round(float(x), 1) for x in nm]


def layout(c):
    n, a = len(c["cylinders"]), sorted({x["bank_angle_deg"] for x in c["cylinders"]})
    if c["is_rotary"]:
        return f"{n // 2} 转子", f"{n // 2}-rotor"
    if c["is_radial"]:
        return f"星型 {n} 缸", f"{n}-cyl radial"
    if c["is_w"]:
        return f"W{n}", f"W{n}"
    if len(a) == 1:
        return f"直列 {n} 缸", f"I{n}"
    if a[-1] - a[0] > 150:
        return f"水平对置 {n} 缸", f"flat-{n}"
    return (f"VR{n}",) * 2 if a[-1] - a[0] < 20 else (f"V{n}",) * 2


def probe(key):
    exe = os.path.join(TARGET, "release", "probe" + (".exe" if os.name == "nt" else ""))
    return key, [json.loads(subprocess.run([exe, key, what], capture_output=True, text=True, check=True).stdout) for what in ("--calibration", "--pipes")]


def wasm():
    env = dict(os.environ, RUSTFLAGS="-C target-feature=+simd128 --remap-path-prefix " + os.path.expanduser("~") + "=.", CARGO_PROFILE_RELEASE_DEBUG="0",
               CARGO_PROFILE_RELEASE_STRIP="symbols", CARGO_PROFILE_RELEASE_LTO="fat", CARGO_PROFILE_RELEASE_CODEGEN_UNITS="1", CARGO_PROFILE_RELEASE_PANIC="abort")
    subprocess.run([CARGO, "build", "--release", "-q", "--target-dir", TARGET], cwd=V2, check=True)
    subprocess.run([CARGO, "build", "--release", "-q", "--target", "wasm32-unknown-unknown", "-p", "v2-voice", "--lib", "--target-dir", os.path.join(TARGET, "web")], cwd=V2, env=env, check=True)
    shutil.copy(os.path.join(TARGET, "web", "wasm32-unknown-unknown", "release", "v2_voice.wasm"), os.path.join(DIST, "data", "voice.wasm"))


def cars():
    with open(os.path.join(ROOT, "docs", "presets.json"), encoding="utf-8") as f:
        fleet = json.load(f)
    with ThreadPoolExecutor(6) as t:
        probed = dict(t.map(probe, fleet))
    with ProcessPoolExecutor(12) as p:
        nm = dict(p.map(curve, fleet, chunksize=4))
    out = {}
    for k, c in fleet.items():
        name, (zh, en) = c["name"], layout(c)
        brand = next((b for b in BRANDS if name.startswith(b)), name.split()[0])
        brand = {"Mercedes-AMG": "Mercedes-Benz", "RJ Anderson": "Race trucks", "Hoonigan": "Ford", "Supermarine": "Aircraft", "Grumman": "Aircraft", "Formula Drift": "Formula Drift"}.get(brand, brand)
        model = name if brand in ("Aircraft", "Race trucks", "Ford") else re.sub("^(Mercedes-Benz|Mercedes-AMG) ", "", name) if brand == "Mercedes-Benz" else name[len(brand):].strip()
        litres = c["_derived"]["total_displacement_L"]
        fed = {"na": ("自然吸气", "NA"), "turbo": ("涡轮", "turbo"), "twincharged": ("双增压", "twincharged")}.get(c["induction"], ("机械增压", "supercharged"))
        cfg = {a: b for a, b in c.items() if b is not None and a != "_derived"}
        cal, cfg["_pipe"] = probed[k]
        cfg["_derived"] = {"total_displacement_L": litres}
        out[k] = {"name": name, "brand": brand, "model": model, "cfg": cfg, "cal": cal, "nm": nm[k],
                  "spec": [f"{zh} · {litres:.1f} 升 · {fed[0]} · {c['redline_rpm']:.0f} 转红线", f"{en} · {litres:.1f} l · {fed[1]} · {c['redline_rpm']:.0f} rpm"]}
    with open(os.path.join(DIST, "data", "cars.json"), "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, separators=(",", ":"))


def files():
    for d in ("src", "data"):
        os.makedirs(os.path.join(DIST, d), exist_ok=True)
    for f in ("index.html", "style.css", "app.js"):
        shutil.copy(os.path.join(WEB, f), DIST)
    shutil.rmtree(os.path.join(DIST, "src"))
    shutil.copytree(os.path.join(WEB, "src"), os.path.join(DIST, "src"), ignore=shutil.ignore_patterns("*.mjs"))
    with open(os.path.join(DIST, "_headers"), "w", encoding="utf-8", newline="\n") as f:
        f.write("/*\n  Cache-Control: no-cache\n  X-Content-Type-Options: nosniff\n")


if __name__ == "__main__":
    files()
    if "--files" not in sys.argv:
        wasm()
        cars()
    for d, _, names in os.walk(DIST):
        for n in names:
            p = os.path.join(d, n)
            print(f"{os.path.getsize(p):>9}  {os.path.relpath(p, DIST)}")
