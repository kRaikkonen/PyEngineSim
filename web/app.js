import { Car, Demo } from './src/car.js';
import { EngineView } from './src/engine/view.js';
import { GROUPS, INDEX } from './src/engine/parts.js';
import { Band, Readout, sign, halves } from './src/glass.js';
import { Panels, modded, el, slider } from './src/panels.js';
import { renew } from './src/engine/exhaust.js';
import { paint } from './src/paint.js';
import { WORDS } from './src/words.js';

const $ = (id) => document.getElementById(id), clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const kept = (() => { try { return JSON.parse(localStorage.getItem('pyenginesim') || '{}'); } catch { return {}; } })();
// Chinese where the system is set to Chinese, English everywhere else; only the language key overrules that, and only that is kept
const tongue = () => (WORDS[kept.picked] ? kept.picked : /^(zh|yue|cmn)\b/i.test(navigator.language) ? 'zh' : 'en');
const S = { car: kept.car || 'ek9', view: kept.view ?? 0, layers: kept.layers || [0, 0, 0, 0], volume: kept.volume ?? 1, tone: kept.tone ?? 80, auto: kept.auto ?? true, mode: kept.lines ? kept.mode ?? 2 : 2, lines: 1, around: false, place: kept.place ?? 1, mods: kept.mods || {}, onlySound: !!kept.onlySound, picked: kept.picked, lang: tongue() };
const keep = () => { try { localStorage.setItem('pyenginesim', JSON.stringify(S)); } catch { /* private window */ } };
let W = WORDS[S.lang], fleet, car, demo = null, status = new Float32Array(21), note = '', noteUntil = 0;
const ask = { gas: 0, brake: 0 }, held = { gas: 0, brake: 0 };
const view = new EngineView($('engine')), band = new Band($('revs')), readout = new Readout($('digits'));

// ---------------------------------------------------------------- the sound
const worker = new Worker('src/voice-worker.js');
let audio = null, ready = false, ear = null, store = 0.024;
worker.onmessage = ({ data: m }) => {
  if (m.ready) ready = true;
  if (m.status) { status = m.status; window.__load = m.load; }
  if (m.heavy && audio) say(W.heavy);
  if (m.scope) panels.dash.feed(m.scope);
  if (m.level !== undefined) panels.level(m.level);
  if (m.error) { console.error(m.error); say(W.broke); }
};
const say = (t) => { note = t; noteUntil = performance.now() + 4000; };

async function sound() {
  if (audio) { if (audio.state !== 'running') audio.resume(); return; }
  // iPhone: play even with the ring switch on silent
  try { if (navigator.audioSession) navigator.audioSession.type = 'playback'; } catch { /* older Safari */ }
  // (always the same rate, so that no browser converts behind our back; the worker makes up the difference itself)
  const Audio = window.AudioContext || window.webkitAudioContext; try { audio = new Audio({ latencyHint: 'interactive', sampleRate: 48000 }); } catch { audio = new Audio(); }
  audio.resume();
  await audio.audioWorklet.addModule('src/player-worklet.js');
  const node = new AudioWorkletNode(audio, 'player', { numberOfInputs: 0, outputChannelCount: [2] });
  const wire = new MessageChannel();
  // a phone gets a little more in store: it is now and then busy with something else
  node.port.postMessage({ port: wire.port1, first: matchMedia('(pointer:coarse)').matches ? 0.045 : 0 }, [wire.port1]);
  node.port.onmessage = (e) => { window.__dry = (window.__dry || 0) + e.data.dry; store = e.data.store; };
  worker.postMessage({ rate: audio.sampleRate, port: wire.port2 }, [wire.port2]);
  if (audio.sampleRate !== 48000) worker.postMessage({ car: pack() });
  ear = audio.createAnalyser(); ear.fftSize = 8192; ear.smoothingTimeConstant = 0.6; node.connect(audio.destination); node.connect(ear);
}
document.addEventListener('visibilitychange', () => { if (!audio) return; if (document.hidden) audio.suspend(); else audio.resume(); });
const pack = () => ({ key: car.key, cfg: car.c, cal: fleet[car.key].cal, stock: JSON.stringify(car.c) === JSON.stringify(fleet[car.key].cfg) });
const balance = () => ({ layers: S.layers, volume: S.volume, tone: S.tone / 100 });

