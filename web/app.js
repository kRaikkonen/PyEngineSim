import { Car, Demo } from './src/car.js';
import { EngineView } from './src/engine/view.js';
import { GROUPS, INDEX } from './src/engine/parts.js';
import { Panels, modded, el } from './src/panels.js';
import { paint } from './src/paint.js';
import { WORDS } from './src/words.js';

const $ = (id) => document.getElementById(id), clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const kept = (() => { try { return JSON.parse(localStorage.getItem('pyenginesim') || '{}'); } catch { return {}; } })();
const S = { car: kept.car || 'ek9', view: kept.view ?? 0, layers: kept.layers || [0, 0, 0, 0], volume: kept.volume ?? 1, auto: kept.auto ?? true, mode: kept.lines ? kept.mode ?? 2 : 2, lines: 1, around: false, place: kept.place ?? 1, mods: kept.mods || {}, onlySound: !!kept.onlySound, lang: kept.lang || (navigator.language.startsWith('zh') ? 'zh' : 'en') };
const keep = () => { try { localStorage.setItem('pyenginesim', JSON.stringify(S)); } catch { /* private window */ } };
let W = WORDS[S.lang], fleet, car, demo = null, status = new Float32Array(21), note = '', noteUntil = 0;
const ask = { gas: 0, brake: 0 }, held = { gas: 0, brake: 0 };
const view = new EngineView($('engine'));

// ---------------------------------------------------------------- the sound
const worker = new Worker('src/voice-worker.js');
let audio = null, ready = false, ear = null, store = 0.024;
worker.onmessage = ({ data: m }) => {
  if (m.ready) ready = true;
  if (m.status) { status = m.status; if (m.load > 0.92 && audio) say(W.heavy); window.__load = m.load; }
  if (m.scope) panels.dash.feed(m.scope);
  if (m.error) { console.error(m.error); say(W.broke); }
};
const say = (t) => { note = t; noteUntil = performance.now() + 4000; };

async function sound() {
  if (audio) { if (audio.state !== 'running') audio.resume(); return; }
  // iPhone: play even with the ring switch on silent
  try { if (navigator.audioSession) navigator.audioSession.type = 'playback'; } catch { /* older Safari */ }
  audio = new (window.AudioContext || window.webkitAudioContext)({ latencyHint: 'interactive' });
  audio.resume();
  await audio.audioWorklet.addModule('src/player-worklet.js');
  const node = new AudioWorkletNode(audio, 'player', { numberOfInputs: 0, outputChannelCount: [2] });
  const wire = new MessageChannel();
  node.port.postMessage({ port: wire.port1 }, [wire.port1]);
  node.port.onmessage = (e) => { window.__dry = (window.__dry || 0) + e.data.dry; store = e.data.store; };
  worker.postMessage({ rate: audio.sampleRate, port: wire.port2 }, [wire.port2]);
  if (audio.sampleRate !== 48000) worker.postMessage({ car: pack() });
  ear = audio.createAnalyser(); ear.fftSize = 8192; ear.smoothingTimeConstant = 0.6; node.connect(audio.destination); node.connect(ear);
}
document.addEventListener('visibilitychange', () => { if (!audio) return; if (document.hidden) audio.suspend(); else audio.resume(); });
const pack = () => ({ key: car.key, cfg: car.c, cal: fleet[car.key].cal });

