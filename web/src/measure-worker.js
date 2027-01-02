// How loud is this car?  Runs it silently and answers with the row of numbers the
// playback needs (see v2/voice/src/master.rs).  `n`: how many they are.
// {wasm, id, cfg, n} -> {id, row}
let x = null, chain = Promise.resolve();
onmessage = ({ data: m }) => { chain = chain.then(async () => {
  if (m.wasm) x = (await WebAssembly.instantiate(await WebAssembly.compile(m.wasm), {})).exports;
  const t = new TextEncoder().encode(JSON.stringify(m.cfg) + '\0'), n = m.n, p = x.v2_alloc(t.length), r = x.v2_alloc(8 * n);
  new Uint8Array(x.memory.buffer, p, t.length).set(t);
  const bad = x.v2_calibrate(p, 32000, r), row = bad ? null : Array.from(new Float64Array(x.memory.buffer, r, n));
  x.v2_free(p, t.length); x.v2_free(r, 8 * n); postMessage({ id: m.id, row });
}).catch(() => { x = null; postMessage({ id: m.id, row: null, again: true }); }); };
