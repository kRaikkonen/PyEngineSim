// node web/test.mjs [first] [step] : every car (or every step-th) driven through the demo and through the voice.
// Checks: loads, no trap, finite sound, revs inside the band, the gears get used; prints 0-100 km/h.
import { readFileSync } from 'node:fs';
import { Car, Demo } from './src/car.js';
const at = (p) => new URL(p, import.meta.url), fleet = JSON.parse(readFileSync(at('dist/data/cars.json'), 'utf8'));
const mod = await WebAssembly.compile(readFileSync(at('dist/data/voice.wasm')));
const [first, step] = [+(process.argv[2] || 0), +(process.argv[3] || 1)];
let bad = 0;
for (const key of Object.keys(fleet).filter((_, i) => i % step === first)) {
  const f = fleet[key], fail = [];
  // the driving alone: a full-throttle run from rest
  const run = new Car(key, f.cfg, f.nm); run.start(); let t100 = 0, top = 0, t = 0;
  for (; t < 3; t += 0.004) run.step(0.004, 0, 0);
  const idle = run.rpm; run.to(1);
  for (t = 0; t < 40; t += 0.004) { run.boost = f.cfg.boost_bar || 0; run.step(0.004, 1, 0); top = Math.max(top, run.rpm); if (!t100 && run.v > 27.78) t100 = t; }
  if (Math.abs(idle / run.idle - 1) > 0.12) fail.push('idle ' + idle.toFixed(0));
  if (!run.prop && run.gear < 2) fail.push('gear ' + run.gear);
  if (top > run.top) fail.push('over ' + top);
  const x = (await WebAssembly.instantiate(mod, {})).exports, view = (T, p, n) => new T(x.memory.buffer, p, n);
  const text = new TextEncoder().encode(JSON.stringify(f.cfg) + '\0'), j = x.v2_alloc(text.length), row = x.v2_alloc(224), out = x.v2_alloc(2048);
  view(Uint8Array, j, text.length).set(text); view(Float64Array, row, 28).set(f.cal);
  const v = x.v2_create_calibrated(j, 48000, row);
  if (!v) fail.push('no voice');
  else {
    const car = new Car(key, f.cfg, f.nm), demo = new Demo(car); let peak = 0, sum = 0, n = 0;
    x.v2_set_view(v, 0); x.v2_set_open(v, 1); x.v2_set_volume(v, 1);
    try {
      for (let s = 0; s < 14; s += 256 / 48000) {
        car.step(256 / 48000, ...demo.step(256 / 48000)); x.v2_set_drive(v, ...car.drive()); x.v2_render(v, out, 256);
        for (const q of view(Float32Array, out, 512)) { if (!Number.isFinite(q)) throw new Error('not finite'); peak = Math.max(peak, Math.abs(q)); sum += q * q; n++; }
      }
    } catch (e) { fail.push(String(e)); }
    const db = 10 * Math.log10(sum / n + 1e-20);
    if (db < -45) fail.push('quiet ' + db.toFixed(0)); if (peak > 1.0001) fail.push('clips ' + peak);
    console.log(key.padEnd(13), 'idle', idle.toFixed(0).padStart(5), ' 0-100', run.prop ? '   -' : t100.toFixed(1).padStart(4), ' level', db.toFixed(0), ' peak', peak.toFixed(2), fail.length ? '  FAIL ' + fail.join(', ') : '');
  }
  if (fail.length) bad++;
}
console.log('failed:', bad); process.exitCode = bad ? 1 : 0;