// ---------------------------------------------------------------- the car
function build(key) {
  const f = fleet[key], m = S.mods[key]; if (m) renew(f.cfg, m); car = new Car(key, modded(f.cfg, m), f.nm, m); car.stockKind = new Car(key, f.cfg, f.nm).kind; car.auto = S.auto;
}
function show3d(burst) {
  const p = paint(car.key), goal = view.goal; view.set(car.key, car.c, parseInt(p.color.slice(1), 16), p.dark); view.s.orig = fleet[car.key].cfg; view.goal = burst ? 0 : goal; panels.fit(); if (burst) { apart = 0; view.burst(demo ? 0 : undefined); }
}
function choose(key, show = !!demo) {
  if (!fleet[key]) key = 'ek9';
  const was = car?.on; build(key); played = null;
  if (was) car.start();
  if (show) ride();
  S.car = key; keep();
  lamps.clear(); panels.level(null); show3d(true); plate(); worker.postMessage({ car: pack(), view: S.view, place: S.place, ...balance() });
}
/** the player changed something on the car: same drive, another machine */
function change(what) {
  const old = car; keep(); build(old.key); for (const k of ['on', 'starting', 'rpm', 'v', 'gear', 'pedal', 'clutch', 'boost', 'coolant', 'auto', 'neutral']) car[k] = old[k];
  if (demo) demo.car = car; if (what !== 'ex' && what !== 'pops' && what !== 'stutter') show3d(false); else panels.dash.open(car);
  if (what !== 'stutter') worker.postMessage({ car: pack() }); words();
}
/** the demo drives: it revs in neutral first and puts the automatic box in by itself.  Meanwhile the engine comes apart and together again:
    `turn` is the time until it does so next, null where it is left alone; `apart` is how the player had it */
let turn = null, apart = 0;
function ride() { if (!demo) apart = view.goal; demo = new Demo(car); car.auto = false; if (!view.still.matches) { view.goal = 0; turn = 6; } words(); }
/** the player drives, with the gearbox and the engine as they were chosen */
function mine() { if (!demo) return; demo = null; car.auto = S.auto; if (turn !== null) view.goal = apart; turn = null; words(); }
/** play one sound: what pedals that takes is in PLAYS */
let played = null;
function play(f) { if (!f) return; mine(); sound(); if (!car.on) car.start(); played = { f, t: 0 }; words(); }
function ignite(on) { mine(); if (on) { sound(); car.start(); } else car.stop(); words(); }
const wake = () => { sound(); if (!car.on) ignite(true); };
function shift(d) {
  if (!car.on) return; mine();
  if (S.auto && car.gear > 0 && !(d < 0 && car.gear === 1)) { S.auto = car.auto = false; keep(); words(); }
  car.to(car.gear + d);
}
/** solid, see-through or line drawing; with or without what stands round the engine */
const ink = () => (S.mode === 2 ? 0x62f0d0 : paint(car.key).dark ? 0xffffff : 0);
function dress() {
  const line = S.mode === 2, p = paint(car.key), root = document.documentElement.style;
  root.setProperty('--paint', p.color); root.setProperty('--on', p.dark ? '#fff' : '#000'); document.body.dataset.mode = ['solid', 'glassy', 'lines'][S.mode];
  if (!line && view.overlay) view.overlay.visible = true; // (the line drawing hides the exhaust's knots and lays them on top itself)
  view.lines = line; view.see = S.mode > 0; view.around = S.around; view.extra.visible = S.around || panels.name === 'mods' || !!S.mods[car.key]?.ex; view.skin(); keep();
}
const panels = new Panels({ S, L: (z, e) => (S.lang === 'zh' ? z : e), W: () => W, car: () => car, base: () => fleet[car.key].cfg, view, worker, keep, change, play, part, open, dress, ink, analyser: () => ear });
function open(name) { menu(false); panels.show(panels.name === name ? '' : name); words(); }
/** what is this part, and what does it do to the sound? */
function part(id) {
  const at = id && INDEX.get(id), p = at ? GROUPS[at[0]][2][at[1]] : null; if (panels.name === 'mods') return; if (p && panels.name !== 'parts') { panels.show('parts'); words(); } view.choose(p ? p[0] : null); panels.mark(p);
}
view.onpick = (id) => { if (!muted) part(id); }; // (the touch that only switches the sound on picks nothing)
function place(v) { S.place = v; keep(); worker.postMessage({ place: v }); }
function look(v) { S.view = v; keep(); worker.postMessage({ view: v }); words(); }

