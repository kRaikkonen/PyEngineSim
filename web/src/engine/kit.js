// Shapes for machined and cast parts: crisp edges, small chamfers, normals that break only where the metal does.
// All sizes in metres.  Everything ends up as plain triangles with position and normal (and colour where asked).
import * as T from '../lib/three.js';
export { T };
export const TAU = Math.PI * 2, RAD = Math.PI / 180;
export const clamp = (x, a, b) => Math.min(b, Math.max(a, x)), lerp = (a, b, t) => a + (b - a) * t;
export const v3 = (x = 0, y = 0, z = 0) => new T.Vector3(x, y, z);

let detail = 1;
/** fewer segments on round parts for small devices */
export const setDetail = (v) => { if (v !== detail) { detail = v; kept.clear(); } };
const geo = (p, n, c) => {
  const g = new T.BufferGeometry();
  g.setAttribute('position', new T.BufferAttribute(p instanceof Float32Array ? p : new Float32Array(p), 3));
  g.setAttribute('normal', new T.BufferAttribute(n instanceof Float32Array ? n : new Float32Array(n), 3));
  if (c) g.setAttribute('color', new T.BufferAttribute(new Float32Array(c), 3));
  return g;
};

/** Normals of a triangle soup: smooth below `deg`, broken above. */
export function crease(g, deg = 35) {
  if (g.index) g = g.toNonIndexed();
  const p = g.attributes.position.array, m = p.length / 9, face = new Float32Array(m * 3), at = new Map(), cut = Math.cos(deg * RAD);
  const key = (i) => (Math.round(p[i] * 2e5) + 524288) + (Math.round(p[i + 1] * 2e5) + 524288) * 1048576 + (Math.round(p[i + 2] * 2e5) & 4095) * 1099511627776;
  const a = v3(), b = v3(), c = v3();
  for (let f = 0; f < m; f++) {
    a.fromArray(p, 9 * f); b.fromArray(p, 9 * f + 3).sub(a); c.fromArray(p, 9 * f + 6).sub(a); b.cross(c).toArray(face, 3 * f);
    for (let k = 0; k < 3; k++) { const q = key(9 * f + 3 * k); (at.get(q) ?? at.set(q, []).get(q)).push(f); }
  }
  const n = new Float32Array(p.length), u = v3(), w = v3(), s = v3();
  for (let f = 0; f < m; f++) for (let k = 0; k < 3; k++) {
    u.fromArray(face, 3 * f); const l = u.length() || 1; s.set(0, 0, 0);
    for (const h of at.get(key(9 * f + 3 * k))) { w.fromArray(face, 3 * h); if (w.dot(u) >= cut * l * w.length()) s.add(w); }
    s.normalize().toArray(n, 9 * f + 3 * k);
  }
  return geo(p, n);
}

/** Turned part round the y axis.  profile: [[r, y], ...] from one end to the other, outside to the right of the way up. */
export function lathe(profile, seg = 28, from = 0, arc = TAU) {
  if (detail < 1) seg = Math.max(8, Math.round(seg * detail));
  const P = profile.filter((q, i) => !i || Math.hypot(q[0] - profile[i - 1][0], q[1] - profile[i - 1][1]) > 1e-7), m = P.length - 1, N = [], p = [], n = [];
  for (let i = 0; i < m; i++) { const dr = P[i + 1][0] - P[i][0], dy = P[i + 1][1] - P[i][1], l = Math.hypot(dr, dy); N.push([dy / l, -dr / l]); }
  const nm = (i, j) => { const a = N[i], b = N[j]; if (!b || a[0] * b[0] + a[1] * b[1] < 0.8) return a; const x = a[0] + b[0], y = a[1] + b[1], l = Math.hypot(x, y); return [x / l, y / l]; };
  for (let i = 0; i < m; i++) {
    const na = nm(i, i - 1), nb = nm(i, i + 1), a = P[i], b = P[i + 1];
    for (let s = 0; s < seg; s++) {
      const t0 = from + arc * s / seg, t1 = from + arc * (s + 1) / seg;
      const q = (c, v, t) => { p.push(c[0] * Math.cos(t), c[1], c[0] * Math.sin(t)); n.push(v[0] * Math.cos(t), v[1], v[0] * Math.sin(t)); };
      if (a[0] > 1e-7) { q(a, na, t0); q(b, nb, t0); q(a, na, t1); }
      if (b[0] > 1e-7) { q(a, na, t1); q(b, nb, t0); q(b, nb, t1); }
    }
  }
  return geo(p, n);
}
/** round bar / disc / ring along y from 0 to h with chamfered edges */
export const rod = (r, h, seg = 24, c = Math.min(r, h) * 0.12) => lathe([[0, 0], [r - c, 0], [r, c], [r, h - c], [r - c, h], [0, h]], seg);
export const ring = (ro, ri, h, seg = 28, c = Math.min(ro - ri, h) * 0.15) => lathe([[ri, 0], [ro - c, 0], [ro, c], [ro, h - c], [ro - c, h], [ri, h], [ri, 0]], seg);

