// The car round the engine: what the pedal, the gears and the road do to the revs.
// The torque curve comes from the simulator's own dyno; the boost from the voice.
const PI = Math.PI, clamp = (x, a, b) => Math.min(b, Math.max(a, x));
/** how long the drive is away in an up-shift (s), and how a box of this kind behaves */
export const BOX = {
  dct: { up: 0.07, down: 0.2, foot: false, guard: true }, single: { up: 0.16, down: 0.26, foot: false, guard: true }, seq: { up: 0.035, down: 0.12, foot: false, guard: true },
  at: { up: 0.24, down: 0.3, foot: false, guard: true }, manual: { up: 0.34, down: 0.34, foot: true, guard: false }, aircraft: { up: 0.3, down: 0.3, foot: true, guard: true },
};

export class Car {
  constructor(key, cfg, nm, mods = {}) {
    this.key = key; this.c = cfg; this.nm = nm;
    this.top = cfg.redline_rpm; this.idle = cfg.idle_rpm;
    this.prop = cfg.gearbox_type === 'aircraft';
    this.gears = cfg.gear_ratios.length;
    this.kind = this.prop ? 'aircraft' : cfg.open_cockpit && cfg.straight_cut && cfg.gearbox_type !== 'manual' || cfg.straight_cut && cfg.gearbox_type === 'single' && !cfg.has_cat ? 'seq' : BOX[cfg.gearbox_type] ? cfg.gearbox_type : 'manual';
    this.box = BOX[this.kind]; this.stutter = !!mods.stutter;
    this.upAt = Math.min(cfg.upshift_rpm > 0 ? cfg.upshift_rpm : 0.97 * this.top, 0.97 * this.top);
    this.litres = cfg._derived.total_displacement_L;
    this.turbo = cfg.induction === 'turbo' || cfg.induction === 'twincharged'; this.diesel = cfg.injection === 'diesel';
    this.grip = 0.85 * cfg.tire_mu * cfg.vehicle_mass * 9.81;
    // the limiter takes the fuel (or the spark) away at the redline and gives it back this much lower
    this.back = this.diesel ? 0.01 * this.top : clamp(0.018 * this.top, 70, 190); this.pause = cfg.open_cockpit ? 0.022 : cfg.has_cat ? 0.07 : 0.045;
    this.on = false; this.starting = 0;
    this.rpm = 0; this.v = 0; this.gear = 0; this.pedal = 0; this.clutch = 1; this.cut = false; this.limit = 0; this.holding = false;
    this.shift = null; this.next = null; this.rest = 0; this.boost = 0; this.eager = 0; this.over = 0; this.broken = false;
    this.auto = true; this.neutral = false; this.events = []; this.coolant = 84; this.fan = false;
  }
  tell(what, more) { this.events.push([what, more]); }
  torqueAt(rpm) {
    const u = clamp((rpm / this.top - 0.1) / 0.95, 0, 1) * (this.nm.length - 1), i = Math.min(u | 0, this.nm.length - 2);
    return this.nm[i] + (this.nm[i + 1] - this.nm[i]) * (u - i);
  }
  drag(rpm) { const x = rpm / this.top; return (1.3e5 + 1.2e5 * x) * this.litres * 1e-3 / (4 * PI); }
  torque(rpm, pedal) {
    const x = rpm / this.top;
    // without its boost a turbo engine is a small engine
    const b = this.c.boost_bar || 0;
    const fed = this.turbo && b > 0 ? (1 + 0.9 * clamp(this.boost, 0, b)) / (1 + 0.9 * b) : 1;
    const full = Math.max(this.torqueAt(rpm), 0) * fed;
    const air = 1 - (1 - pedal) ** (1 + 1.5 * Math.max(0, 1 - x));
    return full * air - this.drag(rpm) * (1 - air);
  }
  ratio(g) { return this.c.gear_ratios[g - 1] * this.c.final_drive; }
  rpmIn(g, v = this.v) { return v / this.c.wheel_radius * this.ratio(g) * 30 / PI; }
  start() { if (!this.on) { this.on = true; this.starting = 1.6; this.broken = false; this.over = 0; this.neutral = false; } }
  /** an automatic pulls away by itself once the gas is pressed, unless the lever was put in neutral */
  pull(pedal) { if (this.auto && !this.prop && !this.gear && !this.neutral && pedal > 0.04) this.to(1); }
  stop() { this.on = false; this.starting = 0; this.cut = false; this.limit = 0; }
  to(g) {
    if (this.prop || !this.on || this.starting > 0 || g < 0 || g > this.gears || g === this.gear) return false;
    if (this.shift) { if (!this.auto) this.next = g; return false; }
    if (g > 0) {
      const r = this.rpmIn(g) / this.top;
      if (r > 1.02 && g < (this.gear || 99)) {
        // a box with a computer will not do it; a hand on a lever can
        if (this.box.guard || r > 1.45) { this.tell('locked', Math.round(this.rpmIn(g))); return false; }
        this.tell('over', Math.round(this.rpmIn(g)));
      }
    }
    if (this.gear === 0 || g === 0) { this.gear = g; this.neutral = !g; this.clutch = g ? 0.15 : 1; return true; }
    const up = g > this.gear; this.shift = { to: g, t: 0, from: this.rpm, up, long: up ? this.box.up : Math.max(this.box.down, (this.rpmIn(g) - this.rpm) / this.top * 0.45) }; this.tell(up ? 'up' : 'down', this.kind);
    return true;
  }
  /** the rev limiter: bounces between the redline and a little below it */
  limiter(dt, at = this.top, back = this.back) {
    if (this.limit > 0) { this.limit -= dt; if (this.limit <= 0) this.limit = this.rpm > at - back ? 0.004 : 0; } else if (this.rpm >= at) { this.limit = this.pause; this.tell('limit'); }
    return this.limit > 0;
  }
  /** pedal and brake 0..1 as the driver asks for them */
  step(dt, pedal, brake) {
    const { top, idle, c } = this, box = this.box;
    this.rest += dt;
    // the water warms while the car stands and works; the thermostat and the air of the road hold it, else the fan comes in
    if (this.coolant > 97) this.fan = true; else if (this.coolant < 93) this.fan = false;
    this.coolant += dt * (this.on ? (0.1 + 0.9 * this.pedal * this.rpm / top) * 0.9 - (this.fan ? 0.5 : 0) - Math.max(0, this.coolant - 86) * (0.004 + 0.004 * this.v) : (70 - this.coolant) * 0.002);
    // (who floors it gets a lower gear under power: the engine pulls itself up to the new revs; else a short dab of gas)
    const foot = this.shift ? (this.shift.up ? (box.foot && this.shift.t < 0.62 * this.shift.long ? 0 : pedal) : pedal > 0.5 ? pedal : (this.shift.t < 0.6 * this.shift.long ? 0.7 : 0)) : pedal;
    this.pedal += clamp(foot - this.pedal, -22 * dt, 20 * dt); this.eager = pedal > this.eager ? pedal : Math.max(0, this.eager - dt / 5); this.holding = false;
    if (!this.on) {
      this.rpm = Math.max(0, this.rpm - dt * (0.6 * idle + (this.broken ? 9 : 1.6) * this.rpm)); this.cut = false;
      if (this.gear) { this.gear = 0; this.clutch = 1; } this.shift = null;
      this.v = Math.max(0, this.v - dt * (1 + 8 * brake));
      return;
    }
    if (this.starting > 0) {
      const t = 1.6 - this.starting;
      this.starting -= dt;
      if (t < 0.7) this.rpm += (clamp(0.27 * idle, 120, 280) * (1 + 0.12 * Math.sin(31 * t)) - this.rpm) * Math.min(1, dt / 0.05);
      else this.rpm += (1.45 * idle - this.rpm) * Math.min(1, dt / 0.1);
      this.pedal = 0;
      return;
    }
    if (this.shift) {
      const s = this.shift;
      s.t += dt;
      const u = Math.min(1, s.t / s.long), goal = this.rpmIn(s.to);
      this.rpm = s.from + (Math.max(goal, idle) - s.from) * u * u * (3 - 2 * u); // (at a standstill the clutch stays open)
      this.cut = s.up && !box.foot && this.kind !== 'at' && u < 0.85;
      this.clutch = box.foot || !s.up ? 0 : 1;
      // dragged up to speed by the wheels: the car jerks
      const jerk = !s.up && goal > top ? 5 : 0; this.v = Math.max(0, this.v - dt * (0.3 + 9 * brake + jerk));
      if (u >= 1) { this.gear = s.to; this.shift = null; this.cut = false; this.clutch = 1; this.rest = 0; if (this.next !== null) { const n = this.next; this.next = null; this.to(n); } }
      this.hurt(dt); return;
    }
    const f = this.pedal, wheel = this.gear ? this.rpmIn(this.gear) : 0; this.cut = false;
    const road = 0.6 * (c.drag_cda > 0 ? c.drag_cda : 0.68) * this.v ** 2 + 0.014 * c.vehicle_mass * 9.81;
    const slow = 9.5 * brake;
    if (this.stutter && this.gear <= 1 && !this.prop && f > 0.6 && brake > 0.3 && this.v < 1.5) {
      // two-step: standing still, flat out, the spark cut in and out: the stutter before a launch
      const at = clamp(0.52 * top, 2.2 * idle, 5200); if (!this.gear) this.gear = 1; this.holding = true; this.clutch = 0; this.v = Math.max(0, this.v - 9 * dt);
      this.cut = this.limiter(dt, at, 0.05 * at); const t = this.cut ? -1.6 * this.drag(this.rpm) : this.torque(this.rpm, f) * 0.55; this.rpm = Math.max(0.8 * idle, this.rpm + t / c.flywheel_inertia * 30 / PI * dt); return;
    }
    if (this.gear && !this.prop && (this.clutch < 1 || wheel < 1.1 * idle)) {
      // The clutch slips until car and engine agree; flat out the tyres do as well.  Off at `bite`, and from there
      // the revs climb all the way to where the slip ends (`meet`), instead of hanging until the car has caught up.
      const go = f > 0.02 && !brake, low = 1.5 * idle, bite = low + f ** 1.5 * Math.max(0, 0.42 * top - low), meet = bite * (1.35 + 0.85 * f * f);
      const hold = go ? Math.max(wheel, bite + wheel * (1 - bite / meet)) : Math.max(idle, wheel);
      this.rpm += (hold - this.rpm) * Math.min(1, dt / 0.07);
      const pull = go ? Math.min(this.torque(this.rpm, f) * this.ratio(this.gear) * 0.9 * (this.kind === 'at' ? 1.35 : 1) / c.wheel_radius, this.grip) : 0;
      this.v = Math.max(0, this.v + dt * ((Math.max(pull, 0) - (this.v > 0.1 ? road : 0)) / c.vehicle_mass - slow));
      this.clutch = wheel >= 0.97 * this.rpm && wheel > 1.1 * idle ? 1 : clamp(wheel / this.rpm, 0.1, 0.95);
    } else if (this.gear && !this.prop) {
      const k = this.ratio(this.gear), m = c.vehicle_mass + c.flywheel_inertia * (k / c.wheel_radius) ** 2; this.cut = this.limiter(dt) && f > 0.05;
      const t = this.cut || this.rpm > top ? -this.drag(this.rpm) * (1 + 3 * Math.max(0, this.rpm / top - 1)) : this.torque(this.rpm, f);
      const push = clamp(t * k * 0.9 / c.wheel_radius, -this.grip, this.grip);
      this.v = Math.max(0, this.v + dt * ((push - road) / m - slow));
      // the drive line is a spring: the limiter shakes the revs more than the car
      this.sag = (this.sag || 0) + ((this.cut ? -this.back * 1.15 : 0) - (this.sag || 0)) * Math.min(1, dt / 0.028); this.rpm = this.rpmIn(this.gear) + this.sag;
    } else {
      // Free of its load: the clutch and the shaft behind it turn along, the manifold has to fill first, and the
      // computer holds back.  An LFA takes 0.6 s from idle to 9000 (Lexus), half of what its torque would do.
      // (a turbo engine without boost is as slow as that already)
      const load = this.prop ? this.torqueAt(top) * (this.rpm / top) ** 2 : 0, free = this.prop || this.turbo ? 1 : c.open_cockpit ? 0.75 : 0.5;
      this.cut = this.limiter(dt) && f > 0.05; let w = (this.cut ? -1.5 * this.drag(this.rpm) : this.torque(this.rpm, f)) - load; if (w > 0) w *= free;
      this.rpm += w / c.flywheel_inertia * 30 / PI * dt;
      if (f < 0.02 && this.rpm < 1.6 * idle) this.rpm += dt * (w / c.flywheel_inertia * -30 / PI + (idle - this.rpm) / 0.3);
      this.v = Math.max(0, this.v - dt * (road / c.vehicle_mass * (this.v > 0.1 ? 1 : 0) + slow)); this.rpm = Math.min(this.rpm, 1.01 * top);
    }
    this.hurt(dt); if (!this.on) return;
    // (nor does it stay in a high gear with the clutch slipping)
    if (this.auto && !this.prop && this.gear && (this.clutch === 1 || this.gear > 1) && this.rest > (this.kind === 'seq' && pedal > 0.75 ? 0.05 : 0.35)) {
      const low = Math.max(0.36 * top, 1.8 * idle), up = low + (this.upAt - low) * clamp(Math.max(f, this.eager) / 0.8, 0, 1) ** 1.3;
      const lower = this.gear > 1 ? this.rpmIn(this.gear - 1) : Infinity, flat = Math.max(f, pedal);
      // off the gas it keeps the gear, so that the overrun can be heard; only a calm driver is shifted up
      if (this.clutch === 1 && this.gear < this.gears && this.rpm > up && (f > 0.06 || this.rpm > 0.985 * top || this.eager < 0.04)) this.to(this.gear + 1);
      // floored: straight into the gear that pulls, not one after the other (only a racing box has to go through them)
      else if (lower < (flat > 0.75 ? 0.78 : f < 0.02 && brake ? 0.72 : 0.33) * top) { let g = this.gear - 1; if (this.kind !== 'seq') while (g > 1 && flat > 0.75 && this.rpmIn(g - 1) < 0.72 * top) g--; this.to(g); }
    }
  }
  /** beyond the redline the valves float; well beyond it something breaks */
  hurt(dt) {
    const x = this.rpm / this.top; if (x > 1.18) this.over += dt * (x - 1.18) * 14; else this.over = Math.max(0, this.over - dt * 0.2);
    if (this.over > 1) { this.broken = true; this.tell('blown', Math.round(this.rpm)); this.stop(); this.shift = null; this.over = 0; } this.rpm = clamp(this.rpm, 0, 1.45 * this.top);
  }
  drive() {
    return [this.rpm, this.pedal, this.gear, this.v, this.clutch, this.on && this.starting < 0.95 ? 1 : 0, this.cut ? (this.shift ? 1 : 2) : 0, this.coolant];
  }
}

