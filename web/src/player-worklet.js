// Plays what the worker renders.  Keeps a short store and asks for more in time;
// if it runs dry, the store grows, and shrinks again after a while without trouble.
//   page -> player   {port, first}   first = seconds to keep in store to begin with
//   player -> worker number of frames wanted; worker -> player interleaved stereo, or 'new' (another car)
const BLOCK = 128, MOST = 0.16;
class Player extends AudioWorkletProcessor {
  constructor() {
    super();
    this.store = [];
    this.at = 0;
    this.have = 0;
    this.asked = 0;
    this.first = this.target = 0.024 * sampleRate; this.calm = 0; this.old = 0;
    this.gain = 0;
    this.dry = 0;
    this.last = [0, 0];
    this.port.onmessage = ({ data }) => {
      if (data.first) this.first = this.target = data.first * sampleRate;
      this.source = data.port;
      // what comes without having been asked for does not count as an answer: or it
      // would stay in the store, and every car change would make the sound later
      this.source.onmessage = (e) => { if (e.data === 'new') { this.old = 0; return; } const n = e.data.length >> 1; this.store.push(e.data); this.have += n; this.asked = Math.max(0, this.asked - n); };
    };
  }
  process(_, [out]) {
    const l = out[0], r = out[1] || out[0], n = l.length;
    for (let i = 0; i < n; i++) {
      const b = this.store[0];
      if (!b) {
        // dry: glide to silence instead of a click
        if (this.gain > 0) { this.gain = 0; if (this.old > 1.5 * sampleRate) this.dry++; }
        l[i] = this.last[0] *= 0.98;
        r[i] = this.last[1] *= 0.98;
        continue;
      }
      this.gain = Math.min(1, this.gain + 0.004);
      l[i] = this.last[0] = b[this.at] * this.gain;
      r[i] = this.last[1] = b[this.at + 1] * this.gain;
      this.at += 2;
      this.have--;
      if (this.at >= b.length) { this.store.shift(); this.at = 0; }
    }
    this.old += n; this.calm += n;
    if (this.calm > 12 * sampleRate && this.target > this.first) { this.target = Math.max(this.target * 0.85, this.first); this.calm = 6 * sampleRate; }
    if (this.dry) {
      this.target = Math.min(this.target * 1.35, MOST * sampleRate); this.calm = 0;
      this.port.postMessage({ dry: this.dry, store: this.target / sampleRate });
      this.source?.postMessage({ dry: this.dry });
      this.dry = 0;
    }
    if (this.source) {
      const need = this.target - this.have - this.asked;
      if (need >= BLOCK / 2) { this.asked += need; this.source.postMessage(need); }
    }
    return true;
  }
}
registerProcessor('player', Player);