/** Outline [[x, y], ...] pushed along z, centred, with a chamfer. */
export function plate(outline, depth, bevel = 0.0015, holes = [], deg = 32) {
  const pts = outline.map((q) => new T.Vector2(q[0], q[1])), sh = new T.Shape(pts);
  for (const h of holes) sh.holes.push(new T.Path(h.map((q) => new T.Vector2(q[0], q[1]))));
  const b = Math.min(bevel, depth * 0.45), g = new T.ExtrudeGeometry(sh, { depth: depth - 2 * b, bevelEnabled: b > 0, bevelThickness: b, bevelSize: b, bevelOffset: -b, bevelSegments: 1, steps: 1, curveSegments: 8 });
  g.translate(0, 0, -(depth - 2 * b) / 2);
  return crease(g, deg);
}
export const circle = (x, y, r, n = 20, from = 0, arc = TAU) => Array.from({ length: arc === TAU ? n : n + 1 }, (_, i) => [x + r * Math.cos(from + arc * i / n), y + r * Math.sin(from + arc * i / n)]);
export const rect = (w, h, r = 0, n = 4) => {
  if (!r) return [[-w / 2, -h / 2], [w / 2, -h / 2], [w / 2, h / 2], [-w / 2, h / 2]];
  const o = []; for (const [sx, sy, a] of [[1, -1, -90], [1, 1, 0], [-1, 1, 90], [-1, -1, 180]]) for (let i = 0; i <= n; i++) { const t = (a + 90 * i / n) * RAD; o.push([sx * (w / 2 - r) + r * Math.cos(t), sy * (h / 2 - r) + r * Math.sin(t)]); }
  return o;
};
/** convex hull of circles [x, y, r] as an outline: castings round bores, belts round pulleys */
export function wrap(cs, n = 28) {
  const p = cs.flatMap(([x, y, r]) => circle(x, y, r, n)).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (q) => { const h = []; for (const c of q) { while (h.length > 1) { const [a, b] = h.slice(-2); if ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 1e-12) break; h.pop(); } h.push(c); } h.pop(); return h; };
  return half(p).concat(half([...p].reverse()));
}
const kept = new Map(), memo = (name, f) => (...a) => { const k = name + a.join(); let g = kept.get(k); if (!g) { if (kept.size > 600) kept.clear(); kept.set(k, g = f(...a)); } return g; };
export const box = memo('b', (x, y, z, c = Math.min(x, y, z) * 0.12, r = 0) => plate(rect(x, y, r || 0), z, c));

