// Plays what the worker renders.  Keeps a short store and asks for more in time;
// if it runs dry, the store grows, and shrinks again after a while without trouble.
const BLOCK = 128, FIRST = 0.024, MOST = 0.16;
class Player extends AudioWorkletProcessor {
  constructor() {
    super();
    this.store = [];
    this.at = 0;
    this.have = 0;
    this.asked = 0;
    this.target = FIRST * sampleRate; this.calm = 0; this.old = 0;
    this.gain = 0;
    this.dry = 0;
    this.last = [0, 0];
    this.port.onmessage = ({ data }) => {
      this.source = data.port;
      this.source.onmessage = (e) => { if (e.data === 'new') { this.old = 0; return; } this.store.push(e.data); this.have += BLOCK; this.asked -= BLOCK; };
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
    if (this.calm > 12 * sampleRate && this.target > FIRST * sampleRate) { this.target = Math.max(this.target * 0.85, FIRST * sampleRate); this.calm = 6 * sampleRate; }
    if (this.dry) {
      this.target = Math.min(this.target * 1.35, MOST * sampleRate); this.calm = 0;
      this.port.postMessage({ dry: this.dry, store: this.target / sampleRate });
      this.dry = 0;
    }
    if (this.source) {
      const need = Math.ceil((this.target - this.have - this.asked) / BLOCK);
      if (need > 0) { this.asked += need * BLOCK; this.source.postMessage(need); }
    }
    return true;
  }
}
registerProcessor('player', Player);
