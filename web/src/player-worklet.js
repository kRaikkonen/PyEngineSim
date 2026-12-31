// Plays what the worker renders.  Keeps a short store and asks for more in time;
// if it ever runs dry, the store grows.
const BLOCK = 256;
class Player extends AudioWorkletProcessor {
  constructor() {
    super();
    this.store = [];
    this.at = 0;
    this.have = 0;
    this.asked = 0;
    this.target = 0.040 * sampleRate;
    this.gain = 0;
    this.dry = 0;
    this.last = [0, 0];
    this.port.onmessage = ({ data }) => {
      this.source = data.port;
      this.source.onmessage = (e) => { this.store.push(e.data); this.have += BLOCK; this.asked -= BLOCK; };
    };
  }
  process(_, [out]) {
    const l = out[0], r = out[1] || out[0], n = l.length;
    for (let i = 0; i < n; i++) {
      const b = this.store[0];
      if (!b) {
        // dry: glide to silence instead of a click
        if (this.gain > 0 && i === 0) this.dry++;
        this.gain = 0;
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
    if (this.dry) {
      this.target = Math.min(this.target * 1.4, 0.2 * sampleRate);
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
