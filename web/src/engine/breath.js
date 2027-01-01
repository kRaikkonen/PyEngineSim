// Intake, charge air, turbos on their manifolds, headers: routed from the real port places, bank angles and pipe lengths.
import { T, TAU, RAD, v3, clamp, lerp, lathe, rod, ring, plate, circle, rect, wrap, box, tube, bolt, place, along, across, shaft, join, flange, bent, gear } from './kit.js';
import { turbo, gate } from './turbo.js';
const FLAT = (x, y, z) => place(x, y, z, -Math.PI / 2);
export const W = (h, p) => v3(p.x, p.y * Math.cos(h.a) - p.z * Math.sin(h.a), p.y * Math.sin(h.a) + p.z * Math.cos(h.a));
const shield = (w) => { const N = 14, o = [], i = []; for (let j = 0; j <= N; j++) { const t = -0.95 + 1.9 * j / N, r = 0.085, b = j % 3 === 1 ? 0.003 : 0; o.push([(r + b) * Math.sin(t), (r + b) * Math.cos(t) - r]); i.push([(r + b - 0.0012) * Math.sin(t), (r + b - 0.0012) * Math.cos(t) - r]); } return plate(o.reverse().concat(i.reverse()), w, 0.0002, [], 20); };
const arc = (pts) => new T.CatmullRomCurve3(pts, false, 'centripetal').getLength();
export const hose = (k, id, pts, r, mat = 'rubber', clamps = true, o = {}) => {
  const P = pts.map((q) => (q.isVector3 ? q : v3(...q))); k.put(id, 'e', mat, tube(P, r, { round: 16, ...o }));
  if (clamps) for (const [a, b] of [[0, 1], [P.length - 1, P.length - 2]]) { const d = P[b].clone().sub(P[a]).normalize(); k.put(id, 'e', 'steel', ring(r * 1.1, r * 0.99, 0.007, 20, 0.0005), along(P[a].clone().addScaledVector(d, 0.006), P[b])); }
};

