// The drawer: gauges, parts, modifications with the exhaust builder, and the sounds a car can make.
import { GROUPS } from './engine/parts.js';
import { Pipes, Editor, PRESETS, MATERIALS, LIMITS, preset, toVoice, lengths } from './engine/exhaust.js';
import { Dash } from './dash.js';
import { PLAYS } from './car.js';
export function el(tag, o = {}, ...kids) { const n = Object.assign(document.createElement(tag), o); n.append(...kids.filter((k) => k != null)); return n; }
const copy = (d) => JSON.parse(JSON.stringify(d));
/** a fader: name, track, value; set(value, let go) */
export function slider(title, lo, hi, step, v, show, set) {
  const o = el('output', { textContent: show(v) }), r = el('input', { type: 'range', min: lo, max: hi, step, value: v, ariaLabel: title }), f = el('span', { className: 'fader' }, r), at = () => f.style.setProperty('--v', (r.value - lo) / (hi - lo)); at();
  r.oninput = () => { at(); o.textContent = show(+r.value); set(+r.value, false); }; r.onchange = () => set(+r.value, true); return el('label', { className: 'slide' }, el('span', { textContent: title }), f, o);
}
const check = (on, title, why, set, off) => el('label', { className: 'check' }, el('input', { type: 'checkbox', checked: on, disabled: !!off, onchange: (e) => set(e.target.checked) }), el('span', {}, title, why ? el('small', { textContent: why }) : null));

/** the car as it is after the player's changes: what the voice, the drive and the 3D get */
export function modded(cfg, m) {
  const c = { ...cfg }; if (!m) return c;
  if (m.box) c.gearbox_type = m.box; if (m.teeth) c.straight_cut = m.teeth === 'straight';
  if (m.bov) { c.bov = m.bov; c.bov_flutter = m.bov === 'none'; } if (m.pops) c.anti_lag = true;
  if (m.ex && m.ex.name !== 'stock') { c.has_gpf = m.ex.cat === 'gpf'; c.has_cat = m.ex.cat !== 'none'; c.real_no_cat = false; if (m.voice) c.exhaust_design = m.voice; }
  return c;
}

export class Panels {
  /** a: the page {S, L, car, cfg, view, worker, change, play, analyser, ink, dress} */
  constructor(a) { this.a = a; this.box = document.getElementById('panel'); this.pipes = new Pipes(a.view); this.editor = new Editor(a.view, this.pipes, (d) => this.exhaust(d)); this.dash = new Dash(document.createElement('div'), a.L, a.analyser); this.name = ''; this.db = null; }
  get mods() { return (this.a.S.mods[this.a.car().key] ??= {}); }
  design() { const m = this.mods; if (!m.ex || !m.ex.paths?.length) return preset(this.a.view.s, 'stock'); return m.ex; }
  /** after another car or another gearbox was drawn */
  fit() { this.editor.close(); const s = this.a.view.s; this.can = !!s.start?.length && s.pro !== 'air'; if (this.can) this.pipes.build(s, this.design()); else this.pipes.clear(); this.dash.open(this.a.car()); this.show(this.name); }
  show(name) {
    const { a, box } = this, at = name && name === this.name ? box.scrollTop : 0; this.name = name; document.body.dataset.panel = name; box.hidden = !name; this.editor.close(); a.worker.postMessage({ tracing: name === 'gauges' }); if (name !== 'parts') a.view.choose(null);
    if (!name) { a.dress(); return; }
    this.lamps = null; const W = a.W(), body = this['_' + name]();
    // at a desk the keys for the panels are always there; on a phone they are in the head of the panel
    const head = document.body.dataset.form === 'desk' ? el('h2', { textContent: W.tools[name] }) : el('div', { className: 'tabs' }, ...Object.entries(W.tools).map(([k, t]) => { const b = el('button', { textContent: t, onclick: () => k !== name && a.open(k) }); b.setAttribute('aria-pressed', k === name); return b; }));
    this.line = el('p', { textContent: name === 'mods' ? this.loud() : '' }); box.replaceChildren(el('div', { className: 'bar' }, head, el('button', { textContent: W.done, onclick: () => a.open('') }), this.line), body); box.scrollTop = at; a.dress();
  }
  /** how much louder than the car left the factory; the voice measures it after the exhaust was changed */
  level(v) { this.db = v; if (this.name === 'mods') this.line.textContent = this.loud(); }
  loud() { const v = this.db; return v == null ? '' : this.a.W().level.replace('#', (v >= 0.05 ? '+' : v <= -0.05 ? '−' : '') + Math.abs(v).toFixed(1) + ' dB'); }
  /** on a phone: what the car has to say, where there is room for it */
  tell(t) { if (this.name === 'gauges' || this.name === 'sounds') this.line.textContent = t; }
  _gauges() { this.dash.L = this.a.L; this.dash.open(this.a.car()); return this.dash.box; }