// ---------------------------------------------------------------- controls
for (const id of ['gas', 'brake']) {
  const el = $(id);
  const set = (v) => { held[id] = v; }, on = new Set(); // (the fingers on it: two thumbs may meet on one pedal)
  const from = (e) => { const b = el.getBoundingClientRect(); if (b.height) set(clamp(0.12 + (b.bottom - e.clientY) / b.height * 1.25, 0.12, 1)); }; // (no height: a panel has just covered it)
  el.addEventListener('pointerdown', (e) => { e.preventDefault(); on.add(e.pointerId); try { el.setPointerCapture(e.pointerId); } catch { /* let go already */ } mine(); if (id === 'gas') wake(); from(e); });
  el.addEventListener('pointermove', (e) => { if (on.has(e.pointerId)) from(e); });
  for (const t of ['pointerup', 'pointercancel', 'lostpointercapture']) el.addEventListener(t, (e) => { if (on.delete(e.pointerId) && !on.size) set(0); });
  // (no magnifying glass, no scrolling, no zoom out of a thumb that stays down)
  el.addEventListener('touchstart', (e) => e.preventDefault(), { passive: false });
}
/** Several fingers at once.  A browser makes a click of a touch only while it is the only one: with a thumb on the
    gas, a tap on a key was none.  So a tap that had company is turned into a click here, and the gear keys work at
    the first contact. */
const fingers = new Map(); let tapped = [null, -1e4];
addEventListener('pointerdown', (e) => {
  if (e.pointerType === 'mouse') return;
  for (const f of fingers.values()) f.company = true;
  fingers.set(e.pointerId, { key: e.target.closest?.('button'), company: fingers.size > 0 });
}, true);
for (const t of ['pointerup', 'pointercancel']) addEventListener(t, (e) => {
  const f = fingers.get(e.pointerId); fingers.delete(e.pointerId); if (t !== 'pointerup' || !f?.key?.isConnected || !f.company) return;
  const b = f.key.getBoundingClientRect(); if (e.clientX < b.left || e.clientX > b.right || e.clientY < b.top || e.clientY > b.bottom) return;
  tapped = [f.key, performance.now()]; f.key.click();
});
// (should the browser make its own click of it after all, that one does not count)
addEventListener('click', (e) => { if (e.isTrusted && performance.now() - tapped[1] < 500 && tapped[0].contains(e.target)) { e.stopImmediatePropagation(); e.preventDefault(); } }, true);
addEventListener('gesturestart', (e) => e.preventDefault(), { passive: false });
const keys = { ArrowUp: 'gas', KeyW: 'gas', ArrowDown: 'brake', KeyS: 'brake' };
addEventListener('keydown', (e) => {
  if (e.code === 'Escape' && document.body.dataset.menu) { menu(false); return; }
  if (document.querySelector('dialog[open]') || e.metaKey || e.ctrlKey) return;
  if (keys[e.code]) { e.preventDefault(); if (e.repeat) return; mine(); if (keys[e.code] === 'gas') wake(); held[keys[e.code]] = 1; return; }
  if (e.repeat) return;
  if (e.code === 'Space') { e.preventDefault(); ignite(!car.on); }
  if (e.code === 'KeyX' || e.code === 'ArrowRight') shift(1);
  if (e.code === 'KeyZ' || e.code === 'ArrowLeft') shift(-1);
  if (e.code === 'KeyV') look((S.view + 1) % 3);
});
addEventListener('keyup', (e) => { if (keys[e.code]) held[keys[e.code]] = 0; });
addEventListener('blur', () => { held.gas = held.brake = 0; fingers.clear(); });
for (const [id, d] of [['up', 1], ['down', -1]]) {
  const b = $(id); let done = false; // (the click that follows a contact is the same touch; one without is the keyboard's)
  b.addEventListener('pointerdown', (e) => { if (e.button) return; done = true; shift(d); });
  b.onclick = () => { if (!done) shift(d); done = false; };
}
$('auto').onclick = () => { S.auto = !S.auto; if (!demo) car.auto = S.auto; keep(); words(); };
$('apart').onclick = () => { turn = null; view.burstT = -1; view.goal = view.goal > 0 ? 0 : 1; words(); };
$('round').onclick = () => { S.around = !S.around; dress(); words(); };
$('key').onclick = () => ignite(!car.on);
$('demo').onclick = () => { if (demo) { mine(); return; } sound(); if (car.on) { car.stop(); car.rpm = 0; car.gear = 0; car.v = 0; } ride(); };
// a browser lets sound start only with a touch: the first one anywhere does it, whatever else it is for
for (const t of ['mousedown', 'pointerup', 'touchend', 'click', 'keydown']) addEventListener(t, () => { if (car?.on && audio?.state !== 'running') sound(); }, true);
let padWas = [];
function gamepad() {
  const p = navigator.getGamepads?.().find?.((q) => q?.connected && q.mapping === 'standard');
  if (!p) return null;
  const hit = p.buttons.map((b, i) => b.pressed && !padWas[i]); padWas = p.buttons.map((b) => b.pressed);
  if (hit[0] || hit[5]) shift(1); if (hit[2] || hit[4]) shift(-1); if (hit[3]) look((S.view + 1) % 3); if (hit[9]) ignite(!car.on);
  return [p.buttons[7].value, p.buttons[6].value];
}