// ---------------------------------------------------------------- the car
function build(key) {
  const f = fleet[key], m = S.mods[key]; car = new Car(key, modded(f.cfg, m), f.nm, m); car.stockKind = new Car(key, f.cfg, f.nm).kind; car.auto = S.auto;
}
function show3d(burst) {
  const p = paint(car.key), goal = view.goal; view.set(car.key, car.c, parseInt(p.color.slice(1), 16), p.dark); view.s.orig = fleet[car.key].cfg; view.goal = burst ? 0 : goal; panels.fit(); if (burst) view.burst();
}
function choose(key) {
  if (!fleet[key]) key = 'ek9';
  const was = car?.on, f = fleet[key]; build(key); played = null;
  if (was) car.start();
  if (demo) demo = new Demo(car);
  S.car = key; keep();
  $('name').textContent = f.name; $('spec').textContent = f.spec[S.lang === 'zh' ? 0 : 1];
  tach = null; lamps.clear(); show3d(true); worker.postMessage({ car: pack(), view: S.view, place: S.place, layers: S.layers, volume: S.volume });
}
/** the player changed something on the car: same drive, another machine */
function change(what) {
  const old = car; keep(); build(old.key); for (const k of ['on', 'starting', 'rpm', 'v', 'gear', 'pedal', 'clutch', 'boost', 'coolant']) car[k] = old[k];
  if (demo) demo.car = car; if (what !== 'ex' && what !== 'pops' && what !== 'stutter') show3d(false); else panels.dash.open(car);
  if (what !== 'stutter') worker.postMessage({ car: pack() }); words();
}
/** play one sound: what pedals that takes is in PLAYS */
let played = null;
function play(f) { if (!f) return; demo = null; sound(); if (!car.on) car.start(); played = { f, t: 0 }; words(); }
function ignite(on) { if (on) { sound(); car.start(); } else { car.stop(); demo = null; } words(); }
const wake = () => { sound(); if (!car.on) ignite(true); };
function shift(d) {
  if (!car.on) return;
  if (S.auto && car.gear > 0 && !(d < 0 && car.gear === 1)) { S.auto = car.auto = false; keep(); words(); }
  car.to(car.gear + d);
}
/** solid, see-through or line drawing; with or without what stands round the engine */
const ink = () => (S.mode === 2 || paint(car.key).dark ? 0xffffff : 0x141416);
function dress() {
  const line = S.mode === 2, p = paint(car.key), root = document.documentElement.style;
  root.setProperty('--paint', line ? '#0a0b0d' : p.color); root.setProperty('--ink', ink() === 0xffffff ? '#ffffff' : '#141416');
  view.lines = line; view.see = S.mode > 0; view.around = S.around; view.extra.visible = S.around || panels.name === 'mods' || !!S.mods[car.key]?.ex; view.skin(); keep();
}
const panels = new Panels({ S, L: (z, e) => (S.lang === 'zh' ? z : e), W: () => W, car: () => car, base: () => fleet[car.key].cfg, view, worker, keep, change, play, part, open, dress, ink, analyser: () => ear });
function open(name) { panels.show(panels.name === name ? '' : name); words(); }
/** what is this part, and what does it do to the sound? */
function part(id) {
  const at = id && INDEX.get(id), p = at ? GROUPS[at[0]][2][at[1]] : null; if (panels.name === 'mods') return; if (p && panels.name !== 'parts') { panels.show('parts'); words(); } view.choose(p ? p[0] : null); panels.mark(p);
}
view.onpick = part;
function place(v) { S.place = v; keep(); worker.postMessage({ place: v }); }
function look(v) { S.view = v; keep(); worker.postMessage({ view: v }); words(); }

