// Shows the engine: light, camera, taking apart, looking through, picking.
import { T, TAU, v3, clamp, ghost, lathe, box } from './kit.js';
import { engine } from './build.js';

const HOUSING = new Set(['block', 'crankcase', 'head', 'valvecover', 'pan', 'ports', 'housing', 'endplate', 'airbox', 'muffler', 'cat', 'gpf', 'dpf', 'tank', 'timingcover', 'heatshield', 'shroud', 'nose', 'gearcase', 'barrel', 'liner']);
// what goes up and down and round inside: the line drawing lays it over all that stands in front of it
const CORE = new Set(['piston', 'rings', 'pin', 'clip', 'rod', 'rodcap', 'rodbearing', 'rodbolt', 'crank', 'rotor', 'apexseal', 'rotorgear', 'eshaft']);
const FINE = new Set([...HOUSING, 'radiator', 'intercooler', 'heatercore', 'airfilter']);
const OWN = new Set(['block', 'crankcase', 'barrel', 'housing', 'endplate', 'head', 'valvecover', 'pan', 'crank', 'eshaft', 'exhaustmanifold', 'intakemanifold', 'turbine', 'turbohousing', 'compressor', 'chra', 'impeller', 'supercharger', 'rotors', 'throttle', 'trumpet', 'carb', 'timingcover', 'liner', 'piston', 'alternator', 'accomp', 'pspump', 'waterpump', 'serpbelt']);
const ease = (t) => (t <= 0 ? 0 : t >= 1 ? 1 : t * t * t * (t * (6 * t - 15) + 10));

function studio(r) {
  const s = new T.Scene(), add = (w, h, x, y, z, v) => { const m = new T.Mesh(new T.PlaneGeometry(w, h), new T.MeshBasicMaterial({ color: new T.Color(v, v, v), side: T.DoubleSide })); m.position.set(x, y, z); m.lookAt(0, 0, 0); s.add(m); };
  s.add(new T.Mesh(new T.SphereGeometry(12, 24, 16), new T.ShaderMaterial({ side: T.BackSide, vertexShader: 'varying float h;void main(){h=normalize(position).y;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}', fragmentShader: 'varying float h;void main(){vec3 c=mix(vec3(.11,.115,.13),vec3(.62,.66,.72),smoothstep(-.25,.9,h));c=mix(c,vec3(.05),smoothstep(-.02,-.5,h));gl_FragColor=vec4(c,1.);}' })));
  add(7, 2.2, 0, 7, 1, 7); add(1.4, 6, -7, 2, 3, 6); add(1.0, 6, 7, 2, -3, 5); add(5, 1, 2, 2.5, 8, 3.2); add(5, 0.8, -2, 1.5, -8, 2.5); add(8, 0.25, 0, 0.3, 7, 1.5);
  const p = new T.PMREMGenerator(r), t = p.fromScene(s, 0.02).texture; p.dispose(); return t;
}

/** Line drawing: what bends or jumps in the picture of directions and distances becomes a stroke.  Picture a holds
    what hangs on the engine, picture b the housings, faint, and over them the moving inside (its distances are negative there): that is
    laid over everything and has a little light of its own. */
