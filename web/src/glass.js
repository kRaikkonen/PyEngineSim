// What is written on the glass: letters in single pen strokes like on a vector screen, numerals in segments, the rev band.
export const INK = { glow: '#62f0d0', text: '#d6ece6', soft: '#8fb0a8', off: '#1b2c28', amber: '#ffb02e', offAmber: '#3a2c10', red: '#ff5038', offRed: '#421811', glass: '#0a1110' };
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const clampW = (w) => Math.max(0, Math.round(w));
// The size of every canvas is kept and only renewed when it changes: nothing here asks the page for its layout while driving.
const sizes = new WeakMap(); let turn = 0; addEventListener('resize', () => { turn++; });
const eye = new ResizeObserver((list) => { for (const e of list) { const q = sizes.get(e.target); if (q && (q.w !== clampW(e.contentRect.width) || q.h !== clampW(e.contentRect.height))) { q.w = clampW(e.contentRect.width); q.h = clampW(e.contentRect.height); q.n++; } } });
export function size(c) { let q = sizes.get(c); if (!q) { sizes.set(c, (q = { w: clampW(c.clientWidth), h: clampW(c.clientHeight), n: 1, turn })); eye.observe(c); } if (q.turn !== turn) { q.turn = turn; q.n++; } return q; }
/** a canvas ready to draw on in CSS pixels; its picture is gone when the size is new */
export function sheet(c, most = 3) {
  const { w, h } = size(c), r = Math.min(devicePixelRatio || 1, most), W = Math.round(w * r), H = Math.round(h * r); if (c.width !== W || c.height !== H) { c.width = W; c.height = H; }
  const g = c.getContext('2d'); g.setTransform(r, 0, 0, r, 0, 0); return { g, w, h, r };
}

// ---------------------------------------------------------------- letters
// pairs of x and y on a field 4 wide and 6 high, a space lifts the pen
const PEN = { A: '060110304146 0343', B: '00063645443303 3342413000', C: '4130100105163645', D: '00063645413000', E: '40000646 0333', F: '400006 0333', G: '41301001051636454323', H: '0006 4046 0343', I: '0006', J: '4045361605', K: '0006 400346', L: '000646', M: '0600234046', N: '06004640', O: '100105163645413010', P: '06003041423303', Q: '100105163645413010 2446', R: '06003041423303 2346', S: '413010010213334445361605', T: '0040 2026', U: '000516364540', V: '002640', W: '0006234640', X: '0046 4006', Y: '002340 2326', Z: '00400646',
  0: '100105163645413010', 1: '011016', 2: '01103041420646', 3: '01103041423313 334445361605', 4: '36300444', 5: '400003334445361605', 6: '4130100105163645443303', 7: '00404116', 8: '100102133342413010 13040516364544 4433', 9: '0516364541301001021343', '-': '0323', '.': '0606', '/': '0630', '&': '4612112031320405162644', '(': '10010516', ')': '00111506', ':': '0202 0505', '+': '0343 2125', "'": '0001', '%': '0630 0011 2536' };
const GAP = 1.7, drawn = new Map();
/** a word as path data, capitals 6 high, and how wide it is */
export function strokes(text) {
  let q = drawn.get(text); if (q) return q; let d = '', x = 0;
  for (const ch of text.normalize('NFD').toUpperCase()) {
    if (ch === ' ') { x += 2.6; continue; } const p = PEN[ch]; if (!p) continue; let wide = 0;
    for (const s of p.split(' ')) for (let i = 0; i < s.length; i += 2) { d += (i ? 'L' : 'M') + (x + +s[i]).toFixed(1) + ' ' + s[i + 1]; wide = Math.max(wide, +s[i]); } x += wide + GAP;
  }
  q = { d, w: Math.max(0, x - GAP) }; if (drawn.size > 400) drawn.clear(); drawn.set(text, q); return q;
}
/** lines of text as one picture that shrinks when there is no room */
export function sign(el, lines, tall) {
  const q = lines.map(strokes), W = Math.max(...q.map((a) => a.w)) + 1.2, H = lines.length * 9 - 3 + 1.2;
  el.innerHTML = `<svg viewBox="-.6 -.6 ${W.toFixed(1)} ${H.toFixed(1)}" preserveAspectRatio="xMinYMid meet" style="height:${tall}px;width:${(W / H * tall).toFixed(1)}px">${q.map((a, i) => `<path pathLength="1" d="${a.d}"${i ? ` transform="translate(0 ${9 * i})"` : ''}/>`).join('')}</svg>`;
}
/** where a name breaks best into two lines */
export function halves(text) { const a = text.split(' '); let best = [text], len = 1e9; for (let i = 1; i < a.length; i++) { const q = [a.slice(0, i).join(' '), a.slice(i).join(' ')], n = Math.max(...q.map((t) => strokes(t).w)); if (n < len) { len = n; best = q; } } return best; }
const paths = new Map();
export function pen(g, text, x, y, cap, colour, align = 'left', thick = 1.4) {
  const s = strokes(text), k = cap / 6, w = s.w * k; let p = paths.get(text); if (!p) { if (paths.size > 400) paths.clear(); paths.set(text, (p = new Path2D(s.d))); }
  g.save(); g.translate(align === 'center' ? x - w / 2 : align === 'right' ? x - w : x, y); g.scale(k, k); g.lineWidth = thick / k; g.lineCap = g.lineJoin = 'round'; g.strokeStyle = colour; g.stroke(p); g.restore(); return w;
}

