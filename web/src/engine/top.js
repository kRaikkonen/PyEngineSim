// Head, valve gear, timing drive, spark and injection.
import { T, TAU, RAD, v3, clamp, lathe, rod, ring, plate, circle, rect, wrap, box, tube, gear, bolt, place, along, across, shaft, spring, join } from './kit.js';
import { slide, lift, camTurn, camSkin } from './spec.js';
const FLAT = (x, y, z) => place(x, y, z, -Math.PI / 2);
const UP = v3(0, 1, 0), ONE = v3(1, 1, 1);

export function top(k, s) {
  const { B, deck, n } = s, e = 'e', D = 0.9 * B, tp = 0.2 * B;
  const th = B * 0.0 + 0.0026; s.valvesAll = [];
  for (const h of s.heads) {
    const f = h.key, L = h.x1 - h.x0 + 1.24 * B, mx = (h.x0 + h.x1) / 2, W = h.w, wide = h.vr ? deck * 0.135 : 0, hb = deck + 0.0026, zs = h.side;
    h.mx = mx; h.L = L; h.halfW = W;
    // --- casting: foot, body with ports cut in, cam carrier, cover
    const sec = [[-W, hb], [W, hb], [W, s.portEx + 0.3 * B], [W * 0.93, s.headTop], [-W * 0.93, s.headTop], [-W, s.portIn + 0.3 * B]];
    const chamber = [[h.zc ? 0 : 0, 0]]; void chamber;
    if (s.air) for (const i of h.cyl) k.put('head', f, 'cast', plate(rect(1.22 * B, 2 * W, 0.02), s.headTop - hb, 0.002), FLAT(s.x[i], (hb + s.headTop) / 2, 0));
    else { k.put('head', f, 'cast', plate(sec, L, 0.003), across(mx, 0, 0)); for (const z of [-1, 1]) for (let j = 0; j <= h.cyl.length; j++) k.put('head', f, 'cast', box(0.014, 0.3 * B, 0.012, 0.002), place(mx - L / 2 + 0.012 + (L - 0.024) * j / h.cyl.length, hb + 0.17 * B, z * (W + 0.002))); }
    const cz = s.camZ.map((z) => z + wide), rc = s.camR + s.liftV + 0.1 * B;
    if (s.train === 'ohv') k.put('valvecover', f, 'paint', plate([[-W * 0.86, s.headTop], [W * 0.86, s.headTop], [W * 0.82, s.coverTop - 0.02], [W * 0.66, s.coverTop], [-W * 0.66, s.coverTop], [-W * 0.82, s.coverTop - 0.02]], L * 0.97, 0.005), across(mx, 0, 0));
    else {
      const c = s.train === 'sohc' ? wrap([[0, s.camU, rc], [W * 0.62, s.headTop + 0.014, 0.012], [-W * 0.62, s.headTop + 0.014, 0.012]], 24) : wrap([[-cz[0], s.camU, rc], [cz[1], s.camU, rc], [W * 0.9, s.headTop + 0.014, 0.012], [-W * 0.9, s.headTop + 0.014, 0.012]], 24);
      k.put('valvecover', f, 'paint', plate(c, L, 0.004), across(mx, 0, 0));
      if (s.train === 'dohc' && !h.vr) k.put('valvecover', f, 'dark', box(L * 0.9, 0.006, cz[0] + cz[1] - 2.0 * s.camR, 0.001), place(mx, s.camU + rc - 0.0005, 0));
      for (let j = 0; j < 5; j++) k.put('valvecover', f, 'paint', box(0.005, 0.005, W * 1.5, 0.001), place(mx + L * (j - 2) / 5.4, s.camU + rc + 0.001, 0));
    }
    for (const z of [-1, 1]) for (let j = 0; j <= h.cyl.length; j++) { const x = h.x0 - 0.52 * B + (L - 0.2 * B) * j / h.cyl.length; k.put('bolts', f, 'dark', bolt(0.007, 0.016), place(x, s.headTop + 0.014, z * W * 0.86)); k.put('bolts', f, 'dark', bolt(0.0105, 0.9 * B), place(x, deck + 0.45 * B, z * 0.56 * B)); }
    k.put('gaskets', f, 'rubber', plate(rect(L, 1.86 * W, 0.01), 0.003, 0.0004, [rect(L - 0.018, 1.86 * W - 0.018, 0.008).reverse()]), FLAT(mx, s.headTop + 0.001, 0));
    // --- valves
    const list = []; for (const i of h.cyl) for (const q of s.valveSet) {
      const P = v3(s.x[i] + q.x, s.seat, h.zc(i) + q.z * zs), iz = q.z < 0 ? 0 : 1;
      const C = s.train === 'dohc' ? v3(P.x, s.camU, (q.k === 'i' ? -cz[0] : cz[1]) * zs) : v3(P.x, 0, 0);
      let d; if (s.train === 'dohc') d = C.clone().sub(P); else d = v3(0, Math.cos(q.tilt), Math.sin(q.tilt) * zs); const reach = s.train === 'dohc' ? d.length() - s.camR - tp * 0.3 - (s.finger ? 0.1 * B : 0) : s.valveL; d.normalize(); void iz;
      list.push({ i, k: q.k, r: q.r, P, d, L: reach, C, q: new T.Quaternion().setFromUnitVectors(UP, d) });
    }
    h.valves = list; s.valvesAll.push(...list);
    const turned = (k, st) => (s.train !== 'dohc' ? 0 : k === 'i' ? st.vi || 0 : -(st.ve || 0)), cyc = (v, st) => (slide(s, v.i, st.deg).cyc + turned(v.k, st) + 720) % 720, off = v3();
    const lay = (v, m, y, sy = 1) => m.compose(off.copy(v.P).addScaledVector(v.d, y), v.q, sy === 1 ? ONE : v3(1, sy, 1));
    const split = (kind) => list.filter((v) => v.k === kind), st0 = 0.0028;
    for (const kind of ['i', 'e']) {
      const l = split(kind), id = kind === 'i' ? 'valvei' : 'valvee', R = l[0].r, mat = kind === 'i' ? 'steel' : 'bronze', down = (i, m, st, y = 0, sy = 1) => lay(l[i], m, y - lift(kind, cyc(l[i], st)) * s.liftV, sy);
      const tulip = lathe([[0, -0.001], [R * 0.9, -0.001], [R, 0.0006], [R, 0.0022], [R * 0.86, 0.0045], [R * 0.5, 0.0045 + R * 0.28], [R * 0.24, 0.0045 + R * 0.72], [st0, 0.0045 + R * 1.3], [st0, 0.006 + R * 1.5]], 30);
      k.many(id, f, mat, tulip, l.length, (i, m, st) => down(i, m, st)); k.many(id, f, mat, rod(st0, 1, 10, 0.0005), l.length, (i, m, st) => down(i, m, st, R * 1.2, l[i].L - R * 1.2));
      const still = (id2, mat2, g, y) => k.many(id2, f, mat2, g, l.length, (i, m) => lay(l[i], m, y(l[i])), true);
      still('valveseat', 'iron', ring(R * 1.1, R * 0.86, 0.0055, 30, 0.0008), () => 0.0015);
      const gL = 0.4 * B; still('guide', 'bronze', ring(0.0058, 0.0029, gL, 16, 0.0008), (v) => v.L * 0.36); still('stemseal', 'green', lathe([[0.0029, 0], [0.0066, 0], [0.0066, 0.006], [0.0045, 0.009], [0.0029, 0.009]], 16), (v) => v.L * 0.36 + gL);
      const base = (v) => v.L * 0.36 + gL * 0.8, free = (v) => v.L - 0.004 - base(v), sr = Math.min(0.135 * B, 0.0135), shortest = Math.min(...l.map(free));
      k.many('spring', f, 'steel', spring(sr, shortest, 0.0017, 6), l.length, (i, m, st) => { const q = lift(kind, cyc(l[i], st)) * s.liftV; lay(l[i], m, base(l[i]) + free(l[i]) - shortest, 1 - q / shortest); });
      k.many('retainer', f, 'titan', lathe([[0.0035, -0.001], [sr * 0.62, -0.001], [sr * 0.66, 0], [sr * 1.15, 0], [sr * 1.15, 0.0025], [0.0062, 0.0042], [0.0042, 0.0042]], 24), l.length, (i, m, st) => down(i, m, st, l[i].L - 0.005));
      k.many('keeper', f, 'bronze', join([0, Math.PI].map((a) => [lathe([[0.0029, 0], [0.0036, 0], [0.0052, 0.006], [0.0029, 0.006]], 8, a + 0.12, Math.PI - 0.24)])), l.length, (i, m, st) => down(i, m, st, l[i].L - 0.0062));
      if (s.train === 'dohc') {
        if (!s.finger) { const br = Math.min(0.17 * B, s.valves > 4 ? 0.12 * B : 1); k.many('tappet', f, 'steel', lathe([[br * 0.92, -0.17 * B], [br, -0.17 * B], [br, -0.001], [br - 0.001, 0], [0, 0], [0, -0.003], [br * 0.92, -0.003], [br * 0.92, -0.17 * B]], 30), l.length, (i, m, st) => down(i, m, st, l[i].L + tp * 0.3)); }
        else k.many('follower', f, 'forged', join([[plate([[-0.004, -0.004], [0.02, -0.002], [0.034, -0.004], [0.036, 0.003], [0.02, 0.007], [-0.004, 0.004]], 0.009, 0.001), place(0, 0, 0, 0, -Math.PI / 2)], [rod(0.0085, 0.0095, 20, 0.0008), place(-0.00475, 0.0045, 0.016, 0, 0, -Math.PI / 2)]]), l.length, (i, m, st) => { const v = l[i], q = lift(kind, cyc(v, st)) * s.liftV, inw = kind === 'i' ? zs : -zs; lay(v, m, v.L + 0.002 - q).multiply(new T.Matrix4().makeRotationY(inw > 0 ? 0 : Math.PI)).multiply(new T.Matrix4().makeRotationX(q * 14)); });
      }
    }
    // --- camshafts: every lobe points where its own cylinder needs it
    const lobe = (kind, w) => { const o = []; for (let j = 0; j < 72; j++) { const a = j / 72 * TAU; const r = camSkin(s, kind, a); o.push([r * Math.sin(a), r * Math.cos(a)]); } return plate(o.reverse(), w, 0.0006); };
    const camBody = (kinds, pos, id, at, x0, x1) => {
      const parts = [[rod(s.camR * 0.62, x1 - x0, 24, 0.001), shaft(x0, 0, 0)]];
      for (const v of list.filter((q) => kinds.includes(q.k))) { const a0 = camTurn(v.k, slide(s, v.i, 0).cyc), lean = Math.atan2(at.z - v.P.z, at.y - v.P.y); const toward = s.train === 'dohc' ? Math.PI + lean : s.train === 'sohc' ? Math.PI / 2 * ((v.P.z - h.zc(v.i)) > 0 ? 1 : -1) * 1 : 0; parts.push([lobe(v.k, s.valves === 2 ? 0.2 * B : 0.13 * B), new T.Matrix4().makeRotationX(a0 + toward).multiply(across(v.P.x, 0, 0))]); }
      for (let j = 0; j <= h.cyl.length; j++) parts.push([ring(s.camR * 0.86, s.camR * 0.5, 0.012, 24, 0.001), shaft(h.x0 - 0.5 * B + (h.x1 - h.x0 + 0.94 * B) * j / h.cyl.length - 0.006, 0, 0)]);
      k.move(id, pos, 'forged', join(parts), (o, st) => { o.position.set(0, at.y, at.z); o.rotation.x = (st.deg + (kinds.length > 1 ? 0 : turned(kinds[0], st))) * RAD / 2; });
    };
    const cx0 = s.xF - 0.012, cx1 = h.x1 + 0.62 * B; h.cams = [];
    if (s.train === 'dohc') { for (const [kind, z] of [['i', -cz[0] * zs], ['e', cz[1] * zs]]) { camBody([kind], f, 'camshaft', v3(0, s.camU, z), cx0, cx1); h.cams.push([s.camU, z, kind]); } }
    else if (s.train === 'sohc') {
      camBody(['i', 'e'], f, 'camshaft', v3(0, s.camU, 0), cx0, cx1); h.cams.push([s.camU, 0, 'i']);
      const arm = join([[plate([[-0.3 * B, -0.008], [0.3 * B, -0.012], [0.32 * B, 0], [0.05 * B, 0.014], [-0.05 * B, 0.014], [-0.3 * B, 0.004]], 0.013, 0.0012), place(0, 0, 0, 0, -Math.PI / 2)], [rod(0.011, 0.02, 18), shaft(-0.01, 0, 0)]]);
      for (const kind of ['i', 'e']) { const l = split(kind); k.many('rocker', f, 'forged', arm, l.length, (i, m, st) => { const v = l[i], q = lift(kind, cyc(v, st)) * s.liftV, tip = v.P.clone().addScaledVector(v.d, v.L), sg = Math.sign(tip.z - h.zc(v.i)) || 1, pv = v3(v.P.x, tip.y + 0.008, tip.z - sg * 0.3 * B); m.makeTranslation(pv.x, pv.y, pv.z).multiply(new T.Matrix4().makeRotationX(sg * (q / (0.3 * B)))); if (sg < 0) m.multiply(new T.Matrix4().makeRotationY(Math.PI)); }); }
    } else {
      // cam in the block, pushrods
      const g = s.heads.length > 1, cy = g ? s.rc + 0.2 * B : 0.55 * s.rc, cze = g ? 0 : -h.side * (s.rc * 0.86), cl = v3(0, cy * Math.cos(h.a) + cze * Math.sin(h.a), -cy * Math.sin(h.a) + cze * Math.cos(h.a)); s.blockCam = [cy, cze];
      const ly = cl.y + s.camR + 0.002, tipz = -zs * 0.42 * B, topY = s.headTop + 0.42 * B; h.push = true;
      const px = (v) => v.P.x + (v.k === 'i' ? 0.06 : -0.06) * B;
      for (const kind of ['i', 'e']) {
        const l = split(kind), low = (v) => v3(px(v), ly + 0.045, cl.z - zs * 0.0), high = (v) => v3(px(v), topY, tipz);
        k.many('lifter', f, 'steel', join([[rod(0.0105, 0.045, 22)], [rod(0.0085, 0.007, 18), place(-0.0035, 0, 0, 0, 0, -Math.PI / 2)]]), l.length, (i, m, st) => m.makeTranslation(px(l[i]), ly + lift(kind, cyc(l[i], st)) * s.liftV * 0.62, cl.z));
        const len = low(l[0]).distanceTo(high(l[0])); k.many('pushrod', f, 'steel', join([[rod(0.004, len, 12, 0.0012)]]), l.length, (i, m, st) => { const q = lift(kind, cyc(l[i], st)) * s.liftV * 0.62, a = low(l[i]), b = high(l[i]); a.y += q; b.y += q; m.copy(along(a, b)); });
        const a2 = 0.25 * B, arm = join([[plate([[-0.2 * B, -0.008], [a2, -0.006], [a2 + 0.006, 0.002], [0.05 * B, 0.017], [-0.05 * B, 0.017], [-0.2 * B - 0.005, 0.004]], 0.016, 0.0015), place(0, 0, 0, 0, -Math.PI / 2)], [rod(0.012, 0.024, 18), shaft(-0.012, 0, 0)]]);
        k.many('rocker', f, 'forged', arm, l.length, (i, m, st) => { const v = l[i], q = lift(kind, cyc(v, st)) * s.liftV, tip = v.P.clone().addScaledVector(v.d, v.L); m.makeTranslation(v.P.x, tip.y + 0.006, tip.z - zs * a2).multiply(new T.Matrix4().makeRotationX(zs * q / a2)); if (zs < 0) m.multiply(new T.Matrix4().makeRotationY(Math.PI)); });
      }
      if (h === s.heads[0]) { const all = []; const parts = [[rod(s.camR * 0.66, s.xR - 0.1 * B - cx0, 24), shaft(cx0, 0, 0)]]; h.camParts = parts; s.ohvCam = { parts, all }; }
      for (const v of list) { const a0 = camTurn(v.k, slide(s, v.i, 0).cyc); s.ohvCam.parts.push([lobe(v.k, 0.15 * B), new T.Matrix4().makeRotationX(a0 + (g ? h.a : 0)).multiply(across(px(v), 0, 0))]); }
    }
    // --- spark or glow, injector
    const o = [[], [], [], []], pz = s.train === 'ohv' ? zs * 0.3 * B : 0, plugTilt = s.train === 'ohv' ? zs * 0.9 : 0, N = h.cyl.length;
    const plugG = [[lathe([[0, 0.012], [0.0024, 0.012], [0.0024, 0.016], [0.0062, 0.018], [0.0062, 0.036], [0.0098, 0.037], [0.0098, 0.041]], 18)], [rod(0.0092, 0.011, 6, 0.0008), place(0, 0.041, 0)], [box(0.0016, 0.0016, 0.0062, 0.0002), place(0, 0.0085, 0.0028)]], por = [[lathe([[0.0066, 0.052], [0.0058, 0.056], [0.0052, 0.078], [0.0026, 0.079], [0.0026, 0.085], [0, 0.085]], 16)]];
    const pm = (i) => place(s.x[i], deck - 0.006 + 0.05 * B, h.zc(i) + pz, plugTilt);
    for (const i of h.cyl) {
      if (s.diesel) { k.put('glowplug', f, 'steel', rod(0.0025, 0.085, 10), place(s.x[i] + 0.16 * B, deck - 0.003, h.zc(i) - zs * 0.1 * B, -zs * 0.25)); k.put('glowplug', f, 'brass', rod(0.006, 0.03, 6), place(s.x[i] + 0.16 * B, deck + 0.078, h.zc(i) - zs * (0.1 * B + 0.02), -zs * 0.25)); continue; }
      k.put('sparkplug', f, 'steel', join(plugG), pm(i)); k.put('sparkplug', f, 'white', join(por), pm(i));
      if (!s.distributor) {
        const y1 = s.train === 'ohv' ? 0.13 : s.coverTop - deck + 0.004, m = pm(i); k.put('coil', f, 'rubber', rod(0.0095, y1 - 0.07, 16), m.clone().multiply(place(0, 0.066, 0)));
        k.put('coil', f, 'plastic', join([[box(0.046, 0.026, 0.032, 0.003), place(0.004, y1 + 0.013, 0)], [box(0.018, 0.014, 0.018, 0.002), place(0.034, y1 + 0.014, 0)]]), m); k.put('bolts', f, 'steel', bolt(0.0065, 0.01), m.clone().multiply(place(-0.012, y1 + 0.027, 0)));
      }
    }
    void o; void N;
    // ports inside the head
    h.faceIn = []; h.faceEx = [];
    for (const i of h.cyl) for (const kind of ['i', 'e']) {
      const vs = list.filter((v) => v.i === i && v.k === kind), sg = kind === 'i' ? -zs : zs, y = kind === 'i' ? s.portIn : s.portEx, F = v3(s.x[i] + (s.train === 'ohv' ? vs[0].P.x - s.x[i] : 0), y, sg * W), q = kind === 'i' ? 0.2 * B : 0.17 * B;
      for (const v of vs) k.put('ports', f, kind === 'i' ? 'alu' : 'iron', tube([v.P.clone().addScaledVector(v.d, 0.004), v.P.clone().addScaledVector(v.d, 0.2 * B), v3(lerp(v.P.x, F.x, 0.6), y - 0.02 * B, sg * W * 0.62), F], (t) => lerp(v.r * 0.84, q, t), { round: 14, caps: false }));
      h[kind === 'i' ? 'faceIn' : 'faceEx'].push({ i, p: F, r: q, dir: v3(0, 0, sg) });
    }
      // filler, pcv, cam sensor
    if (h === s.heads[0]) { k.put('fillercap', f, 'plastic', lathe([[0, 0], [0.021, 0], [0.021, 0.008], [0.024, 0.01], [0.024, 0.02], [0.021, 0.023], [0, 0.023]], 12), place(h.x1 - 0.2 * B, s.coverTop - 0.004, -zs * (s.train === 'dohc' ? cz[0] : 0))); k.put('pcv', f, 'plastic', rod(0.011, 0.028, 16), place(h.x0 + 0.1 * B, s.coverTop - 0.004, -zs * (s.train === 'dohc' ? cz[0] : W * 0.3))); h.pcv = v3(h.x0 + 0.1 * B, s.coverTop + 0.026, -zs * (s.train === 'dohc' ? cz[0] : W * 0.3)); }
    k.put('cmps', f, 'plastic', join([[rod(0.009, 0.03, 16)], [box(0.022, 0.014, 0.014, 0.002), place(0.008, 0.032, 0)]]), place(h.x1 + 0.58 * B, s.train === 'ohv' ? s.headTop : s.camU, (s.train === 'dohc' ? -cz[0] * zs : 0), 0, 0, -Math.PI / 2));
    k.put('knock', f, 'plastic', join([[ring(0.014, 0.004, 0.014, 20)], [box(0.02, 0.012, 0.012, 0.002), place(0.018, 0.007, 0)]]), place(mx, deck * 0.72, -zs * (0.66 * B + wide), -zs * Math.PI / 2));
  }
  if (s.ohvCam) { k.move('camshaft', e, 'forged', join(s.ohvCam.parts), (o, st) => { o.position.set(0, s.blockCam[0], s.blockCam[1]); o.rotation.x = st.deg * RAD / 2; }); }
  timing(k, s);
  const H = { head: 4.2, valvecover: 10.4, camshaft: 8.7, valvei: 5.0, valvee: 5.0, valveseat: 3.75, guide: 6.0, stemseal: 6.35, spring: 6.3, retainer: 7.1, keeper: 7.45, tappet: 7.8, follower: 7.8, rocker: 8.0, lifter: 0.6, pushrod: 5.2, sparkplug: 11.0, coil: 12.2, glowplug: 11, bolts: 4.2, gaskets: 9.4, fillercap: 11.2, pcv: 11.2, cmps: 8.7, knock: 0.4, ports: 4.2, injector: 4.2, rail: 4.2 };
  s.H = H; for (const [id, y] of Object.entries(H)) for (const h of s.heads) k.apart(id, [id === 'cmps' ? 1.6 * B : 0, (y > 3 ? y + 2.9 : y) * D, 0], h.key);
  if (s.ohvCam) k.apart('camshaft', [0, 0, 0], 'e').apart('camshaft', [0, s.heads.length > 1 ? 1.2 * B : 0, s.heads.length > 1 ? 0 : -1.4 * B], 'e');
}
const lerp = (a, b, t) => a + (b - a) * t;

