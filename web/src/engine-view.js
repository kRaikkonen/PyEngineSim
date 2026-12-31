// The engine, drawn see-through from its own numbers: bore, stroke, rod, bank angles, firing order.
// A small painter's-algorithm renderer: everything is a tube between two circles.
const TAU = 2 * Math.PI, SEG = 14, clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const CIRCLE = Array.from({ length: SEG }, (_, i) => [Math.cos(i / SEG * TAU), Math.sin(i / SEG * TAU)]);
const mix = (a, b, t) => a.map((v, i) => Math.round(v + (b[i] - v) * t));
const rgb = (c, a = 1) => `rgba(${c[0]},${c[1]},${c[2]},${a})`;

function hull(p) {
  p.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (q) => {
    const h = [];
    for (const c of q) {
      while (h.length > 1) {
        const [a, b] = [h[h.length - 2], h[h.length - 1]];
        if ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0) break;
        h.pop();
      }
      h.push(c);
    }
    h.pop();
    return h;
  };
  return half(p).concat(half(p.reverse()));
}

export class EngineView {
  constructor(canvas) {
    this.el = canvas; this.g = canvas.getContext('2d');
    this.yaw = -0.62; this.pitch = 0.3; this.angle = 0; this.spin = 0; this.heat = 0.1; this.puffs = [];
    this.still = matchMedia('(prefers-reduced-motion: reduce)');
    let from = null;
    canvas.addEventListener('pointerdown', (e) => { from = [e.clientX, e.clientY, this.yaw, this.pitch]; canvas.setPointerCapture(e.pointerId); });
    canvas.addEventListener('pointermove', (e) => { if (from) { this.yaw = from[2] - (e.clientX - from[0]) * 0.006; this.pitch = clamp(from[3] + (e.clientY - from[1]) * 0.005, -0.2, 1.2); } });
    const up = () => { from = null; };
    canvas.addEventListener('pointerup', up); canvas.addEventListener('pointercancel', up);
  }

  set(cfg, dark) {
    this.c = cfg; this.dark = dark; this.puffs = [];
    const cy = cfg.cylinders, seen = {};
    this.rotary = cfg.is_rotary;
    if (this.rotary) {
      const n = cy.length / 2;
      this.parts = Array.from({ length: n }, (_, i) => ({ x: (i - (n - 1) / 2) * 0.17, phase: cy[2 * i].cycle_offset_deg }));
      this.size = 0.16 + 0.085 * n; this.lift = 0;
      return;
    }
    const angles = [...new Set(cy.map((c) => c.bank_angle_deg))].sort((a, b) => a - b);
    const bore = Math.max(...cy.map((c) => c.bore)), radial = cfg.is_radial, narrow = angles.length === 2 && angles[1] - angles[0] < 20;
    const rows = radial ? 2 : Math.max(...angles.map((a) => cy.filter((c) => c.bank_angle_deg === a).length));
    const pitch = bore * (cfg.is_w ? 1.0 : narrow ? 1.25 : 1.2) * (radial ? 1.3 : 1);
    this.parts = cy.map((c, i) => {
      const k = seen[c.bank_angle_deg] = (seen[c.bank_angle_deg] ?? -1) + 1, b = angles.indexOf(c.bank_angle_deg);
      const row = radial ? i % 2 : k, slip = radial ? 0 : narrow || cfg.is_w ? (b % 2) * 0.5 : angles.length === 2 ? b * 0.2 : 0;
      const a = c.bank_angle_deg * Math.PI / 180;
      return { ...c, x: (row + slip - (rows - 1) / 2) * pitch, a, up: [Math.sin(a), Math.cos(a)], crank: c.stroke / 2, glow: 0, old: 0,
        side: radial ? 1 : cfg.hot_v ? -Math.sign(c.bank_angle_deg || 1) : angles.length === 1 ? 1 : Math.sign(c.bank_angle_deg) || 1 };
    });
    const p = this.parts[0];
    this.deck = p.crank + p.rod_length + p.bore * 0.32;
    this.len = rows * pitch;
    const flat = angles.length === 2 && angles[1] - angles[0] > 150;
    this.lift = radial || flat ? 0 : 0.42 * this.deck;
    this.size = Math.max(this.len * 0.72, this.deck * (radial ? 1.4 : flat ? 1.12 : 0.92)) + bore;
    this.radial = radial;
  }

