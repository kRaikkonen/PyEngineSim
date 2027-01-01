// Block, crank train, oil, starter.
import { T, TAU, RAD, v3, clamp, lathe, rod, ring, plate, circle, rect, wrap, box, tube, gear, bolt, place, along, across, shaft, crease } from './kit.js';
import { slide } from './spec.js';
const FLAT = (x, y, z) => place(x, y, z, -Math.PI / 2); // drawing in x-y laid down: thick along y, drawing y = -z

export function bottom(k, s) {
  const { B, S, r, n, rc, deck } = s, wall = 0.012, e = 'e';
  s.rows.forEach((w, i) => k.frame('c' + i, w.deg * RAD)); s.heads.forEach((h) => k.frame(h.key, h.a));
  const rowOf = Array(n); s.rows.forEach((w, i) => w.cyl.forEach((c) => { rowOf[c] = 'c' + i; }));
  s.rowOf = rowOf;
  // --- housings
  for (const h of s.heads) {
    const zc = (i) => deck * Math.sin(s.a[i] - h.a) * 0.96, low = s.flat ? rc * 0.7 : Math.max(s.linerLow - 0.1 * B, rc * 0.55), cs = h.cyl.map((i) => [s.x[i], -zc(i), 0.64 * B]);
    h.zc = zc;
    if (s.air) { for (const i of h.cyl) { const f = [], y0 = s.linerLow, t = deck - y0, m = 11; f.push([B * 0.53, 0]); for (let j = 0; j < m; j++) { const y = t * (j + 0.5) / m; f.push([B * 0.55, y - 0.0016], [B * 0.64, y - 0.0009], [B * 0.64, y + 0.0009], [B * 0.55, y + 0.0016]); } f.push([B * 0.53, t], [B * 0.508, t], [B * 0.508, 0], [B * 0.53, 0]); k.put('block', rowOf[i], 'cast', lathe(f, 36), place(s.x[i], y0, 0)); } }
    else {
      const hull = wrap(cs, 24), holes = cs.map((q) => circle(q[0], q[1], 0.515 * B, 28).reverse());
      k.put('block', h.key, 'cast', plate(hull, deck - low, 0.002, holes), FLAT(0, (deck + low) / 2, 0));
      if (!h.vr) k.put('block', h.key, 'cast', plate(rect(h.x1 - h.x0 + 1.24 * B, 1.56 * B, 0.01).map(([x, y]) => [x + (h.x0 + h.x1) / 2, y]), 0.2 * B, 0.0015, holes), FLAT(0, deck - 0.1 * B - 0.0004, 0));
      // deck flange, side ribs, core plugs
      for (const z of [-1, 1]) for (let j = 1; j < h.cyl.length * 2; j++) { const x = h.x0 + (h.x1 - h.x0) * (j - 0.5) / (h.cyl.length * 2 - 1); k.put('block', h.key, 'cast', box(0.007, deck - low - 0.02, 0.012, 0.001), place(x, (deck + low) / 2, z * (0.64 * B + 0.004 + (h.vr ? deck * 0.13 : 0)))); }
      const jac = h.cyl.map((i) => [s.x[i], -zc(i), 0.6 * B]), y0 = deck - Math.min(S * 0.95, deck - low - 0.01);
      k.put('waterjacket', h.key, 'water', plate(wrap(jac, 24), deck - y0 - 0.004, 0.001, h.cyl.map((i) => circle(s.x[i], -zc(i), 0.552 * B, 26).reverse())), FLAT(0, (deck + y0) / 2, 0));
      h.cyl.forEach((i) => k.put('block', h.key, 'brass', rod(0.16 * B, 0.004, 18), place(s.x[i], deck - 0.55 * S, h.side * (0.64 * B + (h.vr ? deck * 0.1 : 0)), h.side * Math.PI / 2)));
    }
    const gk = h.cyl.map((i) => [s.x[i], -zc(i), 0.66 * B]);
    k.put('headgasket', h.key, 'gasket', plate(s.air ? gk.length ? wrap(gk, 24) : [] : wrap(gk, 24), 0.0016, 0, h.cyl.map((i) => circle(s.x[i], -zc(i), 0.515 * B, 28).reverse())), FLAT(0, deck + 0.001, 0));
    for (const i of h.cyl) k.put('headgasket', h.key, 'steel', ring(0.53 * B, 0.508 * B, 0.0026, 32, 0.0002), place(s.x[i], deck - 0.0003, zc(i)));
  }
  for (let i = 0; i < n; i++) k.put('liner', rowOf[i], 'iron', lathe([[0.502 * B, 0], [0.52 * B, 0.002], [0.52 * B, deck - s.linerLow - 0.006], [0.54 * B, deck - s.linerLow - 0.004], [0.54 * B, deck - s.linerLow], [0.502 * B, deck - s.linerLow], [0.502 * B, 0]], 40), place(s.x[i], s.linerLow, 0));
  const mid = (s.xF + s.xR) / 2, rail = rc + wall + 0.012, panY = s.flat ? -rc * 0.72 : s.panY;
  const upper = wrap([[0, 0, rc + wall], [rail, panY + 0.01, 0.006], [-rail, panY + 0.01, 0.006]], 40), inner = wrap([[0, 0, rc], [rail - wall - 0.006, panY + 0.002, 0.003], [-(rail - wall - 0.006), panY + 0.002, 0.003]], 40);
  const cut = (p) => p.filter((q) => q[1] >= panY - 1e-6), low = (p) => [...cut(p)];
  // shell of the crankcase with a bulkhead at every main bearing
  k.put('crankcase', e, 'cast', plate(low(upper), s.len, 0.002, [low(inner).reverse()]), across(mid, 0, 0));
  const mains = []; for (let i = 0; i <= s.per; i++) mains.push((i - s.per / 2) * s.pitch);
  if (s.vr) { mains.length = 0; for (let i = 0; i <= n / s.heads.length; i++) mains.push((i - n / s.heads.length / 2) * s.pitch / 2); }
  s.mains = mains; const mw = s.vr ? 0.012 : 0.2 * B;
  for (const x of mains) {
    const half = low(inner).filter((q) => q[1] >= 0).sort((a, b) => Math.atan2(a[1], a[0]) - Math.atan2(b[1], b[0]));
    k.put('crankcase', e, 'cast', plate([...half, ...circle(0, 0, s.main * 1.08, 14, Math.PI, -Math.PI)], mw * 0.75, 0.001), across(x, 0, 0));
    const c = s.main * 1.08; k.put('maincap', e, 'iron', plate([[-c * 1.75, 0], ...circle(0, 0, c, 14, Math.PI, Math.PI).map((q) => q), [c * 1.75, 0], [c * 1.75, -c * 0.9], [c * 1.1, -c * 1.55], [-c * 1.1, -c * 1.55], [-c * 1.75, -c * 0.9]], mw * 0.9, 0.0015), across(x, -0.0006, 0));
    for (const z of [-1, 1]) k.put('bolts', e, 'dark', bolt(0.011, c * 1.1), place(x, -c * 0.98, z * c * 1.4, Math.PI));
    for (const a of [0, Math.PI]) k.put('mainbearing', e, 'bronze', lathe([[s.main * 1.005, 0], [s.main * 1.075, 0], [s.main * 1.075, mw * 0.62], [s.main * 1.005, mw * 0.62], [s.main * 1.005, 0]], 18, a + 0.02, Math.PI - 0.04), shaft(x - mw * 0.31, 0, 0));
  }
  for (const z of [-1, 1]) for (let i = 0; i < 2; i++) k.put('block', e, 'cast', rod(0.016, 0.014, 14), place(mid + (i ? 1 : -1) * s.len * 0.3, 0, z * (rc + wall - 0.004), z * Math.PI / 2));
  // --- sump
  const depth = s.dry ? 0.045 : Math.max(0.075, 0.9 * B), py = panY - 0.002, W = rail, deep = s.len * 0.45;
  const pan = [[-W, 0], [W, 0], [W, -0.008], [W - 0.016, -0.012], [W * 0.78, -depth], [-W * 0.78, -depth], [-(W - 0.016), -0.012], [-W, -0.008]], pin = [[-(W - 0.018), 0.001], [W - 0.018, 0.001], [W * 0.75, -depth + 0.004], [-W * 0.75, -depth + 0.004]];
  const shellPan = [[-W, 0], [-W, -0.008], [-(W - 0.016), -0.012], [-W * 0.78, -depth], [W * 0.78, -depth], [W - 0.016, -0.012], [W, -0.008], [W, 0], [W - 0.02, 0], [W - 0.021, -0.01], [W * 0.78 - 0.004, -depth + 0.004], [-W * 0.78 + 0.004, -depth + 0.004], [-(W - 0.021), -0.01], [-(W - 0.02), 0]];
  k.put('pan', e, 'alu', plate(shellPan, s.len, 0.0005), across(mid, py, 0)); for (const q of [-1, 1]) k.put('pan', e, 'alu', plate(pan, 0.005, 0.0005), across(mid + q * (s.len / 2 - 0.0025), py, 0));
  for (let j = 0; j < 7; j++) k.put('pan', e, 'alu', box(0.005, depth * 0.7, 0.006, 0.001), place(s.xF + s.len * (j + 0.5) / 7, py - depth * 0.55, W * 0.86, 0.22));
  for (let j = 0; j < 7; j++) k.put('pan', e, 'alu', box(0.005, depth * 0.7, 0.006, 0.001), place(s.xF + s.len * (j + 0.5) / 7, py - depth * 0.55, -W * 0.86, -0.22));
  k.put('gaskets', e, 'rubber', plate(rect(s.len, 2 * W, 0.01), 0.002, 0, [rect(s.len - 0.03, 2 * W - 0.036, 0.008).reverse()]), FLAT(mid, py + 0.001, 0));
  k.put('pan', e, 'steel', bolt(0.014, 0.01), place(mid + deep * 0.4, py - depth - 0.001, 0, Math.PI));
  k.put('oil', e, 'oil', plate(pin.map((q) => [q[0] * 0.96, Math.min(q[1], -depth * 0.45)]), s.len * 0.94, 0.001), across(mid, py, 0));
  // --- pistons and rods
  const br = B / 2 * 0.994, g = 0.0016, top = s.ch, groove = (y) => [[br, y + g], [br * 0.93, y + g], [br * 0.93, y - g], [br, y - g]], ys = [0.11, 0.17, 0.235].map((f) => top - f * B), dish = s.diesel ? 0.1 : s.turbo ? 0.035 : 0.012;
  const crown = lathe([[0, top - dish * B], [br * 0.5, top - dish * B], [br * 0.66, top - 0.004], [br * 0.7, top], [br - 0.0012, top], [br, top - 0.0012], ...ys.flatMap(groove), [br, top - 0.3 * B], [br * 0.9, top - 0.3 * B], [br * 0.86, top - 0.1 * B], [0, top - 0.1 * B]], 44);
  const body = [[crown]]; for (const a of [0, Math.PI]) { body.push([lathe([[br * 0.9, top - 0.3 * B], [br * 0.9, -s.skirt], [br * 0.996, -s.skirt], [br * 0.996, top - 0.3 * B]], 16, Math.PI / 2 + a - 0.95, 1.9)]); }
  for (const q of [-1, 1]) body.push([ring(0.17 * B, 0.115 * B, 0.13 * B, 22, 0.001), shaft(q * 0.27 * B - 0.065 * B, 0, 0)], [box(0.06 * B, top - 0.1 * B, 0.3 * B, 0.001), place(q * 0.27 * B, (top - 0.1 * B) / 2 + 0.05 * B, 0)]);
  const at = (i, m, st) => m.makeTranslation(s.x[i], slide(s, i, st.deg).pin, 0), list = s.rows.map((w) => w.cyl);
  const J = (parts) => { let g0 = parts; return joinAll(g0); };
  const ringsG = J(ys.map((y, j) => [lathe([[br * 0.94, y - g * 0.85], [B / 2, y - g * 0.85], [B / 2, y + g * 0.85], [br * 0.94, y + g * 0.85], [br * 0.94, y - g * 0.85]], 44, 0.03 + j * 2.1, TAU - 0.05)]));
  const pinG = J([[lathe([[0.055 * B, 0], [0.105 * B, 0], [0.112 * B, 0.001], [0.112 * B, 0.78 * B - 0.001], [0.105 * B, 0.78 * B], [0.055 * B, 0.78 * B], [0.055 * B, 0]], 24), shaft(-0.39 * B, 0, 0)]]);
  const clipG = J([-1, 1].map((q) => [tube(circle(0, 0, 0.108 * B, 16, 0.3, TAU - 0.9).map((c) => [q * 0.405 * B, c[0], c[1]]), 0.0009, { round: 5, seg: 22 })]));
  // rod: big end split at the pin, I-beam shank
  const w = s.rodW, bo = s.big * 0.93, bi = s.pin * 1.1, so = s.small * 0.92, si = 0.118 * B, Y = s.R, neck = 0.13 * B;
  const beam = (t, o0, o1) => plate([[-o0, bo * 0.8], [o0, bo * 0.8], [o1, Y - so * 0.8], [-o1, Y - so * 0.8]], t, 0.0008);
  const A = (m) => new T.Matrix4().multiplyMatrices(across(0, 0, 0), m || new T.Matrix4());
  const arcUp = [...circle(0, 0, bo, 22, 0, Math.PI), ...circle(0, 0, bi, 22, Math.PI, -Math.PI)], ear = (q) => plate([[q * bi * 1.02, 0], [q * bo * 1.22, 0], [q * bo * 1.16, bo * 0.42], [q * bo * 0.8, bo * 0.62]].sort(() => 0).slice()[q > 0 ? 'slice' : 'reverse'](), w * 0.86, 0.001);
  const flangeBar = (q) => plate([[q * (neck * 1.12), bo * 0.75], [q * (neck * 1.12 + 0.05 * B), bo * 0.75], [q * neck * 0.92, Y - so * 0.75], [q * (neck * 0.92 - 0.05 * B), Y - so * 0.75]][q > 0 ? 'slice' : 'reverse'](), w * 0.72, 0.0008);
  const rodG = J([[plate(arcUp, w, 0.0012), A()], [beam(w * 0.3, neck * 1.15, neck * 0.9), A()], [flangeBar(1), A()], [flangeBar(-1), A()], [ear(1), A()], [ear(-1), A()], [plate(circle(0, 0, so, 28), w * 1.02, 0.001, [circle(0, 0, si, 24).reverse()]), A(place(0, Y, 0))]]);
  const capG = J([[plate([...circle(0, 0, bi, 22, Math.PI, Math.PI), [bo * 1.22, 0], [bo * 1.16, -bo * 0.45], [bo * 0.62, -bo * 1.02], [-bo * 0.62, -bo * 1.02], [-bo * 1.16, -bo * 0.45], [-bo * 1.22, 0]], w, 0.0012), A(place(0, -0.0006, 0))]]);
  const shells = J([0, Math.PI].map((a) => [lathe([[s.pin * 1.005, 0], [s.pin * 1.095, 0], [s.pin * 1.095, w * 0.9], [s.pin * 1.005, w * 0.9], [s.pin * 1.005, 0]], 16, a + 0.02, Math.PI - 0.04), shaft(-w * 0.45, 0, 0)]));
  const rb = J([-1, 1].map((q) => [bolt(0.0085, bo * 0.85), place(0, -bo * 0.47, q * bo * 1.06, Math.PI)]));
  const M = new T.Matrix4();
  list.forEach((cyl, j) => {
    const f = 'c' + j, many = (id, mat, geo, lay) => k.many(id, f, mat, geo, cyl.length, (i, m, st) => lay(cyl[i], m, st));
    many('piston', 'alu', J(body), at); many('rings', 'steel', ringsG, at); many('pin', 'steel', pinG, at); many('clip', 'dark', clipG, at);
    const swing = (drop) => (i, m, st) => { const q = slide(s, i, st.deg); m.makeTranslation(s.x[i], q.u, q.w).multiply(M.makeRotationX(-q.lean)); if (st.open && drop) m.multiply(M.makeTranslation(0, -drop * st.open * B, 0)); };
    many('rod', 'forged', rodG, swing(0)); many('rodcap', 'forged', capG, swing(0.55)); many('rodbearing', 'bronze', shells, swing(0.25)); many('rodbolt', 'dark', rb, swing(1.0));
  });
  // --- crankshaft: throws shared where two cylinders' pins fall together
  const pieces = [], order = [...Array(n).keys()].sort((a, b) => s.x[a] - s.x[b]), throws = [];
  for (const i of order) { const a = ((s.a[i] / RAD - s.off[i]) % 360 + 360) % 360, l = throws[throws.length - 1], same = l && Math.abs(((l.a - a + 540) % 360) - 180) < 2 && s.x[i] - l.x1 < w * 1.5; if (same) { l.x1 = s.x[i]; l.i.push(i); } else throws.push({ a, x0: s.x[i], x1: s.x[i], i: [i] }); }
  const edge = (t) => [t.x0 - w * 0.54, t.x1 + w * 0.54];
  s.throws = throws;
  const web = (x0, x1, a, heavy) => {
    const t = x1 - x0; if (t < 0.001) return; const ro = s.pin * 1.22, mo = s.main * 1.3, c = s.cw;
    const o = heavy ? [...circle(0, r, ro, 12, 0.15, Math.PI - 0.3), [-mo, 0.15 * r], ...circle(0, 0, c, 20, Math.PI + 0.28, Math.PI - 0.56), [mo, 0.15 * r]] : wrap([[0, r, ro], [0, 0, mo]], 24);
    pieces.push([plate(o, t, Math.min(0.002, t * 0.2)), new T.Matrix4().makeRotationX(a * RAD).multiply(across((x0 + x1) / 2, 0, 0))]);
  };
  const front = s.xF - 0.012, rear = s.xR + 0.012; let last = front;
  throws.forEach((t, j) => {
    const [a, b] = edge(t), nx = throws[j + 1], pv = throws[j - 1], between = (p, q) => mains.find((x) => x > p && x < q);
    pieces.push([rod(s.pin, b - a + 0.004, 28, 0.0005), new T.Matrix4().makeRotationX(t.a * RAD).multiply(shaft(a - 0.002, r, 0))]);
    const gapF = pv ? a - edge(pv)[1] : 1, mainF = !pv || between(pv.x1, t.x0) !== undefined, gapR = nx ? edge(nx)[0] - b : 1, mainR = !nx || between(t.x1, nx.x0) !== undefined, wt = 0.15 * B;
    const fw = mainF ? Math.min(wt, gapF * 0.34) : gapF / 2, rw = mainR ? Math.min(wt, gapR * 0.34) : gapR / 2;
    web(a - fw, a, t.a, mainF && (!s.vr || j % 2 === 0)); web(b, b + rw, t.a, mainR && (!s.vr || j % 2)); t.f = a - fw; t.b = b + rw;
  });
  throws.forEach((t, j) => { const x0 = j ? throws[j - 1].b : front, x1 = t.f; if (x1 > x0) pieces.push([rod(s.main, x1 - x0 + 0.004, 32, 0.0005), shaft(x0 - 0.002, 0, 0)]); });
  pieces.push([rod(s.main, rear - throws[throws.length - 1].b, 32, 0.0005), shaft(throws[throws.length - 1].b, 0, 0)], [rod(s.main * 0.62, 0.11, 24), shaft(front - 0.105, 0, 0)], [rod(s.main * 1.35, 0.012, 32), shaft(rear - 0.012, 0, 0)]);
  const turn = (o, st) => { o.rotation.x = st.deg * RAD; };
  k.move('crank', e, 'forged', joinAll(pieces), turn);
  for (const [x, q] of [[s.xF - 0.002, 1], [s.xR - 0.006, 1]]) k.put('crankseal', e, 'rubber', ring(s.main * 1.5, s.main * 1.01, 0.009, 32, 0.001), shaft(x, 0, 0));
  // --- flywheel end
  const Rf = Math.max(rc * 1.18, 0.125) * (s.pro === 'formula' ? 0.72 : 1), fx = rear + 0.001; s.Rf = Rf; s.fx = fx;
  const teeth = Math.round(Rf * 2 * Math.PI / 0.0088);
  k.move('ringgear', e, 'forged', joinAll([[gear(Rf + 0.003, teeth, 0.011, { hole: Rf - 0.006 }), across(fx + 0.009, 0, 0)]]), turn);
  if (s.auto) k.move('flexplate', e, 'steel', joinAll([[plate(circle(0, 0, Rf - 0.006, 48), 0.003, 0.0005, [circle(0, 0, 0.02, 18).reverse(), ...[0, 1, 2, 3, 4, 5].map((j) => circle(Rf * 0.58 * Math.cos(j * TAU / 6), Rf * 0.58 * Math.sin(j * TAU / 6), Rf * 0.17, 16).reverse())]), across(fx + 0.006, 0, 0)], [rod(s.main * 1.2, 0.008, 24), shaft(fx, 0, 0)]]), turn);
  else k.move('flywheel', e, 'dark', joinAll([[lathe([[0, 0], [s.main * 1.3, 0], [s.main * 1.3, 0.008], [Rf * 0.62, 0.008], [Rf * 0.7, 0.002], [Rf - 0.006, 0.002], [Rf - 0.006, 0.02], [Rf * 0.97 - 0.006, 0.022], [Rf * 0.55, 0.022], [Rf * 0.52, 0.016], [0, 0.016]], 56), shaft(fx, 0, 0)], ...Array.from({ length: 6 }, (_, j) => [bolt(0.011, 0.004), new T.Matrix4().makeRotationX(j * TAU / 6).multiply(place(fx + 0.016, s.main * 0.8, 0, 0, 0, -Math.PI / 2))])]), turn);
  const dx = s.xF - 0.075, rd = Math.max(0.062, rc * 0.78); s.dx = dx; s.rd = rd;
  k.move('damper', e, 'iron', joinAll([[lathe([[s.main * 0.65, 0], [s.main * 1.1, 0], [s.main * 1.1, 0.006], [rd * 0.72, 0.006], [rd * 0.72, 0.022], [s.main * 0.65, 0.022]], 40), shaft(dx, 0, 0)], [ring(rd, rd * 0.78, 0.024, 48, 0.0015), shaft(dx, 0, 0)]]), turn);
  k.move('damper', e, 'rubber', joinAll([[ring(rd * 0.785, rd * 0.715, 0.02, 48, 0.0005), shaft(dx + 0.001, 0, 0)]]), turn);
  const gr = [[rd * 0.3, 0]]; for (let j = 0; j < 6; j++) gr.push([rd * 0.86, 0.002 + j * 0.0036], [rd * 0.8, 0.0038 + j * 0.0036]); gr.push([rd * 0.86, 0.0236], [rd * 0.84, 0.026], [rd * 0.3, 0.026], [rd * 0.3, 0]);
  k.move('crankpulley', e, 'dark', joinAll([[lathe(gr, 48), shaft(dx - 0.028, 0, 0)], [bolt(0.022, 0.01), place(dx - 0.028, 0, 0, 0, 0, Math.PI / 2)]]), turn); s.px = dx - 0.015;
  // --- starter
  const si2 = s.heads.length === 1 ? -1 : 1, rs = 0.034, sz = si2 * (Rf + 0.014) * 0.94, sy = -(Rf + 0.014) * 0.34, sl = Math.min(0.15, s.len * 0.4);
  k.put('starter', e, 'dark', lathe([[0, 0], [rs * 0.5, 0], [rs * 0.9, 0.008], [rs, 0.014], [rs, sl - 0.02], [rs * 0.94, sl - 0.014], [rs * 0.94, sl], [0, sl]], 30), shaft(fx - sl - 0.012, sy, sz));
  k.put('starter', e, 'cast', lathe([[0, 0], [rs * 1.12, 0], [rs * 1.12, 0.01], [rs * 0.8, 0.028], [rs * 0.55, 0.03], [0, 0.03]], 30), shaft(fx - 0.022, sy, sz));
  k.put('solenoid', e, 'steel', lathe([[0, 0], [0.019, 0], [0.021, 0.002], [0.021, 0.068], [0.019, 0.07], [0, 0.07]], 24), shaft(fx - 0.095, sy + rs + 0.018, sz)); for (const q of [-1, 1]) k.put('solenoid', e, 'copper', rod(0.004, 0.016, 10), place(fx - 0.095, sy + rs + 0.018 + q * 0.009, sz, 0, 0, Math.PI / 2));
  k.move('starter', e, 'steel', joinAll([[gear(0.0125, 10, 0.016, { hole: 0.004 }), across(0, 0, 0)], [rod(0.005, 0.05, 12), shaft(-0.045, 0, 0)]]), (o, st) => { o.position.set(fx + 0.001 - 0.012 + (st.starter ? 0.014 : -0.008), sy, sz); o.rotation.x = -st.deg * RAD * Rf / 0.0125; });
  // --- oil system
  const ox = s.xF + 0.004, or = Math.max(0.034, 0.42 * B);
  k.put('oilpump', e, 'cast', plate(circle(0, 0, or * 1.15, 40), 0.018, 0.002, [circle(0, 0, or * 0.9, 30).reverse()]), across(ox + 0.012, 0, 0));
  k.move('oilpump', e, 'steel', joinAll([[gear(or * 0.62, 9, 0.012, { hole: s.main * 0.8, depth: or * 0.2 }), across(0, 0, 0)]]), (o, st) => { o.position.set(ox + 0.012, 0, 0); o.rotation.x = st.deg * RAD; });
  k.move('oilpump', e, 'dark', joinAll([[plate(circle(0, 0, or * 0.89, 40), 0.011, 0.0006, [Array.from({ length: 60 }, (_, j) => { const t = j / 60 * TAU, q = or * (0.72 + 0.06 * Math.cos(10 * t)); return [q * Math.cos(t), q * Math.sin(t)]; }).reverse()]), across(0, 0, 0)]]), (o, st) => { o.position.set(ox + 0.012, or * 0.03, 0); o.rotation.x = st.deg * RAD * 0.9; });
  const pu = [mid + s.len * 0.1, py - depth * 0.72, 0];
  k.put('pickup', e, 'steel', tube([[ox + 0.02, -or * 1.05, 0], [ox + 0.05, py - depth * 0.35, 0], [pu[0] - 0.03, pu[1] + 0.02, 0], [pu[0], pu[1] + 0.006, 0]], 0.0075, { round: 12 })); k.put('pickup', e, 'dark', lathe([[0, 0], [0.026, 0], [0.03, 0.003], [0.026, 0.009], [0.009, 0.014], [0, 0.014]], 26), place(...pu));
  const fz = -(rc + wall), fxo = s.xF + s.len * 0.24, dir = [0, -0.45, -1], fp = [fxo, -rc * 0.25, fz + 0.004], fe = [fxo, fp[1] + dir[1], fp[2] + dir[2]], fm = along(fp, fe);
  k.put('oilcooler', e, 'alu', joinAll(Array.from({ length: 7 }, (_, j) => [box(0.078, 0.0034, 0.078, 0.0008, 0.0), place(0, 0.014 + j * 0.0052, 0)])), fm); k.put('oilcooler', e, 'cast', rod(0.03, 0.05, 20), fm);
  k.put('oilfilter', e, 'paint', lathe([[0, 0], [0.036, 0], [0.038, 0.003], [0.038, 0.07], [0.034, 0.08], [0.014, 0.084], [0, 0.084]], 32), fm.clone().multiply(place(0, 0.052, 0)));
  for (let j = 0; j < 12; j++) k.put('oilfilter', e, 'paint', box(0.004, 0.018, 0.0025, 0.0005), fm.clone().multiply(place(0, 0, 0, 0, j * TAU / 12)).multiply(place(0.038, 0.122, 0)));
  const gy = s.flat ? rc * 0.86 : rc + wall * 0.2, gz = s.flat ? 0 : rc * 0.35; k.put('gallery', e, 'oil', rod(0.006, s.len * 0.94, 12), shaft(s.xF + s.len * 0.03, gy, gz)); for (const x of mains) k.put('gallery', e, 'oil', tube([[x, gy, gz], [x, s.main * 1.05, 0]], 0.0032, { round: 8, straight: true, seg: 2 }));
  k.put('gallery', e, 'oil', tube([fp, [fxo, gy * 0.6, fz * 0.75], [fxo, gy, gz]], 0.005, { round: 8 }));
  const ds = -(rc + wall + 0.01) ; k.put('dipstick', e, 'steel', tube([[mid + 0.02, py - 0.01, ds + 0.004], [mid + 0.02, 0.02, ds - 0.01], [mid + 0.035, deck * 0.8, ds - 0.035], [mid + 0.04, s.top * 0.96, ds - 0.045]], 0.0036, { round: 8 })); k.put('dipstick', e, 'yellow', tube(circle(0, 0, 0.011, 14).map((c) => [mid + 0.04 + c[0], s.top * 0.96 + 0.014 + c[1], ds - 0.045]), 0.0028, { closed: true, round: 8, seg: 24 }));
  const gz2 = -(rc + wall + 0.004); k.put('oilsensor', e, 'brass', rod(0.008, 0.012, 6), place(fxo + 0.075, -0.01, gz2, -Math.PI / 2)); k.put('oilsensor', e, 'plastic', rod(0.0095, 0.024, 16), place(fxo + 0.075, -0.01, gz2 - 0.011, -Math.PI / 2));
  // --- feet
  for (const q of [-1, 1]) {
    const z0 = q * (rc + wall - 0.002), z1 = q * (rc + 0.085), x = mid - s.len * 0.06, y = -0.006;
    k.put('mount', e, 'cast', joinAll([[plate([[z0, 0.04], [z1, 0.012], [z1, -0.004], [z0, -0.04]][q > 0 ? 'reverse' : 'slice'](), 0.05, 0.003), across(x, y, 0)]])); k.put('mount', e, 'rubber', lathe([[0, 0], [0.024, 0], [0.03, 0.008], [0.03, 0.03], [0.024, 0.038], [0, 0.038]], 26), place(x, y - 0.043, z1 - q * 0.012)); k.put('mount', e, 'dark', rod(0.033, 0.005, 26), place(x, y - 0.05, z1 - q * 0.012)); k.put('mount', e, 'steel', bolt(0.014, 0.02), place(x, y + 0.014, z1 - q * 0.012));
  }
  s.mid = mid; s.panLow = py - depth;
  const D = 0.9 * B;
  const X = -2.7 * D, sg = sz > 0 ? 1 : -1;
  k.apart('pan', [0, X - 3.6 * B, 0]).apart('oil', [0, X - 2.9 * B, 0]).apart('gaskets', [0, X - 2.6 * B, 0]).apart('pickup', [0, X - 2.0 * B, 0]).apart('crank', [0, X, 0]).apart('mainbearing', [0, X * 0.45, 0]).apart('maincap', [0, X - 1.0 * B, 0]).apart('bolts', [0, X - 1.5 * B, 0]).apart('oilpump', [-1.5 * B, X, 0]).apart('crankseal', [0, X, 0])
    .apart('damper', [-3.4 * B, X, 0]).apart('crankpulley', [-4.1 * B, X, 0]).apart('flywheel', [2.0 * B, X, 0]).apart('flexplate', [2.0 * B, X, 0]).apart('ringgear', [1.3 * B, X, 0]).apart('starter', [-0.6 * B, X * 0.5, sg * 2.0 * B]).apart('solenoid', [-0.6 * B, X * 0.5 + 0.7 * B, sg * 2.0 * B]).apart('oilfilter', [0, -0.9 * B, -3.0 * B]).apart('oilcooler', [0, -0.5 * B, -2.0 * B]).apart('oilsensor', [0, 0, -1.6 * B]).apart('dipstick', [0, 0.8 * B, -2.4 * B]).apart('mount', [0, X * 0.4, 0]).apart('crankcase', [0, 0, 0]);
  s.up = { liner: 1.0 * D, block: 0.75 * D };
  k.apart('liner', [0, 1.3 * D, 0]).apart('headgasket', [0, 6.2 * D, 0]).apart('waterjacket', [0, 0.6 * D, 0]).apart('block', [0, 0.3 * D, 0]).apart('block', [0, 0, 0], 'e').apart('gallery', [0, 0, 0]);
  for (const id of ['piston', 'rings', 'pin', 'clip']) k.apart(id, [0, { piston: 4.3, rings: 5.0, pin: 3.75, clip: 3.6 }[id] * D, 0]); for (const id of ['rod', 'rodcap', 'rodbearing', 'rodbolt']) k.apart(id, [0, 2.9 * D, 0]);
}
import { join } from './kit.js';
export const joinAll = (l) => join(l);
