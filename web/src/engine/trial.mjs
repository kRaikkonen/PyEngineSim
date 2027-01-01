// node web/src/engine/trial.mjs : builds every car's engine; reports errors, bad numbers, triangle counts, times.
import { readFileSync } from 'node:fs'; import { engine } from './build.js';
const F = JSON.parse(readFileSync(new URL('../../dist/data/cars.json', import.meta.url))); let bad = 0, worst = [0], slow = [0], few = [999];
for (const k of (process.argv[2] ? process.argv[2].split(',') : Object.keys(F))) {
  try {
    const t = performance.now(), q = engine(k, F[k].cfg, 0xaa2222), ms = performance.now() - t, st = { deg: 123, thr: 0.5, shaft: 1, heat: 0.3, open: 0, vvt: 0.5, load: 1, fire: true, dt: 0.01, rpm: 3000, starter: 0 }; q.kit.ticks.forEach((f) => f(st));
    let tri = 0, calls = 0; const nan = new Set(); q.kit.root.traverse((o) => { if (!o.geometry) return; calls++; const a = o.geometry.attributes.position.array; tri += a.length / 9 * (o.count || 1); if (!a.length || a.some((v) => !Number.isFinite(v)) || (o.instanceMatrix && o.instanceMatrix.array.some((v) => !Number.isFinite(v)))) nan.add(o.userData.id); });
    if (nan.size) { bad++; console.log(k, 'BAD', [...nan].join(' ')); } if (tri > worst[0]) worst = [tri, k, calls]; if (ms > slow[0]) slow = [ms, k]; if (q.kit.parts.size < few[0]) few = [q.kit.parts.size, k];
  } catch (e) { bad++; console.log(k, e.stack.split('\n').slice(0, 4).join(' ')); }
}
console.log('bad', bad, '| most triangles', worst.join(' '), '| slowest', slow.join(' ms '), '| fewest parts', few.join(' '));