export function breath(k, s) {
  const { B, c } = s, e = 'e', D = 0.9 * B, NA = !s.turbo && !s.blower;
  // ------------------------------------------------------------ intake side: one plenum in the valley, or one per side
  const inner = s.heads.length === 1 || (s.heads[0].side < 0); // false: hot V, intakes outside
  const sets = s.heads.length === 1 || !inner ? s.heads.map((h) => [h]) : [s.heads]; s.plenums = [];
  const rr = 0.19 * B, pr = clamp(0.5 * B * Math.sqrt(s.n / 6), 0.035, 0.07), tbr = c.throttle_bore_mm > 0 && !s.itb ? c.throttle_bore_mm / 2000 : clamp(0.0115 * Math.sqrt(c._derived.total_displacement_L * (1 + 0.4 * (c.boost_bar || 0)) * 2.6), 0.02, 0.05);
  const spray = (h, F) => { // injector and its rail in the head's frame
    const sg = -h.side;
    if (s.diesel) return;
    if (s.direct) { for (const f of h.faceIn) { const a = v3(f.p.x, s.deck + 0.12 * B, sg * h.w * 0.98), b = v3(f.p.x, s.deck + 0.04 * B, sg * 0.45 * B); inj(h, along(b, a)); } rail(h, v3(0, s.deck + 0.2 * B, sg * (h.w + 0.03)), 'steel', 0.0105); }
    else if (!s.carb) { for (const f of h.faceIn) { const b = v3(f.p.x, s.portIn + rr * 0.7, sg * (h.w + 0.012)), a = b.clone().add(v3(0, 0.06, sg * 0.034)); inj(h, along(b, a)); } rail(h, v3(0, s.portIn + rr * 0.7 + 0.066, sg * (h.w + 0.012 + 0.037)), 'alu', 0.0125); }
    void F;
  };
  const inj = (h, m) => { k.put('injector', h.key, 'steel', lathe([[0, 0], [0.003, 0], [0.003, 0.014], [0.006, 0.016], [0.006, 0.026]], 16), m); k.put('injector', h.key, s.direct ? 'dark' : 'green', lathe([[0.006, 0.024], [0.0085, 0.026], [0.0085, 0.05], [0.006, 0.053], [0.0045, 0.066], [0, 0.066]], 18), m); k.put('injector', h.key, 'rubber', ring(0.0076, 0.004, 0.0035, 16), m.clone().multiply(place(0, 0.06, 0))); k.put('injector', h.key, 'plastic', box(0.009, 0.012, 0.016, 0.001), m.clone().multiply(place(0, 0.041, 0.012))); };
  const rail = (h, at, mat, r) => { const x0 = h.x0 - 0.45 * B, x1 = h.x1 + 0.4 * B; k.put('rail', h.key, mat, rod(r, x1 - x0, 20, 0.001), shaft(x0, at.y, at.z)); for (const x of [x0 + 0.02, x1 - 0.02]) k.put('rail', h.key, mat, box(0.014, 0.022, 0.02, 0.001), place(x, at.y - 0.01, at.z)); s.railEnd ??= W(h, v3(x0, at.y, at.z)); s.railR = W(h, v3(x1, at.y, at.z)); if (s.direct) { k.put('fuelpsensor', h.key, 'brass', rod(0.008, 0.016, 6), shaft(x1, at.y, at.z)); k.put('fuelpsensor', h.key, 'plastic', rod(0.0085, 0.018, 16), shaft(x1 + 0.014, at.y, at.z)); } };
  for (const h of s.heads) {
    spray(h);
    if (s.diesel) { const y = s.headTop + 0.25 * B; for (const i of h.cyl) k.put('injector', h.key, 'steel', lathe([[0, 0], [0.0035, 0], [0.0035, 0.03], [0.0085, 0.034], [0.0085, 0.1], [0.012, 0.104], [0.012, 0.15], [0, 0.15]], 20), place(s.x[i], s.deck - 0.002, h.zc(i) - h.side * 0.02)); rail(h, v3(0, y, -h.side * h.w * 0.95), 'forged', 0.014); for (const i of h.cyl) k.put('rail', h.key, 'steel', tube([[s.x[i] + 0.02, y + 0.01, -h.side * h.w * 0.95], [s.x[i] + 0.02, y + 0.05, -h.side * h.w * 0.6], [s.x[i], s.deck + 0.14, h.zc(i) - h.side * 0.02]], 0.0032, { round: 8 })); }
  }
  const topY = Math.max(...s.heads.map((h) => W(h, h.faceIn[0].p).y)), butterfly = (id, at, axis, r, frame = e) => k.move(id, frame, 'brass', join([[rod(r * 0.98, 0.0016, 26, 0.0003), place(0, -0.0008, 0)], [rod(0.0035, r * 2.5, 10), place(0, 0, -r * 1.25, Math.PI / 2)]]), (o, st) => { o.position.copy(at); o.quaternion.setFromUnitVectors(v3(0, 1, 0), axis).multiply(new T.Quaternion().setFromAxisAngle(v3(0, 0, 1), lerp(0.1, 1.5, st.thr || 0))); });
  const body = (id, at, axis, r, L = r * 1.5, mat = 'alu') => { const m = along(at, at.clone().add(axis)); k.put(id, e, mat, lathe([[r, -L / 2], [r * 1.32, -L / 2], [r * 1.32, -L / 2 + 0.006], [r * 1.14, -L / 2 + 0.009], [r * 1.14, L / 2 - 0.009], [r * 1.32, L / 2 - 0.006], [r * 1.32, L / 2], [r, L / 2], [r, -L / 2]], 30), m); butterfly(id, at, axis.clone().normalize(), r); return m; };
  const carb = (at, r) => { const u = v3(0, 1, 0); body('carb', at, u, r, 0.06, 'cast'); k.put('carb', e, 'cast', box(0.05, 0.045, 0.04, 0.004), place(at.x, at.y - 0.002, at.z + r + 0.024)); k.put('carb', e, 'brass', rod(0.004, 0.012, 8), place(at.x, at.y + 0.02, at.z + r + 0.03)); return at; };
  s.tb = [];
  sets.forEach((hs, si) => {
    const sy = W(hs[0], v3(0, 0, -hs[0].side)), two = hs.length > 1, outz = two ? 0 : sy.z, flat = Math.abs(sy.y) > 0.8, mid = (Math.min(...hs.map((h) => h.x0)) + Math.max(...hs.map((h) => h.x1))) / 2, len = Math.max(...hs.map((h) => h.x1 - h.x0)) + 0.9 * B;
    const mean = hs.flatMap((h) => h.faceIn.map((f) => W(h, f.p))).reduce((t, p) => t.add(p), v3()).multiplyScalar(1 / hs.reduce((t, h) => t + h.faceIn.length, 0)), want = clamp(c.intake_runner_m || 0.25, 0.1, 0.5);
    const P0 = s.itb || s.carb ? null : two || flat ? v3(mid, topY + clamp(want * 0.42, 0.07, 0.2) + (flat ? 0.02 : 0), 0) : v3(mid, mean.y + 0.02 + want * 0.16, mean.z + Math.sign(outz || -1) * clamp(want * 0.5, 0.09, 0.22));
    for (const h of hs) for (const f of h.faceIn) {
      const F = W(h, f.p), d = W(h, f.dir), g = new T.Matrix4().compose(F.clone().addScaledVector(d, 0.004), new T.Quaternion().setFromUnitVectors(v3(0, 0, 1), d), v3(1, 1, 1)); k.put('intakemanifold', e, 'cast', flange(f.r * 1.04, 0.008, 1.7), g); k.put('gaskets', e, 'gasket', flange(f.r * 1.02, 0.0015, 1.75), new T.Matrix4().compose(F.clone().addScaledVector(d, 0.0005), new T.Quaternion().setFromUnitVectors(v3(0, 0, 1), d), v3(1, 1, 1)));
      if (s.itb || s.carb) {
        const up = v3(0, 1, 0), bend = d.clone().lerp(up, two || flat ? 0.55 : 0.28).normalize(), L = s.carb ? 0.05 : 0.07, A = F.clone().addScaledVector(d, L * 0.5), C = F.clone().addScaledVector(d, L * 0.6).addScaledVector(bend, L), rt = (c.throttle_bore_mm > 0 && s.itb ? c.throttle_bore_mm / 2000 : f.r * 1.05);
        k.put('intakemanifold', e, 'cast', tube([F, A, C], (t) => lerp(f.r, rt, t) * 1.12, { round: 18, caps: false }));
        const T0 = C.clone().addScaledVector(bend, 0.03); if (s.carb) carb(T0, rt); else body('throttle', T0, bend, rt, 0.05); s.tb.push(T0);
        const ln = clamp(want - 0.16, 0.045, 0.16), m = along(T0.clone().addScaledVector(bend, 0.026), T0.clone().add(bend.clone().multiplyScalar(2))); k.put('trumpet', e, s.racing ? 'carbon' : 'alu', lathe([[rt, 0], [rt * 1.08, 0], [rt * 1.1, ln * 0.7], [rt * 1.25, ln * 0.9], [rt * 1.55, ln], [rt * 1.6, ln * 0.985], [rt * 1.3, ln * 0.86], [rt * 1.16, ln * 0.66], [rt * 1.12, 0]].map((q) => q), 30), m); s.trumpetTop = Math.max(s.trumpetTop || 0, T0.y + bend.y * (ln + 0.03));
        continue;
      }
      // runner bent so that its length is the car's
      const Q = v3(F.x * 0.96 + mid * 0.04, P0.y + (two ? -0.2 : 0.15) * pr, P0.z + (two ? Math.sign(F.z || h.deg || 1) * pr * 0.8 : -Math.sign(outz || -1) * pr * 0.5 * (flat ? 0 : 1))), into = two ? v3(0, 0.3, Math.sign(F.z || 1)) : flat ? v3(0, -1, 0) : v3(0, 1, Math.sign(outz || -1) * 0.5); into.normalize();
      let lo = 0, hi = 0.3, pts; for (let q = 0; q < 14; q++) { const b = (lo + hi) / 2; pts = [F, F.clone().addScaledVector(d, 0.03 + b * 0.35), Q.clone().addScaledVector(into, 0.03 + b * 0.8), Q]; if (arc(pts) < want) lo = b; else hi = b; }
      k.put('intakemanifold', e, 'alu', tube(pts, (t) => lerp(f.r, f.r * 1.1, t), { round: 16, caps: false }));
    }
    if (P0) {
      const g = lathe([[0, 0], [pr * 0.86, 0], [pr, 0.012], [pr, len - 0.03], [pr * 0.72, len], [0, len]], 34); k.put('intakemanifold', e, 'alu', g, shaft(mid - len / 2, P0.y, P0.z)); for (let j = 1; j < 6; j++) k.put('intakemanifold', e, 'alu', ring(pr * 1.05, pr * 0.97, 0.005, 34, 0.0008), shaft(mid - len / 2 + len * j / 6, P0.y, P0.z));
      const at = v3(mid - len / 2 - 0.03, P0.y, P0.z), ax = v3(-1, 0, 0); k.put('intakemanifold', e, 'alu', rod(tbr * 1.3, 0.02, 30), shaft(at.x + 0.014, at.y, at.z)); body('throttle', at, ax, tbr, 0.045); k.put('throttle', e, 'plastic', box(0.05, 0.05, 0.03, 0.004), place(at.x, at.y - 0.01, at.z - Math.sign(P0.z || 1) * -(tbr * 1.3 + 0.014))); k.put('tps', e, 'plastic', join([[rod(0.013, 0.014, 20)], [box(0.018, 0.01, 0.012, 0.001), place(0.014, 0.008, 0)]]), place(at.x, at.y, at.z - Math.sign(P0.z || -1) * (tbr * 1.34), Math.sign(P0.z || -1) * -Math.PI / 2)); s.tb.push(at.clone().add(v3(-0.03, 0, 0)));
      k.put('mapsensor', e, 'plastic', join([[box(0.03, 0.014, 0.024, 0.002), place(0, 0.01, 0)], [rod(0.005, 0.01, 12), place(0, -0.004, 0)]]), place(mid + len * 0.3, P0.y + pr + 0.002, P0.z)); k.put('iat', e, 'brass', rod(0.006, 0.02, 6), place(mid + len * 0.1, P0.y + pr - 0.002, P0.z)); k.put('iat', e, 'plastic', rod(0.008, 0.014, 14), place(mid + len * 0.1, P0.y + pr + 0.016, P0.z)); s.plenums.push({ at: P0, r: pr, len, mid });
    } else { k.put('tps', e, 'plastic', join([[rod(0.013, 0.014, 20)]]), place(s.tb[s.tb.length - 1].x + 0.06, s.tb[s.tb.length - 1].y, s.tb[s.tb.length - 1].z, 0, 0, -Math.PI / 2)); }
    void si;
  });
  const pv = s.heads[0].pcv && W(s.heads[0], s.heads[0].pcv); if (pv) { const P = s.plenums[0]; hose(k, 'pcvhose', [pv, pv.clone().add(v3(0, 0.03, 0)), P ? P.at.clone().add(v3(-P.len * 0.25, P.r + 0.03, 0)) : s.tb[0].clone().add(v3(0, 0.05, 0.05)), P ? P.at.clone().add(v3(-P.len * 0.25, P.r - 0.002, 0)) : s.tb[0].clone().add(v3(0, 0.0, 0.03))], 0.008); }
  // ------------------------------------------------------------ headers
  const ex = s.heads.map((h) => h.faceEx.map((f) => ({ i: f.i, p: W(h, f.p), d: W(h, f.dir), r: f.r, h }))), all = ex.flat(); let groups;
  const sharedTurbo = s.turbos === 1 && s.heads.length > 1;
  if (s.heads.length === 1 && s.turbos === 2) { const q = [...ex[0]].sort((a, b) => a.p.x - b.p.x); groups = [q.slice(0, q.length / 2), q.slice(q.length / 2)]; } else if (s.turbos === 4) groups = ex.flatMap((l) => { const q = [...l].sort((a, b) => a.p.x - b.p.x); return [q.slice(0, q.length / 2), q.slice(q.length / 2)]; }); else groups = ex;
  s.out = []; s.turboPlaces = []; const flow = c._derived.total_displacement_L * (1 + (c.boost_bar || 0.6)) / Math.max(1, s.turbos), r2 = clamp(c.turbo_d2_mm > 0 ? c.turbo_d2_mm / 2000 : 0.0137 * Math.sqrt(flow) * (c.turbo_size || 1), 0.017, 0.056);
  const pipeR = clamp(c.exhaust_radius_m || 0.03, 0.018, 0.075), stub = s.pro === 'air';
  groups.forEach((g, gi) => {
    const mean = g.reduce((t, f) => t.add(f.p), v3()).multiplyScalar(1 / g.length), d = g[0].d.clone(), x1 = Math.max(...g.map((f) => f.p.x)), sz = Math.sign(d.z) || 1, hotv = !!c.hot_v, prim = clamp(c.exhaust_primary_m || 0.4, 0.12, 0.9), r = clamp(0.19 * B, 0.014, 0.026);
    const lo = v3(0, hotv ? 0.9 : Math.abs(d.y) > 0.8 ? -0.35 : -1, Math.abs(d.y) > 0.8 ? sz * 0.0 : 0); let C, flow2;
    if (s.turbos && !sharedTurbo) { C = mean.clone().addScaledVector(d, hotv ? 0.05 : 0.075 + r2 * 0.4).add(v3(0, hotv ? 0.07 : Math.abs(d.y) > 0.8 ? -0.03 : 0.0, 0)); flow2 = hotv ? v3(0, 1, 0) : d.clone().add(v3(0, 0.1, 0)).normalize(); }
    else { const back = s.pro === 'formula' || c.engine_layout !== 'front' ? 0.1 : 0.14; C = v3(Math.max(x1 + 0.02, s.xR - 0.3 * B) + back * 0.6, Math.max(s.panLow + 0.04, mean.y - clamp(prim * 0.45, 0.1, 0.3)), mean.z + d.z * 0.09); if (Math.abs(d.y) > 0.8) { C.y = Math.min(mean.y - 0.1, s.panLow * 0.6); C.z = mean.z * 0.72; } if (hotv) { C = v3(s.xR + 0.04, mean.y + 0.1, mean.z * 0.5); } flow2 = v3(1, 0, 0); }
    // the pipes of one set, as far as the place where they meet
    const pipes = (set, C) => { for (const [fi, f] of set.entries()) {
      const fm = new T.Matrix4().compose(f.p.clone().addScaledVector(f.d, 0.005), new T.Quaternion().setFromUnitVectors(v3(0, 0, 1), f.d), v3(1, 1, 1)); k.put('exhaustmanifold', e, 'iron', flange(f.r * 1.02, 0.009, 1.75), fm); k.put('gaskets', e, 'steel', flange(f.r, 0.0014, 1.8), new T.Matrix4().compose(f.p.clone().addScaledVector(f.d, 0.0006), new T.Quaternion().setFromUnitVectors(v3(0, 0, 1), f.d), v3(1, 1, 1)));
      if (stub) { k.put('exhaustmanifold', e, 'hot', tube([f.p, f.p.clone().addScaledVector(f.d, 0.06), f.p.clone().addScaledVector(f.d, 0.11).add(v3(0.09, 0, 0))], f.r * 1.15, { caps: false })); continue; }
      const t = fi / set.length * TAU, ring2 = s.turbos && !sharedTurbo ? 0.55 : 0.95, off = set.length > 1 ? v3(s.turbos && !sharedTurbo ? Math.cos(t) * r * ring2 : 0, Math.sin(t) * r * ring2, s.turbos && !sharedTurbo ? 0 : Math.cos(t) * r * ring2) : v3(), E = C.clone().add(off);
      const shape = (b) => (s.turbos && !sharedTurbo ? [f.p, f.p.clone().addScaledVector(d, 0.03 + b * 0.25), E.clone().addScaledVector(flow2, -0.05).add(v3((f.p.x - C.x) * 0.25, hotv ? 0 : b * 0.3, 0)), E] : [f.p, f.p.clone().addScaledVector(d, 0.045 + b * 0.55), v3(lerp(f.p.x, E.x, 0.35) - b * 0.2, lerp(f.p.y, E.y, 0.72) - b * 0.15, E.z + d.z * (0.02 + b * 0.5)), E.clone().add(v3(-0.07 - b * 0.1, 0, 0)), E]);
      let a = 0, z = 0.45, pts; for (let q = 0; q < 14; q++) { const m = (a + z) / 2; pts = shape(m); if (arc(pts) < prim) a = m; else z = m; }
      k.put('exhaustmanifold', e, 'hot', tube(pts, (u) => lerp(f.r * 1.05, r * 1.06, Math.min(1, u * 5)), { seg: 44, round: 16, caps: false })); void lo;
      if (!(s.turbos && !sharedTurbo)) k.put('exhaustmanifold', e, 'steel', ring(r * 1.16, r * 1.04, 0.004, 20, 0.0008), along(pts[pts.length - 1].clone().addScaledVector(flow2, -0.045), pts[pts.length - 1]));
    } };
    // three and three (or two and two) of a row may meet first, each set in front of the next, and go on as one pipe each
    const sets = s.turbos || stub || hotv ? [] : (c._pipe?.sets || []).flat().map((q) => g.filter((f) => q.includes(f.i))).filter((q) => q.length), far = (q) => Math.max(...q.map((f) => f.p.x)); let cone = r;
    if (sets.length > 1 && sets.every((q) => q.length > 1) && sets.flat().length === g.length) {
      const J = C.clone().add(v3(0.1, -0.015, 0)), rs = clamp(r * 1.34, 0.017, 0.034), q0 = Math.abs(d.z) > 0.2 ? d.z : sz * 0.6; sets.sort((a, b) => far(a) - far(b));
      sets.forEach((q, i) => {
        const back = i === sets.length - 1, A = back ? C.clone().add(v3(-0.05, 0.028, 0)) : v3(Math.min(far(q) + 0.05, C.x - 0.17 * (sets.length - 1 - i)), C.y + 0.012, C.z + q0 * 0.045), B1 = A.clone().add(v3(0.055, 0, 0)), E = J.clone().add(v3(0, (i - (sets.length - 1) / 2) * rs * 2.02, 0));
        pipes(q, A); k.put('exhaustmanifold', e, 'hot', lathe([[r * 2.05, 0], [r * 2.1, 0.004], [rs * 1.05, 0.055], [rs * 0.98, 0.055], [r * 1.95, 0]], 30), along(A.clone().add(v3(-0.008, 0, 0)), B1));
        const L1 = E.x - B1.x; k.put('exhaustmanifold', e, 'hot', tube([B1, v3(B1.x + L1 * 0.25, lerp(B1.y, E.y, back ? 0.2 : 0.35), lerp(B1.z, E.z, 0.05)), v3(B1.x + L1 * 0.72, lerp(B1.y, E.y, back ? 0.8 : 1), lerp(B1.z, E.z, back ? 1 : 0.8)), E], rs, { seg: 30, round: 16, caps: false }));
      });
      C = J; cone = rs;
    } else pipes(g, C);
    if (stub) return;
    // merge cone
    const rc = s.turbos ? Math.max(r * 1.3, r2 * 0.55) : clamp(pipeR, r * 1.2, 0.05), L = s.turbos && !sharedTurbo ? 0.03 : 0.085, end = C.clone().addScaledVector(flow2, L), m = along(C.clone().addScaledVector(flow2, -0.008), end);
    k.put('exhaustmanifold', e, 'hot', lathe([[cone * 2.05, 0], [cone * 2.1, 0.004], [rc * 1.06, L], [rc * 0.98, L], [cone * 1.95, 0]], 30), m);
    const io = C.clone().addScaledVector(flow2, L * 0.75), side = flow2.clone().cross(v3(0, 0, 1)).lengthSq() > 0.2 ? v3(0, 0.6, sz).normalize() : v3(1, 0.4, 0).normalize(); o2(k, 'o2', io.clone().addScaledVector(side, rc * 0.9), side); s.o2at ??= io.clone().addScaledVector(side, rc + 0.06);
    if (!hotv && s.cat) { const pz = mean.z + d.z * 0.12, xs = (Math.min(...g.map((f) => f.p.x)) + x1) / 2, w = x1 - Math.min(...g.map((f) => f.p.x)) + 0.07; k.put('heatshield', e, 'foil', shield(w), new T.Matrix4().compose(v3(xs, mean.y + 0.02, pz + sz * 0.02), new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(v3(0, 1, 0), v3(0, 0, sz), v3(sz, 0, 0))), v3(1, 1, 1))); }
    s.out.push({ p: end, d: flow2.clone(), r: rc, sz, g: gi });
  });
  // ------------------------------------------------------------ turbos
  if (s.turbos && !stub) {
    if (sharedTurbo) { const q = s.out, y = Math.max(...q.map((o) => o.p.y)) + 0.12, M = v3(s.xR + 0.16, Math.max(y, s.rc * 0.9), 0); for (const o of q) k.put('exhaustmanifold', e, 'hot', tube([o.p, o.p.clone().addScaledVector(o.d, 0.05), M.clone().add(v3(-0.01, -0.06, o.sz * 0.05)), M.clone().add(v3(0, 0, o.sz * 0.012))], o.r * 1.02, { round: 16, caps: false })); s.out = [{ p: M, d: v3(0, 1, 0), r: q[0].r, sz: 1, g: 0 }]; }
    const ext = c.wastegate === 'external', rows = [];
    s.out.forEach((o, i) => {
      // turbine flange sits on the manifold's flange, shaft along the engine
      const f = 't' + i, d = o.d, hand = 1, probe = { }; void probe; const rt = r2 * 0.94, mr = rt * 1.24 + rt * 0.52 * 0.86, neck = rt * 0.9, a0 = Math.PI, t1 = a0 - TAU, loc = v3(r2 * 1.4, mr * Math.cos(a0), mr * Math.sin(a0)), dir = v3(0, -Math.sin(t1) * -1, Math.cos(t1) * -1); loc.addScaledVector(dir, neck);
      const want = d.clone().negate(), rot = Math.atan2(want.z, want.y) - Math.atan2(dir.z, dir.y), R = new T.Matrix4().makeRotationX(rot), L = loc.clone().applyMatrix4(R), pos = o.p.clone().addScaledVector(d, r2 * 0.14).sub(L); void hand;
      k.frame(f, 0, new T.Matrix4().makeTranslation(pos.x, pos.y, pos.z).multiply(R)); const t = turbo(k, s, f, r2, { external: ext, water: !s.old, index: i }); const M = new T.Matrix4().makeTranslation(pos.x, pos.y, pos.z).multiply(R), g = (p) => p.clone().applyMatrix4(M), v = (p) => p.clone().applyMatrix4(R);
      rows.push({ in: g(t.in), inR: t.inR, out: g(t.out), outDir: v(t.outDir), outR: t.outR, exit: g(t.exit), exitR: t.exitR, sz: o.sz, pos }); if (ext) gate(k, e, o.p.clone().add(v3(-r2 * 1.4, r2 * 0.2, 0)), v3(-0.5, 0.75, 0.1 * o.sz).normalize(), r2 * 0.42);
    });
    s.out = rows.map((t) => ({ p: t.exit, d: v3(1, 0, 0), r: t.exitR, sz: t.sz })); s.turboPlaces = rows;
    // charge air: compressor -> intercooler -> throttle
    const iw = clamp(0.42 + 0.02 * s.n, 0.45, 0.62), ih = clamp(0.1 + 0.012 * s.n, 0.13, 0.22), id = 0.07, ic = v3(s.xF - 0.42, -0.03, 0), cr = clamp(r2 * 0.62, 0.02, 0.042); s.ic = ic;
    k.put('intercooler', e, 'alu', join([...Array.from({ length: Math.round(ih / 0.013) }, (_, j) => [box(id, 0.0035, iw * 0.78, 0.0006), place(ic.x, ic.y - ih / 2 + 0.006 + j * 0.013, 0)]), ...Array.from({ length: Math.round(iw * 0.76 / 0.006) }, (_, j) => [box(id * 0.9, ih, 0.0007, 0), place(ic.x, ic.y, -iw * 0.38 + j * 0.006)])]));
    for (const q of [-1, 1]) { k.put('intercooler', e, 'alu', plate([[0, -ih / 2], [iw * 0.11, -ih * 0.34], [iw * 0.11, ih * 0.34], [0, ih / 2]].map(([a, b]) => [q * a, b])[q > 0 ? 'slice' : 'reverse'](), id * 1.05, 0.006), across(ic.x, ic.y, q * iw * 0.39)); k.put('intercooler', e, 'alu', rod(cr, 0.05, 24), along(v3(ic.x, ic.y, q * iw * 0.47), v3(ic.x + 1, ic.y, q * iw * 0.47))); }
    const side = (z) => Math.sign(z) || 1, tbs = s.tb.length ? [s.tb[0]] : [], inSide = rows.length > 1 ? 0 : side(rows[0].out.z);
    rows.forEach((t) => { const q = inSide || side(t.out.z), A = t.out.clone().addScaledVector(t.outDir, 0.05), g = v3(ic.x + 0.05, ic.y, q * iw * 0.47); hose(k, 'chargepipe', [t.out, A, v3(lerp(A.x, s.xF, 0.7), lerp(A.y, ic.y, 0.35), A.z + q * 0.04), v3(s.xF - 0.16, ic.y + 0.01, q * Math.max(Math.abs(A.z) * 0.9, iw * 0.47)), g], cr, 'alu'); });
    const tb = tbs[0], q = rows.length > 1 ? 1 : -inSide, from = v3(ic.x + 0.05, ic.y, (rows.length > 1 ? 1 : q) * iw * 0.47);
    if (tb) { const P = rows.length > 1 ? [v3(ic.x, ic.y + ih / 2, 0), v3(ic.x + 0.05, ic.y + ih / 2 + 0.09, 0.0), v3(tb.x - 0.16, tb.y * 0.9, tb.z * 0.8), v3(tb.x - 0.05, tb.y, tb.z), tb] : [from, from.clone().add(v3(0.08, 0.03, 0)), v3(s.xF - 0.14, tb.y * 0.6, (from.z + tb.z) / 2), v3(tb.x - 0.07, tb.y, tb.z), tb]; hose(k, 'chargepipe', P, cr * 1.05, 'alu'); const at = new T.CatmullRomCurve3(P, false, 'centripetal').getPointAt(0.62);
      const m = place(at.x, at.y + cr, at.z); k.put('bov', e, 'alu', lathe([[cr * 0.5, 0], [cr * 0.5, 0.02], [0.022, 0.022], [0.022, 0.03], [0.019, 0.034], [0.019, 0.05], [0.024, 0.052], [0.024, 0.058], [0.018, 0.064], [0, 0.064]], 28), m); k.put('bov', e, 'dark', tube([v3(at.x, at.y + cr + 0.034, at.z + 0.015), v3(at.x - 0.0, at.y + cr + 0.034, at.z + 0.05), v3(at.x - 0.04, at.y + cr + 0.02, at.z + 0.08)], 0.014, { caps: false })); k.put('vacuum', e, 'rubber', tube([v3(at.x, at.y + cr + 0.064, at.z), v3(at.x + 0.03, at.y + cr + 0.1, at.z), (s.plenums[0] ? s.plenums[0].at.clone().add(v3(-s.plenums[0].len * 0.35, s.plenums[0].r, 0)) : tb)], 0.0035, { round: 8 })); k.move('bov', e, 'brass', rod(0.012, 0.012, 20), (o, st) => { o.position.set(at.x, at.y + cr + 0.064 + 0.008 * clamp((st.boost || 0) * 3, 0, 1) * (1 - (st.thr || 0)), at.z); }); }
    s.intakes = rows.map((t) => ({ p: t.in, d: v3(-1, 0, 0), r: t.inR, sz: t.sz }));
  } else s.intakes = s.itb || s.carb ? [] : s.tb.map((p) => ({ p, d: v3(-1, 0, 0), r: tbr, sz: Math.sign(p.z) || -1 }));
  // ------------------------------------------------------------ mechanical charger
  if (s.blower) supercharger(k, s, tbr);
  if (c.electric_turbo || c.induction_subtype === 'twincharge') { const t = s.tb[0] || v3(s.xF, s.top, 0), m = shaft(t.x - 0.2, t.y + 0.02, t.z - 0.14); k.put('esuper', e, 'alu', lathe([[0.03, 0], [0.062, 0.004], [0.066, 0.02], [0.062, 0.04], [0.045, 0.046], [0.045, 0.12], [0, 0.12]], 34), m); }
  // ------------------------------------------------------------ filter and air meter
  const pod = c.intake_filter === 'pod' || s.racing;
  if (s.itb || s.carb) { const y = (s.trumpetTop || s.top) + 0.004, zs = s.tb.map((p) => p.z), xs = s.tb.map((p) => p.x), z0 = Math.min(...zs) - 0.07, z1 = Math.max(...zs) + 0.07, L = Math.max(...xs) - Math.min(...xs) + 0.16, mx = (Math.max(...xs) + Math.min(...xs)) / 2; k.put('airbox', e, 'carbon', box(L, 0.1, z1 - z0, 0.01, 0.03), place(mx, y + 0.02, (z0 + z1) / 2)); k.put('airfilter', e, 'filter', box(L * 0.94, 0.022, (z1 - z0) * 0.92, 0.002), place(mx, y + 0.086, (z0 + z1) / 2)); for (let j = 0; j < Math.round(L / 0.012); j++) k.put('airfilter', e, 'filter', box(0.003, 0.026, (z1 - z0) * 0.9, 0.0004), place(mx - L * 0.46 + j * 0.0115 * (L * 0.92) / (Math.round(L / 0.012) * 0.0115), y + 0.088, (z0 + z1) / 2)); s.meter = v3(mx, y + 0.11, 0); }
  else s.intakes.forEach((o, i) => {
    const sz = s.intakes.length > 1 ? o.sz : Math.sign(o.p.z) || -1, r = Math.max(o.r, 0.026), m0 = pod ? v3(o.p.x - 0.1, o.p.y + 0.02, o.p.z + sz * 0.05) : v3(s.xF - 0.16, Math.max(o.p.y, s.top * 0.7), sz * (s.wide * 0.9 + 0.1)), f0 = m0.clone().add(v3(-0.1, 0, sz * 0.01)), dir = f0.clone().sub(m0).normalize();
    hose(k, 'inducer', [o.p, o.p.clone().add(v3(-0.05, 0, sz * 0.01)), m0.clone().addScaledVector(dir, -0.05), m0], r, 'rubber');
    k.put('maf', e, 'plastic', ring(r * 1.16, r, 0.06, 28), along(m0, f0)); k.put('maf', e, 'plastic', box(0.03, 0.022, 0.028, 0.002), place(m0.x - 0.03, m0.y + r * 1.15 + 0.008, m0.z)); if (!i) s.meter = m0.clone().add(v3(-0.03, r + 0.03, 0));
    if (pod) { const g = along(m0.clone().addScaledVector(dir, 0.055), f0); k.put('airfilter', e, 'red', join(Array.from({ length: 34 }, (_, j) => [box(0.0035, 0.1, 0.012, 0.0008), new T.Matrix4().makeRotationY(j / 34 * TAU).multiply(place(0, 0.06, r * 1.45, -0.16))])), g); k.put('airfilter', e, 'rubber', lathe([[r, -0.005], [r * 1.9, 0], [r * 1.9, 0.014], [r, 0.014]], 30), g); k.put('airfilter', e, 'steel', lathe([[0, 0.112], [r * 1.25, 0.11], [r * 1.25, 0.118], [0, 0.124]], 30), g); }
    else { const a = f0.clone().add(v3(-0.1, -0.01, 0)); k.put('airbox', e, 'plastic', box(0.2, 0.13, 0.17, 0.008, 0.02), place(a.x, a.y, a.z)); k.put('airfilter', e, 'filter', join(Array.from({ length: 22 }, (_, j) => [box(0.0028, 0.03, 0.145, 0.0003), place(a.x - 0.088 + j * 0.0083, a.y, a.z, 0, 0, j % 2 ? 0.22 : -0.22)]))); k.put('airfilter', e, 'rubber', plate(rect(0.19, 0.16, 0.01), 0.008, 0.001, [rect(0.176, 0.146, 0.008).reverse()]), FLAT(a.x, a.y, a.z)); k.put('nose', e, 'plastic', tube([a.clone().add(v3(-0.09, -0.03, 0)), a.clone().add(v3(-0.16, -0.03, -sz * 0.02)), a.clone().add(v3(-0.24, -0.04, -sz * 0.08))], 0.034)); }
  });
  // ------------------------------------------------------------ EGR
  if (s.diesel && s.plenums[0]) { const a = s.out[0], P = s.plenums[0], m = v3(P.at.x + P.len * 0.38, P.at.y + P.r + 0.02, P.at.z), y = s.top + 0.03; k.put('egr', e, 'cast', box(0.05, 0.05, 0.05, 0.004), place(m.x, m.y, m.z)); k.put('egr', e, 'dark', rod(0.022, 0.05, 22), place(m.x, m.y + 0.024, m.z)); const z = m.z * 0.3 + a.p.z * 0.3; k.put('egrcooler', e, 'steel', box(0.2, 0.05, 0.05, 0.005), place(s.xR - 0.06, y, z)); hose(k, 'egrcooler', [a.p.clone().add(v3(-0.03, 0.02, 0)), v3(s.xR + 0.06, a.p.y + 0.1, a.p.z), v3(s.xR + 0.06, y, z), v3(s.xR + 0.03, y, z)], 0.014, 'steel'); hose(k, 'egrcooler', [v3(s.xR - 0.16, y, z), v3(s.xR - 0.2, y, lerp(z, m.z, 0.5)), m.clone().add(v3(0.02, 0.01, 0))], 0.014, 'steel'); }
  // downpipes up to where the player's own pipe begins
  s.start = []; const yLow = s.panLow + (s.pro === 'car' ? 0.03 : 0.05);
  if (!stub) for (const o of s.out) { const pr2 = pipeR, z = clamp(Math.abs(o.p.z), 0.09, 0.3) * (o.sz || 1), E = v3(Math.max(s.xR + 0.24, o.p.x + 0.16), s.pro === 'formula' ? 0.16 : yLow, s.out.length > 1 ? z : o.p.z * 0.8); const g = [o.p, o.p.clone().addScaledVector(o.d, 0.05 + o.r), E.clone().add(v3(-0.13, (o.p.y - E.y) * 0.25, 0)), E]; k.put('downpipe', e, 'hot', tube(g, (t) => lerp(o.r, pr2, Math.min(1, t * 1.8)), { seg: 40, round: 20, caps: false })); k.put('downpipe', e, 'steel', flange(pr2 * 1.02, 0.009, 1.7), across(E.x - 0.005, E.y, E.z)); if (!s.racing) { const cv = new T.CatmullRomCurve3(g, false, 'centripetal'), q = cv.getPointAt(0.6), t = cv.getTangentAt(0.6), u = v3(0, 1, 0).addScaledVector(t, -t.y).normalize(); o2(k, 'o2', q.addScaledVector(u, pr2 * 0.95), u); } s.start.push({ p: E, r: pr2, sz: o.sz }); }
  void RAD; void gear; void bent; void D; void NA; void all;
  const up = (id, v, f = '*') => k.apart(id, v, f), Y = 4 * B, side = (q) => (s.heads.length === 1 ? q : 0);
  up('intakemanifold', [0, s.heads.length > 1 ? 11 * D : 5 * D, side(-3.6 * B)]); up('throttle', [-1.5 * B, s.heads.length > 1 ? 11 * D : 5 * D, side(-3.6 * B)]); for (const id of ['tps', 'mapsensor', 'iat', 'vacuum', 'pcvhose']) up(id, [id === 'tps' ? -1.5 * B : 0, (s.heads.length > 1 ? 12 : 6) * D, side(-3.6 * B)]);
  if (s.itb || s.carb) for (const [id, q] of [['throttle', 2], ['carb', 2], ['trumpet', 3.4], ['airbox', 5.2], ['airfilter', 6.6]]) up(id, [0, (q + 9) * D, side(-4.2 * B)]); else for (const id of ['airbox', 'airfilter', 'maf', 'inducer', 'nose']) up(id, [-2 * B, 4 * B, side(-4 * B)]);
  up('chargepipe', [-3 * B, 0, 0]); up('bov', [-3 * B, 1.2 * B, 0]); up('intercooler', [-5 * B, 0, 0]); up('downpipe', [3 * B, -1.4 * B, 0]); up('o2', [2.4 * B, 0.5 * B, side(3 * B)]); up('heatshield', [0, B, side(5.4 * B)]); up('exhaustmanifold', [0, 0, side(3 * B)]); up('egr', [0, 9 * B, 0]); up('egrcooler', [2 * B, 9 * B, 0]); up('supercharger', [0, 13 * D, 0]); up('rotors', [0, 15 * D, 0]); up('esuper', [-2 * B, 6 * B, 0]); up('wastegate', [0, 2.4 * B, side(3 * B)], 'e'); void Y;
}
export function o2(k, id, p, d) { const m = along(p, p.clone().add(d)); k.put(id, 'e', 'steel', lathe([[0, -0.004], [0.006, -0.004], [0.006, 0.002], [0.0115, 0.002], [0.0115, 0.01], [0.007, 0.012], [0.007, 0.034], [0.0045, 0.037], [0, 0.037]], 18), m); k.put(id, 'e', 'plastic', tube([v3(0, 0.035, 0), v3(0, 0.06, 0), v3(0.02, 0.09, 0.01), v3(0.05, 0.1, 0.02)].map((q) => q.applyMatrix4(m)), 0.0028, { round: 8 })); }