/** Swept round tube through points; r a number or a function of 0..1; optional colour function. */
export function tube(points, r, { seg = 0, round = 14, closed = false, tension = 0.5, straight = false, caps = true, color = null } = {}) {
  const pts = points.map((q) => (q.isVector3 ? q : v3(...q)));
  const curve = straight ? polyline(pts) : new T.CatmullRomCurve3(pts, closed, 'centripetal', tension);
  seg ||= Math.max(6, pts.length * 9); if (detail < 1) { seg = Math.max(6, Math.round(seg * detail)); round = Math.max(6, Math.round(round * detail)); }
  const F = curve.computeFrenetFrames ? T.Curve.prototype.computeFrenetFrames.call(curve, seg, closed) : null, rad = typeof r === 'function' ? r : () => r;
  const p = [], n = [], c = [], rows = [];
  for (let i = 0; i <= seg; i++) {
    const t = i / seg, o = curve.getPointAt(t), R = rad(t), row = [];
    for (let k = 0; k <= round; k++) { const a = k / round * TAU, x = Math.cos(a), y = Math.sin(a), q = v3().addScaledVector(F.normals[i], x).addScaledVector(F.binormals[i], y); row.push([o.clone().addScaledVector(q, R), q, t]); }
    rows.push(row);
  }
  const put = (q) => { const a = q[0], b = q[1]; p.push(a.x, a.y, a.z); n.push(b.x, b.y, b.z); if (color) c.push(...color(q[2])); };
  for (let i = 0; i < seg; i++) for (let k = 0; k < round; k++) { const a = rows[i][k], b = rows[i + 1][k], d = rows[i][k + 1], e = rows[i + 1][k + 1]; put(a); put(d); put(b); put(d); put(e); put(b); }
  if (caps && !closed) for (const [i, s] of [[0, -1], [seg, 1]]) { const m = curve.getPointAt(i ? 1 : 0), d = F.tangents[i].clone().multiplyScalar(s); for (let k = 0; k < round; k++) { const a = rows[i][k], b = rows[i][k + 1]; for (const q of s > 0 ? [m, a[0], b[0]] : [m, b[0], a[0]]) put([q, d, i ? 1 : 0]); } }
  return geo(p, n, color ? c : null);
}
/** straight runs with mandrel bends between them: how a pipe is really bent */
export function bent(points, bend) {
  const P = points.map((q) => (q.isVector3 ? q.clone() : v3(...q))), o = [P[0]];
  for (let i = 1; i < P.length - 1; i++) {
    const a = P[i - 1].clone().sub(P[i]), b = P[i + 1].clone().sub(P[i]), la = a.length(), lb = b.length(); a.normalize(); b.normalize();
    const ang = Math.acos(clamp(a.dot(b), -1, 1)), turn = Math.PI - ang;
    if (turn < 0.03) { o.push(P[i]); continue; }
    const d = Math.min(bend / Math.tan(ang / 2), la * 0.48, lb * 0.48), R = d * Math.tan(ang / 2), m = a.clone().add(b).normalize(), c = P[i].clone().addScaledVector(m, R / Math.sin(ang / 2));
    const s = P[i].clone().addScaledVector(a, d), e = P[i].clone().addScaledVector(b, d), u = s.clone().sub(c), ax = u.clone().cross(e.clone().sub(c)).normalize(), k = Math.max(3, Math.ceil(turn / 0.16));
    for (let j = 0; j <= k; j++) o.push(c.clone().add(u.clone().applyAxisAngle(ax, turn * j / k)));
  }
  o.push(P[P.length - 1]);
  return o;
}
export function polyline(pts) {
  const L = [0]; for (let i = 1; i < pts.length; i++) L.push(L[i - 1] + pts[i].distanceTo(pts[i - 1]));
  const total = L[L.length - 1], c = new T.Curve();
  c.total = total;
  c.getPoint = c.getPointAt = (t, o = v3()) => { const s = clamp(t, 0, 1) * total; let i = 1; while (i < L.length - 1 && L[i] < s) i++; return o.lerpVectors(pts[i - 1], pts[i], L[i] > L[i - 1] ? (s - L[i - 1]) / (L[i] - L[i - 1]) : 0); };
  c.getTangentAt = c.getTangent = (t, o = v3()) => o.copy(c.getPoint(Math.min(1, t + 0.004))).sub(c.getPoint(Math.max(0, t - 0.004))).normalize();
  return c;
}
export function spring(r, h, wire, turns, flat = 0) {
  const n = turns * 12, pts = []; for (let i = 0; i <= n; i++) { const t = i / n; pts.push(v3(r * Math.cos(t * turns * TAU), wire + (h - 2 * wire) * t, r * Math.sin(t * turns * TAU))); }
  return tube(pts, wire, { seg: n, round: 6, caps: false });
}
/** toothed wheel in the x-y plane, thickness along z */
export function gear(r, teeth, w, { depth = r * 2.1 / teeth * 1.1, hole = r * 0.25, lighten = 0, tip = 0.42 } = {}) {
  const o = []; for (let i = 0; i < teeth; i++) { const a = i / teeth * TAU, d = TAU / teeth; o.push([a, r - depth / 2], [a + d * (0.5 - tip / 2) * 0.6, r - depth / 2], [a + d * (0.5 - tip / 4), r + depth / 2], [a + d * (0.5 + tip / 4), r + depth / 2], [a + d * (1 - (0.5 - tip / 2) * 0.6), r - depth / 2]); }
  const holes = [circle(0, 0, hole, 20).reverse()];
  if (lighten) for (let i = 0; i < lighten; i++) { const a = i / lighten * TAU, m = (hole + r - depth) / 2 + hole * 0.05; holes.push(circle(m * Math.cos(a), m * Math.sin(a), Math.min((r - depth - hole) * 0.3, m * Math.PI / lighten * 0.72), 14).reverse()); }
  return plate(o.map(([a, q]) => [q * Math.cos(a), q * Math.sin(a)]), w, w * 0.06, holes, 25);
}
/** hexagon bolt, head up the y axis, seat at y = 0, shank downwards */
export const bolt = memo('s', (d, shank = 2 * d) => join([[plate(circle(0, 0, d * 0.92, 6), d * 0.7, d * 0.06), place(0, d * 0.45, 0, Math.PI / 2)], [rod(d * 1.12, d * 0.14, 16)], [rod(d * 0.5, shank, 10), place(0, -shank, 0)]]));
/** pipe flange: two-bolt plate in the x-y plane with a hole */
export const flange = memo('f', (r, t = 0.008, span = 1.75) => plate(wrap([[0, 0, r * 1.22], [r * span, 0, r * 0.42], [-r * span, 0, r * 0.42]], 20), t, t * 0.15, [circle(0, 0, r, 22).reverse(), circle(r * span, 0, r * 0.16, 10).reverse(), circle(-r * span, 0, r * 0.16, 10).reverse()]));