class Lines {
  constructor(r) {
    this.r = r; const rt = (samples) => new T.WebGLRenderTarget(4, 4, { type: T.HalfFloatType, samples, minFilter: T.NearestFilter, magFilter: T.NearestFilter }); this.a = rt(4); this.b = rt(4);
    this.m = new T.ShaderMaterial({ side: T.DoubleSide, uniforms: { sign: { value: 1 } }, vertexShader: 'varying vec3 n;varying float d;void main(){vec4 p=vec4(position,1.);vec3 m=normal;\n#ifdef USE_INSTANCING\np=instanceMatrix*p;m=mat3(instanceMatrix)*m;\n#endif\np=modelViewMatrix*p;n=normalMatrix*m;d=-p.z;gl_Position=projectionMatrix*p;}', fragmentShader: 'uniform float sign;varying vec3 n;varying float d;void main(){vec3 q=normalize(n);gl_FragColor=vec4(gl_FrontFacing?q:-q,d*sign);}' });
    this.q = new T.Mesh(new T.PlaneGeometry(2, 2), new T.ShaderMaterial({ depthTest: false, depthWrite: false, transparent: true, uniforms: { a: { value: null }, b: { value: null }, core: { value: 0 }, px: { value: new T.Vector2() }, ink: { value: new T.Color(1, 1, 1) }, dim: { value: 0.3 } }, vertexShader: 'varying vec2 u;void main(){u=uv;gl_Position=vec4(position.xy,0.,1.);}',
      fragmentShader: `uniform sampler2D a,b;uniform vec2 px;uniform vec3 ink;uniform float dim,core;varying vec2 u;
vec4 at(sampler2D t,vec2 p,float s){vec4 q=texture2D(t,p);return q.a*s>0.?vec4(q.xyz,q.a*s):vec4(0.);}
float line(sampler2D t,float s){vec4 c=at(t,u,s),l=at(t,u-vec2(px.x,0.),s),r=at(t,u+vec2(px.x,0.),s),o=at(t,u+vec2(0.,px.y),s),w=at(t,u-vec2(0.,px.y),s);
float any=max(c.a,max(max(l.a,r.a),max(o.a,w.a)));if(any<=0.)return 0.;float far=1e3,z=c.a>0.?c.a:far;
#define Z(q) (q.a>0.?q.a:far)
float e=max(0.,Z(l)+Z(r)-2.*z)+max(0.,Z(o)+Z(w)-2.*z);float j=smoothstep(.006,.02,e/min(z,min(min(Z(l),Z(r)),min(Z(o),Z(w)))));
float k=length(l.xyz-r.xyz)+length(o.xyz-w.xyz);return max(j,.75*smoothstep(.28,.8,k));}
void main(){float x=max(line(a,1.),dim*line(b,1.));vec3 k=ink;
if(core>0.){vec4 q=texture2D(b,u);float in_=q.a<0.?1.:0.,s=line(b,-1.);x*=mix(1.,.38,in_*core);
float body=in_*(.09+.26*pow(1.-min(1.,abs(q.z)),1.4));float y=core*max(s,body);k=mix(ink,mix(ink,vec3(1.),.62),y>x?s:0.);x=max(x,y);}
gl_FragColor=vec4(k,x);}` })); this.s = new T.Scene(); this.s.add(this.q); this.c = new T.Camera(); this.q.frustumCulled = false;
  }
  draw(scene, cam, roots, near, core, w, h) { // what is laid over the picture is not drawn with the pen
    const r = this.r, W = Math.round(w), H = Math.round(h); for (const t of [this.a, this.b]) if (t.width !== W || t.height !== H) t.setSize(W, H);
    const hid = [], pass = (t, keep, over) => { for (const q of roots) q.traverse((o) => { if (o.userData.id && o.visible && !keep(o)) { o.visible = false; hid.push(o); } }); r.setRenderTarget(t); r.setClearColor(0, 0); if (over) { r.clearDepth(); r.autoClear = false; this.m.uniforms.sign.value = -1; } else r.clear(); r.render(scene, cam); r.autoClear = true; this.m.uniforms.sign.value = 1; for (const o of hid.splice(0)) o.visible = true; };
    const old = scene.overrideMaterial, env = scene.environment; scene.overrideMaterial = this.m; scene.environment = null; const inside = (o) => !!core && CORE.has(o.userData.id); pass(this.a, (o) => near(o) && !inside(o)); pass(this.b, (o) => !near(o) && !inside(o)); if (core) pass(this.b, inside, true); scene.overrideMaterial = old; scene.environment = env; r.setRenderTarget(null); r.setClearColor(0, 0);
    const u = this.q.material.uniforms; u.a.value = this.a.texture; u.b.value = this.b.texture; u.core.value = core; u.px.value.set(1 / W, 1 / H); r.render(this.s, this.c);
  }
}