  p(x, y, z) {
    // x along the crank, y to the right, z up
    const { cy, sy, cp, sp } = this.cam;
    const X = x * cy + y * sy, D = -x * sy + y * cy, Z = z - this.lift;
    const depth = D * cp - Z * sp, h = Z * cp + D * sp, k = this.k / (1 + depth * 0.45 / this.size);
    return [this.ox + X * k, this.oy - h * k, depth, k];
  }
  ring(c, u, v, r) { return CIRCLE.map(([a, b]) => this.p(c[0] + r * (u[0] * a + v[0] * b), c[1] + r * (u[1] * a + v[1] * b), c[2] + r * (u[2] * a + v[2] * b))); }
  path(pts) { const g = this.g; g.beginPath(); pts.forEach((q, i) => (i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]))); g.closePath(); }
  /** a tube along `d` (unit) from `c`, length l, radius r */
  tube(c, d, l, r, fill, line, cap) {
    const g = this.g, u = Math.abs(d[0]) > 0.9 ? [0, 1, 0] : [1, 0, 0];
    const v = [d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0]];
    const a = this.ring(c, u, v, r), e = [c[0] + d[0] * l, c[1] + d[1] * l, c[2] + d[2] * l], b = this.ring(e, u, v, r);
    this.path(hull(a.concat(b).map((q) => [q[0], q[1]])));
    if (fill) { g.fillStyle = fill; g.fill(); }
    if (line) { g.strokeStyle = line; g.stroke(); }
    const near = this.p(...c)[2] < this.p(...e)[2] ? a : b;
    if (cap) { this.path(near); g.fillStyle = cap; g.fill(); if (line) g.stroke(); }
    return b;
  }

  draw(dt, s) {
    const el = this.el, r = Math.min(devicePixelRatio || 1, 2), w = el.clientWidth, h = el.clientHeight, g = this.g;
    if (!w || !h || !this.c) return;
    if (el.width !== Math.round(w * r) || el.height !== Math.round(h * r)) { el.width = Math.round(w * r); el.height = Math.round(h * r); }
    g.setTransform(r, 0, 0, r, 0, 0); g.clearRect(0, 0, w, h); g.lineJoin = 'round';
    this.cam = { cy: Math.cos(this.yaw), sy: Math.sin(this.yaw), cp: Math.cos(this.pitch), sp: Math.sin(this.pitch) };
    this.k = Math.min(h * 0.70 / this.size, w * 0.47 / this.size); this.ox = w * 0.47; this.oy = h * 0.47;
    // real speed up to 90 rpm, then ever more slowed down: nobody sees 100 turns a second
    const shown = this.still.matches ? 0 : s.rpm < 90 ? s.rpm : 90 * (s.rpm / 90) ** 0.28;
    this.slow = shown ? s.rpm / shown : 1;
    this.angle = (this.angle + shown * 6 * dt) % 1080;
    this.heat += (0.08 + 0.92 * s.load * Math.min(1, s.rpm / this.c.redline_rpm * 1.3) - this.heat) * Math.min(1, dt * 0.7);
    this.shaft = ((this.shaft || 0) + clamp(s.shaft / 60000, 0, 3) * 5 * dt) % TAU;
    const ink = this.dark ? [245, 245, 242] : [22, 22, 24], steel = this.dark ? [226, 229, 232] : [120, 125, 131];
    this.tone = { ink, steel, shade: mix(steel, [10, 12, 16], 0.45), line: rgb(ink, 0.55), thin: rgb(ink, 0.28) };
    g.lineWidth = 1.1;
    if (this.rotary) this.rotors(s); else this.pistons(s);
    if (s.turbo) this.turbo(s);
  }

  hot(t) { return mix(mix(this.tone.shade, [196, 62, 20], clamp(t * 1.6, 0, 1)), [255, 196, 110], clamp(t * 1.8 - 0.95, 0, 1)); }

  pistons(s) {
    const g = this.g, T = this.tone, jobs = [], add = (p, f) => jobs.push([this.p(...p)[2], f]);
    const L = this.len, sides = {};
    // crankshaft
    for (let x = -L / 2; x < L / 2; x += L / 8) add([x, 0, 0], () => this.tube([x, 0, 0], [1, 0, 0], L / 8, 0.024, rgb(T.shade), T.thin, rgb(T.steel)));
    for (const c of this.parts) {
      const th = (this.angle - c.cycle_offset_deg) * Math.PI / 180, cyc = ((this.angle - c.cycle_offset_deg) % 720 + 720) % 720;
      const dir = (l, off = 0) => [c.x, c.up[0] * l + c.up[1] * off, c.up[1] * l - c.up[0] * off];
      const pin = [c.crank * Math.cos(th), c.crank * Math.sin(th)], pinAt = dir(pin[0], pin[1]);
      const wrist = pin[0] + Math.sqrt(Math.max(1e-9, c.rod_length ** 2 - pin[1] ** 2)), crown = wrist + c.bore * 0.3;
      const axis = [0, c.up[0], c.up[1]], w = 0.10 * c.bore;
      const lit = cyc < 130 && s.fire ? Math.exp(-cyc / 45) * (0.25 + 0.75 * s.load) : 0;
      // web and pin
      add(dir(0), () => { for (const e of [-1, 1]) this.tube([c.x + e * 0.19 * c.bore - w / 2, pinAt[1] * 0.42, pinAt[2] * 0.42], [1, 0, 0], w, c.crank * 0.95, rgb(T.shade, 0.95), T.thin, rgb(mix(T.steel, T.shade, 0.35)));
        this.tube([c.x - 0.18 * c.bore, pinAt[1], pinAt[2]], [1, 0, 0], 0.36 * c.bore, 0.02, rgb(T.steel), T.thin); });
      add(dir(0.55 * this.deck), () => {
        // rod
        const e = dir(wrist), d = [e[0] - pinAt[0], e[1] - pinAt[1], e[2] - pinAt[2]], l = Math.hypot(...d);
        this.tube(pinAt, d.map((v) => v / l), l, 0.085 * c.bore, rgb(mix(T.steel, T.shade, 0.3)), T.line);
        // far wall, piston, fire, near wall
        const bot = this.deck - c.stroke - 0.62 * c.bore, tall = this.deck - bot;
        this.tube(dir(bot), axis, tall, c.bore / 2 * 1.04, rgb(T.ink, 0.07), T.thin);
        this.tube(dir(crown - 0.55 * c.bore), axis, 0.55 * c.bore, c.bore / 2 * 0.98, rgb(mix(T.steel, T.shade, 0.12)), T.line, rgb(T.steel));
        g.lineWidth = 1.6;
        for (const y of [0.09, 0.19]) { const q = this.ring(dir(crown - y * c.bore), [1, 0, 0], [0, c.up[1], -c.up[0]], c.bore / 2 * 0.98); this.path(q); g.strokeStyle = rgb(T.shade, 0.75); g.stroke(); }
        g.lineWidth = 1.1;
        if (lit > 0.02) this.tube(dir(crown), axis, Math.max(this.deck - crown, 0.004), c.bore / 2 * 0.96, rgb(mix([255, 120, 30], [255, 244, 214], lit), 0.25 + 0.7 * lit), null, rgb([255, 236, 190], 0.5 * lit));
        this.tube(dir(this.deck), axis, 0.16 * c.bore, c.bore / 2 * 1.12, rgb(T.ink, 0.12), T.line);
      });
      // the exhaust runner, lit by the gas that has just gone through
      const puff = cyc > 140 && cyc < 420 ? Math.exp(-(cyc - 140) / 90) * (s.fire ? 0.35 + 0.65 * s.load : 0) : 0;
      const side = c.side, port = dir(this.deck + 0.02, side * c.bore * 0.55), key = this.radial ? 0 : side;
      const col = this.radial ? [L * 0.9, port[1] * 1.12, port[2] * 1.12] : [L / 2 + 0.05, port[1] + side * 0.5 * c.bore, port[2] - (this.c.hot_v ? -0.05 : 0.14)];
      if (!this.radial) (sides[key] ??= { col, puff: 0 }).puff += puff * 0.6;
      add([c.x, port[1] + side * 0.1, port[2]], () => {
        const a = this.p(...port), b = this.p(c.x, col[1], port[2]), d = this.p(c.x + 0.25 * (col[0] - c.x), col[1], col[2]), e = this.p(...col);
        g.beginPath(); g.moveTo(a[0], a[1]); g.bezierCurveTo(b[0], b[1], d[0], d[1], e[0], e[1]);
        g.lineCap = 'round';
        const wide = c.bore * 0.36 * a[3];
        g.strokeStyle = T.line; g.lineWidth = wide + 2; g.stroke();
        g.strokeStyle = rgb(this.hot(this.heat * 0.75 + puff * 0.5)); g.lineWidth = wide; g.stroke(); g.lineWidth = 1.1;
      });
    }
    this.outlets = [];
    for (const { col, puff } of Object.values(sides)) {
      const far = [col[0] + 6 * this.size, col[1], col[2] - 0.25];
      this.outlets.push(col);
      add([col[0] + 0.1, col[1], col[2]], () => {
        const a = this.p(...col), b = this.p(col[0] + 0.35 * this.size, col[1], col[2] - 0.02), e = this.p(...far), wide = this.c.exhaust_radius_m * 2.1 * a[3];
        const paint = g.createLinearGradient(a[0], a[1], e[0], e[1]);
        paint.addColorStop(0, rgb(this.hot(this.heat * 0.7 + puff * 0.35))); paint.addColorStop(0.35, rgb(this.hot(this.heat * 0.25)));  paint.addColorStop(1, rgb(T.shade));
        g.beginPath(); g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]); g.lineTo(e[0], e[1]);
        g.strokeStyle = T.line; g.lineWidth = wide + 2; g.stroke(); g.strokeStyle = paint; g.lineWidth = wide; g.stroke(); g.lineWidth = 1.1;
      });
    }
    jobs.sort((a, b) => b[0] - a[0]);
    for (const j of jobs) j[1]();
  }

  rotors(s) {
    const g = this.g, T = this.tone, R = 0.105, e = 0.015, face = (f, x) => { const q = []; for (let i = 0; i < 48; i++) { const [y, z] = f(i / 48 * TAU); q.push(this.p(x, y, z)); } return q; };
    const jobs = this.parts.map((o) => [this.p(o.x, 0, 0)[2], o]).sort((a, b) => b[0] - a[0]);
    for (const [, o] of jobs) {
      const th = (this.angle * 1 - o.phase) * Math.PI / 180, rot = th / 3, cx = e * Math.cos(th), cz = e * Math.sin(th);
      const house = (t) => [e * Math.cos(3 * t) + R * Math.cos(t), e * Math.sin(3 * t) + R * Math.sin(t)].reverse().map((v) => v * 1.05);
      const rotor = (t) => { const k = R * (1 - 0.13 * (0.5 - 0.5 * Math.cos(3 * t)) * 1.6); return [cz + k * Math.sin(t + rot), cx + k * Math.cos(t + rot)]; };
      const near = this.p(o.x - 0.04, 0, 0)[2] < this.p(o.x + 0.04, 0, 0)[2] ? -1 : 1;
      const body = (f, half, fill, cap) => { const a = face(f, o.x - half), b = face(f, o.x + half); this.path(hull(a.concat(b).map((q) => [q[0], q[1]]))); g.fillStyle = fill; g.fill(); g.strokeStyle = T.thin; g.stroke(); this.path(near < 0 ? a : b); if (cap) { g.fillStyle = cap; g.fill(); } g.strokeStyle = T.line; g.stroke(); };
      body(house, 0.042, rgb(T.ink, 0.08));
      const cyc = (((this.angle - o.phase) % 360) + 360) % 360, lit = s.fire ? Math.exp(-cyc / 60) * (0.3 + 0.7 * s.load) : 0;
      if (lit > 0.02) { const c = this.p(o.x + near * 0.04, R * 0.85, 0), rr = 0.085 * c[3], f = g.createRadialGradient(c[0], c[1], 0, c[0], c[1], rr); f.addColorStop(0, rgb([255, 240, 200], lit)); f.addColorStop(1, rgb([255, 110, 30], 0)); g.fillStyle = f; g.beginPath(); g.arc(c[0], c[1], rr, 0, TAU); g.fill(); }
      body(rotor, 0.034, rgb(T.shade), rgb(T.steel));
      this.tube([o.x - 0.05, cz * 0.9, cx * 0.9], [1, 0, 0], 0.1, 0.034, rgb(T.shade), T.line, rgb(mix(T.steel, T.shade, 0.4)));
    }
    const n = this.parts.length; this.outlets = [[this.parts[n - 1].x + 0.07, 0.16, -0.05]];
  }

  turbo(s) {
    const g = this.g, T = this.tone, n = Math.min(s.turbos, Math.max(1, (this.outlets || []).length)), at = (this.outlets?.length ? this.outlets : [[this.size * 0.6, 0.1, this.deck || 0]]).slice(0, n);
    for (const o of at) {
      const c = this.p(o[0] + 0.07, o[1] + Math.sign(o[1] || 1) * 0.02, o[2] + 0.05), R = clamp(0.055 * c[3], 16, 46);
      const snail = (x, y, r, fill) => {
        g.beginPath(); for (let i = 0; i <= 40; i++) { const t = i / 40 * TAU * 0.97, q = r * (1.02 + 0.055 * t); g.lineTo(x + q * Math.cos(t), y + q * Math.sin(t)); }
        g.lineTo(x + r * 1.75, y - r * 0.35); g.closePath(); g.fillStyle = fill; g.fill(); g.strokeStyle = T.line; g.stroke();
      };
      snail(c[0] + R * 0.5, c[1] - R * 0.25, R * 0.92, rgb(this.hot(this.heat * 0.95)));
      snail(c[0], c[1], R, rgb(mix(T.steel, T.shade, 0.15)));
      g.beginPath(); g.arc(c[0], c[1], R * 0.82, 0, TAU); g.fillStyle = rgb([18, 20, 24]); g.fill();
      g.lineWidth = Math.max(1.5, R * 0.09); g.strokeStyle = rgb([232, 235, 238], 1 - 0.5 * clamp(s.shaft / 120000, 0, 1));
      for (let i = 0; i < 7; i++) { const t = this.shaft + i / 7 * TAU; g.beginPath(); g.moveTo(c[0] + 0.2 * R * Math.cos(t), c[1] + 0.2 * R * Math.sin(t)); g.quadraticCurveTo(c[0] + 0.6 * R * Math.cos(t + 0.15), c[1] + 0.6 * R * Math.sin(t + 0.15), c[0] + 0.76 * R * Math.cos(t + 0.5), c[1] + 0.76 * R * Math.sin(t + 0.5)); g.stroke(); }
      if (s.shaft > 30000) { g.beginPath(); g.arc(c[0], c[1], R * 0.76, 0, TAU); g.fillStyle = rgb([232, 235, 238], 0.35 * clamp(s.shaft / 120000, 0, 1)); g.fill(); }
      g.beginPath(); g.arc(c[0], c[1], R * 0.17, 0, TAU); g.fillStyle = rgb(T.steel); g.fill(); g.lineWidth = 1.1;
    }
  }
}
