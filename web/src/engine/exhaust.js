// The exhaust behind the headers: the car's own, or the one the player draws.  Points are kept in the engine's space (metres).
import { T, TAU, v3, clamp, lerp, lathe, ring, tube, flange, pierced, plate, circle, box, along, place, join, rod } from './kit.js';
import { ghost } from './kit.js';
const POS = { mid: [-0.75, 0.45], rear: [-1.65, 0.45], front: [1.35, 0.55] };
export const where = (s) => (s.pro === 'truck' ? [2, 1.1] : s.pro === 'air' ? [1, 1.9] : s.pro === 'formula' ? POS.mid : POS[s.c.engine_layout] || POS.front);
export const toCar = (s, p) => { const [y, h] = where(s); return [-p[2], y - p[0], p[1] + h].map((v) => Math.round(v * 1000) / 1000); };
const fromCar = (s, [x, y, z]) => { const [e, h] = where(s); return [e - y, z - h, -x]; };
export const MATERIALS = { stainless: [0xd6d8d8, 1, 0.24, 1.2], titanium: [0xb9b2a8, 1, 0.3, 0.9], inconel: [0x9a948c, 1, 0.38, 0.8], steel: [0x6a6866, 0.8, 0.55, 1.6] };
export const LIMITS = { bore: [36, 130], wall: [0.6, 3], litres: [2, 45], holeBox: [2, 6], poroBox: [0.1, 0.5], hole: [3, 12], poro: [0.1, 0.55], tipLen: [0.06, 0.3] };
/** designs kept in the browser from before the pipes had their right size are brought up to date by `renew` */
const NOW = 2;

