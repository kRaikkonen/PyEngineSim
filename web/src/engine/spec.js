// Every size of the drawn engine, from the car's own numbers.  Bore, stroke, rod, bank angle and firing order are
// the car's; what a cfg does not say (journals, head height, valve sizes ...) follows the usual proportions to the bore.
import { RAD, clamp } from './kit.js';
const has = (s) => { const t = new Set(s.split(' ')); return (k) => t.has(k); };
// general knowledge about these engines, used for what is drawn and nothing else
const BELT = has('2jzst 0 r34 22b gdb gv vt15r ae86 ek9 nsx evo7 f355 f40 deltas4 escrs p205 s1 xj220 a3 rs200'), GEARS = has('7 f2007 r25 sf25 mp44 917 merlin w154 f50gt clkgtr 787b');
const AIRCOOLED = has('1 930 993gt2 crs27 singer 917 wildcat'), SOHC = has('1 930 993gt2 crs27 singer 250cal merlin ek9x'), DISTRIB = has('ae86 ek9 p205 s1 f40'), DRY = has('7 f2007 r25 sf25 mp44 917 lfax 5 gt3 991rs gt2rs 996gt1 997rs4 crs27 f50gt clkgtr r390 787b c7 z28 918 p1 senna valk lafe fxxk mf1 250cal merlin w154 aven hura');
const FINGER = has('b48 330i e92m3 e60m5 7 f2007 r25 sf25 458 4 488 pista rs3 rs5 2 a45 gt3 991rs bmwv8 c63bs e63 amggt giulia a3 e36m3x');