// ---------------------------------------------------------------- controls
for (const id of ['gas', 'brake']) {
  const el = $(id);
  const set = (v) => { held[id] = v; };
  const from = (e) => { const b = el.getBoundingClientRect(); set(clamp(0.12 + (b.bottom - e.clientY) / b.height * 1.25, 0.12, 1)); };
  el.addEventListener('pointerdown', (e) => { e.preventDefault(); try { el.setPointerCapture(e.pointerId); } catch { /* let go already */ } demo = null; if (id === 'gas') wake(); from(e); words(); });
  el.addEventListener('pointermove', (e) => { if (held[id] > 0 && el.hasPointerCapture(e.pointerId)) from(e); });
  for (const t of ['pointerup', 'pointercancel', 'lostpointercapture']) el.addEventListener(t, () => set(0));
}
const keys = { ArrowUp: 'gas', KeyW: 'gas', ArrowDown: 'brake', KeyS: 'brake' };
addEventListener('keydown', (e) => {
  if (document.querySelector('dialog[open]') || e.metaKey || e.ctrlKey) return;
  if (keys[e.code]) { e.preventDefault(); if (e.repeat) return; if (demo) { demo = null; words(); } if (keys[e.code] === 'gas') wake(); held[keys[e.code]] = 1; return; }
  if (e.repeat) return;
  if (e.code === 'Space') { e.preventDefault(); ignite(!car.on); }
  if (e.code === 'KeyX' || e.code === 'ArrowRight') shift(1);
  if (e.code === 'KeyZ' || e.code === 'ArrowLeft') shift(-1);
  if (e.code === 'KeyV') look((S.view + 1) % 3);
});
addEventListener('keyup', (e) => { if (keys[e.code]) held[keys[e.code]] = 0; });
addEventListener('blur', () => { held.gas = held.brake = 0; });
$('up').onclick = () => shift(1); $('down').onclick = () => shift(-1);
$('auto').onclick = () => { S.auto = car.auto = !S.auto; keep(); words(); };
$('key').onclick = () => ignite(!car.on);
$('demo').onclick = () => { if (demo) demo = null; else { sound(); if (car.on) { car.stop(); car.rpm = 0; car.gear = 0; car.v = 0; } demo = new Demo(car); } words(); };
let padWas = [];
function gamepad() {
  const p = navigator.getGamepads?.().find?.((q) => q?.connected && q.mapping === 'standard');
  if (!p) return null;
  const hit = p.buttons.map((b, i) => b.pressed && !padWas[i]); padWas = p.buttons.map((b) => b.pressed);
  if (hit[0] || hit[5]) shift(1); if (hit[2] || hit[4]) shift(-1); if (hit[3]) look((S.view + 1) % 3); if (hit[9]) ignite(!car.on);
  return [p.buttons[7].value, p.buttons[6].value];
}

// ---------------------------------------------------------------- dialogs
function garage() {
  const q = $('find').value.trim().toLowerCase().split(/\s+/), hit = Object.entries(fleet).filter(([k, f]) => q.every((w) => (f.name + ' ' + f.spec.join(' ')).toLowerCase().includes(w)));
  const by = {}; for (const [k, f] of hit) (by[f.brand] ??= []).push([k, f]);
  $('list').replaceChildren(...Object.keys(by).sort().flatMap((b) => [el('h3', { textContent: b }), el('div', {}, ...by[b].map(([k, f]) => {
    const n = el('button', { className: k === car.key ? 'on' : '', onclick: () => { $('garage').close(); choose(k); words(); } }, el('b', { textContent: f.model }), el('small', { textContent: f.spec[S.lang === 'zh' ? 0 : 1] }));
    n.style.setProperty('--c', paint(k).color); return n; }))]));
  if (!hit.length) $('list').append(el('p', { textContent: W.none }));
}
$('car').onclick = () => { $('find').value = ''; garage(); $('garage').showModal(); $('list').querySelector('.on')?.scrollIntoView({ block: 'center' }); };
$('find').oninput = garage;
$('find').onkeydown = (e) => { if (e.key === 'Enter') { e.preventDefault(); $('list').querySelector('button')?.click(); } };
function faders() {
  const row = (name, v, lo, hi, step, show, set) => { const o = el('output', { textContent: show(v) }), r = el('input', { type: 'range', min: lo, max: hi, step, value: v }); r.oninput = () => { set(+r.value); o.textContent = show(+r.value); keep(); worker.postMessage({ layers: S.layers, volume: S.volume }); }; return el('label', {}, el('span', { textContent: name }), r, o); };
  const db = (v) => (v <= -30 ? '—' : (v > 0 ? '+' : '') + v + ' dB');
  const at = el('div', { className: 'picks' }, ...W.places.map((t, i) => { const b = el('button', { type: 'button', textContent: t, onclick: () => { place(i); faders(); } }); b.setAttribute('aria-pressed', i === S.place); return b; }));
  $('faders').replaceChildren(el('h3', { textContent: W.place }), at, ...W.layers.map((n, i) => row(n, S.layers[i] <= -90 ? -30 : S.layers[i], -30, 18, 1, db, (v) => { S.layers[i] = v <= -30 ? -100 : v; })), row(W.volume, Math.round(S.volume * 100), 0, 200, 5, (v) => v + '%', (v) => { S.volume = v / 100; }));
}
const mixer = () => { faders(); $('mixer').showModal(); };
$('flat').onclick = () => { S.layers = [0, 0, 0, 0]; S.volume = 1; keep(); worker.postMessage({ layers: S.layers, volume: 1 }); faders(); };
$('lang').onclick = () => { S.lang = S.lang === 'zh' ? 'en' : 'zh'; W = WORDS[S.lang]; keep(); words(); faders(); panels.show(panels.name); };
for (const d of document.querySelectorAll('dialog')) d.addEventListener('click', (e) => { if (e.target === d) d.close(); });
for (const d of document.querySelectorAll('dialog')) d.addEventListener('close', () => setTimeout(() => document.activeElement?.blur()));