/** the two banks' pipes end in one silencer, and side by side behind it */
const shared = (c, two) => two && (c.bank_joint === 'box' || c.exhaust_channels < 2);
/** pipe ends of the car as it left the factory, in engine space */
function ends(s) {
  const c = s.c, two = s.start.length > 1, C = (x, y, z) => v3(...fromCar(s, [x, y, z]));
  if (s.pro === 'truck') return [C(-1.1, 0.4, 3.4), C(1.1, 0.4, 3.4)];
  if (s.pro === 'formula') return c.induction === 'turbo' || !two ? [C(0, -1.9, 0.75)] : [C(-0.28, -1.35, 0.75), C(0.28, -1.35, 0.75)];
  if (shared(c, two)) return c.bank_joint === 'box' ? [C(-0.085, -2.2, 0.42), C(0.085, -2.2, 0.42)] : [C(0.42, -2.2, 0.33), C(0.58, -2.2, 0.33)];
  return two ? [C(-0.5, -2.2, 0.33), C(0.5, -2.2, 0.33)] : [C(0.5, -2.2, 0.33)];
}
const nearest = (s, z) => s.start.reduce((a, b) => (Math.abs(b.p.z - z) < Math.abs(a.p.z - z) ? b : a)).p;
const mm = (v) => Math.round(v * 1000) / 1000, list = (pts) => pts.map((p) => [p.x, p.y, p.z].map(mm));
const curve = (p) => new T.CatmullRomCurve3(p.map((q) => v3(...q)), false, 'centripetal');
/** half a metre of pipe is the least there can be.  With the engine in the tail it is led outwards (to end there, or round and back to the middle), on a single-seater further back. */
const atLeast = (s, p, round = false, least = 0.55) => {
  for (let i = 0; i < 60 && curve(p).getLength() < least; i++) {
    const n = p.length - 1, q = Math.sign(p[n][2]) || 1, out = s.pro !== 'formula' && (round || Math.abs(p[n][2]) < 0.62) ? 0.02 : 0;
    for (let j = 1; j <= n; j++) { const f = round ? (j < n ? 1 : 0) : j === n ? 1 : j === n - 1 && n > 1 ? 0.6 : 0; p[j][2] = mm(p[j][2] + q * out * f); p[j][0] = mm(p[j][0] + (out ? 0 : 0.02) * f); }
  }
  return p;
};
export function stock(s) {
  const fl = s.start[0].p.y, out = ends(s), one = shared(s.c, s.start.length > 1);
  const way = (e, i) => {
    const a = nearest(s, one ? out[i].z * 9 - (out[0].z + out[1].z) * 4.5 : e.z), L = e.x - a.x, f = Math.min(fl, e.y), mid = (out[0].z + out[out.length - 1].z) / 2;
    if (s.pro === 'formula') return [a, v3(lerp(a.x, e.x, 0.4), lerp(a.y, e.y, 0.55), lerp(a.z, e.z, 0.45)), v3(lerp(a.x, e.x, 0.75), e.y - 0.01, e.z), e];
    if (s.pro === 'truck') return [a, v3(lerp(a.x, e.x, 0.5), a.y, lerp(a.z, e.z, 0.5)), v3(e.x, a.y + 0.05, e.z * 0.96), v3(e.x, a.y + 0.6, e.z), e];
    // into the front of a silencer that lies across the tail
    if (one) { const w = mid + Math.sign(e.z - mid) * 0.2, x = e.x - 0.3; return L > 1.6 ? [a, v3(a.x + 0.35, f, lerp(a.z, w * 0.6, 0.5)), v3(a.x + L * 0.55, f, w * 0.7), v3(x - 0.34, f + 0.02, w), v3(x, e.y, lerp(w, e.z, 0.4)), e] : [a, v3(lerp(a.x, x, 0.5), lerp(a.y, e.y, 0.45), lerp(a.z, w, 0.6)), v3(x, e.y, lerp(w, e.z, 0.4)), e]; }
    return L > 1.6 ? [a, v3(a.x + 0.35, f, lerp(a.z, e.z * 0.35, 0.5)), v3(a.x + L * 0.55, f, e.z * 0.35), v3(e.x - 0.75, f + 0.02, e.z * 0.7), v3(e.x - 0.42, e.y, e.z), e] : [a, v3(a.x + L * 0.35, lerp(a.y, e.y, 0.4), lerp(a.z, e.z, 0.35)), v3(a.x + L * 0.6, e.y, lerp(a.z, e.z, 0.9)), e];
  };
  return out.map((e, i) => atLeast(s, list(way(e, i)), one));
}
/** what the voice's own model of this car is made of (probe --pipes), or a guess */
const PIPE = (c) => c._pipe || { bore: [60, 44], boxes: [['chambered', 12]], valve: false };
function base(s) {
  const c = s.orig || s.c, P = PIPE(c), last = P.boxes[P.boxes.length - 1], paths = stock(s), one = shared(c, s.start.length > 1);
  return { v: NOW, paths, bore: Math.round(P.bore[paths.length > 1 ? 1 : 0]), wall: 1.2, mat: 'stainless', cat: c.has_gpf ? 'gpf' : c.has_cat && !c.real_no_cat ? 'cat' : 'none', muffler: last ? last[0] : 'none', litres: last ? last[1] : 12, front: P.boxes.length > 1 ? P.boxes[0][1] : 0,
    valve: !!P.valve, x: c.bank_joint === 'y', one, holeBox: 3.5, poroBox: 0.3, tip: 'round', tipLen: 0.12, hole: 6, poro: 0.3, sleeve: 'plain', mirror: true };
}
export const PRESETS = ['stock', 'twin', 'side', 'high', 'straight', 'ak'];
/** a whole design from a name */
export function preset(s, name) {
  const d = { ...base(s), name }; if (name === 'stock') return d;
  const P = PIPE(s.orig || s.c), fl = s.start[0].p.y, [ey, eh] = where(s), back = ey + 2.2, a = (z) => nearest(s, z), low = Math.max(fl, -eh + 0.16), big = P.boxes.length ? d.litres : 8;
  // a sports silencer: a pierced tube in wool, smaller than the factory's, with a flap past it
  const sport = (share) => Object.assign(d, { muffler: 'perforated', litres: mm(clamp(big * share, 4, 24)), front: 0, valve: true }), open = () => Object.assign(d, { muffler: 'none', front: 0, valve: false, cat: 'none' });
  const pair = (way, one = false) => { d.paths = [1, -1].map((q) => atLeast(s, list(way(a(q), q)), one)); d.bore = Math.round(P.bore[1]); d.one = one; };
  const twin = (zEnd, yEnd, xEnd) => pair((p, q) => { const L = xEnd - p.x; return [p, v3(p.x + L * 0.25, low, lerp(p.z, q * zEnd * 0.5, 0.6)), v3(p.x + L * 0.62, low + 0.01, q * zEnd * 0.8), v3(xEnd - Math.min(0.34, L * 0.22), yEnd, q * zEnd), v3(xEnd, yEnd, q * zEnd)]; });
  if (name === 'twin') { twin(0.5, 0.33 - eh, back); d.x = s.start.length > 1; if (!P.boxes.length) sport(0.6); }
  if (name === 'side') { const x = s.pro === 'car' ? Math.min(Math.max(s.start[0].p.x + 0.55, s.c.engine_layout === 'front' ? 1.6 : 0), back - 0.12) : s.start[0].p.x + 0.55; pair((p, q) => [p, v3(lerp(p.x, x, 0.45), low, q * 0.42), v3(x - 0.1, low, q * 0.68), v3(x + 0.08, low + 0.02, q * 0.9)]); open(); d.x = false; d.tip = 'slash'; }
  if (name === 'high') { const y = 0.66 - eh; pair((p, k) => { const L = back - p.x; return [p, v3(p.x + L * 0.4, low + 0.03, k * 0.16), v3(p.x + L * 0.72, lerp(low, y, 0.45), k * 0.1), v3(back - Math.min(0.24, L * 0.2), y, k * 0.07), v3(back, y + 0.01, k * 0.07)]; }, true); sport(0.35); d.x = false; }
  if (name === 'straight') { if (s.start.length > 1) pair((p) => { const L = back - p.x; return [p, v3(p.x + L * 0.33, low, p.z), v3(p.x + L * 0.7, low + 0.01, p.z), v3(back, low + 0.03, p.z)]; }); else { const p = s.start[0].p, L = back - p.x; d.paths = [atLeast(s, list([p, v3(p.x + L * 0.33, low, p.z), v3(p.x + L * 0.7, low + 0.01, p.z), v3(back, low + 0.03, p.z)]))]; d.bore = Math.round(P.bore[0]); } open(); d.x = false; d.bore = Math.round(clamp(d.bore * 1.08, ...LIMITS.bore)); }
  if (name === 'ak') { if (!d.one) { twin(0.52, 0.35 - eh, back + 0.02); d.x = s.start.length > 1; } sport(0.45); Object.assign(d, { mat: 'titanium', wall: 0.9, tip: 'pierced', tipLen: 0.15, sleeve: 'carbon', hole: 7, poro: 0.34, cat: d.cat === 'none' ? 'none' : 'cat' }); }
  return d;
}
/** boxes on the way: share of the length, what they are, how large.  One that both pipes share lies across the car, `wide` metres of it. */
function boxes(s, d, L) {
  const o = [], r = d.bore / 2000, n = d.paths.length, one = d.one && n === 2, put = (at, id, kind, len, R, more) => o.push({ at, id, kind, len, R, ...more });
  const round = (litres, len, kind) => clamp(Math.sqrt(litres / 1000 / Math.PI / len + (kind === 'chambered' ? 0 : (r + 0.0012) ** 2)), r * 1.25 + 0.006, 0.2);
  if (d.cat !== 'none') { const h = Math.min(d.cat === 'gpf' ? 0.26 : 0.17, L * 0.3); put(clamp(0.24 / L + 0.05, 0.08, 0.3), d.cat === 'gpf' ? (s.diesel ? 'dpf' : 'gpf') : s.diesel ? 'dpf' : 'cat', 'brick', h, r * 1.75 + 0.012); }
  if (d.muffler === 'none') return o;
  // the shapes the voice's own model has (sizes.rs, exhaust.rs): 42 mm of wool round the tube; chambers 1.6 times as long as wide
  const wool = (q) => Math.PI * ((q + 0.042) ** 2 - q * q), short = L < 1.5;
  if (d.front > 0 && !short) { const h = clamp(d.front / n / 1000 / wool(r), 0.14, Math.min(0.5, L * 0.2)); put(0.46, 'resonator', 'perforated', h, round(d.front / n, h, 'perforated'), { hole: 3.5, poro: 0.3 }); }
  // (no room for two boxes behind an engine in the tail: one that is as large)
  const V = (d.litres + (short ? d.front : 0)) / (one ? 1 : n), most = one ? 0.72 : Math.min(0.65, L * 0.34);
  const h = clamp(d.muffler === 'chambered' ? 1.6 * Math.cbrt(V / 1600) : V / 1000 / wool(one ? r * Math.SQRT2 : r), one ? 0.36 : 0.18, most), R = round(V, h, d.muffler), along = one ? 2 * R : h;
  // behind it a tail pipe, a fifth of the way: the gas standing in it is what holds the low notes back
  put(clamp(1 - (along / 2 + clamp(0.19 * (L - along), 0.24, 0.5)) / L, 0.35, 0.92), 'muffler', d.muffler, along, R, { hole: d.holeBox, poro: d.poroBox, wide: one ? h : 0 }); return o;
}
/** what the voice is told; null for the car's own exhaust.  `way`: the pipes in the car's space, where they are known already */
export function toVoice(s, d, way) {
  if (!d || d.name === 'stock') return null;
  const L = Math.min(...lengths(d)), two = d.paths.length === 2, r = d.bore / 2000, list = boxes(s, d, L).filter((b) => b.kind !== 'brick');
  return { paths: way || d.paths.map((p) => p.map((q) => toCar(s, q))), radius_m: r, wall_mm: d.wall, material: d.mat, cat: d.cat !== 'none', valve: !!d.valve && list.length > 0, ...(two && d.x ? { x: 0.36 } : {}), ...(two && d.one ? { one: true } : {}),
    boxes: list.map((b) => ({ at: +b.at.toFixed(3), kind: b.kind, length_m: +(b.wide || b.len).toFixed(3), diameter_m: +(b.R * 2).toFixed(3), hole_mm: b.hole, porosity: b.poro })),
    tip: { radius_m: +(r * (d.tip === 'round' ? 1 : 1.12)).toFixed(4), length_m: d.tipLen, perforated: d.tip === 'pierced', hole_mm: d.hole, porosity: d.poro, slash: d.tip === 'slash', sleeve: true } };
}
export const lengths = (d) => d.paths.map((p) => curve(p).getLength());
/** a design that was kept by an older page: the lines as they were drawn, everything else as it is done now */
export function renew(cfg, m) {
  const d = m.ex; if (!d || d.v === NOW) return; const way = m.voice?.paths; if (!way || way.length > 2) { delete m.ex; delete m.voice; return; }
  const P = PIPE(cfg), last = P.boxes[P.boxes.length - 1], n = d.paths.length, was = d.name === 'straight' ? 1.08 : 1;
  Object.assign(d, { v: NOW, bore: Math.round(P.bore[n > 1 ? 1 : 0] * was), litres: last ? last[1] : 8, front: 0, valve: d.muffler !== 'none' && (!!P.valve || d.name === 'ak'), x: false, one: false }); delete d.box;
  try { m.voice = toVoice({ c: cfg, diesel: cfg.injection === 'diesel' }, d, way); } catch { delete m.ex; delete m.voice; }
}

