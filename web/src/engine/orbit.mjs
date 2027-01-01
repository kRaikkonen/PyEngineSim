// node web/src/engine/orbit.mjs [keys,...] : whatever spins must spin about its own axis.  Lists turning parts whose middle travels.
import { readFileSync } from 'node:fs'; import { engine } from './build.js'; import { T } from './kit.js';
const F = JSON.parse(readFileSync(new URL('../../dist/data/cars.json', import.meta.url))), found = new Map(); let n = 0;
// these do go round or to and fro
const FREE = new Set(['piston', 'rings', 'pin', 'clip', 'rod', 'rodcap', 'rodbolt', 'rodbearing', 'rotor', 'apexseal', 'sideseal', 'propeller']);
for (const k of process.argv[2] ? process.argv[2].split(',') : Object.keys(F)) {
  const q = engine(k, F[k].cfg, 0xaa2222, 0.5), mv = []; q.kit.root.traverse((o) => { if (o.geometry && !o.isInstancedMesh && !FREE.has(o.userData.id)) { o.geometry.computeBoundingBox(); mv.push({ o, c: o.geometry.boundingBox.getCenter(new T.Vector3()), lo: null, hi: null, turned: 0, r0: null }); } }); n++;
  for (let i = 0; i < 24; i++) { const st = { deg: i * 67, thr: 0.5, shaft: 90000, heat: 0.3, open: 0, vi: 0, ve: 0, load: 1, fire: true, dt: 0.016, shown: 3000, rpm: 3000, starter: 1, boost: 0.5, gear: 3, clutch: 1 }; q.kit.ticks.forEach((f) => f(st));
    for (const m of mv) { m.o.updateMatrix(); const p = m.c.clone().applyMatrix4(m.o.matrix), r = m.o.quaternion; m.r0 ??= r.clone(); m.turned = Math.max(m.turned, m.r0.angleTo(r)); m.lo ? (m.lo.min(p), m.hi.max(p)) : ((m.lo = p.clone()), (m.hi = p.clone())); } }
  for (const m of mv) if (m.turned > 1) { const s = m.hi.clone().sub(m.lo), d = Math.max(s.x, s.y, s.z); if (d > 0.006) { const e = found.get(m.o.userData.id) || found.set(m.o.userData.id, [0, []]).get(m.o.userData.id); e[0] = Math.max(e[0], d); e[1].push(k); } }
  q.kit.dispose?.();
}
for (const [id, [d, ks]] of found) console.log(id.padEnd(18), (d * 1000).toFixed(0).padStart(4) + ' mm', ks.length, ks.slice(0, 6).join(' ')); console.log('cars', n, 'parts off their axis', found.size);