function supercharger(k, s, tbr) {
  const { B } = s, e = 'e', P = s.plenums[0] || { at: v3(s.mid, s.top, 0), r: 0.05, len: 0.3, mid: s.mid }, turn = (f) => (o, st) => { o.rotation.x = st.deg * RAD * f; }; void tbr;
  if (s.blower === 'roots') {
    const r = clamp(0.5 * B, 0.036, 0.06), L = clamp(s.len * 0.62, 0.2, 0.42), y = P.at.y + P.r + r + 0.03, x0 = P.mid - L / 2, sec = wrap([[-r * 0.72, 0, r * 1.1], [r * 0.72, 0, r * 1.1]], 40);
    k.put('supercharger', e, 'cast', plate(sec, L, 0.003, [wrap([[-r * 0.72, 0, r * 1.02], [r * 0.72, 0, r * 1.02]], 40).reverse()]), across(P.mid, y, 0)); for (const q of [-1, 1]) k.put('supercharger', e, 'cast', plate(sec, 0.012, 0.002), across(P.mid + q * (L / 2 + 0.005), y, 0)); for (let j = 1; j < 9; j++) k.put('supercharger', e, 'cast', box(0.004, 0.012, r * 2.4, 0.0008), place(x0 + L * j / 9, y + r * 1.13, 0));
    k.put('supercharger', e, 'cast', box(L * 0.8, 0.05, r * 1.8, 0.004), place(P.mid, y - r - 0.018, 0));
    const lobes = 4, rotor = (h) => { const N = 72, M = 22, p = [], at = (i, j) => { const t = i / N * TAU, q = r * (0.72 + 0.27 * Math.cos(lobes * t)), a = t + h * j / M * 1.4; return [j / M * (L - 0.006) - (L - 0.006) / 2, q * Math.cos(a), q * Math.sin(a)]; }; for (let j = 0; j < M; j++) for (let i = 0; i < N; i++) { const a = at(i, j), b = at(i + 1, j), c = at(i + 1, j + 1), d = at(i, j + 1); p.push(...a, ...b, ...c, ...a, ...c, ...d); } const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(new Float32Array(p), 3)); return g; };
    for (const q of [-1, 1]) { const g = rotor(q); g.computeVertexNormals(); const g2 = new T.BufferGeometry(); g2.copy(g); k.move('rotors', e, 'wheel', g2, (o, st) => { o.position.set(P.mid, y, q * r * 0.72); o.rotation.x = q * st.deg * RAD * (s.c.blower_ratio || 2) + (q > 0 ? Math.PI / 4 : 0); }); }
    const px = s.px; k.put('supercharger', e, 'cast', rod(0.03, x0 - px - 0.02, 24), shaft(px + 0.02, y, r * 0.72)); k.move('scpulley', e, 'dark', join([[lathe([[0, 0], [0.036, 0], [0.033, 0.004], [0.036, 0.008], [0.033, 0.012], [0.036, 0.016], [0.033, 0.02], [0.036, 0.024], [0, 0.026]], 36), shaft(-0.013, 0, 0)]]), (o, st) => { o.position.set(px, y, r * 0.72); turn(s.c.blower_ratio || 2)(o, st); }); s.scPulley = [y, r * 0.72, 0.035]; s.top = Math.max(s.top, y + r * 1.2);
  } else {
    const r2 = clamp(0.06 + 0.012 * Math.sqrt(s.c._derived.total_displacement_L), 0.07, 0.11), rear = s.pro === 'air', y = rear ? 0.05 : s.rc + 0.14, x = rear ? s.xR + 0.16 : s.px - 0.01, z = rear ? 0 : -(s.rc + 0.05); k.frame('sc', 0, new T.Matrix4().makeTranslation(x, y, z));
    k.move('rotors', 'sc', 'wheel', (() => join([[gearWheel(r2)]]))(), (o, st) => { o.rotation.x = st.deg * RAD * (s.c.blower_ratio || 6) * 0.25; });
    k.put('supercharger', 'sc', 'alu', lathe([[r2 * 0.8, -r2 * 1.1], [r2 * 0.95, -r2 * 1.1], [r2 * 0.95, -r2 * 0.6], [r2 * 1.3, -r2 * 0.3], [r2 * 1.75, -r2 * 0.25], [r2 * 1.95, 0], [r2 * 1.75, r2 * 0.25], [r2 * 1.1, r2 * 0.3], [r2 * 0.5, r2 * 0.4], [0, r2 * 0.4]], 52), shaft(0, 0, 0)); void s.scPulley; if (!rear) { s.scPulley = [y, z, 0.036]; k.move('scpulley', e, 'dark', join([[rod(0.036, 0.026, 36), shaft(-0.013, 0, 0)]]), (o, st) => { o.position.set(s.px, y, z); turn(2)(o, st); }); }
    hose(k, 'chargepipe', [v3(x, y + r2 * 1.9, z), v3(x + 0.0, y + r2 * 2.6, z * 0.6), (s.tb[0] || v3(s.xF, s.top, 0)).clone().add(v3(-0.05, 0, 0)), s.tb[0] || v3(s.xF, s.top, 0)], 0.034, 'alu');
  }
}
import { wheel } from './turbo.js';
const gearWheel = (r) => wheel(r, { n: 8 });
