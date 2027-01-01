// Runs the engine voice (Rust, WebAssembly) away from the page.
//   page -> worker   {wasm} {car: {key, cfg, cal}, rate} {drive: [...]} {view} {place} {layers} {volume} {open} {tracing} {port}
//   worker -> page   {ready} {car} {status, load} {scope} {error}
//   player -> worker (over the port) number of blocks it wants; worker -> player blocks of 128 stereo frames
const BLOCK = 128;
let module, x, voice = 0, out = 0, stat = 0, trace = 0, tracing = false, traced = 0, rate = 48000, player = null;
let current = null, spent = 0, played = 0, told = 0;
const want = { view: 0, place: 1, layers: [0, 0, 0, 0], volume: 1, open: 1, drive: [0, 0, 0, 0, 1, 1, 0, 88] };

const mem = (T, p, n) => new T(x.memory.buffer, p, n);

async function fresh() {
  x = (await WebAssembly.instantiate(module, {})).exports;
  out = x.v2_alloc(BLOCK * 8);
  stat = x.v2_alloc(84);
  trace = x.v2_alloc(256 * 32);
  voice = 0;
}

function apply() {
  x.v2_set_view(voice, want.view); x.v2_set_place(voice, want.place);
  want.layers.forEach((db, i) => x.v2_set_layer_gain(voice, i, db));
  x.v2_set_volume(voice, want.volume);
  x.v2_set_open(voice, want.open);
  x.v2_set_drive(voice, ...want.drive);
}

async function load(car) {
  if (!x) await fresh();
  player?.postMessage('new');
  if (voice) {
    // out of the old car without a click
    x.v2_set_open(voice, 0);
    if (player) for (let i = 0; i < Math.ceil(0.06 * rate / BLOCK); i++) send();
    x.v2_destroy(voice);
    voice = 0;
  }
  const text = new TextEncoder().encode(JSON.stringify(car.cfg) + '\0');
  const json = x.v2_alloc(text.length), row = x.v2_alloc(224);
  mem(Uint8Array, json, text.length).set(text);
  mem(Float64Array, row, 28).set(car.cal);
  voice = x.v2_create_calibrated(json, rate, row);
  x.v2_free(json, text.length);
  x.v2_free(row, 224);
  if (!voice) {
    const e = mem(Uint8Array, x.v2_last_error(), 400);
    throw new Error(new TextDecoder().decode(e.slice(0, e.indexOf(0))));
  }
  current = car;
  apply();
  postMessage({ car: car.key });
}

function send() {
  const t = performance.now();
  x.v2_render(voice, out, BLOCK);
  spent += performance.now() - t;
  played += BLOCK / rate * 1000;
  const b = mem(Float32Array, out, 2 * BLOCK).slice();
  player.postMessage(b, [b.buffer]);
}

let healing = false;
async function blocks(n) {
  if (!voice || healing) {
    for (let i = 0; i < n; i++) player.postMessage(new Float32Array(2 * BLOCK));
    return;
  }
  try {
    for (let i = 0; i < n; i++) send();
    const now = performance.now();
    if (now - told > 14) {
      told = now;
      x.v2_status(voice, stat);
      postMessage({ status: mem(Float32Array, stat, 21).slice(), load: spent / played });
      if (tracing && now - traced > 60 && x.v2_scope(voice, trace, 256) === 256) { traced = now; postMessage({ scope: mem(Float32Array, trace, 2048).slice() }); }
      if (played > 1000) { spent *= 0.5; played *= 0.5; }
    }
  } catch (e) {
    // a trap leaves the instance in an unknown state: start over with a new one
    healing = true;
    postMessage({ error: String(e) });
    await fresh();
    if (current) await load(current);
    healing = false;
  }
}

let queue = Promise.resolve();
onmessage = ({ data: m }) => {
  if (m.drive) {
    want.drive = m.drive;
    if (voice) x.v2_set_drive(voice, ...m.drive);
    return;
  }
  queue = queue.then(async () => {
    if (m.wasm) { module = await WebAssembly.compile(m.wasm); await fresh(); postMessage({ ready: true }); }
    if (m.rate) rate = m.rate;
    if (m.port) { player = m.port; player.onmessage = (e) => blocks(e.data); }
    if (m.tracing !== undefined) tracing = m.tracing;
    for (const k of ['view', 'place', 'layers', 'volume', 'open']) if (m[k] !== undefined) want[k] = m[k];
    if (m.car) await load(m.car); else if (voice) apply();
  }).catch((e) => postMessage({ error: String(e.message || e) }));
};
