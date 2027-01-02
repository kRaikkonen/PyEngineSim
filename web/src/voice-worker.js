// Runs the engine voice (Rust, WebAssembly) away from the page.
//   page -> worker   {wasm} {car: {key, cfg, cal, stock}, rate} {drive: [...]} {view} {place} {layers} {volume} {tone} {open} {tracing} {port}
//   worker -> page   {ready} {car} {status, load, rate} {level} {heavy} {scope} {error}
//   player <-> worker, over the port: see player-worklet.js
//
// The voice runs at the sound card's rate where there is power to spare.  A phone
// starts at 32 kHz (all there is to hear up to 14 kHz, a third less work), and
// whoever cannot keep up is moved down a step before the sound breaks up.
const BLOCK = 128, STEPS = [48000, 32000, 24000], phone = /iPhone|iPad|iPod|Android|Mobile/i.test(navigator.userAgent);
let bytes = null, module, x, now = null, next = null, out = 0, stat = 0, trace = 0, tracing = false, traced = 0, rate = 48000, player = null;
let step = phone ? 1 : 0, spent = 0, played = 0, told = 0, strain = 0, dries = [], warm = false, fade = 0;
const want = { view: 0, place: 1, layers: [0, 0, 0, 0], volume: 1, tone: 0, open: 1, drive: [0, 0, 0, 0, 1, 1, 0, 88] };

const mem = (T, p, n) => new T(x.memory.buffer, p, n);

async function fresh() {
  x = (await WebAssembly.instantiate(module, {})).exports;
  out = x.v2_alloc(BLOCK * 8); stat = x.v2_alloc(84); trace = x.v2_alloc(256 * 32);
  now = next = null;
}

// ------------------------------------------------------------------ one voice
const pitch = () => Math.min(rate, STEPS[step]);
function apply(v) {
  x.v2_set_view(v.p, want.view); x.v2_set_place(v.p, want.place);
  want.layers.forEach((db, i) => x.v2_set_layer_gain(v.p, i, db));
  x.v2_set_volume(v.p, want.volume); x.v2_set_tone(v.p, want.tone);
  x.v2_set_open(v.p, want.open);
  x.v2_set_drive(v.p, ...want.drive);
}
function put(T, list) { const a = T.from(list), p = x.v2_alloc(a.byteLength); mem(T, p, a.length).set(a); return [p, a.byteLength]; }
function make(car, row) {
  const text = put(Uint8Array, new TextEncoder().encode(JSON.stringify(car.cfg) + '\0')), cal = put(Float64Array, car.cal), sr = pitch();
  const p = x.v2_create_calibrated(text[0], sr, cal[0]); x.v2_free(...text); x.v2_free(...cal);
  if (!p) { const e = mem(Uint8Array, x.v2_last_error(), 400); throw new Error(new TextDecoder().decode(e.slice(0, e.indexOf(0)))); }
  const v = { p, car, sr, up: sr === rate ? null : stretch(sr, rate), ahead: 0 }; apply(v); if (row) beside(v, row); return v;
}
/** the car was worked on: how loud it is beside itself as built */
function beside(v, row) { const r = put(Float64Array, row), db = x.v2_compare(v.p, r[0]); x.v2_free(...r); v.row = row; postMessage({ level: db }); }
/** the next 128 samples of a voice, at the sound card's rate */
function render(v) { x.v2_render(v.p, out, BLOCK); const b = mem(Float32Array, out, 2 * BLOCK); return v.up ? v.up(b) : b.slice(); }