  // ------------------------------------------------------------ parts
  _parts() {
    const { a } = this, W = a.W(), z = a.S.lang === 'zh', have = a.view.ids(), out = el('div', { className: 'parts' }), only = a.S.onlySound;
    out.append(el('p', { className: 'why', textContent: W.partsHelp }), check(!!only, W.onlySound, '', (v) => { a.S.onlySound = v; a.keep(); this.show('parts'); }));
    this.rows = new Map();
    for (const [zh, en, list] of GROUPS) {
      const rows = list.filter((p) => !only || p[3] > 0).map((p) => { const there = p[0].some((id) => have.has(id)); const b = el('button', { disabled: !there, onclick: () => a.part(this.chosen === p ? null : p[0][0]) }, el('b', { textContent: z ? p[1] : p[2] }), el('small', { className: 'w' + (p[3] || 0), textContent: there ? W.weight[p[3] || 0] : W.without }), el('span', { textContent: (z ? p[4] : p[5]) || W.noSound })); this.rows.set(p, b); return b; });
      if (rows.length) out.append(el('h3', { textContent: z ? zh : en }), ...rows);
    }
    this.mark(this.chosen); return out;
  }
  mark(p) { this.chosen = p; if (this.name !== 'parts' || !this.rows) return; for (const [q, b] of this.rows) b.classList.toggle('on', q === p); if (p) this.rows.get(p)?.scrollIntoView({ block: 'nearest', behavior: 'smooth' }); }

  // ------------------------------------------------------------ modifications
  pick(title, list, now, set, why) { return el('fieldset', {}, el('legend', { textContent: title }), el('div', { className: 'picks' }, ...list.map(([v, t]) => { const b = el('button', { textContent: t, onclick: () => set(v) }); b.setAttribute('aria-pressed', v === now); return b; })), why ? el('p', { className: 'why', textContent: why }) : null); }
  _mods() {
    const { a, mods: m } = this, W = a.W(), M = W.mods, car = a.car(), base = a.base(), out = el('div', { className: 'modlist' }), put = (k, v) => { if (v) m[k] = v; else delete m[k]; a.change(k); this.show('mods'); };
    if (this.can) out.append(this.pipeForm(W));
    if (!car.prop) out.append(this.pick(M.box, [['', M.stock + ' · ' + M.boxes[car.stockKind]], ...['dct', 'single', 'manual', 'at'].filter((k) => k !== base.gearbox_type).map((k) => [k, M.boxes[k]])], m.box || '', (v) => put('box', v), M.boxWhy[car.kind]), this.pick(M.teeth, [['', M.stock], ['helical', M.helical], ['straight', M.straight]], m.teeth || '', (v) => put('teeth', v), M.teethWhy));
    if (car.turbo) out.append(this.pick(M.bov, [['', M.stock], ['recirc', M.recirc], ['atmo', M.atmo], ['none', M.none]], m.bov || '', (v) => put('bov', v), M.bovWhy));
    if (!car.diesel && !car.prop) out.append(this.pick(M.pops, [['', M.stock], ['on', M.more]], m.pops || '', (v) => put('pops', v), M.popsWhy), this.pick(M.stutter, [['', M.off], ['on', M.on]], m.stutter || '', (v) => put('stutter', v), M.stutterWhy));
    out.append(el('button', { className: 'wide', textContent: M.reset, onclick: () => { a.S.mods[car.key] = {}; a.change('all'); this.show('mods'); } })); return out;
  }
  exhaust(d, redraw = true) { const s = this.a.view.s, m = this.mods; if (d.name === 'stock') { delete m.ex; delete m.voice; } else { m.ex = d; m.voice = toVoice(s, d); } clearTimeout(this.t); this.t = setTimeout(() => this.a.change('ex'), 260); if (redraw && this.name === 'mods') this.show('mods'); }
  pipeForm(W) {
    const { a } = this, X = W.pipe, d = this.design(), s = a.view.s, z = a.S.lang === 'zh', set = (k, v, done = true) => { const q = this.design(); if (q.name === 'stock') q.name = 'own'; q[k] = v; this.mods.ex = q; if (done) this.exhaust(q); else { this.pipes.build(s, q); a.view.skin(); this.editor.knots(); } };
    if (this.pipes.d !== d) this.pipes.build(s, d); this.editor.open(a.ink());
    const pct = (v) => Math.round(v * 100) + '%', mm = (v) => v + ' mm', f = el('div', { className: 'pipe' }, el('p', { className: 'why', textContent: X.help }));
    f.append(this.pick(X.title, PRESETS.map((n) => [n, X.names[n]]).concat(d.name === 'own' ? [['own', X.names.own]] : []), d.name, (v) => { if (v === 'own') return; this.exhaust(copy(preset(s, v))); }, X.about[d.name] + ' ' + X.long + lengths(d).map((l) => l.toFixed(2)).join(' / ') + ' m'));
    f.append(this.pick(X.mat, Object.keys(MATERIALS).map((k) => [k, X.mats[k]]), d.mat, (v) => set('mat', v), X.matWhy), this.pick(X.cat, [['cat', X.cats.cat], ['gpf', X.cats.gpf], ['none', X.cats.none]], d.cat, (v) => set('cat', v), X.catWhy), this.pick(X.muffler, ['chambered', 'perforated', 'none'].map((k) => [k, X.mufflers[k]]), d.muffler, (v) => set('muffler', v), X.mufflerWhy[d.muffler]), el('fieldset', {}, check(!!d.valve && d.muffler !== 'none', X.valve, X.valveWhy, (v) => set('valve', v), d.muffler === 'none'), s.start.length > 1 && d.paths.length > 1 ? check(!!d.x, X.x, X.xWhy, (v) => set('x', v)) : null, s.start.length > 1 || d.paths.length > 1 ? check(!!d.one && d.paths.length > 1, X.one, X.oneWhy, (v) => set('one', v), d.paths.length < 2) : null), this.pick(X.tip, ['round', 'pierced', 'slash'].map((k) => [k, X.tips[k]]), d.tip, (v) => set('tip', v), d.tip === 'pierced' ? X.tipWhy : ''));
    if (d.tip === 'pierced') f.append(this.pick(X.sleeve, [['plain', X.sleeves.plain], ['carbon', X.sleeves.carbon]], d.sleeve, (v) => set('sleeve', v)));
    const T = (k, t, step, show, scale = 1) => slider(t, LIMITS[k][0] * scale, LIMITS[k][1] * scale, step, d[k] * scale, show, (v, done) => set(k, v / scale, done));
    f.append(T('bore', X.bore, 1, mm), T('wall', X.wall, 0.1, mm), T('tipLen', X.tipLen, 1, (v) => v + ' cm', 100)); if (d.tip === 'pierced') f.append(T('hole', X.hole, 0.5, mm), T('poro', X.poro, 0.01, pct)); if (d.muffler !== 'none') f.append(T('litres', X.litres, 1, (v) => Math.round(v) + X.l)); if (d.muffler === 'perforated') f.append(T('holeBox', X.holeBox, 0.5, mm), T('poroBox', X.poroBox, 0.01, pct));
    if (d.paths.length === 2) f.append(check(!!d.mirror, X.mirror, '', (v) => set('mirror', v))); void z; return f;
  }