function words() {
  document.documentElement.lang = S.lang;
  const B = (t, on, f) => { const b = el('button', { textContent: t, onclick: f }); if (on !== null) b.setAttribute('aria-pressed', on); return b; }, small = Math.min(innerWidth, innerHeight) <= 560;
  $('views').replaceChildren(...(small ? [B(W.views[S.view], null, () => look((S.view + 1) % 3))] : W.views.map((t, i) => B(t, i === S.view, () => look(i)))));
  $('tools').replaceChildren(...Object.entries(W.tools).map(([k, t]) => B(t, panels.name === k, () => open(k))), B(W.mix, null, mixer));
  const mode = (i) => { S.mode = i; dress(); panels.show(panels.name); words(); };
  $('show').replaceChildren(...(small ? [B(W.modes[S.mode], null, () => mode((S.mode + 1) % 3))] : W.modes.map((t, i) => B(t, i === S.mode, () => mode(i)))), ...(innerWidth <= 560 ? [B(W.views[S.view], null, () => look((S.view + 1) % 3))] : []), B(W.apart, view.goal > 0, () => { view.burstT = -1; view.goal = view.goal > 0 ? 0 : 1; words(); }), B(W.around, S.around, () => { S.around = !S.around; dress(); words(); }));
  $('key').textContent = W.key[+car.on]; $('demo').textContent = W.demo[+!!demo]; $('auto').textContent = W.auto[+S.auto];
  $('key').classList.toggle('on', !car.on); $('hint').textContent = W.hint; $('find').placeholder = W.find; $('mixer').querySelector('h2').textContent = W.mixer; $('mixnote').textContent = W.note; $('flat').textContent = W.flat; $('lang').textContent = W.lang;
  for (const b of document.querySelectorAll('dialog form button')) b.textContent = W.done;
  for (const id of ['gas', 'brake']) { $(id).querySelector('span').textContent = W[id]; $(id).setAttribute('aria-label', W[id]); }
  $('spec').textContent = fleet[car.key].spec[S.lang === 'zh' ? 0 : 1];
}

// ---------------------------------------------------------------- the rev band
let tach = null;
function revs() {
  const c = $('revs'), r = Math.min(devicePixelRatio || 1, 2), w = c.clientWidth, h = c.clientHeight, g = c.getContext('2d'), ink = getComputedStyle(document.body).color;
  if (c.width !== Math.round(w * r)) { c.width = Math.round(w * r); c.height = Math.round(h * r); }
  const top = car.top, end = Math.ceil(top * 1.06 / 500) * 500, x = (v) => v / end * w, x0 = x(car.rpm), H = 26;
  g.setTransform(r, 0, 0, r, 0, 0); g.clearRect(0, 0, w, h);
  g.fillStyle = ink; g.globalAlpha = 0.16; g.fillRect(0, 0, w, H);
  g.globalAlpha = 1; g.fillRect(0, 0, x0, H);
  // the red end: hatched, so that it reads on every paint
  g.save(); g.beginPath(); g.rect(x(top), 0, w - x(top), H); g.clip(); g.strokeStyle = ink; g.lineWidth = 3; for (let i = x(top) - H; i < w; i += 8) { g.beginPath(); g.moveTo(i, H); g.lineTo(i + H, 0); g.stroke(); } g.restore();
  const step = end > 12000 ? (w < 600 ? 3000 : 2000) : end < 3500 ? 500 : 1000; g.font = `700 17px ${getComputedStyle(document.documentElement).getPropertyValue('--num')}`; g.textAlign = 'center'; g.fillStyle = ink;
  for (let v = step; v < end; v += step) { g.fillRect(x(v) - 1, H + 2, 2, 5); g.fillText(end < 3500 ? v / 1000 : v / 1000, x(v), H + 22); }
  // the number rides in front of the band
  const t = String(Math.round(car.rpm / 10) * 10); g.font = g.font.replace('17px', '25px'); const tw = g.measureText('00000').width, inside = x0 > tw + 16;
  g.textAlign = inside ? 'right' : 'left'; g.fillStyle = inside ? getComputedStyle(document.body).backgroundColor : ink; g.fillText(t, inside ? x0 - 8 : x0 + 8, 22);
}