/** colours that heat leaves on titanium and steel: straw, purple, blue, then bare metal again */
const TINT = [[1, 1, 1], [0.98, 0.83, 0.5], [0.82, 0.5, 0.42], [0.55, 0.38, 0.75], [0.33, 0.5, 0.95], [0.6, 0.78, 0.92]];
const tint = (h) => { const u = clamp(h, 0, 0.999) * (TINT.length - 1), i = u | 0, f = u - i; return TINT[i].map((v, k) => lerp(v, TINT[i + 1][k], f)); };

export class Pipes {
  constructor(view) { this.view = view; this.root = new T.Group(); view.extra.add(this.root); this.mats = []; }
  clear() { this.root.traverse((o) => { o.geometry?.dispose(); }); this.root.clear(); for (const m of this.mats) m.dispose(); this.mats = []; }
  add(id, g, m) { const o = new T.Mesh(g, m); o.userData = { id, solid: m }; this.root.add(o); return o; }
  mat(c, metal, rough, more = {}) { const m = new T.MeshStandardMaterial({ color: c, metalness: metal, roughness: rough, ...more }); this.mats.push(m); return m; }
  build(s, d) {
    this.clear(); this.s = s; this.d = d; if (!s.start?.length || !d) return; const r = d.bore / 2000, [col, me, ro] = MATERIALS[d.mat], M = this.mat(col, me, ro, { vertexColors: true }), S = this.mat(0xcfd3d6, 1, 0.3), K = this.mat(0x1b1d20, 0.35, 0.28), B = this.mat(0xc9b48a, 0.1, 0.9), W = this.mat(0xe6e0c8, 0, 1), I = this.mat(col, me, ro * 0.9, { side: T.DoubleSide });
    // one box: shell, and what is in it; `m` stands it on its front face
    const can = (b, m, h) => {
      const R = b.R, oval = b.id === 'muffler' ? new T.Matrix4().makeScale(1.25, 1, 0.92) : new T.Matrix4(), c = 0.03, mm = m.clone().multiply(oval), hole = b.wide ? 0 : r;
      this.add(b.id, join([[lathe([[hole, 0], [hole * 1.05, 0.0], [R - 0.004, c], [R, c + 0.006], [R, h - c - 0.006], [R - 0.004, h - c], [hole * 1.05, h], [hole, h]], 44), mm], ...[0.16, 0.84].map((q) => [ring(R * 1.015, R * 0.99, 0.008, 44), mm.clone().multiply(place(0, h * q, 0))])]), b.id === 'muffler' && d.sleeve === 'carbon' ? K : I);
      if (b.kind === 'brick') { const q = [], n = 9; for (let i = -n; i <= n; i++) for (let j = -n; j <= n; j++) { const u = i / n * R * 0.9, w = j / n * R * 0.9; if (Math.hypot(u, w) < R * 0.88) q.push([box(R * 0.075, h - 2.4 * c, R * 0.075, 0), place(u, h / 2, w)]); } this.add(b.id, join(q.map(([g, x]) => [g, mm.clone().multiply(x)])), b.id === 'cat' ? B : W); }
      else if (b.kind === 'chambered') { const pl = (y) => [plate(circle(0, 0, R * 0.985, 40), 0.002, 0.0003, [circle(R * 0.42, 0, r * 0.62, 18).reverse(), circle(-R * 0.42, 0, r * 0.62, 18).reverse()]), mm.clone().multiply(place(0, y, 0, Math.PI / 2))]; this.add(b.id, join([pl(h * 0.36), pl(h * 0.66), ...[[1, 0.02, 0.5], [-1, 0.22, 0.82], [1, 0.52, 0.98]].map(([q, y0, y1]) => [ring(r * 0.62, r * 0.58, h * (y1 - y0), 24), mm.clone().multiply(place(q * R * 0.42, h * y0, 0))])]), S); }
      else { const core = pierced(r, h - 0.02 - (b.wide ? 2 * c : 0), Math.max(b.hole, 3.2) / 1000, b.poro, 0.0012, 0.04, 6); this.add(b.id, join([[core, m.clone().multiply(place(0, 0.01 + (b.wide ? c : 0), 0))]]), I); this.add(b.id, join([[lathe([[R * 0.96, c + 0.01], [r * 1.04, c + 0.01], [r * 1.04, c + 0.02], [R * 0.96, c + 0.02], [R * 0.96, c + 0.01]], 30), mm]]), W); }
    }, across = [];
    this.pipes = d.paths.map((p) => {
      const cv = curve(p), L = cv.getLength(), bx = boxes(s, d, L), at = (x) => cv.getPointAt(clamp(x / L, 0, 1)), tipAt = L - d.tipLen * 0.55, cuts = []; let from = 0; for (const b of bx) { cuts.push([from, b.at * L - b.len / 2 + 0.01]); from = b.at * L + b.len / 2 - 0.01; } cuts.push([from, L - d.tipLen * 0.4]);
      const heat = d.mat === 'titanium' ? 1 : d.mat === 'stainless' ? 0.42 : 0, weld = [];
      for (const [a, b] of cuts) {
        if (b - a < 0.02) continue; const N = Math.max(3, Math.ceil((b - a) / 0.05)), pts = Array.from({ length: N + 1 }, (_, i) => at(a + (b - a) * i / N));
        const col2 = (t) => { const x = a + (b - a) * t, near = Math.exp(-x / 0.5) * 0.85 + Math.max(...[a, b].map((q) => Math.exp(-Math.abs(x - q) / 0.035))) * 0.95; return tint(Math.min(1, near) * heat); };
        this.add('pipe', tube(pts, r, { seg: N * 4, round: 26, caps: false, color: col2 }), M); weld.push(a, b);
      }
      const dirAt = (x) => cv.getTangentAt(clamp(x / L, 0, 1)), seat = (x, back = 0) => { const q = at(x), t = dirAt(x); return along(q.clone().addScaledVector(t, -back), q.clone().add(t)); };
      this.add('pipe', join([...weld.slice(1, -1).map((x) => [ring(r * 1.07, r * 0.98, 0.006, 30, 0.002), seat(x, 0.003)]), [flange(r * 1.03, 0.01, 1.7), new T.Matrix4().compose(at(0.006), new T.Quaternion().setFromUnitVectors(v3(0, 0, 1), dirAt(0)), v3(1, 1, 1))]]), S);
      for (const b of bx) { const a = b.at * L - b.len / 2; if (b.wide) { across.push([b, at(b.at * L)]); continue; } can(b, along(at(a), at(a + b.len)), at(a).distanceTo(at(a + b.len))); }
      // the mouth
      const e = at(L), u = dirAt(L), mt = along(e.clone().addScaledVector(u, -d.tipLen), e), rt = r * (d.tip === 'round' ? 1.14 : 1.24), h = d.tipLen;
      if (d.tip === 'pierced') { this.add('tip', join([[lathe([[r, 0], [rt, 0.018], [rt, h], [rt - 0.0016, h], [rt - 0.0016, 0.02], [r, 0.003]], 56), mt]]), d.sleeve === 'carbon' ? this.mat(0x1b1d20, 0.35, 0.28, { side: T.DoubleSide }) : I); this.add('tip', join([[pierced(rt - 0.009, h - 0.012, d.hole / 1000, d.poro, 0.0013, 0.05, 10), mt.clone().multiply(place(0, 0.01, 0))], [ring(rt - 0.001, rt - 0.0105, 0.0016, 56, 0.0004), mt.clone().multiply(place(0, h - 0.003, 0))]]), I); }
      else { const g = lathe([[r, 0], [rt, 0.014], [rt, h * 0.97], [rt + 0.0016, h], [rt - 0.003, h], [rt - 0.003, 0.016], [r, 0.003]], 56); if (d.tip === 'slash') { const P = g.attributes.position; for (let i = 0; i < P.count; i++) P.setY(i, P.getY(i) + (P.getY(i) / h) * P.getX(i) * 0.55); } this.add('tip', join([[g, mt]]), I); }
      this.add('tip', join([[ring(r * 1.25, r * 1.02, 0.012, 30), seat(tipAt - d.tipLen * 0.6)]]), S); void rod; void TAU;
      return { cv, L };
    });
    const mid = (x) => this.pipes.map((q) => q.cv.getPointAt(x));
    if (across.length === 2) { const [b, p] = across[0], c = p.clone().add(across[1][1]).multiplyScalar(0.5), h = v3(0, 0, b.wide / 2); can(b, along(c.clone().sub(h), c.clone().add(h)), b.wide); }
    if (d.x && d.paths.length === 2) { const [p, q] = mid(0.36), u = q.clone().sub(p).setLength(r * 0.6); this.add('pipe', tube([p.add(u), q.sub(u)], r * 0.92, { seg: 10, round: 24, caps: false }), I); }
    // four turbines, two pipes: the others join on
    for (const o of s.start) { if (d.paths.some((p) => o.p.distanceTo(v3(...p[0])) < 0.03)) continue; const e = this.pipes.map((q) => q.cv.getPointAt(Math.min(0.5, 0.26 / q.L))).sort((a, b) => a.distanceTo(o.p) - b.distanceTo(o.p))[0]; this.add('pipe', tube([o.p.clone(), o.p.clone().add(v3(0.07, 0, 0)), e], Math.min(r, o.r || r) * 0.96, { seg: 16, round: 22, caps: false }), I); }
    this.size();
  }
  size() { const b = new T.Box3().setFromObject(this.root); this.box = b.isEmpty() ? null : { c: b.getCenter(v3()), h: b.getSize(v3()).multiplyScalar(0.5) }; }
}