// ---------------------------------------------------------------- the sheet with the rest, on a phone
function menu(on) { if (!!document.body.dataset.menu === on) return; document.body.dataset.menu = on ? '1' : ''; $('fold').setAttribute('aria-expanded', on); layout(); }
$('fold').onclick = () => menu(true); $('shut').onclick = () => menu(false);
// a touch anywhere else puts it away and does nothing more
for (const t of ['pointerdown', 'pointerup', 'click']) addEventListener(t, (e) => { if (!document.body.dataset.menu || form === 'desk' || $('menu').contains(e.target) || e.target.closest?.('dialog')) return; e.stopPropagation(); e.preventDefault(); if (t === 'click') menu(false); }, true);

// ---------------------------------------------------------------- dialogs
function garage() {
  const q = $('find').value.trim().toLowerCase().split(/\s+/), hit = Object.entries(fleet).filter(([k, f]) => q.every((w) => (f.name + ' ' + f.spec.join(' ')).toLowerCase().includes(w)));
  const by = {}; for (const [k, f] of hit) (by[f.brand] ??= []).push([k, f]);
  $('list').replaceChildren(...Object.keys(by).sort().flatMap((b) => [el('h3', { textContent: b }), el('div', {}, ...by[b].map(([k, f]) => {
    const n = el('button', { className: k === car.key ? 'on' : '', onclick: () => { $('garage').close(); choose(k); words(); } }, el('b', { textContent: f.model }), el('small', { textContent: f.spec[S.lang === 'zh' ? 0 : 1] }));
    n.style.setProperty('--c', paint(k).color); return n; }))]));
  if (!hit.length) $('list').append(el('p', { textContent: W.none }));
}
// on a touch screen the keyboard only comes up when the field is touched
$('car').onclick = () => { const f = $('find'); f.value = ''; garage(); f.disabled = matchMedia('(pointer:coarse)').matches || form !== 'desk'; $('garage').showModal(); f.disabled = false; $('list').querySelector('.on')?.scrollIntoView({ block: 'center' }); };
$('find').oninput = garage;
$('find').onkeydown = (e) => { if (e.key === 'Enter') { e.preventDefault(); $('list').querySelector('button')?.click(); } };
function faders() {
  const row = (name, v, lo, hi, step, show, set) => slider(name, lo, hi, step, v, show, (x) => { set(x); keep(); worker.postMessage(balance()); });
  const db = (v) => (v <= -30 ? '—' : (v > 0 ? '+' : '') + v + ' dB'), pct = (v) => v + '%';
  const at = el('div', { className: 'picks' }, ...W.places.map((t, i) => { const b = el('button', { type: 'button', textContent: t, onclick: () => { place(i); faders(); } }); b.setAttribute('aria-pressed', i === S.place); return b; }));
  $('faders').replaceChildren(el('h3', { textContent: W.place }), at, row(W.volume, Math.round(S.volume * 100), 0, 200, 5, pct, (v) => { S.volume = v / 100; }),
    row(W.tone, S.tone, 0, 100, 5, pct, (v) => { S.tone = v; }), el('p', { className: 'why', textContent: W.toneNote }),
    ...W.layers.map((n, i) => row(n, S.layers[i] <= -90 ? -30 : S.layers[i], -30, 18, 1, db, (v) => { S.layers[i] = v <= -30 ? -100 : v; })), el('p', { className: 'why', textContent: W.note }));
}
const mixer = () => { menu(false); faders(); $('mixer').showModal(); };
$('flat').onclick = () => { S.layers = [0, 0, 0, 0]; S.volume = 1; S.tone = 80; keep(); worker.postMessage(balance()); faders(); };
$('lang').onclick = () => { S.lang = S.picked = S.lang === 'zh' ? 'en' : 'zh'; W = WORDS[S.lang]; keep(); words(); panels.show(panels.name); };
for (const d of document.querySelectorAll('dialog')) d.addEventListener('click', (e) => { if (e.target === d) d.close(); });
for (const d of document.querySelectorAll('dialog')) d.addEventListener('close', () => setTimeout(() => document.activeElement?.blur()));