// ---------------------------------------------------------------- where the picture is free
let measured = 0;
function layout() {
  const w = innerWidth, h = innerHeight, box = (id) => { const e = $(id), r = e.getBoundingClientRect(); return e.hidden || !r.width ? null : r; }, top = box('show').bottom + 6, p = box('panel'), low = h <= 460, tall = w <= 560 && h > w;
  const mid = box('mid'), left = box('left'), gas = box('pedals'); if (p && tall) view.frame([8, top, 8, h - p.top + 6]); else view.frame([tall ? 8 : p && p.right > w * 0.3 ? p.right + 10 : left ? left.right + 10 : 10, top, tall ? 8 : gas ? w - gas.left + 10 : 10, tall ? h - mid.top + 6 : low ? h - mid.top : h - mid.top + 4]);
}
addEventListener('resize', () => { words(); layout(); });

// ---------------------------------------------------------------- every frame
let before = performance.now(), shown = '', quiet = 0, lifted = -1e4, litWas = ''; const lamps = new Map(), camWas = [false, 0, 0];
function frame(now) {
  requestAnimationFrame(frame);
  const dt = clamp((now - before) / 1000, 0, 0.1); before = now;
  const pad = gamepad(); let want = [Math.max(held.gas, pad?.[0] || 0), Math.max(held.brake, pad?.[1] || 0)];
  if (played && (want[0] > 0.1 || want[1] > 0.1)) { played = null; car.auto = S.auto; }
  if (demo) want = demo.step(dt); else if (played) { if (car.starting <= 0) { want = played.f(car, played.t); played.t += dt; } else want = [0, 0]; if (!want) { played = null; want = [0, 0]; car.auto = S.auto; } }
  if (pad && pad[0] > 0.1 && !car.on) wake();
  [ask.gas, ask.brake] = want;
  car.boost = audio?.state === 'running' ? status[1] : (car.c.boost_bar || 0);
  for (let left = dt; left > 1e-6; left -= 0.004) car.step(Math.min(left, 0.004), ask.gas, ask.brake);
  const live = audio?.state === 'running' && car.on, flash = (k, t, sec) => lamps.set(k, [t || W.lamps[k], now + sec * 1000]);
  for (const [what, x] of car.events.splice(0)) { const t = W.events[what]; if (t && now > quiet) { say(t.replace('#', x)); quiet = now + 500; } if (what === 'blown') words(); if (what === 'up' || what === 'down') flash(what, W.mods.boxes[car.kind] + ' · ' + W.lamps[what], 0.9); else if (what !== 'blown' && what !== 'limit') flash(what, '', 2); }
  if (car.cut && !car.shift) flash(car.holding ? 'stutter' : 'limit', '', 0.35); if (live && status[7] > 0.5) flash('pops', '', 0.5);
  if (car.pedal > 0.5) lifted = now; if (live && car.turbo && !car.diesel && car.pedal < 0.1 && now - lifted < 1100 && status[1] > 0.15) flash(car.c.bov === 'none' || car.c.bov_flutter && !car.c.bov ? 'flutter' : 'bov', '', 0.25);
  if (live) {
    const high = status[16] > 0.5; if (high !== camWas[0]) { camWas[0] = high; if (car.c.cam_switch) { flash('cam', (car.c.variable_valve || '') + ' ' + (high ? W.camHigh : W.camLow), 2); view.flash(['camshaft', 'follower', 'rocker', 'vvtsolenoid']); } }
    for (const [i, t] of [[1, W.camIn], [2, W.camEx]]) { const v = status[16 + i]; if (Math.abs(v - camWas[i]) > 5) { camWas[i] = v; flash('cam', `${car.c.variable_valve && car.c.variable_valve !== 'VTEC' ? car.c.variable_valve : 'VVT'} ${t} ${Math.round(v)}°`, 1.5); view.flash(['phaser', 'vvtsolenoid'], 0.9); } }
  }
  for (const [k, v] of lamps) if (v[1] < now) lamps.delete(k); const lit = [...lamps.values()].map((v) => v[0]).join('|'); if (lit !== litWas) { litWas = lit; $('lights').replaceChildren(...[...lamps.values()].slice(-3).map((v) => el('button', { textContent: v[0], onclick: () => panels.name !== 'sounds' && open('sounds') }))); panels.light({ ...Object.fromEntries([...lamps.keys()].map((k) => [k === 'up' || k === 'down' ? 'shift' : k === 'over' ? 'locked' : k, 1])) }); }
  worker.postMessage({ drive: car.drive() });
  $('gas').style.setProperty('--v', car.on ? car.pedal : ask.gas); $('brake').style.setProperty('--v', ask.brake);
  for (const id of ['gas', 'brake']) $(id).classList.toggle('lit', $(id).style.getPropertyValue('--v') > 0.2);
  $('gear').textContent = car.prop ? 'P' : car.gear || 'N';
  $('speed').firstChild.textContent = Math.round(car.v * 3.6);
  revs();
  const fed = car.c.induction !== 'na', shaft = live ? status[3] : 0;
  if (now - measured > 300) { measured = now; layout(); }
  view.draw(dt, { rpm: car.rpm, load: car.on && !car.cut ? car.pedal : 0, thr: car.on ? car.pedal : 0, fire: car.on && car.starting < 0.95 && !car.cut, shaft, starter: car.starting > 0.95 ? 1 : 0, boost: fed ? status[1] : 0, gear: car.gear, clutch: car.clutch, vi: live ? status[17] : 0, ve: live ? status[18] : 0 });
  if (panels.name === 'gauges') panels.dash.tick({ car, status, deg: view.deg, lag: 1000 * (store + (audio?.baseLatency || 0) + (audio?.outputLatency || 0)), load: window.__load || 0, dt }, now);
  let line = now < noteUntil ? note : '';
  if (!line && fed && live) line = `${W.bar} ${Math.max(status[1], -0).toFixed(1)} bar` + (car.turbo && shaft > 500 ? ` · ${S.lang === 'zh' ? (shaft / 10000).toFixed(1) + ' ' + W.shaft : (shaft / 1000).toFixed(0) + ' ' + W.shaft}` : '');
  if (line !== shown) $('boost').textContent = shown = line;
}