/** closed path round pulleys given as [y, z, r] */
function loop(ps) { const o = wrap(ps.map(([y, z, r]) => [z, y, r]), 64), L = [0]; for (let i = 1; i <= o.length; i++) { const a = o[i - 1], b = o[i % o.length]; L.push(L[i - 1] + Math.hypot(b[0] - a[0], b[1] - a[1])); } return { o, L, total: L[o.length] }; }
export function band(k, s, id, frame, mat, ps, x, { w = 0.02, t = 0.0035, teeth = 0, rate = () => 0, link = false }) {
  const P = loop(ps), { o, L, total } = P, inner = loop(ps.map(([y, z, r]) => [y, z, r - t])).o;
  if (!link) k.put(id, frame, mat, plate(o, w, 0.0004, [inner.reverse()]), across(x, 0, 0));
  const pitch = link ? 0.0095 : 0.0095, n = Math.min(420, Math.round(total / pitch)); if (!teeth && !link) return;
  const g = link ? join([-1, 1].flatMap((q) => [[plate(wrap([[-0.0042, 0, 0.0036], [0.0042, 0, 0.0036]], 8), 0.0016, 0.0003), place(0, 0, q * 0.0042)]]).concat([[rod(0.0017, 0.012, 8, 0.0003), place(0.0042, 0, -0.006, Math.PI / 2)]])) : box(0.0042, 0.0026, w * 0.96, 0.0005);
  k.many(id, frame, mat, g, n, (i, m, st) => {
    let d = ((i / n * total + rate(st)) % total + total) % total, a = 0, b = o.length; while (b - a > 1) { const c = (a + b) >> 1; if (L[c] <= d) a = c; else b = c; }
    const p = o[a], q = o[(a + 1) % o.length], l = L[a + 1] - L[a] || 1, f = (d - L[a]) / l, ang = Math.atan2(q[1] - p[1], q[0] - p[0]);
    m.copy(across(x, p[1] + (q[1] - p[1]) * f, p[0] + (q[0] - p[0]) * f)).multiply(new T.Matrix4().makeRotationZ(ang)); if (!link) m.multiply(new T.Matrix4().makeTranslation(0, t + 0.0006, 0));
  });
}
function timing(k, s) {
  const { B } = s, e = 'e', r0 = Math.max(0.021, 0.27 * B), r1 = 2 * r0, kind = s.gears ? 'timinggear' : s.belt ? 'timingbelt' : 'timingchain', x0 = s.xF - 0.026, teeth = Math.round(r0 * TAU / 0.0095);
  const wheel = (r, n, w = 0.007) => join([[gear(r, n, w, { lighten: r > 0.03 ? 5 : 0, hole: r * 0.3, depth: 0.005 }), across(0, 0, 0)], [ring(r * 0.42, r * 0.2, 0.018, 24), shaft(-0.009, 0, 0)]]);
  const cw = (o, st) => { o.rotation.x = st.deg * RAD; }, hw = s.belt ? 0.02 : 0.008;
  const world = (h, [y, z]) => [y * Math.cos(h.a) - z * Math.sin(h.a), y * Math.sin(h.a) + z * Math.cos(h.a)];
  const sets = s.ohvCam ? [[s.blockCam]] : s.belt && s.heads.length > 1 ? [s.heads.flatMap((h) => h.cams.map((c) => world(h, c)))] : s.heads.map((h) => h.cams.map((c) => world(h, c)));
  sets.forEach((cams, j) => {
    const x = x0 - j * (hw + 0.006) - (s.gears ? 0 : 0.002), turn = (o, st, f) => { o.rotation.x = st.deg * RAD * f; };
    const close = cams.length > 1 ? Math.min(...cams.slice(1).map((c, i) => Math.hypot(c[0] - cams[i][0], c[1] - cams[i][1]))) : 1, rk = Math.min(1, close * 0.47 / r1), rcam = r1 * rk, rcr = r0 * rk;
    k.move('cranksprocket', e, 'forged', wheel(rcr, Math.max(12, Math.round(teeth * rk)), hw), (o, st) => { o.position.x = x; cw(o, st); });
    cams.forEach((c) => {
      const g = s.gears ? join([[gear(rcam, Math.round(teeth * rk) * 2, 0.012, { lighten: 6, depth: 0.0045 }), across(0, 0, 0)]]) : wheel(rcam, Math.round(teeth * rk) * 2, hw);
      k.move('camsprocket', e, s.belt ? 'alu' : 'forged', g, (o, st) => { o.position.set(x, c[0], c[1]); turn(o, st, 0.5); });
      if (s.vvt && !s.ohvCam) { k.move('phaser', e, 'dark', join([[lathe([[0, 0], [rcam * 0.82, 0], [rcam * 0.82, 0.02], [rcam * 0.76, 0.023], [0, 0.023]], 30), shaft(-0.029, 0, 0)], ...Array.from({ length: 5 }, (_, q) => [bolt(0.006, 0.003), new T.Matrix4().makeRotationX(q * TAU / 5).multiply(place(-0.03, rcam * 0.6, 0, 0, 0, Math.PI / 2))])]), (o, st) => { o.position.set(x, c[0], c[1]); turn(o, st, 0.5); o.rotation.x += (c[2] === 'e' ? -(st.ve || 0) : st.vi || 0) * RAD / 2; }); }
      if (s.vvt && !s.ohvCam) k.put('vvtsolenoid', e, 'plastic', join([[rod(0.011, 0.034, 18)], [box(0.018, 0.014, 0.016, 0.002), place(0.012, 0.022, 0)]]), place(x - 0.05, c[0], c[1], 0, 0, Math.PI / 2));
    });
    if (s.gears) {
      // a train of idlers from crank to cams
      for (const [ci, c] of cams.entries()) { if (ci && cams.length < 3) break; const d = Math.hypot(c[0], c[1]), span = d - rcr - rcam, m = Math.max(1, Math.round(span / (2 * r1 * 0.95))), ri = span / m / 2; for (let q = 0; q < m; q++) { const t = (rcr + ri * (2 * q + 1)) / d; k.move('timinggear', e, 'steel', join([[gear(ri, Math.max(14, Math.round(ri * TAU / 0.0095)), 0.012, { lighten: ri > 0.03 ? 5 : 0, depth: 0.0045 }), across(0, 0, 0)]]), (o, st) => { o.position.set(x, c[0] * t, c[1] * t); o.rotation.x = (q % 2 ? 1 : -1) * st.deg * RAD * rcr / ri; }); } }
      return;
    }
    const cz = cams.reduce((t, c) => t + c[1], 0) / cams.length, cy = cams.reduce((t, c) => t + c[0], 0) / cams.length, len = Math.hypot(cy, cz), ux = cy / len, uz = cz / len, sg = 1, tr = 0.019;
    const tn = [cy * 0.45 + uz * sg * (rcam * 0.95), cz * 0.45 - ux * sg * (rcam * 0.95)], ps = [[0, 0, rcr], ...cams.map((c) => [c[0], c[1], rcam])];
    if (s.belt) ps.push([tn[0], tn[1], tr + 0.004]);
    band(k, s, kind, e, s.belt ? 'rubber' : 'steel', ps.map(([a, b, r]) => [a, b, r + 0.002]), x, { w: hw, t: 0.003, teeth: 1, link: !s.belt, rate: (st) => st.deg * RAD * rcr });
    if (s.belt) { k.move('tensioner', e, 'steel', join([[lathe([[0.006, 0], [tr + 0.003, 0], [tr + 0.003, 0.024], [0.006, 0.024], [0.006, 0]], 28), shaft(-0.012, 0, 0)], [bolt(0.01, 0.01), place(-0.013, 0, 0, 0, 0, Math.PI / 2)]]), (o, st) => { o.position.set(x, tn[0], tn[1]); o.rotation.x = st.deg * RAD * rcr / tr; }); k.put('tensioner', e, 'dark', rod(0.011, 0.07, 18), along(v3(x + 0.004, tn[0] - 0.075, tn[1] - 0.02 * sg), v3(x + 0.004, tn[0], tn[1]))); }
    else if (!s.ohvCam) {
      const far = cams.map((c) => ({ c, w: c[1] * ux - c[0] * uz })).sort((a, b) => a.w - b.w), rail = (c, q) => { const nrm = [-uz * q, ux * q]; return [[rcr * 0.9, 0.16], [rcam * 0.78, 0.5], [rcam * 0.96, 0.84]].map(([o, t]) => [lerp(0, c[0], t) + nrm[0] * (o - 0.0075) , lerp(0, c[1], t) + nrm[1] * (o - 0.0075)]); };
      const strip = (pts) => tube(pts.map(([y, z]) => [x, y, z]), 0.0042, { round: 8, seg: 20 });
      k.put('guiderail', e, 'plastic', strip(rail(far[far.length - 1].c, 1))); k.put('guiderail', e, 'plastic', strip(rail(far[0].c, -1)));
      const m = rail(far[0].c, -1)[1]; k.put('tensioner', e, 'steel', rod(0.0095, 0.036, 18), along(v3(x, m[0] - (-uz * -1) * 0.006 - 0.0, m[1]), v3(x, m[0] + uz * 0.05, m[1] - ux * 0.05)));
    }
  });
  const nn = sets.length, px = x0 - (nn - 1) * (hw + 0.006); s.timeX = px - hw;
  for (const id of ['cranksprocket', 'camsprocket', 'phaser', 'vvtsolenoid', 'timingchain', 'timingbelt', 'timinggear', 'tensioner', 'guiderail']) k.apart(id, [-{ cranksprocket: 1.9, camsprocket: 1.9, phaser: 2.9, vvtsolenoid: 3.8, timingchain: 2.4, timingbelt: 2.4, timinggear: 1.9, tensioner: 1.5, guiderail: 1.5 }[id] * B, 0, 0]);
}