// ---------------------------------------------------------------- numerals
const SEG = { 0: 'abcdef', 1: 'bc', 2: 'abged', 3: 'abgcd', 4: 'fgbc', 5: 'afgcd', 6: 'afgedc', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg', '-': 'g', P: 'abefg', N: 'bcefx', R: 'efg' }, LEAN = 0.1, cut = new Map();
function segments(w, h, t) {
  const key = `${w}|${h}|${t}`; let q = cut.get(key); if (q) return q; const e = t / 2, s = Math.max(0.5, t * 0.16), m = h / 2; q = {};
  const bar = (k, pts) => { const p = new Path2D(); pts.forEach(([x, y], i) => { const X = x + (h - y) * LEAN; i ? p.lineTo(X, y) : p.moveTo(X, y); }); p.closePath(); q[k] = p; };
  const flat = (k, y) => bar(k, [[e + s, y], [t + s, y - e], [w - t - s, y - e], [w - e - s, y], [w - t - s, y + e], [t + s, y + e]]), up = (k, x, a, b) => bar(k, [[x, a + s], [x + e, a + e + s], [x + e, b - e - s], [x, b - s], [x - e, b - e - s], [x - e, a + e + s]]);
  flat('a', e); flat('g', m); flat('d', h - e); up('f', e, e, m); up('e', e, m, h - e); up('b', w - e, e, m); up('c', w - e, m, h - e);
  bar('x', [[t + s * 2, t], [t * 1.9 + s, t], [w - t - s * 2, h - t], [w - t * 1.9 - s, h - t]]); cut.set(key, q); return q;
}
/** a number in segments; the dark ones show as on the real glass, and where they do not a 1 takes less room */
const slim = (ch, w, off) => (ch === '1' && !off ? w * 0.5 : 0);
export function digits(g, text, x, y, w, h, on, off, t = h * 0.13) {
  w = Math.round(w * 2) / 2; h = Math.round(h * 2) / 2; const q = segments(w, h, t), step = w + t * 1.15;
  for (const ch of text) {
    if (ch === '.') { g.fillStyle = on; g.fillRect(x - t * 0.9, y + h - t, t, t); x += t * 0.5; continue; }
    x -= slim(ch, w, off); g.save(); g.translate(x, y); const lit = SEG[ch] || ''; for (const k of 'abcdefg') if (!lit.includes(k) && off) { g.fillStyle = off; g.fill(q[k]); } g.fillStyle = on; for (const k of lit) g.fill(q[k]); g.restore(); x += step;
  }
  return x - t * 1.15;
}
export const wide = (n, w, h) => n * w + (n - 1) * h * 0.13 * 1.15 + h * LEAN;
export const length = (t, w, h) => { const n = t.replace('.', ''); return wide(n.length, w, h) + (t.includes('.') ? h * 0.065 : 0) - w * 0.5 * (n.split('1').length - 1); };

// ---------------------------------------------------------------- gear, speed, revs
/** three numbers on one glass; only the one that changed is drawn again, the quick ones ten times a second */
export class Readout {
  constructor(c) { this.c = c; this.n = 0; this.last = 0; this.was = []; }
  plan() {
    const { g, w, h } = sheet(this.c), p = Math.max(8, h * 0.13), H = h - 2 * p, gw = H * 0.56, x = p + gw + H * LEAN + Math.max(7, w * 0.05), unit = Math.max(5.5, h * 0.07), u = strokes('KM/H').w * unit / 6, room = w - x - u - p * 0.75 - 5; this.g = g; this.was = []; g.clearRect(0, 0, w, h);
    const fit = (n, most) => Math.min(most, room / (wide(n, 0.58, 1))), h1 = fit(3, H * 0.52), w1 = h1 * 0.58, h2 = fit(5, H * 0.34), w2 = h2 * 0.58, y2 = h - p - h2, side = x + Math.max(wide(3, w1, h1), wide(5, w2, h2)) + 5;
    this.box = [[1, p, p, gw, H], [3, x, p, w1, h1], [5, x, y2, w2, h2]]; pen(g, 'KM/H', side, p + h1 - unit, unit, INK.soft, 'left', 1.2); pen(g, 'RPM', side, y2 + h2 - unit, unit, INK.soft, 'left', 1.2);
  }
  /** the gear, and a D beside it while the box changes by itself */
  lever(gear, drive) {
    const [n, x, y, w, h] = this.box[0], t = (drive ? 'D' : '') + gear; if (this.was[0] === t) return; this.was[0] = t; this.g.clearRect(0, y - 2, x + wide(n, w, h) + 1, h + 3);
    digits(this.g, String(gear), x, y, w, h, INK.glow, INK.off); pen(this.g, 'D', x * 0.42, y + 0.8, Math.max(9, h * 0.17), drive ? INK.glow : INK.off, 'left', Math.max(1.7, h * 0.027));
  }
  put(i, v) { const [n, x, y, w, h] = this.box[i], t = String(v).padStart(n); if (this.was[i] === t) return; this.was[i] = t; this.g.clearRect(x - 1, y - 1, wide(n, w, h) + 2, h + 2); digits(this.g, t, x, y, w, h, INK.glow, INK.off); }
  /** true when something new is on the glass */
  draw(gear, drive, kmh, rpm, now) {
    const s = size(this.c); if (!s.w) return; if (s.n !== this.n) { this.n = s.n; this.last = 0; this.plan(); } this.lever(gear, drive); if (now - this.last < 95) return; this.last = now; this.put(1, kmh); this.put(2, rpm);
  }
}

// ---------------------------------------------------------------- the rev band
/** bars as high as the power this engine makes there, as in the digital dashboards of 1984 */
export class Band {
  constructor(c) { this.c = c; this.dark = document.createElement('canvas'); this.lit = document.createElement('canvas'); this.n = 0; this.top = 0; this.held = 0; this.hot = 0; this.was = ''; }
  plan(car) {
    const { g, w, h, r } = sheet(this.c), top = car.top, end = Math.ceil(top * 1.06 / 500) * 500, n = Math.floor(w / (w < 700 ? 6 : w < 1300 ? 8 : 10)), H = h - 17, lean = 0.2, run = (w - H * lean) / n, v = Array.from({ length: n }, (_, i) => (i + 0.5) / n * end), p = v.map((x) => Math.max(0, car.torqueAt(x)) * x), most = Math.max(...p, 1);
    Object.assign(this, { g, car, w, h, H, lean, end, bars: n, run, red: v.findIndex((x) => x >= top) * run });
    const shape = v.map((x, i) => { const a = i * run, b = a + run - 2, y = H * (1 - (0.2 + 0.8 * (p[i] / most) ** 0.8)), s = (H - y) * lean, q = new Path2D(); q.moveTo(a, H); q.lineTo(a + s, y); q.lineTo(b + s, y); q.lineTo(b, H); q.closePath(); return [q, x >= top ? 2 : x >= 0.9 * top ? 1 : 0]; });
    for (const [c, col] of [[this.dark, [INK.off, INK.offAmber, INK.offRed]], [this.lit, [INK.glow, INK.amber, INK.red]]]) { c.width = Math.round(w * r); c.height = Math.round(h * r); const q = c.getContext('2d'); q.setTransform(r, 0, 0, r, 0, 0); for (const [b, k] of shape) { q.fillStyle = col[k]; q.fill(b); } }
    const q = this.dark.getContext('2d'), step = end > 12000 ? (w < 600 ? 3000 : 2000) : end < 3500 ? 500 : 1000; for (let x = step; x < end; x += step) pen(q, String(x / 1000), clamp(x / end * (w - H * lean), 8, w - 8), H + 7, 8, x >= top ? INK.red : INK.soft, 'center', 1.5);
  }
  /** the lit picture shows between two slanted cuts */
  show(a, b) { const { g, H, lean } = this; g.save(); g.beginPath(); g.moveTo(a - 1, H + 1); g.lineTo(a - 1 + (H + 1) * lean, 0); g.lineTo(b - 1 + (H + 1) * lean, 0); g.lineTo(b - 1, H + 1); g.closePath(); g.clip(); g.drawImage(this.lit, 0, 0, this.w, this.h); g.restore(); }
  /** cut: the limiter works.  Its sign is the red end, steadily lit as long as it does */
  draw(car, now, cut) {
    const s = size(this.c); if (!s.w) return; if (s.n !== this.n || car !== this.car) { this.n = s.n; this.plan(car); this.was = ''; }
    if (cut) this.hot = now + 350; if (car.rpm >= this.top) { this.top = car.rpm; this.held = now + 900; } else if (now > this.held) this.top = Math.max(car.rpm, this.top - this.end * 0.011);
    const x = Math.round(car.rpm / this.end * this.bars * 3) / 3, keep = Math.min(this.bars - 1, Math.floor(this.top / this.end * this.bars)), hot = now < this.hot, t = `${x}|${keep}|${hot}`; if (t === this.was) return; this.was = t;
    const { g, w, h, run } = this; g.clearRect(0, 0, w, h); g.drawImage(this.dark, 0, 0, w, h); if (x > 0) this.show(0, x * run); if (keep > x + 1) this.show(keep * run, (keep + 1) * run); if (hot) this.show(this.red, w);
  }
}