// ---------------------------------------------------------------- go
async function get(url, size, done) {
  const r = await fetch(url); if (!r.ok) throw new Error(url + ' ' + r.status);
  const read = r.body.getReader(), parts = []; let n = 0;
  for (;;) { const { done: end, value } = await read.read(); if (end) break; parts.push(value); n += value.length; done(Math.min(1, n / size)); }
  return new Blob(parts);
}
(async () => {
  const L = $('loading'); L.querySelector('span').textContent = W.load;
  const part = [0, 0], bar = () => L.querySelector('i').style.setProperty('--v', (part[0] + part[1]) / 2);
  try {
    const [cars, wasm] = await Promise.all([get('data/cars.json', 1e6, (v) => { part[0] = v; bar(); }), get('data/voice.wasm', 8.4e5, (v) => { part[1] = v; bar(); })]);
    fleet = JSON.parse(await cars.text()); const b = await wasm.arrayBuffer(); worker.postMessage({ wasm: b }, [b]);
  } catch (e) { console.error(e); L.querySelector('span').textContent = W.fail; return; }
  choose(S.car); words(); L.style.opacity = 0; setTimeout(() => L.remove(), 300); requestAnimationFrame(frame);
  window.__app = { S, get car() { return car; }, get status() { return status; }, get audio() { return audio; }, choose, change, open, play, panels, view, ignite, look, fleet, demo: () => $('demo').click() };
})();