/** From one sample rate to a higher one: a windowed sinc per phase, flat to 0.42 of the lower rate. */
const SINCS = new Map();
function stretch(from, to) {
  const TAPS = 32; let a = from, b = to; while (b) [a, b] = [b, a % b]; const L = to / a, M = from / a; let tab = SINCS.get(from + '/' + to);
  if (!tab) {
    tab = new Float32Array(L * TAPS); const c = 0.48, i0 = (z) => { let s = 1, t = 1; for (let k = 1; k < 20; k++) { t *= (z / (2 * k)) ** 2; s += t; } return s; };
    for (let p = 0; p < L; p++) { let sum = 0; for (let k = 0; k < TAPS; k++) { const d = k - TAPS / 2 + 1 - p / L, w = Math.abs(d) < TAPS / 2 ? i0(6.5 * Math.sqrt(1 - (d / (TAPS / 2)) ** 2)) / i0(6.5) : 0; sum += tab[p * TAPS + k] = w * (d ? Math.sin(2 * Math.PI * c * d) / (Math.PI * d) : 2 * c); } for (let k = 0; k < TAPS; k++) tab[p * TAPS + k] /= sum; }
    SINCS.set(from + '/' + to, tab);
  }
  const buf = new Float32Array(2 * (TAPS + BLOCK)); let at = 0;
  return (x) => {
    buf.copyWithin(0, 2 * BLOCK); buf.set(x, 2 * TAPS); const y = new Float32Array(2 * Math.ceil((BLOCK * L - at) / M)); let n = 0;
    for (; at < BLOCK * L; at += M) { const p = at % L, i = 2 * ((at - p) / L + 1); let l = 0, r = 0; for (let k = 0, q = p * TAPS; k < TAPS; k++, q++) { l += buf[i + 2 * k] * tab[q]; r += buf[i + 2 * k + 1] * tab[q]; } y[n++] = l; y[n++] = r; }
    at -= BLOCK * L; return y;
  };
}

/** The browser translates the voice into machine code while it runs, and what runs
 *  before that is done is ten times slower.  So it is run unheard first; that also
 *  tells how fast this device is. */
function limber(car) {
  const t0 = performance.now(); let v = make(car), best = 9, same = 0;
  const go = (n) => { const t = performance.now(); for (let i = 0; i < n; i++) x.v2_render(v.p, out, BLOCK); return (performance.now() - t) / (n * BLOCK / v.sr * 1000); };
  x.v2_set_drive(v.p, 0.6 * car.cfg.redline_rpm, 1, 3, 30, 1, 1, 0, 88);
  while (performance.now() - t0 < 1800 && same < 4) { const s = go(40); if (s < best * 0.93) same = 0; else same++; best = Math.min(best, s); }
  x.v2_destroy(v.p); warm = true;
  // what a phone does cold it does not do for long once it is hot
  const limit = phone ? 0.45 : 0.6; while (best * STEPS[step] / v.sr > limit && step < STEPS.length - 1) { best *= (STEPS[step + 1] / STEPS[step]) ** 1.15; step++; }
}

// ------------------------------------------------------------- changing the car
/** how loud a car is, measured by a second worker, so that the sound goes on */
let side = null, asks = 0; const waits = new Map();
function measure(car) {
  return new Promise((done) => {
    try {
      side ??= Object.assign(new Worker('measure-worker.js'), { onmessage: ({ data }) => { if (data.again) side.fed = false; waits.get(data.id)?.(data.row); waits.delete(data.id); }, onerror: () => { for (const f of waits.values()) f(null); waits.clear(); } });
      const id = ++asks; waits.set(id, done); side.postMessage({ wasm: side.fed ? null : bytes, id, cfg: car.cfg, n: car.cal.length }); side.fed = true;
    } catch { done(null); } // (no workers inside workers: the limiter has to do)
  });
}
let turn = 0;
async function load(car) {
  if (!x) await fresh();
  const mine = ++turn, changed = car.stock === false, same = now && now.car.key === car.key;
  if (!warm) limber(car);
  const row = changed ? measure(car) : null;
  // another car begins at once; the same one goes on as it was until the new parts have been measured
  const got = row && same ? await Promise.race([row, new Promise((r) => setTimeout(r, 1600))]) : null;
  if (mine !== turn) return;
  if (next) { x.v2_destroy(next.p); next = null; }
  const v = make(car, got);
  if (same && player) { next = v; v.ahead = 0.6 * v.sr; fade = 0; }
  else {
    player?.postMessage('new');
    if (now) { x.v2_set_open(now.p, 0); if (player) for (let t = 0; t < 0.06 * now.sr; t += BLOCK) post(render(now)); x.v2_destroy(now.p); }
    now = v;
  }
  postMessage({ car: car.key }); if (!changed) postMessage({ level: null });
  if (row && !got) row.then((r) => { if (r && mine === turn && (next || now)) beside(next || now, r); });
}
const post = (b) => player.postMessage(b, [b.buffer]);

/** A new set of parts runs along unheard until it is up to speed (a turbo has to
 *  spin up first), then takes over within a tenth of a second. */