/** a wall with real round holes, rolled to a tube along y: rows round, staggered */
export function pierced(r, h, hole, open, wall = 0.0012, keep = 0.06, sides = 8) {
  const pitch = Math.sqrt(Math.PI * hole * hole / 4 / open * 2 / Math.sqrt(3)), nu = Math.max(6, Math.round(TAU * r / pitch)), nv = Math.max(1, Math.floor((h * (1 - 2 * keep)) / (pitch * 0.866))), du = TAU / nu, dv = h * (1 - 2 * keep) / nv, hu = hole / 2 / r, p = [], n = [];
  const at = (u, v, R) => [R * Math.cos(u), v, R * Math.sin(u)], ro = r, ri = r - wall;
  const tri = (a, b, c, k) => { for (const q of [a, b, c]) { p.push(...at(q[0], q[1], k > 0 ? ro : ri)); n.push(k * Math.cos(q[0]), 0, k * Math.sin(q[0])); } };
  for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) {
    const u = (i + (j % 2) * 0.5) * du, v = h * keep + (j + 0.5) * dv, H = [], Q = [];
    for (let k = 0; k < sides; k++) { const t = (k + 0.5) / sides * TAU, c = Math.cos(t), s = Math.sin(t), m = Math.max(Math.abs(c), Math.abs(s)); H.push([u + hu * c, v + hole / 2 * s]); Q.push([u + du / 2 * c / m, v + dv / 2 * s / m]); }
    for (let k = 0; k < sides; k++) { const l = (k + 1) % sides; tri(H[k], Q[l], Q[k], 1); tri(H[k], H[l], Q[l], 1); tri(H[k], Q[k], Q[l], -1); tri(H[k], Q[l], H[l], -1);
      const a = at(...H[k], ro), b = at(...H[l], ro), c = at(...H[l], ri), d = at(...H[k], ri), t = (k + 1) / sides * TAU, e = [Math.sin(u) * Math.cos(t), -Math.sin(t), -Math.cos(u) * Math.cos(t)]; for (const q of [a, c, b, a, d, c]) { p.push(...q); n.push(...e); } }
    // corners of the square that the polygon leaves out
    for (const [x, y] of [[1, 1], [-1, 1], [-1, -1], [1, -1]]) { const k = Q.map((q, i) => [Math.hypot(q[0] - u - x * du / 2, (q[1] - v - y * dv / 2) / r), i]).sort((a, b) => a[0] - b[0]), a = Q[k[0][1]], b = Q[k[1][1]], c = [u + x * du / 2, v + y * dv / 2], s = (a[0] - c[0]) * (b[1] - c[1]) - (b[0] - c[0]) * (a[1] - c[1]) < 0; tri(c, s ? a : b, s ? b : a, 1); tri(c, s ? b : a, s ? a : b, -1); }
  }
  const g = geo(p, n), e = h * keep;
  return join([[g], [lathe([[ri, 0], [ro, 0], [ro, e], [ri, e], [ri, 0]], nu * 2)], [lathe([[ri, h - e], [ro, h - e], [ro, h], [ri, h], [ri, h - e]], nu * 2)]]);
}

