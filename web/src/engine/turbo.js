// A turbocharger as it is built: compressor cover with volute and ported inlet, milled wheel with splitters, backplate,
// bearing housing with oil and water, turbine wheel, iron volute with flange and V-band, wastegate with its actuator.
// Local frame: shaft along x, compressor towards -x; r2 = compressor wheel radius.
import { T, TAU, RAD, v3, clamp, lathe, rod, ring, plate, circle, rect, wrap, box, tube, bolt, place, along, across, shaft, join, crease, flange } from './kit.js';

/** blades of a radial wheel: u runs along the flow, v from hub to shroud */
export function wheel(r2, { n = 6, splitter = true, turbine = false } = {}) {
  const L = r2 * (turbine ? 0.62 : 0.66), p = [], put = (...q) => { for (const a of q) p.push(...a); };
  const hubR = (u) => r2 * (turbine ? 0.24 + 0.74 * u ** 2.4 : 0.21 + 0.77 * u ** 2.2), hubX = (u) => -L * Math.cos(u * Math.PI / 2) ** 0.9;
  const shR = (u) => r2 * (turbine ? 0.8 + 0.2 * u ** 2 : 0.73 + 0.27 * u ** 3), shX = (u) => -L * 0.98 * (1 - u) ** (turbine ? 1.05 : 0.8) - r2 * 0.085 * u;
  const th = (u, v) => (turbine ? -0.95 * (1 - u) ** 1.8 * (0.55 + 0.45 * v) : -1.0 * (1 - u) ** 1.5 * (0.6 + 0.4 * v) + 0.62 * u ** 2.2);
  const blade = (a0, from) => {
    const N = 14, M = 5, at = (i, j, side) => { const u = from + (1 - from) * i / N, v = j / M, r = hubR(u) + (shR(u) - hubR(u)) * v, x = hubX(u) + (shX(u) - hubX(u)) * v, t = a0 + th(u, v) + side * r2 * 0.016 * (1.5 - v) / r; return [x, r * Math.cos(t), r * Math.sin(t)]; };
    for (const s of [-1, 1]) for (let i = 0; i < N; i++) for (let j = 0; j < M; j++) { const a = at(i, j, s), b = at(i + 1, j, s), c = at(i + 1, j + 1, s), d = at(i, j + 1, s); if (s > 0) put(a, b, c, a, c, d); else put(a, c, b, a, d, c); }
    for (let i = 0; i < N; i++) put(at(i, M, -1), at(i, M, 1), at(i + 1, M, 1), at(i, M, -1), at(i + 1, M, 1), at(i + 1, M, -1)); for (const i of [0, N]) for (let j = 0; j < M; j++) put(at(i, j, -1), at(i, j + 1, -1), at(i, j + 1, 1), at(i, j, -1), at(i, j + 1, 1), at(i, j, 1));
  };
  for (let i = 0; i < n; i++) { blade(i / n * TAU, 0); if (splitter) blade((i + 0.5) / n * TAU, 0.3); }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(new Float32Array(p), 3));
  const hub = []; for (let i = 0; i <= 18; i++) hub.push([hubR(i / 18), hubX(i / 18)]);
  return join([[crease(g, 50)], [lathe([[0, hub[0][1] - r2 * 0.02], [hubR(0) * 0.96, hub[0][1] - r2 * 0.02], ...hub, [r2, 0], [r2, r2 * 0.05], [r2 * 0.3, r2 * 0.1], [0, r2 * 0.1]], 48), shaft(0, 0, 0)], [plate(circle(0, 0, hubR(0) * 0.62, 6), r2 * 0.14, r2 * 0.01), across(hub[0][1] - r2 * 0.09, 0, 0)]]);
}
/** spiral casing round the x axis whose section grows with the angle, then a straight neck */
function volute(r, amax, neck, { hand = 1, start = 0, wall = 1, x = 0 } = {}) {
  const pts = [], rad = [], N = 64, a = (f) => amax * Math.sqrt(0.06 + 0.94 * f), rc = (f) => r + a(f) * 0.86;
  for (let i = 0; i <= N; i++) { const f = i / N, t = start + hand * f * TAU; pts.push(v3(x, rc(f) * Math.cos(t), rc(f) * Math.sin(t))); rad.push(a(f)); }
  const t1 = start + hand * TAU, d = v3(0, -Math.sin(t1) * hand, Math.cos(t1) * hand), end = pts[N].clone(); for (let i = 1; i <= 6; i++) { pts.push(end.clone().addScaledVector(d, neck * i / 6)); rad.push(amax * (1 + 0.04 * i / 6)); }
  const L = [0]; for (let i = 1; i < pts.length; i++) L.push(L[i - 1] + pts[i].distanceTo(pts[i - 1])); const tot = L[L.length - 1];
  const R = (t) => { const s = t * tot; let i = 1; while (i < L.length - 1 && L[i] < s) i++; const f = clamp((s - L[i - 1]) / (L[i] - L[i - 1]), 0, 1); return (rad[i - 1] + (rad[i] - rad[i - 1]) * f) * wall; };
  return { g: tube(pts, R, { seg: 120, round: 20, caps: false }), mouth: pts[pts.length - 1], dir: d, r: amax * 1.04 };
}
export function turbo(k, s, f, r2, { race = false, external = false, water = true, index = 0, hand = 1 } = {}) {
  const rt = r2 * 0.94, xc = -r2 * 1.35, xt = r2 * 1.35, hous = 'turbohousing', P = {};
  // compressor cover
  const c = volute(r2 * 1.38, r2 * 0.46, r2 * 1.1, { hand, start: 0, x: xc - r2 * 0.1 });
  k.put('compressor', f, 'alu', c.g);
  const lip = r2 * 0.765, face = (o) => o.map(([r, x]) => [r, x]);
  k.put('compressor', f, 'alu', lathe(face([[r2 * 1.5, r2 * 0.30], [r2 * 1.5, r2 * 0.18], [r2 * 1.02, r2 * 0.16], [r2 * 1.01, 0.02 * r2], [lip * 1.02, -r2 * 0.42], [lip, -r2 * 0.62], [lip, -r2 * 1.3], [lip * 1.14, -r2 * 1.62], [lip * 1.24, -r2 * 1.66], [lip * 1.3, -r2 * 1.6], [lip * 1.3, -r2 * 0.9], [lip * 1.42, -r2 * 0.7], [r2 * 1.38, -r2 * 0.42], [r2 * 1.5, -r2 * 0.3]]).reverse(), 56), shaft(xc + r2 * 0.06, 0, 0));
  k.put('compressor', f, 'alu', join([0, 1, 2, 3, 4, 5].map((i) => [bolt(r2 * 0.14, r2 * 0.2), new T.Matrix4().makeRotationX((i + 0.5) * TAU / 6).multiply(place(xc + r2 * 0.36, r2 * 1.55, 0, 0, 0, -Math.PI / 2))]))); k.put('compressor', f, 'alu', ring(c.r * 1.12, c.r * 0.96, r2 * 0.12, 28), along(c.mouth.clone().addScaledVector(c.dir, -r2 * 0.14), c.mouth));
  k.put('compressor', f, 'dark', join([[lathe([[0.3 * r2, 0], [1.6 * r2, 0], [1.6 * r2, 0.1 * r2], [0.9 * r2, 0.14 * r2], [0.62 * r2, 0.3 * r2], [0.3 * r2, 0.3 * r2], [0.3 * r2, 0]], 48), shaft(xc + r2 * 0.34, 0, 0)]]));
  const spin = (o, st) => { const v = clamp((st.shaft || 0) / 60000, 0, 3) * 7; o.userData.a = (o.userData.a || 0) + v * (st.dt || 0) * (1 + 0.02 * index); o.rotation.x = o.userData.a; };
  k.move('turbine', f, 'steel', join([[rod(r2 * 0.13, xt - xc, 18), shaft(xc, 0, 0)]]), spin);
  k.move('impeller', f, 'wheel', join([[wheel(r2), place(xc + r2 * 0.12, 0, 0)]]), spin);
  k.move('turbine', f, 'blade', join([[wheel(rt, { n: 11, splitter: false, turbine: true }), place(xt - r2 * 0.1, 0, 0, 0, Math.PI, 0)]]), spin);
  // bearing housing
  k.put('chra', f, 'cast', lathe([[0.2 * r2, 0], [0.95 * r2, 0], [0.95 * r2, 0.14 * r2], [0.62 * r2, 0.3 * r2], [0.56 * r2, 0.55 * r2], [0.56 * r2, 1.15 * r2], [0.7 * r2, 1.3 * r2], [1.1 * r2, 1.36 * r2], [1.1 * r2, 1.52 * r2], [0.2 * r2, 1.52 * r2]], 44), shaft(xc + r2 * 0.62, 0, 0));
  for (const i of [0, 1, 2, 3, 4, 5]) k.put('chra', f, 'cast', box(r2 * 0.7, r2 * 0.28, r2 * 0.08, 0.0006), new T.Matrix4().makeRotationX(i * TAU / 6 + 0.5).multiply(place(xc + r2 * 1.45, r2 * 0.66, 0)));
  for (const x of [0.95, 1.75]) k.put('chra', f, 'bronze', ring(r2 * 0.24, r2 * 0.135, r2 * 0.3, 20), shaft(xc + r2 * x, 0, 0));
  const xm = xc + r2 * 1.4; k.put('turbolines', f, 'cast', rod(r2 * 0.26, r2 * 0.3, 18), place(xm, r2 * 0.45, 0)); k.put('turbolines', f, 'brass', rod(r2 * 0.15, r2 * 0.24, 6), place(xm, r2 * 0.74, 0)); k.put('turbolines', f, 'braid', tube([[xm, r2 * 0.95, 0], [xm, r2 * 1.5, 0], [xm - r2 * 0.6, r2 * 2.1, -hand * r2 * 0.9], [xm - r2 * 0.9, r2 * 1.6, -hand * r2 * 2.3]], r2 * 0.09, { round: 10 }));
  k.put('turbolines', f, 'steel', tube([[xm, -r2 * 0.5, 0], [xm, -r2 * 1.3, 0], [xm, -r2 * 1.9, -hand * r2 * 0.5], [xm, -r2 * 2.3, -hand * r2 * 1.6]], r2 * 0.2, { round: 14 })); k.put('turbolines', f, 'steel', plate(wrap([[0, 0, r2 * 0.28], [r2 * 0.4, 0, r2 * 0.1], [-r2 * 0.4, 0, r2 * 0.1]], 16), r2 * 0.1, 0.0006), place(xm, -r2 * 0.62, 0, Math.PI / 2));
  if (water) for (const q of [-1, 1]) k.put('turbolines', f, 'rubber', tube([[xm + r2 * 0.15, r2 * 0.1, q * r2 * 0.5], [xm + r2 * 0.15, r2 * 0.1, q * r2 * 0.9], [xm + r2 * 0.1, r2 * 0.9, q * r2 * 1.3], [xm - r2 * 0.4, r2 * 1.5, q * r2 * 1.2]], r2 * 0.13, { round: 12 }));
  // turbine housing
  const h = volute(rt * 1.24, rt * 0.52, rt * 0.9, { hand: -hand, start: Math.PI, x: xt + r2 * 0.05 }); P.inlet = h;
  k.put(hous, f, 'hot', h.g); const Xt = xt - r2 * 0.1;
  k.put(hous, f, 'hot', lathe([[rt * 1.34, -r2 * 0.32], [rt * 1.34, -r2 * 0.18], [rt * 1.03, -r2 * 0.1], [rt * 1.03, r2 * 0.05], [rt * 0.86, r2 * 0.42], [rt * 0.84, r2 * 0.66], [rt * 1.0, r2 * 1.25], [rt * 1.2, r2 * 1.3], [rt * 1.2, r2 * 1.16], [rt * 1.06, r2 * 1.02], [rt * 1.02, r2 * 0.7], [rt * 1.3, r2 * 0.42], [rt * 1.42, r2 * 0.2], [rt * 1.34, -r2 * 0.32]].reverse(), 52), shaft(Xt, 0, 0));
  k.put(hous, f, 'iron', join([[plate(rect(h.r * 3.1, h.r * 2.7, h.r * 0.35), r2 * 0.22, 0.001, [circle(0, 0, h.r * 0.95, 26).reverse()])]].map(([g]) => [g, new T.Matrix4().compose(h.mouth, new T.Quaternion().setFromUnitVectors(v3(0, 0, 1), h.dir), v3(1, 1, 1))])));
  for (const [a, b] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) k.put(hous, f, 'steel', bolt(r2 * 0.16, r2 * 0.4), new T.Matrix4().compose(h.mouth, new T.Quaternion().setFromUnitVectors(v3(0, 1, 0), h.dir.clone().negate()), v3(1, 1, 1)).multiply(place(a * h.r * 1.2, r2 * 0.11, b * h.r * 1.0)));
  k.put(hous, f, 'steel', ring(rt * 1.44, rt * 1.3, r2 * 0.16, 44), shaft(xt - r2 * 0.44, 0, 0)); k.put(hous, f, 'steel', box(r2 * 0.14, r2 * 0.3, r2 * 0.36, 0.0008), place(xt - r2 * 0.36, rt * 1.55, 0));
  // wastegate
  const wy = -r2 * 1.75, can = v3(xc - r2 * 0.1, wy, hand * r2 * 1.5), arm = v3(Xt + r2 * 0.72, wy * 0.72, hand * r2 * 1.25);
  if (!external) {
    k.put('actuator', f, 'dark', lathe([[0, 0], [r2 * 0.55, 0], [r2 * 0.62, r2 * 0.08], [r2 * 0.62, r2 * 0.3], [r2 * 0.7, r2 * 0.33], [r2 * 0.7, r2 * 0.4], [r2 * 0.6, r2 * 0.44], [r2 * 0.56, r2 * 0.75], [r2 * 0.3, r2 * 0.84], [0, r2 * 0.84]], 32), shaft(can.x - r2 * 0.4, can.y, can.z)); k.put('actuator', f, 'brass', rod(r2 * 0.07, r2 * 0.3, 10), place(can.x - r2 * 0.68, can.y, can.z, 0, 0, -Math.PI / 2)); k.put('actuator', f, 'steel', box(r2 * 0.06, r2 * 0.9, r2 * 0.5, 0.0006), place(can.x + r2 * 0.48, can.y + r2 * 0.4, can.z - hand * r2 * 0.1, hand * 0.25));
    const len = arm.x - can.x - r2 * 0.4; k.move('actuator', f, 'steel', join([[rod(r2 * 0.06, len, 10), shaft(0, 0, 0)]]), (o, st) => { const g = clamp((st.boost || 0) * 1.3 - 0.35, 0, 1); o.position.set(can.x + r2 * (0.4 + 0.16 * g), can.y, can.z); o.rotation.z = Math.asin(clamp((arm.y - can.y) / len, -0.6, 0.6)); });
    k.move('wastegate', f, 'iron', join([[plate(wrap([[0, 0, r2 * 0.14], [r2 * 0.52 * hand, -r2 * 0.44, r2 * 0.12]], 14), r2 * 0.14, 0.0008), across(0, 0, 0)], [rod(r2 * 0.1, r2 * 0.5, 14), shaft(-r2 * 0.4, 0, 0)], [rod(r2 * 0.09, r2 * 0.26, 12), shaft(-r2 * 0.1, -r2 * 0.44, r2 * 0.52 * hand)]]), (o, st) => { o.position.set(arm.x - r2 * 0.05, arm.y + r2 * 0.44, arm.z - hand * r2 * 0.52); o.rotation.x = 0.4 * clamp((st.boost || 0) * 1.3 - 0.35, 0, 1); });
  }
  P.r2 = r2; P.out = c.mouth; P.outDir = c.dir; P.outR = c.r; P.in = v3(xc - r2 * 1.6, 0, 0); P.inR = lip * 1.25; P.exit = v3(Xt + r2 * 1.3, 0, 0); P.exitR = rt * 1.05; P.Xt = Xt;
  const u = r2; k.apart('compressor', [-5.2 * u, 0, 0], f).apart('impeller', [-3.2 * u, 0, 0], f).apart('chra', [0, 0, 0], f).apart('turbine', [2.6 * u, 0, 0], f).apart(hous, [5.6 * u, 0, 0], f).apart('actuator', [-5.2 * u, -2.2 * u, 0], f).apart('wastegate', [5.6 * u, -2 * u, 0], f).apart('turbolines', [0, 2.6 * u, 0], f);
  void RAD; void flange; return P;
}
/** external wastegate on its own flange: two-piece can, blue cap, spring inside */
export function gate(k, f, at, dir, r) {
  const m = along(at, at.clone().add(dir)); k.put('wastegate', f, 'steel', lathe([[r * 0.8, 0], [r * 1.25, 0], [r * 1.25, r * 0.3], [r, r * 0.5], [r, r * 1.5], [r * 1.35, r * 1.7], [r * 1.35, r * 1.95], [0, r * 1.95]], 30), m); k.put('wastegate', f, 'blue', lathe([[r * 1.35, r * 1.97], [r * 1.45, r * 2.05], [r * 1.45, r * 2.3], [r * 1.2, r * 2.7], [r * 1.2, r * 3.2], [r * 1.05, r * 3.3], [0, r * 3.3]], 30), m);
  k.put('wastegate', f, 'dark', tube([[0, 0, 0], [r * 1.6, 0, 0], [r * 2.6, -r * 1.2, 0], [r * 3, -r * 4, 0]].map((q) => v3(...q).applyMatrix4(m.clone().multiply(place(r * 0.6, r, 0)))), r * 0.62, { caps: false }));
}