export function spec(key, c) {
  // a flat four: pistons that reach the top together face each other (the voice reads the numbering the same way)
  let cy = c.cylinders; if (cy.length === 4 && !c.is_rotary && cy.every((k) => Math.abs(Math.abs(k.bank_angle_deg) - 90) < 1) && Math.abs((cy[0].cycle_offset_deg - cy[1].cycle_offset_deg) % 360) < 1 && cy[0].bank_angle_deg === cy[1].bank_angle_deg) cy = [cy[0], { ...cy[1], bank_angle_deg: cy[2].bank_angle_deg }, { ...cy[2], bank_angle_deg: cy[1].bank_angle_deg }, cy[3]];
  const n = cy.length, q = cy[0], B = q.bore, S = q.stroke, R = q.rod_length;
  const kind = c.is_rotary ? 'rotary' : c.is_radial ? 'radial' : 'piston';
  const deg = [...new Set(cy.map((k) => k.bank_angle_deg))].sort((a, b) => a - b);
  const s = { key, c, kind, n, B, S, R, r: S / 2, deg, diesel: c.injection === 'diesel', turbo: c.induction === 'turbo', blower: c.induction === 'roots' || c.induction === 'centrifugal' ? c.induction : '' };
  s.pro = c.gearbox_type === 'aircraft' ? 'air' : c.vehicle_mass > 5000 ? 'truck' : c.open_cockpit ? 'formula' : 'car';
  s.air = AIRCOOLED(key); s.belt = BELT(key); s.gears = GEARS(key); s.dry = DRY(key);
  s.train = c.valvetrain === 'ohv' ? 'ohv' : c.valvetrain === 'sohc' || SOHC(key) ? 'sohc' : 'dohc';
  s.finger = s.train === 'dohc' && FINGER(key);
  s.old = ['carb', 'mech'].includes(c.injection) && !/^(7|f2007|r25|cgt|clkgtr|zonda|zondar)$/.test(key); s.distributor = !s.diesel && (s.old || DISTRIB(key)); s.carb = c.injection === 'carb'; s.direct = ['direct', 'dual', 'diesel'].includes(c.injection);
  s.itb = !!c.individual_throttle; s.auto = c.gearbox_type === 'at'; s.vvt = !!c.variable_valve && c.variable_valve !== 'VTEC'; s.valves = c.valves_per_cyl; s.cat = !!c.has_cat && !c.real_no_cat; s.gpf = !!c.has_gpf; s.racing = !c.has_cat;
  if (kind === 'rotary') { s.rotors = n / 2; return s; }
  // heads: rows less than 20 degrees apart sit under one head (VR, W)
  s.rows = deg.map((d) => ({ deg: d, cyl: cy.map((k, i) => i).filter((i) => cy[i].bank_angle_deg === d) }));
  if (kind === 'radial') { s.deck = S / 2 + R + 0.36 * B; return s; }
  s.heads = []; for (const r of s.rows) { const h = s.heads[s.heads.length - 1]; if (h && r.deg - h.rows[h.rows.length - 1].deg < 20) h.rows.push(r); else s.heads.push({ rows: [r] }); }
  s.heads.forEach((h, i) => { h.deg = h.rows.reduce((t, r) => t + r.deg, 0) / h.rows.length; h.a = h.deg * RAD; h.key = 'b' + i; h.vr = h.rows.length > 1; });
  s.vee = s.heads.length > 1 ? s.heads[1].deg - s.heads[0].deg : 0; s.flat = s.vee > 150; s.vr = s.heads[0].vr;
  const per = Math.max(...s.rows.map((r) => r.cyl.length)), pair = s.heads.length > 1;
  s.rodW = (pair ? 0.215 : 0.27) * B; s.pitch = B * (s.vr ? 1.66 : s.air ? 1.3 : pair ? 1.19 : 1.14); s.per = per;
  s.x = new Array(n); s.a = cy.map((k) => k.bank_angle_deg * RAD); s.off = cy.map((k) => k.cycle_offset_deg); s.head = new Array(n);
  s.heads.forEach((h, hi) => h.rows.forEach((r, ri) => r.cyl.forEach((i, k) => {
    s.x[i] = (k - (per - 1) / 2) * s.pitch + (h.vr ? (ri - 0.5) * s.pitch / 2 : 0) + (pair ? (hi - 0.5) * (s.rodW + 0.001) : 0); s.head[i] = hi;
  })));
  s.heads.forEach((h) => { h.cyl = h.rows.flatMap((r) => r.cyl).sort((a, b) => s.x[a] - s.x[b]); h.x0 = Math.min(...h.cyl.map((i) => s.x[i])); h.x1 = Math.max(...h.cyl.map((i) => s.x[i])); });
  s.xF = Math.min(...s.x) - 0.68 * B; s.xR = Math.max(...s.x) + 0.72 * B; s.len = s.xR - s.xF;
  s.main = 0.30 * B; s.pin = 0.255 * B; s.big = 0.385 * B; s.small = 0.2 * B; s.ch = 0.36 * B; s.skirt = 0.26 * B;
  s.deck = S / 2 + R + s.ch + 0.001; s.linerLow = R - S / 2 - 0.18 * B; s.rc = S / 2 + s.big + 0.008;
  s.cw = Math.min(S / 2 + 0.36 * B, R - S / 2 - s.skirt - 0.001, s.rc - 0.006); s.panY = -s.rc * 0.62;
  // heads and valves (in a bank's frame: y along the bore, z across; exhaust side = side)
  s.heads.forEach((h) => { h.side = s.heads.length === 1 ? 1 : Math.sign(h.deg) || 1; if (c.hot_v) h.side *= -1; h.w = B * (h.vr ? 1.05 : 0.8) ; });
  const V = s.valves, t = 11 * RAD; s.valveL = 1.12 * B; s.liftV = clamp(0.115 * B, 0.007, 0.0135);
  const v4 = [['i', -0.205, -0.225, 0.183, -t], ['i', 0.205, -0.225, 0.183, -t], ['e', -0.195, 0.245, 0.155, t], ['e', 0.195, 0.245, 0.155, t]];
  const v5 = [['i', -0.29, -0.17, 0.135, -t], ['i', 0, -0.3, 0.135, -t], ['i', 0.29, -0.17, 0.135, -t], ['e', -0.185, 0.245, 0.15, t], ['e', 0.185, 0.245, 0.15, t]];
  const v2 = s.train === 'ohv' ? [['i', -0.235, 0.03, 0.235, 0], ['e', 0.25, 0.03, 0.19, 0]] : [['i', 0, -0.215, 0.24, -1.9 * t], ['e', 0, 0.245, 0.2, 1.9 * t]];
  s.valveSet = (V === 2 ? v2 : V === 5 ? v5 : v4).map(([k, x, z, r, tilt]) => ({ k, x: x * B, z: z * B, r: r * B, tilt }));
  if (s.train === 'ohv' && V > 2) s.valveSet.forEach((q) => { q.tilt = 0; });
  s.seat = s.deck + 0.05 * B; s.camR = 0.175 * B;
  s.camU = s.train === 'sohc' ? s.deck + 1.32 * B : s.seat + (s.valveL + 0.055 * B + s.camR) * Math.cos(t); s.camZ = s.train === 'sohc' ? [0, 0] : [0.235 * B + (s.valveL + 0.055 * B + s.camR) * Math.sin(t), 0.235 * B + (s.valveL + 0.055 * B + s.camR) * Math.sin(t)];
  if (s.train === 'ohv') s.camU = s.deck + 1.3 * B;
  s.headTop = s.train === 'ohv' ? s.deck + 0.82 * B : s.camU - 0.02 * B; s.coverTop = (s.train === 'ohv' ? s.deck + 1.72 * B : s.camU + s.camR + s.liftV + 0.13 * B);
  s.top = Math.max(...s.heads.map((h) => s.coverTop * Math.cos(h.a) + h.w * Math.abs(Math.sin(h.a)))); s.wide = Math.max(...s.heads.map((h) => s.coverTop * Math.abs(Math.sin(h.a)) + h.w * Math.cos(h.a)));
  // ports in a bank's frame: height on the head's side face
  s.portIn = s.deck + 0.52 * B; s.portEx = s.deck + 0.34 * B;
  s.turbos = !s.turbo ? 0 : c.turbo_layout === 'quad' ? 4 : c.turbo_layout === 'twin' || ['twin', 'sequential'].includes(c.induction_subtype) ? 2 : s.heads.length < 2 || c.mgu_h || n === 4 || key === '930' ? 1 : 2;
  s.transverse = s.pro === 'car' && c.engine_layout === 'front' && s.heads.length === 1 && n <= 5;
  return s;
}
/** sizes of a cylinder at crank angle th (degrees) */
export function slide(s, i, deg) {
  const f = deg - s.off[i], t = f * RAD, u = s.r * Math.cos(t), w = s.r * Math.sin(t);
  return { u, w, pin: u + Math.sqrt(s.R * s.R - w * w), lean: Math.asin(w / s.R), cyc: ((f % 720) + 720) % 720 };
}
const HALF = { i: 124, e: 122 }, MID = { i: 468, e: 252 };
export function lift(kind, cyc) { let d = Math.abs(cyc - MID[kind]); if (d > 360) d = 720 - d; return d >= HALF[kind] ? 0 : Math.cos(d / HALF[kind] * Math.PI / 2) ** 2; }
export const camTurn = (kind, cyc) => (cyc - MID[kind]) / 2 * RAD;
/** distance of a cam's skin from its axis at angle t from the nose */
export const camSkin = (s, kind, t) => { const d = Math.abs(((t + Math.PI) % (2 * Math.PI) + 2 * Math.PI) % (2 * Math.PI) - Math.PI) / RAD * 2; return s.camR + (d >= HALF[kind] ? 0 : s.liftV * Math.cos(d / HALF[kind] * Math.PI / 2) ** 2); };