// ---------------------------------------------------------------- the words on the keys
function words() {
  document.documentElement.lang = S.lang; $('engine').setAttribute('aria-label', W.picture);
  const B = (t, on, f) => { const b = el('button', { textContent: t, onclick: f }); if (on !== null) b.setAttribute('aria-pressed', on); return b; }, set = (id, t, on) => { const b = $(id); if (b.textContent !== t) b.textContent = t; if (on !== undefined) b.setAttribute('aria-pressed', on); };
  $('tools').replaceChildren(...Object.entries(W.tools).map(([k, t]) => B(t, panels.name === k, () => open(k))), B(W.mix, null, mixer));
  $('views').replaceChildren(...W.views.map((t, i) => B(t, i === S.view, () => look(i))));
  const mode = (i) => { S.mode = i; dress(); if (panels.name) panels.show(panels.name); words(); };
  $('modes').replaceChildren(...W.modes.map((t, i) => B(t, i === S.mode, () => mode(i))));
  const [a, b] = $('podR').querySelectorAll('.cap'); a.textContent = W.from; b.textContent = W.draw; $('views').setAttribute('aria-label', W.from); $('modes').setAttribute('aria-label', W.draw);
  set('key', W.key[+car.on]); const desk = form === 'desk'; set('demo', W.demo[desk ? 0 : 1], !!demo); set('auto', W.auto[desk ? 0 : 1], S.auto); set('hush', W.hush[desk ? 0 : 1]); set('apart', W.apart, view.goal > 0); set('round', W.around, S.around); set('lang', W.lang); set('shut', W.done); set('hint', W.hint); $('fold').setAttribute('aria-label', W.menu); $('up').setAttribute('aria-label', W.lamps.up); $('down').setAttribute('aria-label', W.lamps.down);
  $('key').classList.toggle('on', !car.on); $('find').placeholder = W.find; $('mixer').querySelector('h2').textContent = W.mixer; set('flat', W.flat);
  for (const b of document.querySelectorAll('dialog form button')) b.textContent = W.done;
  for (const id of ['gas', 'brake']) { $(id).querySelector('span').textContent = W[id]; $(id).setAttribute('aria-label', W[id]); }
  $('spec').textContent = fleet[car.key].spec[S.lang === 'zh' ? 0 : 1];
}
/** the car's name, drawn with the same pen as the engine */
function plate() { const t = fleet[car.key].name, rem = parseFloat(getComputedStyle(document.documentElement).fontSize); $('name').textContent = t; if (form === 'desk') sign($('sign'), [t], 1.75 * rem); else sign($('sign'), halves(t), 2.35 * rem); }

// ---------------------------------------------------------------- the form of the page and where the picture is free
let form = '';
function shape() {
  const w = innerWidth, h = innerHeight, f = w >= 1000 && h > 460 ? 'desk' : h >= w ? 'tall' : 'wide'; if (f === form) return false;
  form = document.body.dataset.form = f; menu(false);
  // the automatic box, the demo and taking apart are always in sight, on a phone beside the pedals
  if (f === 'desk') { $('hint').before($('demo'), $('auto')); $('show').prepend($('apart')); } else $('fold').after($('auto'), $('demo'), $('apart')); return true;
}
/** only called when something moved: the sheet over the stage, a panel, the window */
function layout() {
  const s = $('stage').getBoundingClientRect(); if (!s.width) return; const over = document.body.dataset.menu && form !== 'desk' ? Math.max(0, s.bottom - $('menu').getBoundingClientRect().top) : 0, m = form === 'desk' ? 16 : 6; view.frame([m, 12, m, 12 + over]);
}
addEventListener('resize', () => { const other = shape(); if (!car) return; plate(); if (other) { words(); panels.show(panels.name); } layout(); });
new ResizeObserver(() => { if (car) layout(); }).observe($('stage'));
shape();