const E = new T.Euler(), QN = new T.Quaternion(), ONE = v3(1, 1, 1);
export const place = (x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0, s = 1) => new T.Matrix4().compose(v3(x, y, z), QN.setFromEuler(E.set(rx, ry, rz)), v3(s, s, s));
/** the y axis of a part laid from a to b */
export const along = (a, b) => { const A = a.isVector3 ? a : v3(...a), B = b.isVector3 ? b : v3(...b); return new T.Matrix4().compose(A, QN.setFromUnitVectors(v3(0, 1, 0), B.clone().sub(A).normalize()), ONE); };
/** part drawn in x-y, thick along z, put so that z runs along the crank (x) and the drawing's x runs along z */
export const ACROSS = new T.Matrix4().set(0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1);
export const across = (x = 0, y = 0, z = 0) => new T.Matrix4().makeTranslation(x, y, z).multiply(ACROSS);
/** y axis of a turned part along the crank */
export const shaft = (x = 0, y = 0, z = 0) => place(x, y, z, 0, 0, -Math.PI / 2);
export const fromTo = (a, b) => a.distanceTo(b);

export function join(list) {
  let size = 0, col = false; for (const [g] of list) { size += g.attributes.position.count; col ||= !!g.attributes.color; }
  const p = new Float32Array(size * 3), n = new Float32Array(size * 3), c = col ? new Float32Array(size * 3).fill(1) : null, N = new T.Matrix3(); let o = 0;
  for (const [g, m] of list) {
    const a = g.attributes.position.array, b = g.attributes.normal.array; if (m) N.getNormalMatrix(m);
    if (!m) { p.set(a, o); n.set(b, o); }
    else {
      const e = m.elements, d = N.elements, flip = m.determinant() < 0, L = a.length;
      for (let i = 0; i < L; i += 3) {
        const r = i % 9, j = flip && r ? i + (r === 3 ? 3 : -3) : i, k = o + i, x = a[j], y = a[j + 1], z = a[j + 2], u = b[j], v = b[j + 1], w = b[j + 2];
        p[k] = e[0] * x + e[4] * y + e[8] * z + e[12]; p[k + 1] = e[1] * x + e[5] * y + e[9] * z + e[13]; p[k + 2] = e[2] * x + e[6] * y + e[10] * z + e[14];
        const X = d[0] * u + d[3] * v + d[6] * w, Y = d[1] * u + d[4] * v + d[7] * w, Z = d[2] * u + d[5] * v + d[8] * w, l = 1 / (Math.sqrt(X * X + Y * Y + Z * Z) || 1);
        n[k] = X * l; n[k + 1] = Y * l; n[k + 2] = Z * l;
      }
    }
    if (g.attributes.color) c.set(g.attributes.color.array, o); o += a.length;
  }
  return geo(p, n, c);
}

// ------------------------------------------------------------------ metals
const std = (color, metalness, roughness, more = {}) => new T.MeshStandardMaterial({ color, metalness, roughness, ...more });
export function metals(paint) {
  return {
    steel: std(0xcfd4d8, 1, 0.24), forged: std(0x8d9297, 1, 0.4), dark: std(0x3a3d41, 0.85, 0.45), iron: std(0x5e6266, 0.75, 0.62), alu: std(0xdfe2e4, 1, 0.34), cast: std(0xb9bdc0, 0.85, 0.56),
    bronze: std(0xc28a48, 1, 0.33), brass: std(0xd7b257, 1, 0.3), gasket: std(0x24272a, 0.3, 0.6), plastic: std(0x1d1f22, 0, 0.48), rubber: std(0x131415, 0, 0.82), paint: std(paint, 0.25, 0.38), white: std(0xecebe6, 0, 0.5), red: std(0xc62a22, 0.05, 0.42),
    yellow: std(0xe9b520, 0.05, 0.45), green: std(0x2f8a52, 0.05, 0.45), blue: std(0x2b62b8, 0.05, 0.45), filter: std(0xd8c7a0, 0, 0.9), copper: std(0xd08156, 1, 0.3), titan: std(0xb3aca2, 1, 0.36), carbon: std(0x24262a, 0.35, 0.3), foil: std(0xd9dcde, 1, 0.5),
    water: std(0x3f9fd8, 0, 0.2, { transparent: true, opacity: 0.5, depthWrite: false }), oil: std(0xd08a1c, 0, 0.18, { transparent: true, opacity: 0.72 }),
    wheel: std(0xe3e6e8, 1, 0.22, { side: T.DoubleSide }), blade: std(0x8f7f72, 1, 0.36, { side: T.DoubleSide, emissive: 0xff4a10, emissiveIntensity: 0 }), braid: std(0x9aa0a5, 0.9, 0.5),
    hot: std(0x6f6a66, 0.8, 0.5, { emissive: 0xff4a10, emissiveIntensity: 0 }),
  };
}
/** what a housing looks like when one looks through it: only its edges hold light */
export const ghost = (color, strength = 1) => new T.ShaderMaterial({
  transparent: true, depthWrite: false, side: T.DoubleSide, uniforms: { c: { value: new T.Color(color) }, s: { value: strength } },
  vertexShader: '#include <common>\nvarying vec3 n,v;void main(){vec4 p=vec4(position,1.);vec3 m=normal;\n#ifdef USE_INSTANCING\np=instanceMatrix*p;m=mat3(instanceMatrix)*m;\n#endif\np=modelViewMatrix*p;n=normalMatrix*m;v=-p.xyz;gl_Position=projectionMatrix*p;}',
  fragmentShader: 'uniform vec3 c;uniform float s;varying vec3 n,v;void main(){float f=1.-abs(dot(normalize(n),normalize(v)));gl_FragColor=vec4(c,(.045+.5*pow(f,2.6))*s);}',
});