export class EngineView {
  constructor(canvas) {
    this.el = canvas; const small = Math.min(screen.width, screen.height) < 500; this.small = small;
    this.r = new T.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'high-performance' }); this.r.toneMapping = T.ACESFilmicToneMapping; this.r.toneMappingExposure = 1.05;
    this.scene = new T.Scene(); this.scene.environment = studio(this.r); this.scene.environmentIntensity = 1.25;
    const sun = new T.DirectionalLight(0xffffff, 1.7); sun.position.set(-2, 4, 3); this.scene.add(sun); const rim = new T.DirectionalLight(0xdfe8ff, 0.9); rim.position.set(3, 1.5, -4); this.scene.add(rim);
    this.cam = new T.PerspectiveCamera(26, 1, 0.01, 60); this.yaw = innerWidth < 560 && innerHeight > innerWidth ? -0.95 : -0.62; this.pitch = 0.3; this.zoom = 1; this.open = 0; this.goal = 0; this.deg = 0; this.heat = 0.1; this.see = true; this.sel = null; this.inset = [0, 0, 0, 0]; this.look = v3(); this.size = 0.5; this.burstT = -1; this.extra = new T.Group(); this.scene.add(this.extra);
    this.still = matchMedia('(prefers-reduced-motion: reduce)'); this.tier = 0; this.mean = 1 / 60; this.since = -2; this.owed = 0; this.spare = 0;
    this.hand();
  }
  hand() {
    const el = this.el, P = new Map(); let moved = 0, pinch = 0;
    el.addEventListener('pointerdown', (e) => { el.focus?.(); P.set(e.pointerId, [e.clientX, e.clientY]); moved = 0; if (this.grab?.(e)) { P.delete(e.pointerId); return; } try { el.setPointerCapture(e.pointerId); } catch { /* gone */ } });
    el.addEventListener('pointermove', (e) => {
      if (this.drag?.(e)) return; const a = P.get(e.pointerId); if (!a) { if (e.pointerType === 'mouse') this.hover?.(e); return; }
      const dx = e.clientX - a[0], dy = e.clientY - a[1]; moved += Math.abs(dx) + Math.abs(dy); a[0] = e.clientX; a[1] = e.clientY;
      if (P.size === 1) { this.yaw -= dx * 0.006; this.pitch = clamp(this.pitch + dy * 0.005, -0.9, 1.45); this.touched = performance.now(); }
      else { const [p, q] = [...P.values()], d = Math.hypot(p[0] - q[0], p[1] - q[1]); if (pinch) this.zoom = clamp(this.zoom * pinch / d, 0.12, 3); pinch = d; }
    });
    const up = (e) => { if (this.drop?.(e)) return; const was = P.delete(e.pointerId); if (P.size < 2) pinch = 0; if (was && moved < 6 && e.type === 'pointerup') this.pick(e.clientX, e.clientY); };
    el.addEventListener('pointerup', up); el.addEventListener('pointercancel', up);
    el.addEventListener('wheel', (e) => { e.preventDefault(); this.zoom = clamp(this.zoom * Math.exp(e.deltaY * 0.0011), 0.12, 3); }, { passive: false });
  }
  ray(x, y) { const b = this.el.getBoundingClientRect(), R = new T.Raycaster(); R.setFromCamera(new T.Vector2((x - b.left) / b.width * 2 - 1, 1 - (y - b.top) / b.height * 2), this.cam); return R; }
  pick(x, y) {
    if (!this.kit) return; const R = this.ray(x, y), hit = R.intersectObject(this.kit.root, true).concat(R.intersectObject(this.extra, true)).filter((h) => h.object.visible && h.object.userData.id).sort((a, b) => a.distance - b.distance);
    const first = hit.find((h) => h.object.material === h.object.userData.solid && !h.object.material.transparent) || hit[0]; this.onpick?.(first ? first.object.userData.id : null);
  }
  set(key, cfg, paint, dark) {
    this.kit && (this.scene.remove(this.kit.root), this.kit.dispose()); this.sel = null; this.target = null; this.held = null; this.litFor = 0;
    const { s, kit } = engine(key, cfg, paint, this.small ? 0.6 : 1); this.s = s; this.kit = kit; this.cfg = cfg; this.scene.add(kit.root);
    this.glass = ghost(dark ? 0xffffff : 0x20242a, dark ? 1 : 0.85); this.dim = ghost(dark ? 0xffffff : 0x20242a, dark ? 0.28 : 0.3);
    const lifts = kit.nodes.map((n) => n.lift.length()), far = Math.max(...lifts, 1e-6); kit.nodes.forEach((n, i) => { n.rank = lifts[i] / far; });
    this.tick({ dt: 0, rpm: 0, thr: 0, load: 0, fire: false, shaft: 0, starter: 0, boost: 0 });
    // what has to fit in the picture: the corners of the box round every part, closed and taken apart.
    // 0 and 1: the engine and what hangs on it; 2: the engine itself, for a narrow picture; 3 and 4: with all that stands round it
    const sets = [[], [], [], [], []], all = [], own = new T.Box3(), q = v3(), lift = v3(); this.pose(0); kit.root.updateMatrixWorld(true);
    for (const n of kit.nodes) { const b = new T.Box3(); n.g.traverse((o) => { if (!o.geometry) return; if (o.isInstancedMesh) o.computeBoundingBox(); else o.geometry.computeBoundingBox(); b.union((o.isInstancedMesh ? o.boundingBox : o.geometry.boundingBox).clone().applyMatrix4(o.matrixWorld)); }); if (b.isEmpty()) continue; all.push([n, b]); if (OWN.has(n.id)) own.union(b); } own.expandByScalar(0.03);
    for (const [n, b] of all) {
      const far = kit.far?.has(n.id), near = !far && own.containsPoint(b.getCenter(q)); lift.copy(n.lift).applyQuaternion(n.g.parent.quaternion);
      for (let i = 0; i < 8; i++) { q.set(i & 1 ? b.max.x : b.min.x, i & 2 ? b.max.y : b.min.y, i & 4 ? b.max.z : b.min.z); const at = [q.x, q.y, q.z], off = [q.x + lift.x, q.y + lift.y, q.z + lift.z]; sets[3].push(...at); sets[4].push(...at, ...off); if (!far) { sets[0].push(...at); sets[1].push(...at, ...off); } if (near) { own.clampPoint(q, q); sets[2].push(q.x, q.y, q.z); } }
    }
    if (!sets[2].length) sets[2] = sets[0]; this.fit = sets.map((p) => { const b = new T.Box3().setFromArray(p); return { p, c: b.getCenter(v3()), h: b.getSize(v3()).multiplyScalar(0.5) }; }); this.skin();
  }
  /** take it apart and put it together again */
  burst(turn = this.still.matches ? 0 : 1.26) { const [yaw, pitch] = this.best(); this.yaw = yaw + turn; this.pitch = pitch; this.zoom = 1; this.burstT = turn ? 0 : -1; } // (it turns by as much while it comes together; 0: only the view)
  pose(o) { for (const n of this.kit.nodes) { const t = ease(clamp(o * 1.9 - 0.9 * (1 - n.rank), 0, 1)); n.g.position.copy(n.lift).multiplyScalar(t); } }
  /** is this part chosen? (a choice is a list of part names) */
  has(id) { return !!this.sel?.includes(id); }
  /** make parts glow for a moment: something just happened in them */
  flash(ids, sec = 1.6) { this.lit = ids; this.litFor = sec; if (this.kit) this.skin(); }
  /** every part there is in this engine */
  ids() { const q = new Set(); for (const r of [this.kit.root, this.extra]) r.traverse((o) => { if (o.userData.id) q.add(o.userData.id); }); return q; }
  choose(ids) { this.sel = ids; this.skin(); this.near(); }
  near() {
    if (!this.sel) { this.target = this.held || null; return; } const b = new T.Box3(), q = new T.Box3(); this.kit.root.updateMatrixWorld(true);
    for (const r of [this.kit.root, this.extra]) r.traverse((o) => { if (!this.has(o.userData.id) || !o.geometry) return; if (o.isInstancedMesh) o.computeBoundingBox(); else if (!o.geometry.boundingBox) o.geometry.computeBoundingBox(); b.union(q.copy(o.isInstancedMesh ? o.boundingBox : o.geometry.boundingBox).applyMatrix4(o.matrixWorld)); });
    if (b.isEmpty()) { this.target = null; return; } const least = this.fit[0].h.length() * 0.3, h = b.getSize(v3()).multiplyScalar(0.55); h.set(Math.max(h.x, least), Math.max(h.y, least * 0.7), Math.max(h.z, least)); this.target = { c: b.getCenter(v3()), h };
  }
  skin() {
    const glassy = this.see && this.open < 0.45, sel = this.sel, lit = this.litFor > 0 ? this.lit : null; this.was = glassy + '|' + sel; this.glow ??= new T.MeshStandardMaterial({ color: 0xffd23a, emissive: 0xffb400, emissiveIntensity: 1.1, roughness: 0.4 });
    const each = (o) => { const u = o.userData; if (!u.id || !u.solid) return; o.visible = this.around || !this.kit.far?.has(u.id) || this.has(u.id); o.material = lit?.includes(u.id) ? this.glow : sel ? (this.has(u.id) ? u.solid : this.dim) : glassy && HOUSING.has(u.id) ? this.glass : u.solid; o.renderOrder = o.material === u.solid && !u.solid.transparent ? 0 : 2; };
    this.kit.root.traverse(each); this.extra.traverse(each);
  }
  tick(s) { const q = { ...s, deg: this.deg, open: this.open, heat: this.heat }; for (const f of this.kit.ticks) f(q); }
  /** the pen: phosphor, and amber for a part that was picked */
  tint(u, sel) { u.dim.value = sel ? 0.22 : 0.34; if (sel) u.ink.value.setRGB(1, 0.69, 0.18); else u.ink.value.setRGB(0.42, 0.95, 0.83); }
  /** the three directions of a camera that looks from there: to the right, up, back */
  way(yaw, pitch) { const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch), dir = v3(sy * cp, sp, cy * cp), right = v3(cy, 0, -sy); return [right, dir.clone().cross(right), dir]; }
  /** the nearest place from which no corner is cut off: [to the right, up, back] from the middle c */
  from(p, c, [right, up, dir], tx, ty) {
    let a = -1e9, b = -1e9, t = -1e9, d = -1e9;
    for (let i = 0; i < p.length; i += 3) { const X = p[i] - c.x, Y = p[i + 1] - c.y, Z = p[i + 2] - c.z, r = (X * right.x + Z * right.z) / tx, u = (X * up.x + Y * up.y + Z * up.z) / ty, n = X * dir.x + Y * dir.y + Z * dir.z; if (n + r > a) a = n + r; if (n - r > b) b = n - r; if (n + u > t) t = n + u; if (n - u > d) d = n - u; }
    return [(a - b) / 2 * tx, (t - d) / 2 * ty, Math.max(a + b, t + d) / 2];
  }
  free(w, h) { const [il, it, ir, ib] = this.inset, fw = Math.max(60, w - il - ir), fh = Math.max(60, h - it - ib), tan = Math.tan(this.cam.fov * Math.PI / 360); return [tan * fw / h, tan * fh / h, this.around ? 3 : fw < 560 && fw < 1.5 * fh ? 2 : 0]; }
  /** the side this engine looks biggest from: three quarters in a wide picture, more from the front where it is narrow */
  best() {
    const w = this.el.clientWidth || 800, h = this.el.clientHeight || 500, [tx, ty, set] = this.free(w, h), { p, c } = this.fit[set]; let least = 1e9, out = [-0.62, 0.3]; if (tx > 1.35 * ty) return out;
    for (const yaw of [-0.7, -0.8, -0.9, -1, -1.1, -1.2]) for (const pitch of [0.3, 0.38, 0.46]) { const d = this.from(p, c, this.way(yaw, pitch), tx, ty)[2] * (1 + 0.25 * Math.abs(yaw + 0.9) + 0.3 * (pitch - 0.3)); if (d < least) { least = d; out = [yaw, pitch]; } } return out;
  }
  /** stand where what is to be seen just fills the free part of the picture */
  aim(w, h, dt) {
    const e = ease(this.open), [il, it, ir, ib] = this.inset, [tx, ty, set] = this.free(w, h), way = this.way(this.yaw, this.pitch), shut = this.fit[set], wide = this.fit[this.around ? 4 : 1], c = v3(); let g;
    if (this.target) { const { c: m, h: q } = this.target, p = []; c.copy(m); for (let i = 0; i < 8; i++) p.push(m.x + (i & 1 ? q.x : -q.x), m.y + (i & 2 ? q.y : -q.y), m.z + (i & 4 ? q.z : -q.z)); g = this.from(p, c, way, tx, ty); }
    else { c.copy(shut.c).lerp(wide.c, e); g = e < 1 ? this.from(shut.p, c, way, tx, ty) : [0, 0, 0]; if (e > 0) { const o = this.from(wide.p, c, way, tx, ty); g = g.map((v, i) => v + (o[i] - v) * e); } }
    const k = this.first === undefined ? 1 : Math.min(1, dt * 5); this.first = 1; this.look.lerp(c, k); this.at ??= [0, 0, 0]; g.forEach((v, i) => { this.at[i] += (v - this.at[i]) * k; }); this.size = this.at[2];
    const D = this.size * this.zoom, look = this.look.clone().addScaledVector(way[0], this.at[0]).addScaledVector(way[1], this.at[1]); this.cam.position.copy(look).addScaledVector(way[2], D); this.cam.up.set(0, 1, 0); this.cam.lookAt(look); this.cam.aspect = w / h; this.cam.near = Math.max(0.005, D * 0.05); this.cam.far = D * 12 + 10;
    this.cam.setViewOffset(w, h, (ir - il) / 2, (ib - it) / 2, w, h); this.cam.updateProjectionMatrix();
  }
  /** Time since the last picture that was drawn, or 0: leave this one out.  Where the pictures come too slowly they get coarser, then fewer; and fewer at once where the sound needs the power. */
  pace(dt, busy) {
    this.mean += (dt - this.mean) * Math.min(1, dt / 1.2); this.since += dt; this.owed += dt;
    if (this.since > 2.5 && this.mean > 0.0235 && this.tier < 3) { this.tier++; this.since = 0; this.mean = 1 / 60; }
    if (busy > 0.72) this.spare = 20; else if (this.spare > 0) this.spare -= dt;
    if ((this.tier > 2 || this.spare > 0) && this.owed < 0.0305) return 0; const t = this.owed; this.owed = 0; return t;
  }
  /** the area of the canvas not covered by controls: left, top, right, bottom in px */
  frame(inset) { this.inset = inset; }
  draw(dt, s) {
    const el = this.el, w = el.clientWidth, h = el.clientHeight; if (!w || !h || !this.kit) return; dt = this.pace(dt, s.busy || 0); if (!dt) return;
    const pr = Math.min(devicePixelRatio || 1, [2, 1.6, 1.3, 1.3][this.tier]); if (this.w !== w || this.h !== h || this.pr !== pr) { this.w = w; this.h = h; this.pr = pr; this.r.setPixelRatio(pr); this.r.setSize(w, h, false); }
    // the engine turns as fast as the real one, also where the phone asks for less motion: that only spares the taking apart
    const shown = s.rpm; this.deg = (this.deg + shown * 6 * dt) % 1440;
    this.heat += (0.05 + 0.95 * s.load * Math.min(1, s.rpm / this.cfg.redline_rpm * 1.3) - this.heat) * Math.min(1, dt * 0.7);
    if (this.burstT >= 0) { this.burstT += dt; const t = this.burstT; this.show = t < 1.5 ? t / 1.5 : t < 2.9 ? 1 : 1 - (t - 2.9) / 1.6; if (t > 4.5) { this.burstT = -1; this.show = this.goal; } else this.yaw -= dt * 0.28; this.open = clamp(Math.max(this.show, this.goal), 0, 1); }
    else this.open += clamp(this.goal - this.open, -dt / 1.2, dt / 1.2);
    this.pose(this.open); if (this.litFor > 0 && (this.litFor -= dt) <= 0) this.skin(); if (this.sel && this.open !== this.seen) { this.seen = this.open; this.near(); } this.tick({ ...s, dt, shown }); if ((this.see && this.open < 0.45) + '|' + this.sel !== this.was) this.skin();
    const hot = this.kit.mat.hot; hot.emissiveIntensity = Math.max(0, this.heat - 0.32) ** 1.6 * 2.6; hot.emissive.setHSL(0.02 + 0.05 * this.heat, 1, 0.5);
    this.aim(w, h, dt);
    if (this.lines) { this.pen ??= new Lines(this.r); const s = this.sel, housing = this.open < 0.45; if (this.overlay) this.overlay.visible = false; this.tint(this.pen.q.material.uniforms, s); this.pen.draw(this.scene, this.cam, [this.kit.root, this.extra], (o) => (s ? this.has(o.userData.id) : !(housing && FINE.has(o.userData.id))), s ? 0 : clamp((0.45 - this.open) / 0.15, 0, 1), w * pr, h * pr); if (this.overlay?.children.length) { const o = this.overlay, a = this.kit.root, b = this.extra, v = b.visible; o.visible = true; a.visible = b.visible = false; this.r.autoClear = false; this.r.render(this.scene, this.cam); this.r.autoClear = true; a.visible = true; b.visible = v; } } else this.r.render(this.scene, this.cam);
  }
}
void TAU; void lathe; void box;
