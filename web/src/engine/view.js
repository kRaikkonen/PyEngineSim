// Shows the engine: light, camera, taking apart, looking through, picking.
import { T, TAU, v3, clamp, ghost, lathe, box } from './kit.js';
import { engine } from './build.js';

const HOUSING = new Set(['block', 'crankcase', 'head', 'valvecover', 'pan', 'ports', 'housing', 'endplate', 'airbox', 'muffler', 'cat', 'gpf', 'dpf', 'tank', 'timingcover', 'heatshield', 'shroud', 'nose', 'gearcase', 'barrel']);
const FINE = new Set([...HOUSING, 'radiator', 'intercooler', 'heatercore', 'airfilter']);
const ease = (t) => (t <= 0 ? 0 : t >= 1 ? 1 : t * t * t * (t * (6 * t - 15) + 10));

function studio(r) {
  const s = new T.Scene(), add = (w, h, x, y, z, v) => { const m = new T.Mesh(new T.PlaneGeometry(w, h), new T.MeshBasicMaterial({ color: new T.Color(v, v, v), side: T.DoubleSide })); m.position.set(x, y, z); m.lookAt(0, 0, 0); s.add(m); };
  s.add(new T.Mesh(new T.SphereGeometry(12, 24, 16), new T.ShaderMaterial({ side: T.BackSide, vertexShader: 'varying float h;void main(){h=normalize(position).y;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}', fragmentShader: 'varying float h;void main(){vec3 c=mix(vec3(.11,.115,.13),vec3(.62,.66,.72),smoothstep(-.25,.9,h));c=mix(c,vec3(.05),smoothstep(-.02,-.5,h));gl_FragColor=vec4(c,1.);}' })));
  add(7, 2.2, 0, 7, 1, 7); add(1.4, 6, -7, 2, 3, 6); add(1.0, 6, 7, 2, -3, 5); add(5, 1, 2, 2.5, 8, 3.2); add(5, 0.8, -2, 1.5, -8, 2.5); add(8, 0.25, 0, 0.3, 7, 1.5);
  const p = new T.PMREMGenerator(r), t = p.fromScene(s, 0.02).texture; p.dispose(); return t;
}

/** line drawing: what bends or jumps in the picture of directions and distances becomes a stroke */
class Lines {
  constructor(r) {
    this.r = r; const rt = () => new T.WebGLRenderTarget(4, 4, { type: T.HalfFloatType, samples: 4, minFilter: T.NearestFilter, magFilter: T.NearestFilter }); this.a = rt(); this.b = rt();
    this.m = new T.ShaderMaterial({ side: T.DoubleSide, vertexShader: 'varying vec3 n;varying float d;void main(){vec4 p=vec4(position,1.);vec3 m=normal;\n#ifdef USE_INSTANCING\np=instanceMatrix*p;m=mat3(instanceMatrix)*m;\n#endif\np=modelViewMatrix*p;n=normalMatrix*m;d=-p.z;gl_Position=projectionMatrix*p;}', fragmentShader: 'varying vec3 n;varying float d;void main(){vec3 q=normalize(n);gl_FragColor=vec4(gl_FrontFacing?q:-q,d);}' });
    this.q = new T.Mesh(new T.PlaneGeometry(2, 2), new T.ShaderMaterial({ depthTest: false, depthWrite: false, transparent: true, uniforms: { a: { value: null }, b: { value: null }, px: { value: new T.Vector2() }, ink: { value: new T.Color(1, 1, 1) }, dim: { value: 0.3 } }, vertexShader: 'varying vec2 u;void main(){u=uv;gl_Position=vec4(position.xy,0.,1.);}',
      fragmentShader: `uniform sampler2D a,b;uniform vec2 px;uniform vec3 ink;uniform float dim;varying vec2 u;
float line(sampler2D t){vec4 c=texture2D(t,u),l=texture2D(t,u-vec2(px.x,0.)),r=texture2D(t,u+vec2(px.x,0.)),o=texture2D(t,u+vec2(0.,px.y)),w=texture2D(t,u-vec2(0.,px.y));
float any=max(c.a,max(max(l.a,r.a),max(o.a,w.a)));if(any<=0.)return 0.;float far=1e3,z=c.a>0.?c.a:far;
#define Z(q) (q.a>0.?q.a:far)
float e=max(0.,Z(l)+Z(r)-2.*z)+max(0.,Z(o)+Z(w)-2.*z);float j=smoothstep(.006,.02,e/min(z,min(min(Z(l),Z(r)),min(Z(o),Z(w)))));
float k=length(l.xyz-r.xyz)+length(o.xyz-w.xyz);return max(j,.75*smoothstep(.28,.8,k));}
void main(){float x=max(line(a),dim*line(b));gl_FragColor=vec4(ink,x);}` })); this.s = new T.Scene(); this.s.add(this.q); this.c = new T.Camera(); this.q.frustumCulled = false;
  }
  draw(scene, cam, roots, near, w, h) { // what is laid over the picture is not drawn with the pen
    const r = this.r, W = Math.round(w), H = Math.round(h); for (const t of [this.a, this.b]) if (t.width !== W || t.height !== H) t.setSize(W, H);
    const hid = [], pass = (t, keep) => { for (const q of roots) q.traverse((o) => { if (o.userData.id && o.visible && !keep(o)) { o.visible = false; hid.push(o); } }); r.setRenderTarget(t); r.setClearColor(0, 0); r.clear(); r.render(scene, cam); for (const o of hid.splice(0)) o.visible = true; };
    const old = scene.overrideMaterial, env = scene.environment; scene.overrideMaterial = this.m; scene.environment = null; pass(this.a, near); pass(this.b, (o) => !near(o)); scene.overrideMaterial = old; scene.environment = env; r.setRenderTarget(null); r.setClearColor(0, 0);
    const u = this.q.material.uniforms; u.a.value = this.a.texture; u.b.value = this.b.texture; u.px.value.set(1 / W, 1 / H); r.render(this.s, this.c);
  }
}