/** drag the knots, press a small plus to add one; double click takes one away */
export class Editor {
  constructor(view, pipes, change) { Object.assign(this, { view, pipes, change, on: false }); this.g = new T.Group(); view.scene.add(this.g); view.overlay = this.g; this.hit = null; this.lastTap = 0; }
  open(ink) {
    this.on = true; this.ink = ink; const v = this.view; v.grab = (e) => this.grab(e); v.drag = (e) => this.drag(e); v.drop = (e) => this.drop(e); v.hover = (e) => this.hover(e); v.target = null; this.ground(); this.knots(); this.aim();
  }
  close() { this.on = false; const v = this.view; v.grab = v.drag = v.drop = v.hover = null; v.target = null; this.wipe(this.g); v.el.style.cursor = ''; }
  wipe(g) { if (g === this.g) this.k = null; g.traverse((o) => { o.geometry?.dispose(); o.material?.dispose?.(); }); g.clear(); }
  aim() { const b = this.pipes.box; if (b) { const h = b.h.clone(); h.y = Math.max(h.y, 0.3); h.z = Math.max(h.z, 0.55); this.view.target = { c: b.c.clone(), h }; } }
  ground() { // the car's wheels and tail as thin lines, for scale
    this.wipe(this.g); const s = this.pipes.s, m = new T.LineBasicMaterial({ color: this.ink, transparent: true, opacity: 0.38 }), line = (p) => { const l = new T.Line(new T.BufferGeometry().setFromPoints(p.map((q) => v3(...fromCar(s, q)))), m); this.g.add(l); }; if (s.pro === 'air') return;
    const wb = s.pro === 'truck' ? 2.4 : 1.32, tw = s.pro === 'truck' ? 1.05 : 0.79, R = s.c.wheel_radius || 0.33;
    for (const x of [-tw, tw]) for (const y of [-wb, wb]) for (const q of [0, 0.22]) line(Array.from({ length: 41 }, (_, i) => [x - Math.sign(x) * q * (q ? 1 : 0), y + R * Math.cos(i / 40 * TAU), R + R * Math.sin(i / 40 * TAU)]));
    if (s.pro === 'car') { const w = 0.92; for (const z of [0.28, 0.62]) line([[-w, -1.72, z], [-w + 0.05, -2.02, z], [-w + 0.28, -2.17, z], [0, -2.2, z], [w - 0.28, -2.17, z], [w - 0.05, -2.02, z], [w, -1.72, z]]); for (const q of [-1, 1]) { line([[q * (w - 0.28), -2.17, 0.28], [q * (w - 0.28), -2.17, 0.62]]); line([[q * w, -0.95, 0.24], [q * w, 0.95, 0.24]]); } } line([[-1.1, -2.2, 0], [1.1, -2.2, 0], [1.1, 2.1, 0], [-1.1, 2.1, 0], [-1.1, -2.2, 0]]);
  }
  knots() {
    if (this.k) { this.wipe(this.k); this.g.remove(this.k); } this.k = new T.Group(); this.g.add(this.k); const d = this.pipes.d, rr = d.bore / 2000 * 0.62 + 0.014;
    d.paths.forEach((p, pi) => { p.forEach((q, i) => { if (!i) return; const o = new T.Mesh(new T.SphereGeometry(rr, 20, 14), new T.MeshBasicMaterial({ color: i === p.length - 1 ? 0xffd23a : 0xffffff, transparent: true, opacity: 0.95, depthTest: false })); o.position.set(...q); o.renderOrder = 5; o.userData = { pi, i, kind: 'knot' }; this.k.add(o); });
      if (p.length < 12) for (let i = 0; i < p.length - 1; i++) { const a = v3(...p[i]), b = v3(...p[i + 1]); if (a.distanceTo(b) < 0.16) continue; const o = new T.Mesh(new T.SphereGeometry(rr * 0.52, 14, 10), new T.MeshBasicMaterial({ color: 0x2fa8ff, transparent: true, opacity: 0.9, depthTest: false })), cv = curve(p); o.position.copy(cv.getPoint((i + 0.5) / (p.length - 1))); o.renderOrder = 5; o.userData = { pi, i, kind: 'plus' }; this.k.add(o); } });
  }
  find(e) { const r = this.view.el.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top, reach = e.pointerType === 'touch' ? 30 : 18; let best = null; this.view.cam.updateMatrixWorld(); for (const o of this.k.children) { const q = o.position.clone().project(this.view.cam), d = Math.hypot((q.x + 1) / 2 * r.width - x, (1 - q.y) / 2 * r.height - y) + (o.userData.kind === 'plus' ? 5 : 0); if (d < reach && (!best || d < best.d)) best = { d, o }; } return best?.o; }
  hover(e) { this.view.el.style.cursor = this.find(e) ? 'grab' : ''; }
  grab(e) {
    const o = this.find(e); if (!o) return false; const d = this.pipes.d, { pi, i, kind } = o.userData, now = performance.now(); this.view.el.setPointerCapture?.(e.pointerId);
    if (kind === 'knot' && this.last === pi + ':' + i && now - this.lastTap < 350 && d.paths[pi].length > 3 && i < d.paths[pi].length - 1) { for (const q of this.twins(pi)) d.paths[q].splice(i, 1); this.last = null; this.redo(true); return true; } this.last = pi + ':' + i; this.lastTap = now;
    let n = i; if (kind === 'plus') { const mid = o.position.toArray(); for (const q of this.twins(pi)) d.paths[q].splice(i + 1, 0, q === pi ? mid : [mid[0], mid[1], -mid[2]]); n = i + 1; }
    const p = v3(...d.paths[pi][n]), nrm = this.view.cam.getWorldDirection(v3()); this.hit = { pi, i: n, id: e.pointerId, plane: new T.Plane().setFromNormalAndCoplanarPoint(nrm, p) }; const g = this.view.ray(e.clientX, e.clientY).ray.intersectPlane(this.hit.plane, v3()); this.hit.off = p.clone().sub(g || p); this.redo(false); this.view.el.style.cursor = 'grabbing'; return true;
  }
  /** the other pipe follows when both are drawn alike */
  twins(pi) { const d = this.pipes.d; return d.mirror && d.paths.length === 2 && d.paths[0].length === d.paths[1].length ? [pi, 1 - pi] : [pi]; }
  drag(e) {
    const h = this.hit; if (!h || h.id !== e.pointerId) return false; const g = this.view.ray(e.clientX, e.clientY).ray.intersectPlane(h.plane, v3()); if (!g) return true; g.add(h.off); const d = this.pipes.d, s = this.pipes.s, [ey, eh] = where(s), r = d.bore / 2000;
    g.y = clamp(g.y, -eh + r + 0.05, s.pro === 'truck' ? 3 : 1.15 - eh + 0.3); g.z = clamp(g.z, -1.15, 1.15); g.x = clamp(g.x, s.start[0].p.x - 0.6, ey + 2.6); for (const q of this.twins(h.pi)) d.paths[q][h.i] = [g.x, g.y, q === h.pi ? g.z : -g.z].map((v) => Math.round(v * 1000) / 1000);
    d.name = 'own'; const now = performance.now(); if (now - (this.t || 0) > 40) { this.t = now; this.redo(false); } return true;
  }
  drop(e) { if (!this.hit || this.hit.id !== e.pointerId) return false; this.hit = null; this.view.el.style.cursor = ''; this.redo(true); return true; }
  redo(done) { const d = this.pipes.d; if (d.name === 'stock') d.name = 'own'; this.pipes.build(this.pipes.s, d); this.view.skin(); this.knots(); if (done) { this.aim(); this.change(d); } }
}
void ghost;