// ------------------------------------------------------------------ the register of parts
/** Collects geometry per (part, frame, metal), then makes the meshes.
 *  frame: 'e' the engine, or a bank's key; a bank's frame has y along its cylinders. */
export class Kit {
  constructor(paint) { this.root = new T.Group(); this.mat = metals(paint); this.bits = new Map(); this.frames = { e: 0 }; this.nodes = []; this.ticks = []; this.parts = new Map(); this.lift = {}; }
  frame(key, angle, matrix = null) { this.frames[key] = angle; if (matrix) (this.places ??= {})[key] = matrix; }
  /** how far and where a part goes when the engine is taken apart (in its frame) */
  apart(id, v, frame = '*') { this.lift[id + '|' + frame] = v3(...v); return this; }
  put(id, frame, mat, g, m) { const k = `${id}|${frame}|${mat}`; (this.bits.get(k) ?? this.bits.set(k, []).get(k)).push([g, m]); return this; }
  node(id, frame) {
    const k = id + '|' + frame; let n = this.nodes.find((q) => q.k === k);
    if (!n) { const g = new T.Group(), inner = new T.Group(); if (this.places?.[frame]) g.applyMatrix4(this.places[frame]); else g.rotation.x = this.frames[frame] || 0; g.add(inner); this.root.add(g); n = { k, id, frame, g: inner }; this.nodes.push(n); (this.parts.get(id) ?? this.parts.set(id, []).get(id)).push(n); }
    return n;
  }
  mesh(id, frame, mat, g, matrix) { const m = new T.Mesh(g, typeof mat === 'string' ? this.mat[mat] : mat); m.userData = { id, solid: m.material }; if (matrix) m.applyMatrix4(matrix); this.node(id, frame).g.add(m); return m; }
  /** a moving part: `go(object, state)` every frame */
  move(id, frame, mat, g, go) { const m = this.mesh(id, frame, mat, g); this.ticks.push((s) => go(m, s)); return m; }
  /** many equal parts; `go(i, matrix, state)` writes the matrix; still = true when they never move */
  many(id, frame, mat, g, n, go, still = false) {
    const m = new T.InstancedMesh(g, typeof mat === 'string' ? this.mat[mat] : mat, n), M = new T.Matrix4(); m.userData = { id, solid: m.material }; m.frustumCulled = false; this.node(id, frame).g.add(m);
    const run = (s) => { for (let i = 0; i < n; i++) { go(i, M, s); m.setMatrixAt(i, M); } m.instanceMatrix.needsUpdate = true; };
    if (still) run({}); else this.ticks.push(run);
    return m;
  }
  done() {
    for (const [k, list] of this.bits) { const [id, frame, mat] = k.split('|'); this.mesh(id, frame, mat, join(list)); } this.bits.clear();
    for (const n of this.nodes) n.lift = this.lift[n.k] || this.lift[n.id + '|*'] || v3();
    return this;
  }
  dispose() { this.root.traverse((o) => { o.geometry?.dispose(); o.dispose?.(); }); for (const m of Object.values(this.mat)) m.dispose(); }
}
