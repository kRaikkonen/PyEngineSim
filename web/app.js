import { Car, Demo } from './src/car.js';
import { EngineView } from './src/engine-view.js';
import { paint } from './src/paint.js';
import { WORDS } from './src/words.js';

const $ = (id) => document.getElementById(id), clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const kept = (() => { try { return JSON.parse(localStorage.getItem('pyenginesim') || '{}'); } catch { return {}; } })();
const S = { car: kept.car || 'ek9', view: kept.view ?? 0, layers: kept.layers || [0, 0, 0, 0], volume: kept.volume ?? 1, auto: kept.auto ?? true, lang: kept.lang || (navigator.language.startsWith('zh') ? 'zh' : 'en') };
const keep = () => { try { localStorage.setItem('pyenginesim', JSON.stringify(S)); } catch { /* private window */ } };
let W = WORDS[S.lang], fleet, car, demo = null, status = new Float32Array(16), note = '', noteUntil = 0;
const ask = { gas: 0, brake: 0 }, held = { gas: 0, brake: 0 };
const view = new EngineView($('engine'));

// ---------------------------------------------------------------- the sound
const worker = new Worker('src/voice-worker.js');
let audio = null, ready = false;
worker.onmessage = ({ data: m }) => {
  if (m.ready) ready = true;
  if (m.status) { status = m.status; if (m.load > 0.92 && audio) say(W.heavy); window.__load = m.load; }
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
  node.port.onmessage = (e) => { window.__dry = (window.__dry || 0) + e.data.dry; };
  worker.postMessage({ rate: audio.sampleRate, port: wire.port2 }, [wire.port2]);
  if (audio.sampleRate !== 48000) worker.postMessage({ car: pack() });
  node.connect(audio.destination);
}
document.addEventListener('visibilitychange', () => { if (!audio) return; if (document.hidden) audio.suspend(); else audio.resume(); });
const pack = () => ({ key: car.key, cfg: fleet[car.key].cfg, cal: fleet[car.key].cal });

// ---------------------------------------------------------------- the car
function choose(key) {
  if (!fleet[key]) key = 'ek9';
  const was = car?.on, f = fleet[key];
  car = new Car(key, f.cfg, f.nm); car.auto = S.auto;
  if (was) car.start();
  if (demo) demo = new Demo(car);
  S.car = key; keep();
  const p = paint(key), root = document.documentElement.style;
  root.setProperty('--paint', p.color); root.setProperty('--ink', p.dark ? '#ffffff' : '#141416');
  $('name').textContent = f.name; $('spec').textContent = f.spec[S.lang === 'zh' ? 0 : 1];
  view.set(f.cfg, p.dark); tach = null;
  worker.postMessage({ car: pack(), view: S.view, layers: S.layers, volume: S.volume });
}
function ignite(on) { if (on) { sound(); car.start(); } else { car.stop(); demo = null; } words(); }
const wake = () => { sound(); if (!car.on) ignite(true); };
function shift(d) {
  if (!car.on) return;
  if (S.auto && car.gear > 0 && !(d < 0 && car.gear === 1)) { S.auto = car.auto = false; keep(); words(); }
  car.to(car.gear + d);
}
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
const el = (tag, o = {}, ...kids) => { const n = Object.assign(document.createElement(tag), o); n.append(...kids); return n; };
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
  $('faders').replaceChildren(...W.layers.map((n, i) => row(n, S.layers[i] <= -90 ? -30 : S.layers[i], -30, 18, 1, db, (v) => { S.layers[i] = v <= -30 ? -100 : v; })), row(W.volume, Math.round(S.volume * 100), 0, 200, 5, (v) => v + '%', (v) => { S.volume = v / 100; }));
}
$('mix').onclick = () => { faders(); $('mixer').showModal(); };
$('flat').onclick = () => { S.layers = [0, 0, 0, 0]; S.volume = 1; keep(); worker.postMessage({ layers: S.layers, volume: 1 }); faders(); };
$('lang').onclick = () => { S.lang = S.lang === 'zh' ? 'en' : 'zh'; W = WORDS[S.lang]; keep(); words(); faders(); };
for (const d of document.querySelectorAll('dialog')) d.addEventListener('click', (e) => { if (e.target === d) d.close(); });
for (const d of document.querySelectorAll('dialog')) d.addEventListener('close', () => setTimeout(() => document.activeElement?.blur()));

function words() {
  document.documentElement.lang = S.lang;
  $('views').replaceChildren(...W.views.map((t, i) => { const b = el('button', { textContent: t, onclick: () => look(i) }); b.setAttribute('aria-pressed', i === S.view); return b; }));
  $('mix').textContent = W.mix; $('key').textContent = W.key[+car.on]; $('demo').textContent = W.demo[+!!demo]; $('auto').textContent = W.auto[+S.auto];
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

// ---------------------------------------------------------------- every frame
let before = performance.now(), shown = '';
function frame(now) {
  requestAnimationFrame(frame);
  const dt = clamp((now - before) / 1000, 0, 0.1); before = now;
  const pad = gamepad(); let want = [Math.max(held.gas, pad?.[0] || 0), Math.max(held.brake, pad?.[1] || 0)];
  if (demo) want = demo.step(dt);
  if (pad && pad[0] > 0.1 && !car.on) wake();
  [ask.gas, ask.brake] = want;
  car.boost = audio?.state === 'running' ? status[1] : (car.c.boost_bar || 0);
  for (let left = dt; left > 1e-6; left -= 0.004) car.step(Math.min(left, 0.004), ask.gas, ask.brake);
  worker.postMessage({ drive: car.drive() });
  $('gas').style.setProperty('--v', car.on ? car.pedal : ask.gas); $('brake').style.setProperty('--v', ask.brake);
  for (const id of ['gas', 'brake']) $(id).classList.toggle('lit', $(id).style.getPropertyValue('--v') > 0.2);
  $('gear').textContent = car.prop ? 'P' : car.gear || 'N';
  $('speed').firstChild.textContent = Math.round(car.v * 3.6);
  revs();
  const live = audio?.state === 'running', fed = car.c.induction !== 'na', shaft = live ? status[3] : 0, spins = [...status.slice(3, 7)].filter((v) => v > 500).length;
  view.draw(dt, { rpm: car.rpm, load: car.on ? car.pedal : 0, fire: car.on && car.starting < 0.95, shaft, turbos: Math.max(1, spins), turbo: car.turbo });
  let line = now < noteUntil ? note : '';
  if (!line && fed && live && car.on) line = `${W.bar} ${Math.max(status[1], -0).toFixed(1)} bar` + (car.turbo && shaft > 500 ? ` · ${S.lang === 'zh' ? (shaft / 10000).toFixed(1) + ' ' + W.shaft : (shaft / 1000).toFixed(0) + ' ' + W.shaft}` : '');
  if (!line && car.on && view.slow > 1.5) line = S.lang === 'zh' ? `${W.slow} ${Math.round(view.slow)} ${W.times}` : `${W.slow} ${Math.round(view.slow)}${W.times}`;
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
  window.__app = { S, get car() { return car; }, get status() { return status; }, get audio() { return audio; }, choose, ignite, look, fleet, demo: () => $('demo').click() };
})();