export class EngineView {
  constructor(canvas) {
    this.el = canvas; const small = Math.min(screen.width, screen.height) < 500; this.small = small;
    this.r = new T.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'high-performance' }); this.r.toneMapping = T.ACESFilmicToneMapping; this.r.toneMappingExposure = 1.05;
    this.scene = new T.Scene(); this.scene.environment = studio(this.r); this.scene.environmentIntensity = 1.25;
    const sun = new T.DirectionalLight(0xffffff, 1.7); sun.position.set(-2, 4, 3); this.scene.add(sun); const rim = new T.DirectionalLight(0xdfe8ff, 0.9); rim.position.set(3, 1.5, -4); this.scene.add(rim);
    this.cam = new T.PerspectiveCamera(26, 1, 0.01, 60); this.yaw = -0.62; this.pitch = 0.3; this.zoom = 1; this.open = 0; this.goal = 0; this.deg = 0; this.heat = 0.1; this.see = true; this.sel = null; this.inset = [0, 0, 0, 0]; this.look = v3(); this.size = 0.5; this.burstT = -1; this.extra = new T.Group(); this.scene.add(this.extra);
    this.still = matchMedia('(prefers-reduced-motion: reduce)');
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
    const core = (n) => this.around || !kit.far?.has(n.id), full = new T.Box3(), shut = new T.Box3(), b = new T.Box3(); this.pose(0); kit.root.updateMatrixWorld(true);
    for (const n of kit.nodes) { if (!core(n)) continue; b.makeEmpty(); n.g.traverse((o) => { if (!o.geometry) return; if (o.isInstancedMesh) o.computeBoundingBox(); else o.geometry.computeBoundingBox(); b.union((o.isInstancedMesh ? o.boundingBox : o.geometry.boundingBox).clone().applyMatrix4(o.matrixWorld)); }); if (b.isEmpty()) continue; shut.union(b); full.union(b.clone().translate(n.lift.clone().applyQuaternion(n.g.parent.quaternion))); }
    this.fit = [shut, full.union(shut)].map((q) => ({ c: q.getCenter(v3()), h: q.getSize(v3()).multiplyScalar(0.5) })); this.skin();
  }
  /** take it apart and put it together again */
  burst() { if (!this.still.matches) this.burstT = 0; }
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
  /** the area of the canvas not covered by controls: left, top, right, bottom in px */
  frame(inset) { this.inset = inset; }
  draw(dt, s) {
    const el = this.el, w = el.clientWidth, h = el.clientHeight; if (!w || !h || !this.kit) return;
    const pr = Math.min(devicePixelRatio || 1, 2); if (this.w !== w || this.h !== h || this.pr !== pr) { this.w = w; this.h = h; this.pr = pr; this.r.setPixelRatio(pr); this.r.setSize(w, h, false); }
    const shown = this.still.matches ? 0 : s.rpm; // as fast as the real one this.deg = (this.deg + shown * 6 * dt) % 1440;
    this.heat += (0.05 + 0.95 * s.load * Math.min(1, s.rpm / this.cfg.redline_rpm * 1.3) - this.heat) * Math.min(1, dt * 0.7);
    if (this.burstT >= 0) { this.burstT += dt; const t = this.burstT; this.show = t < 1.5 ? t / 1.5 : t < 2.9 ? 1 : 1 - (t - 2.9) / 1.6; if (t > 4.5) { this.burstT = -1; this.show = this.goal; } else this.yaw -= dt * 0.28; this.open = clamp(Math.max(this.show, this.goal), 0, 1); }
    else this.open += clamp(this.goal - this.open, -dt / 1.2, dt / 1.2);
    this.pose(this.open); if (this.litFor > 0 && (this.litFor -= dt) <= 0) this.skin(); if (this.sel && this.open !== this.seen) { this.seen = this.open; this.near(); } this.tick({ ...s, dt, shown }); if ((this.see && this.open < 0.45) + '|' + this.sel !== this.was) this.skin();
    const hot = this.kit.mat.hot; hot.emissiveIntensity = Math.max(0, this.heat - 0.32) ** 1.6 * 2.6; hot.emissive.setHSL(0.02 + 0.05 * this.heat, 1, 0.5);
    // frame what is to be seen in the free part of the picture
    const e = ease(this.open), f = this.target || { c: this.fit[0].c.clone().lerp(this.fit[1].c, e), h: this.fit[0].h.clone().lerp(this.fit[1].h, e) }, [il, it, ir, ib] = this.inset, fw = Math.max(60, w - il - ir), fh = Math.max(60, h - it - ib);
    const cy = Math.cos(this.yaw), sy = Math.sin(this.yaw), cp = Math.cos(this.pitch), sp = Math.sin(this.pitch), dir = v3(sy * cp, sp, cy * cp), right = v3(cy, 0, -sy), up = dir.clone().cross(right);
    const span = (v) => Math.abs(v.x) * f.h.x + Math.abs(v.y) * f.h.y + Math.abs(v.z) * f.h.z, tan = Math.tan(this.cam.fov * Math.PI / 360), need = Math.max(span(up) / (tan * fh / h), span(right) / (tan * fw / h)) * 1.02 + span(dir) * 0.2;
    const k = this.first === undefined ? 1 : Math.min(1, dt * 5); this.first = 1; this.size += (need - this.size) * k; this.look.lerp(f.c, k);
    const D = this.size * this.zoom; this.cam.position.copy(this.look).addScaledVector(dir, D); this.cam.up.set(0, 1, 0); this.cam.lookAt(this.look); this.cam.aspect = w / h; this.cam.near = Math.max(0.005, D * 0.05); this.cam.far = D * 12 + 10;
    this.cam.setViewOffset(w, h, (ir - il) / 2, (ib - it) / 2, w, h); this.cam.updateProjectionMatrix();
    if (this.lines) { this.pen ??= new Lines(this.r); const s = this.sel, housing = this.open < 0.45; if (this.overlay) this.overlay.visible = false; this.pen.q.material.uniforms.dim.value = s ? 0.22 : 0.34; this.pen.draw(this.scene, this.cam, [this.kit.root, this.extra], (o) => (s ? this.has(o.userData.id) : !(housing && FINE.has(o.userData.id))), w * pr, h * pr); if (this.overlay?.children.length) { const o = this.overlay, a = this.kit.root, b = this.extra, v = b.visible; o.visible = true; a.visible = b.visible = false; this.r.autoClear = false; this.r.render(this.scene, this.cam); this.r.autoClear = true; a.visible = true; b.visible = v; } } else this.r.render(this.scene, this.cam);
  }
}
void TAU; void lathe; void box;