  // ------------------------------------------------------------ the sounds
  _sounds() {
    const { a } = this, W = a.W(), car = a.car(), c = car.c, out = el('div', { className: 'sounds' }), m = this.mods; this.lamps = new Map();
    const road = !car.diesel && !car.prop, can = { cam: !!(c.variable_valve || c.cam_switch), limit: !car.prop, stutter: road, flutter: car.turbo, bov: car.turbo, pops: road, gpf: this.can && !car.diesel, straight: this.can, shift: !car.prop, teeth: !car.prop, locked: !car.prop };
    const was = { stutter: !!m.stutter, flutter: c.bov === 'none' || c.bov_flutter && !c.bov, bov: c.bov !== 'none' && !(c.bov_flutter && !c.bov), pops: !!c.anti_lag, gpf: c.has_gpf, straight: !c.has_cat, teeth: c.straight_cut }, set = { stutter: () => { m.stutter = 'on'; }, flutter: () => { m.bov = 'none'; }, bov: () => { m.bov = 'atmo'; }, pops: () => { m.pops = 'on'; }, gpf: () => this.quick('gpf'), straight: () => this.quick('none'), teeth: () => { m.teeth = 'straight'; } };
    for (const id of ['cam', 'limit', 'stutter', 'flutter', 'bov', 'pops', 'gpf', 'straight', 'shift', 'teeth', 'locked']) {
      if (car.prop && id === 'shift') continue; // an aircraft has no gears to tell about
      const [t, text, play] = W.sounds[id === 'shift' ? 'shift_' + car.kind : id], lamp = el('i', { className: 'lamp' }); this.lamps.set(id, lamp); const fitted = was[id] === undefined || was[id];
      const row = el('section', { className: can[id] ? '' : 'no' }, el('h3', {}, lamp, t), el('p', { textContent: can[id] ? text : W.cannot[id] || W.without })); if (can[id]) { const go = (v) => a.play(PLAYS[v], v); row.append(el('button', { textContent: fitted ? W.listen : W.fitListen, onclick: () => { if (!fitted) { set[id](); a.change(id); this.show('sounds'); } setTimeout(() => go(play), fitted ? 0 : 350); } })); } out.append(row);
    }
    const now = car.stockKind; if (!car.prop) out.append(el('h3', { className: 'other', textContent: W.otherBox }), el('div', { className: 'picks' }, ...['dct', 'single', 'manual', 'at'].map((k) => el('button', { textContent: W.mods.boxes[k], ariaPressed: String((m.box || a.base().gearbox_type) === k), onclick: () => { if (k === a.base().gearbox_type) delete m.box; else m.box = k; a.change('box'); this.show('sounds'); setTimeout(() => a.play(PLAYS.shift, 'shift'), 350); } })))); void now;
    return out;
  }
  quick(cat) { const s = this.a.view.s, d = cat === 'none' ? preset(s, 'straight') : this.design(); if (d.name === 'stock') d.name = 'own'; d.cat = cat; this.mods.ex = d; this.mods.voice = toVoice(s, d); }
  /** lamps of what sounds right now */
  light(live) { if (this.lamps) for (const [k, n] of this.lamps) n.classList.toggle('on', !!live[k]); }
}