/** A lap of the pedals for whoever only wants to listen. */
export class Demo {
  constructor(car) { this.car = car; this.t = 0; this.part = 0; car.start(); }
  step(dt) {
    const c = this.car, free = c.gear === 0;
    this.t += dt;
    const next = () => { this.part++; this.t = 0; };
    switch (this.part) {
      case 0: if (this.t > 3.6) next(); return [0, 0];
      case 1: case 3: if (c.rpm > (this.part === 1 ? 0.5 : 0.75) * c.top || this.t > 1.4) next(); return [0.85, 0];
      case 2: case 4: if (this.t > 1.5) next(); return [0, 0];
      case 5: if (free && !c.prop) { c.auto = true; c.to(1); } if (c.gear >= Math.min(4, c.gears) && c.rpm > 0.93 * c.top || this.t > 26) next(); return [1, 0];
      case 6: if (this.t > 2.2) next(); return [0, 0];
      case 7: if (c.v < 9 || this.t > 9) next(); return [0, 0.55];
      case 8: if (c.gear >= 3 && c.rpm > 0.6 * c.top || this.t > 9) next(); return [0.45, 0];
      case 9: if (this.t > 1.5) next(); return [0, 0];
      default: this.part = 5; this.t = 0; return [0, 0];
    }
  }
}
/** Short plays of one sound each: [pedal, brake] over time; null when over. */
export const PLAYS = {
  locked: (c, t) => { if (t < 0.03) { c.auto = false; c.asked = false; c.gear = Math.min(3, c.gears); c.clutch = 1; c.v = 1.22 * c.top / (c.ratio(c.gear - 1) * 30 / PI) * c.c.wheel_radius; } if (t > 0.9 && !c.asked) { c.asked = true; c.to(c.gear - 1); } return t > 4 ? null : t < 0.8 ? [0.6, 0] : [0, 0]; },
  limit: (c, t) => (t > 3.2 ? null : t < 0.05 && c.gear ? (c.to(0), [0, 0]) : [1, 0]), pops: (c, t) => (t > 5.2 ? null : [t % 1.7 < 0.75 ? 1 : 0, 0]), stutter: (c, t) => (t < 0.1 && c.v > 1.5 ? (c.v = 0, [0, 1]) : t > 3.6 ? t > 5 ? null : [1, 0] : [1, 1]),
  flutter: (c, t) => { if (t < 0.03) { c.v = Math.max(c.v, 0.5 * c.top / (c.ratio(Math.min(3, c.gears)) * 30 / PI) * c.c.wheel_radius); c.gear = Math.min(3, c.gears); c.clutch = 1; c.auto = false; } return t > 5.4 ? null : t < 2.3 || t > 3.9 && t < 4.5 ? [1, 0] : [0, 0]; },
  shift: (c, t) => { if (t < 0.03) { c.auto = true; if (!c.gear) c.to(1); } return t > 7.5 ? null : [1, 0]; }, cam: (c, t) => { if (t < 0.03) { c.auto = false; c.gear = Math.min(2, c.gears); c.v = 0.4 * c.top / (c.ratio(c.gear) * 30 / PI) * c.c.wheel_radius; c.clutch = 1; } return t > 4.5 || c.rpm > 0.985 * c.top ? null : [1, 0]; },
};