function one() {
  const t = performance.now(); let b = render(now), frames = b.length / 2;
  if (next) {
    if (next.ahead > 0) { const until = performance.now() + Math.max(0.1, 0.8 - (played ? spent / played : 0)) * 1000 * frames / rate; do { x.v2_render(next.p, out, BLOCK); next.ahead -= BLOCK; } while (next.ahead > 0 && performance.now() < until); }
    else if (next.sr !== now.sr || frames !== (next.peek ??= render(next)).length / 2) { x.v2_destroy(now.p); now = next; next = null; if (now.peek) { b = now.peek; now.peek = null; } }
    else {
      const c = next.peek, n = 0.1 * rate; next.peek = null;
      for (let i = 0; i < frames; i++) { const g = Math.min(1, (fade + i) / n), h = Math.cos(g * Math.PI / 2), k = Math.sin(g * Math.PI / 2); b[2 * i] = h * b[2 * i] + k * c[2 * i]; b[2 * i + 1] = h * b[2 * i + 1] + k * c[2 * i + 1]; }
      fade += frames; if (fade >= n) { x.v2_destroy(now.p); now = next; next = null; }
    }
  }
  if (!next) { spent += performance.now() - t; played += frames / rate * 1000; }
  post(b); return frames;
}

// ----------------------------------------------------------------- keeping up
/** down a step: another voice at the lower rate takes over */
function lighter() {
  strain = 0; dries = []; spent = played = 0; if (step >= STEPS.length - 1) return false;
  step++; const v = make(now.car, now.row); x.v2_set_open(now.p, 0); x.v2_destroy(now.p); if (next) { x.v2_destroy(next.p); next = null; } now = v; return true;
}
function watch(t) {
  const load = played ? spent / played : 0; dries = dries.filter((d) => t - d < 8000);
  strain = load > 0.8 ? strain + 1 : Math.max(0, strain - 1);
  if (!next && (strain > 25 || dries.length > 2 && load > 0.5) && !lighter() && load > 0.9) postMessage({ heavy: true });
  return load;
}

let healing = false;
async function blocks(n) {
  if (!now || healing) { while (n > 0) { player.postMessage(new Float32Array(2 * BLOCK)); n -= BLOCK; } return; }
  try {
    while (n > 0) n -= one();
    const t = performance.now();
    if (t - told > (phone ? 30 : 14)) {
      told = t; x.v2_status(now.p, stat);
      postMessage({ status: mem(Float32Array, stat, 21).slice(), load: watch(t), rate: now.sr });
      if (tracing && t - traced > 60 && x.v2_scope(now.p, trace, 256) === 256) { traced = t; postMessage({ scope: mem(Float32Array, trace, 2048).slice() }); }
      if (played > 1000) { spent *= 0.5; played *= 0.5; }
    }
  } catch (e) { await heal(e); }
}
/** a trap leaves the instance in an unknown state: start over with a new one */
async function heal(e) {
  healing = true; const car = now?.car, row = now?.row; postMessage({ error: String(e.message || e) });
  try { await fresh(); if (car) now = make(car, row); } catch (again) { now = null; postMessage({ error: String(again) }); } finally { healing = false; }
}

let queue = Promise.resolve();
onmessage = ({ data: m }) => {
  if (m.drive) {
    want.drive = m.drive; for (const v of [now, next]) if (v) x.v2_set_drive(v.p, ...m.drive);
    return;
  }
  queue = queue.then(async () => {
    if (m.wasm) { bytes = m.wasm; module = await WebAssembly.compile(bytes); await fresh(); postMessage({ ready: true }); }
    if (m.port) { player = m.port; player.onmessage = (e) => { if (e.data.dry) dries.push(performance.now()); else blocks(e.data); }; }
    if (m.tracing !== undefined) tracing = m.tracing;
    for (const k of ['view', 'place', 'layers', 'volume', 'tone', 'open']) if (m[k] !== undefined) want[k] = m[k];
    if (m.rate && m.rate !== rate) { rate = m.rate; if (now && !m.car) m.car = now.car; }
    for (const v of [now, next]) if (v) apply(v);
  }).catch(heal);
  // (not waited for: a part that is being measured must not hold up the volume)
  if (m.car || m.rate) queue = queue.then(() => { if (m.car) load(m.car).catch(heal); });
};