// ---------------------------------------------------------------- every frame: nothing is written to the page unless it changed, nothing is measured
let before = performance.now(), shown = '', quiet = 0, lifted = -1e4, litWas = '', deg = 0, told = 0, kmhWas = -1, gearWas = '', muted = false; const lamps = new Map(), camWas = [false, 0, 0], pressed = { gas: -1, brake: -1 }, foot = { gas: $('gas'), brake: $('brake') }, spoken = [$('gear'), $('speed').firstChild];
function press(id, v) { const q = Math.round(v * 20) / 20; if (q === pressed[id]) return; pressed[id] = q; foot[id].style.setProperty('--v', q); foot[id].setAttribute('aria-valuenow', Math.round(q * 100)); }
function frame(now) {
  requestAnimationFrame(frame);
  const dt = clamp((now - before) / 1000, 0, 0.1); before = now;
  const pad = gamepad(); let want = [Math.max(held.gas, pad?.[0] || 0), Math.max(held.brake, pad?.[1] || 0)];
  if (played && (want[0] > 0.1 || want[1] > 0.1)) { played = null; car.auto = S.auto; }
  if (pad && Math.max(...pad) > 0.1) mine();
  // (who builds an exhaust gets the engine in one piece, who reads about the parts gets it as it is)
  if (turn !== null && (panels.name === 'mods' ? view.goal > 0 : panels.name !== 'parts' && (turn -= dt) <= 0)) { view.goal = 1 - view.goal; turn = view.goal ? 6 : 7; $('apart').setAttribute('aria-pressed', view.goal > 0); }
  if (!demo && !played) car.pull(want[0]);
  if (demo) want = demo.step(dt); else if (played) { if (car.starting <= 0) { want = played.f(car, played.t); played.t += dt; } else want = [0, 0]; if (!want) { played = null; want = [0, 0]; car.auto = S.auto; } }
  if (pad && pad[0] > 0.1 && !car.on) wake();
  [ask.gas, ask.brake] = want;
  car.boost = audio?.state === 'running' ? status[1] : (car.c.boost_bar || 0);
  for (let left = dt; left > 1e-6; left -= 0.004) car.step(Math.min(left, 0.004), ask.gas, ask.brake);
  const live = audio?.state === 'running' && car.on, flash = (k, t, sec) => lamps.set(k, [t || W.lamps[k], now + sec * 1000]);
  for (const [what, x] of car.events.splice(0)) { const t = W.events[what]; if (t && now > quiet) { say(t.replace('#', x)); quiet = now + 500; } if (what === 'blown') words(); if (what === 'up' || what === 'down') flash(what, W.mods.boxes[car.kind] + ' · ' + W.lamps[what], 0.9); else if (what !== 'blown' && what !== 'limit') flash(what, '', 2); }
  const cutting = car.cut && !car.shift; if (cutting) flash(car.holding ? 'stutter' : 'limit', '', 0.35); if (live && status[7] > 0.5) flash('pops', '', 0.5);
  if (car.pedal > 0.5) lifted = now; if (live && car.turbo && !car.diesel && car.pedal < 0.1 && now - lifted < 1100 && status[1] > 0.15) flash(car.c.bov === 'none' || car.c.bov_flutter && !car.c.bov ? 'flutter' : 'bov', '', 0.25);
  if (live) {
    const high = status[16] > 0.5; if (high !== camWas[0]) { camWas[0] = high; if (car.c.cam_switch) { flash('cam', (car.c.variable_valve || '') + ' ' + (high ? W.camHigh : W.camLow), 2); view.flash(['camshaft', 'follower', 'rocker', 'vvtsolenoid']); } }
    for (const [i, t] of [[1, W.camIn], [2, W.camEx]]) { const v = status[16 + i]; if (Math.abs(v - camWas[i]) > 5) { camWas[i] = v; flash('cam', `${car.c.variable_valve && car.c.variable_valve !== 'VTEC' ? car.c.variable_valve : 'VVT'} ${t} ${Math.round(v)}°`, 1.5); view.flash(['phaser', 'vvtsolenoid'], 0.9); } }
  }
  if (lamps.size || litWas) {
    for (const [k, v] of lamps) if (v[1] < now) lamps.delete(k); let lit = ''; for (const v of lamps.values()) lit += v[0] + '|';
    if (lit !== litWas) { litWas = lit; if (form === 'desk') $('lights').replaceChildren(...[...lamps.values()].slice(-3).map((v) => el('button', { textContent: v[0], onclick: () => panels.name !== 'sounds' && open('sounds') }))); if (panels.name === 'sounds') panels.light({ ...Object.fromEntries([...lamps.keys()].map((k) => [k === 'up' || k === 'down' ? 'shift' : k === 'over' ? 'locked' : k, 1])) }); }
  }
  worker.postMessage({ drive: car.drive() });
  press('gas', car.on ? car.pedal : ask.gas); press('brake', ask.brake);
  // an automatic waits in D with first gear ready; N is only what was put in neutral, or a manual out of gear
  const drive = car.on && car.starting <= 0 && car.auto && !car.prop && !car.neutral, gear = car.prop ? 'P' : car.gear || (drive ? 1 : 'N'), kmh = Math.round(car.v * 3.6);
  readout.draw(gear, drive, kmh, Math.round(car.rpm / 10) * 10, now); band.draw(car, now, cutting && !car.holding);
  const fed = car.c.induction !== 'na', shaft = live ? status[3] : 0;
  deg = (deg + car.rpm * 6 * dt) % 1440;
  view.draw(dt, { rpm: car.rpm, load: car.on && !car.cut ? car.pedal : 0, thr: car.on ? car.pedal : 0, fire: car.on && car.starting < 0.95 && !car.cut, shaft, starter: car.starting > 0.95 ? 1 : 0, boost: fed ? status[1] : 0, gear: car.gear, clutch: car.clutch, vi: live ? status[17] : 0, ve: live ? status[18] : 0, busy: live ? window.__load || 0 : 0 });
  if (panels.name === 'gauges') panels.dash.tick({ car, status, deg, lag: 1000 * (store + (audio?.baseLatency || 0) + (audio?.outputLatency || 0)), load: window.__load || 0, dt }, now);
  if (now - told < 120) return; told = now;
  const lever = (drive ? 'D' : '') + gear, mute = car.on && audio?.state !== 'running'; if (lever !== gearWas) spoken[0].textContent = gearWas = lever; if (mute !== muted) { muted = mute; $('hush').hidden = !mute; } if (kmh !== kmhWas) spoken[1].textContent = kmhWas = kmh;
  // the words: on the glass at a desk, on a phone only in the gauges and the sounds
  let line = now < noteUntil ? note : '';
  if (!line && fed && live) line = `${W.bar} ${Math.max(status[1], -0).toFixed(1)} bar` + (car.turbo && shaft > 500 ? ` · ${S.lang === 'zh' ? (shaft / 10000).toFixed(1) + ' ' + W.shaft : (shaft / 1000).toFixed(0) + ' ' + W.shaft}` : '');
  if (line !== shown) { shown = line; if (form === 'desk') $('boost').textContent = line; else panels.tell(line); }
}

