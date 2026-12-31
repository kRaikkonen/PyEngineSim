// The car round the engine: what the pedal, the gears and the road do to the revs.
// The torque curve comes from the simulator's own dyno; the boost from the voice.
const PI = Math.PI, clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const SHIFT = { dct: [0.06, false], single: [0.11, false], at: [0.2, false], manual: [0.3, true], aircraft: [0.3, true] };

export class Car {
  constructor(key, cfg, nm) {
    this.key = key; this.c = cfg; this.nm = nm;
    this.top = cfg.redline_rpm; this.idle = cfg.idle_rpm;
    this.prop = cfg.gearbox_type === 'aircraft';
    this.gears = cfg.gear_ratios.length;
    [this.shiftTime, this.manualBox] = SHIFT[cfg.gearbox_type] || SHIFT.manual;
    this.upAt = Math.min(cfg.upshift_rpm > 0 ? cfg.upshift_rpm : 0.97 * this.top, 0.97 * this.top);
    this.litres = cfg._derived.total_displacement_L;
    this.turbo = cfg.induction === 'turbo' || cfg.induction === 'twincharged';
    this.grip = 0.85 * cfg.tire_mu * cfg.vehicle_mass * 9.81;
    this.on = false; this.starting = 0;
    this.rpm = 0; this.v = 0; this.gear = 0; this.pedal = 0; this.clutch = 1; this.cut = false;
    this.shift = null; this.rest = 0; this.boost = 0;
    this.auto = true;
  }
  torqueAt(rpm) {
    const u = clamp((rpm / this.top - 0.1) / 0.95, 0, 1) * (this.nm.length - 1), i = Math.min(u | 0, this.nm.length - 2);
    return this.nm[i] + (this.nm[i + 1] - this.nm[i]) * (u - i);
  }
  torque(rpm, pedal) {
    const x = rpm / this.top, per = this.litres * 1e-3 / (4 * PI);
    // without its boost a turbo engine is a small engine
    const b = this.c.boost_bar || 0;
    const fed = this.turbo && b > 0 ? (1 + 0.9 * clamp(this.boost, 0, b)) / (1 + 0.9 * b) : 1;
    const full = Math.max(this.torqueAt(rpm), 0) * fed;
    const drag = (1.3e5 + 1.2e5 * x) * per;
    const air = 1 - (1 - pedal) ** (1 + 1.5 * Math.max(0, 1 - x));
    return full * air - drag * (1 - air);
  }
  ratio(g) { return this.c.gear_ratios[g - 1] * this.c.final_drive; }
  rpmIn(g, v = this.v) { return v / this.c.wheel_radius * this.ratio(g) * 30 / PI; }
  start() { if (!this.on) { this.on = true; this.starting = 1.6; } }
  stop() { this.on = false; this.starting = 0; }
  to(g) {
    if (this.shift || this.prop || !this.on || g < 0 || g > this.gears || g === this.gear) return false;
    if (g > 0 && this.rpmIn(g) > 1.03 * this.top) return false;          // it would burst
    if (this.gear === 0 || g === 0) { this.gear = g; this.clutch = g ? 0.15 : 1; return true; }
    this.shift = { to: g, t: 0, from: this.rpm, up: g > this.gear, long: g > this.gear ? this.shiftTime : Math.max(0.22, this.shiftTime) };
    return true;
  }
  /** pedal and brake 0..1 as the driver asks for them */
  step(dt, pedal, brake) {
    const { top, idle, c } = this;
    this.rest += dt;
    const foot = this.shift ? (this.shift.up ? (this.manualBox && this.shift.t < 0.6 * this.shift.long ? 0 : pedal) : (this.shift.t < 0.6 * this.shift.long ? 0.6 : 0)) : pedal;
    this.pedal += clamp(foot - this.pedal, -14 * dt, 11 * dt);
    if (!this.on) {
      this.rpm = Math.max(0, this.rpm - dt * (0.6 * idle + 1.6 * this.rpm));
      if (this.gear) { this.gear = 0; this.clutch = 1; }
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
      this.rpm = s.from + (goal - s.from) * u * u * (3 - 2 * u);
      this.cut = s.up && !this.manualBox && u < 0.85;
      this.clutch = this.manualBox || !s.up ? 0 : 1;
      this.v = Math.max(0, this.v - dt * (0.3 + 9 * brake));
      if (u >= 1) { this.gear = s.to; this.shift = null; this.cut = false; this.clutch = 1; this.rest = 0; }
      this.rpm = clamp(this.rpm, 0, 0.995 * top);
      return;
    }
    const f = this.pedal, wheel = this.gear ? this.rpmIn(this.gear) : 0;
    const road = 0.6 * (c.drag_cda > 0 ? c.drag_cda : 0.68) * this.v ** 2 + 0.014 * c.vehicle_mass * 9.81;
    const slow = 9.5 * brake;
    if (this.gear && !this.prop && (this.clutch < 1 || wheel < 1.1 * idle)) {
      // the clutch slips until car and engine agree
      const go = f > 0.02 && !brake;
      const hold = Math.max(go ? (1.5 + 2.2 * f) * idle : idle, wheel);
      this.rpm += (Math.min(hold, 0.6 * top) - this.rpm) * Math.min(1, dt / 0.12);
      const pull = go ? Math.min(this.torque(this.rpm, f) * this.ratio(this.gear) * 0.9 / c.wheel_radius, this.grip) : 0;
      this.v = Math.max(0, this.v + dt * ((Math.max(pull, 0) - (this.v > 0.1 ? road : 0)) / c.vehicle_mass - slow));
      this.clutch = wheel >= 0.97 * this.rpm && wheel > 1.1 * idle ? 1 : clamp(wheel / this.rpm, 0.1, 0.95);
    } else if (this.gear && !this.prop) {
      const k = this.ratio(this.gear), m = c.vehicle_mass + c.flywheel_inertia * (k / c.wheel_radius) ** 2;
      let t = this.torque(this.rpm, f);
      if (this.rpm >= 0.994 * top) t = Math.min(t, 0);
      const push = Math.min(t * k * 0.9 / c.wheel_radius, this.grip);
      this.v = Math.max(0, this.v + dt * ((push - road) / m - slow));
      this.rpm = this.rpmIn(this.gear);
    } else {
      const load = this.prop ? this.torqueAt(top) * (this.rpm / top) ** 2 : 0;
      const w = this.torque(this.rpm, f) - load;
      this.rpm += w / c.flywheel_inertia * 30 / PI * dt;
      if (f < 0.02 && this.rpm < 1.6 * idle) this.rpm += dt * (w / c.flywheel_inertia * -30 / PI + (idle - this.rpm) / 0.3);
      this.v = Math.max(0, this.v - dt * (road / c.vehicle_mass * (this.v > 0.1 ? 1 : 0) + slow));
    }
    this.rpm = clamp(this.rpm, 0, 0.995 * top);
    if (this.auto && !this.prop && this.gear && this.clutch === 1 && this.rest > 0.35) {
      const up = Math.max(0.36 * top, 1.8 * idle) + (this.upAt - Math.max(0.36 * top, 1.8 * idle)) * clamp(f / 0.8, 0, 1) ** 1.3;
      const lower = this.gear > 1 ? this.rpmIn(this.gear - 1) : Infinity;
      if (this.gear < this.gears && this.rpm > up) this.to(this.gear + 1);
      else if (lower < (f > 0.75 ? 0.78 : f < 0.02 && brake ? 0.72 : 0.33) * top) this.to(this.gear - 1);
    }
  }
  drive() {
    return [this.rpm, this.pedal, this.gear, this.v, this.clutch, this.on && this.starting < 0.95 ? 1 : 0, this.cut ? 1 : 0, 88];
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
      case 6: if (this.t > 1.3) next(); return [0, 0];
      case 7: if (c.v < 9 || this.t > 9) next(); return [0, 0.55];
      case 8: if (c.gear >= 3 && c.rpm > 0.6 * c.top || this.t > 9) next(); return [0.45, 0];
      case 9: if (this.t > 1.5) next(); return [0, 0];
      default: this.part = 5; this.t = 0; return [0, 0];
    }
  }
}