// ---------------------------------------------------------------- go
async function get(url, size, done) {
  const r = await fetch(url); if (!r.ok) throw new Error(url + ' ' + r.status);
  const read = r.body.getReader(), parts = []; let n = 0;
  for (;;) { const { done: end, value } = await read.read(); if (end) break; parts.push(value); n += value.length; done(Math.min(1, n / size)); }
  return new Blob(parts);
}
(async () => {
  const L = $('loading'); L.querySelector('span').textContent = W.load; sign($('title'), ['PyEngineSim'], 58);
  const part = [0, 0], bar = () => L.querySelector('i').style.setProperty('--v', (part[0] + part[1]) / 2);
  try {
    const [cars, wasm] = await Promise.all([get('data/cars.json', 1e6, (v) => { part[0] = v; bar(); }), get('data/voice.wasm', 8.4e5, (v) => { part[1] = v; bar(); })]);
    fleet = JSON.parse(await cars.text()); const b = await wasm.arrayBuffer(); worker.postMessage({ wasm: b }, [b]);
  } catch (e) { console.error(e); L.querySelector('span').textContent = W.fail; return; }
  choose(S.car, true); layout(); L.style.opacity = 0; // (the demo runs from the start, silent until the first touch)
  setTimeout(() => L.remove(), 300); requestAnimationFrame(frame);
  window.__app = { S, get car() { return car; }, get status() { return status; }, get audio() { return audio; }, choose, change, open, play, panels, view, ignite, look, fleet, demo: () => $('demo').click() };
})();
