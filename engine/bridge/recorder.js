// 실시간 콘텐츠의 움직임을 glTF(.glb) 한 파일로 기록한다. 렌더링 방식이나 물리 엔진과 상관없이 쓸 수 있다.
// 조작이 아니라 결과(물체와 카메라의 위치)를 적으므로, 영상 엔진은 게임의 규칙을 몰라도 그대로 되살릴 수 있다.
const same = (a, b) => a.every((v, i) => Math.abs(v - b[i]) < 1e-6);
const IDENT = { p: [0, 0, 0], q: [0, 0, 0, 1], s: [1, 1, 1] };
const three = s => typeof s === 'number' ? [s, s, s] : [...s];

// 물체 하나의 기록. 멈춰 있는 동안은 적지 않고, 다시 움직이기 직전의 값만 남긴다
class Track {
  t = []; v = []; idle = null;
  push(t, p, q, s) {
    const last = this.v.at(-1), v = [...p, ...q, ...s];
    if (last) {
      if (t <= (this.idle ?? this.t.at(-1))) return;                                   // 시간은 앞으로만 간다
      if (last[3] * v[3] + last[4] * v[4] + last[5] * v[5] + last[6] * v[6] < 0) for (let i = 3; i < 7; i++) v[i] = -v[i];
      if (same(v, last)) { this.idle = t; return; }
      if (this.idle !== null) { this.t.push(this.idle); this.v.push(last); this.idle = null; }
    }
    this.t.push(t); this.v.push(v);
  }
}

export class Recorder {
  constructor({ exposure = 1 } = {}) { this.exposure = exposure; this.geos = []; this.mats = []; this.nodes = []; this.sunLight = null; this.reset(); }
  /** 모형. pos와 nrm은 xyz가 이어진 배열, idx는 삼각형 번호 */
  geometry(pos, nrm, idx) { return this.geos.push({ pos: new Float32Array(pos), nrm: new Float32Array(nrm), idx: new Uint32Array(idx) }) - 1; }
  /** 재질. name으로 영상 쪽에서 더 자세한 재질로 바꿀 수 있다. glass는 굴절률(0이면 불투명) */
  material({ name, color, metal = 0, rough = .5, glass = 0, emit = [0, 0, 0] }) { return this.mats.push({ name, color, metal, rough, glass, emit }) - 1; }
  /** 물체. 같은 모형을 여러 번 써도 파일에는 한 번만 들어간다 */
  node(name, geo, mat, at = {}) { const n = { name, geo, mat, rest: { ...IDENT, ...at }, track: new Track() }; if (this.first !== null) n.track.push(this.first, n.rest.p, n.rest.q, [0, 0, 0]); return this.nodes.push(n) - 1; }
  /** 해. dir은 해가 있는 쪽 */
  sun(dir, power, color = [1, 1, 1]) { this.sunLight = { dir, power, color }; }
  /** 기록을 비우고 처음부터 다시 적는다. 모형과 재질은 남는다 */
  reset() { this.first = null; this.last = 0; this.events = []; this.cam = new Track(); this.foc = new Track(); this.lens = null; for (const n of this.nodes) n.track = new Track(); }
  /** 한 프레임. t는 초이고 간격이 일정하지 않아도 된다. camera: {p, q, fov(세로, 라디안), aspect}, focus: 초점을 맞출 곳 */
  frame(t, { camera, focus }) {
    if (this.first === null) { this.first = t; this.lens = { fov: camera.fov, aspect: camera.aspect }; }
    this.last = t; this.cam.push(t, camera.p, camera.q, [1, 1, 1]); if (focus) this.foc.push(t, focus, IDENT.q, [1, 1, 1]);
  }
  /** 그 프레임의 물체 위치. s가 0이면 보이지 않는다 */
  move(t, node, p, q = IDENT.q, s = 1) { this.nodes[node].track.push(t, p, q, three(s)); }
  /** 소리를 붙일 순간. 예: event(1.2, 'hit', {power: .8, p: [0, 1, 0]}) */
  event(t, name, data = {}) { this.events.push({ t, name, ...data }); }
  get seconds() { return this.first === null ? 0 : this.last - this.first; }

  /** .glb 파일의 내용(Uint8Array) */
  finish() {
    if (this.first === null) throw new Error('기록한 프레임이 없다');
    const parts = [], views = [], accessors = []; let size = 0;
    const put = (a, type, target, range) => {
      const n = { SCALAR: 1, VEC3: 3, VEC4: 4 }[type]; views.push({ buffer: 0, byteOffset: size, byteLength: a.byteLength, ...(target && { target }) }); parts.push(a); size += a.byteLength;
      const c = { bufferView: views.length - 1, componentType: a instanceof Uint32Array ? 5125 : 5126, count: a.length / n, type };
      if (range) { c.min = Array(n).fill(Infinity); c.max = Array(n).fill(-Infinity); a.forEach((v, i) => { c.min[i % n] = Math.min(c.min[i % n], v); c.max[i % n] = Math.max(c.max[i % n], v); }); }
      return accessors.push(c) - 1;
    };
    const geo = this.geos.map(g => ({ attributes: { POSITION: put(g.pos, 'VEC3', 34962, true), NORMAL: put(g.nrm, 'VEC3', 34962) }, indices: put(g.idx, 'SCALAR', 34963) }));
    const used = new Set(), ext = (k, v) => (used.add(k), { [k]: v });
    const materials = this.mats.map(m => ({ name: m.name, pbrMetallicRoughness: { baseColorFactor: [...m.color, 1], metallicFactor: m.metal, roughnessFactor: m.rough }, ...(m.emit.some(v => v > 0) && { emissiveFactor: m.emit }), ...(m.glass > 0 && { extensions: { ...ext('KHR_materials_transmission', { transmissionFactor: 1 }), ...ext('KHR_materials_ior', { ior: m.glass }) } }) }));
    const meshes = [], meshOf = new Map(), nodes = [], samplers = [], channels = [];
    const animate = (node, tr, scale) => { // 움직인 물체만 애니메이션으로, 나머지는 고정된 위치로 적는다
      const v = tr.v[0]; if (v) { nodes[node].translation = v.slice(0, 3); nodes[node].rotation = v.slice(3, 7); if (scale) nodes[node].scale = v.slice(7); } if (tr.t.length < 2) return;
      const input = put(Float32Array.from(tr.t, t => t - this.first), 'SCALAR', 0, true);
      for (const [path, a, b, type] of [['translation', 0, 3, 'VEC3'], ['rotation', 3, 7, 'VEC4'], ...(scale ? [['scale', 7, 10, 'VEC3']] : [])]) {
        if (tr.v.every(w => same(w.slice(a, b), v.slice(a, b)))) continue;
        const output = put(Float32Array.from(tr.v.flatMap(w => w.slice(a, b))), type); samplers.push({ input, output, interpolation: path === 'scale' ? 'STEP' : 'LINEAR' }); channels.push({ sampler: samplers.length - 1, target: { node, path } });
      }
    };
    for (const n of this.nodes) {
      const key = n.geo + ':' + n.mat; if (!meshOf.has(key)) meshOf.set(key, meshes.push({ primitives: [{ ...geo[n.geo], material: n.mat }] }) - 1);
      nodes.push({ name: n.name, mesh: meshOf.get(key), translation: n.rest.p, rotation: n.rest.q, scale: three(n.rest.s) }); animate(nodes.length - 1, n.track, true);
    }
    nodes.push({ name: 'camera', camera: 0 }); animate(nodes.length - 1, this.cam);
    if (this.foc.v.length) { nodes.push({ name: 'focus' }); animate(nodes.length - 1, this.foc); }
    const top = {};
    if (this.sunLight) { // glTF의 해는 -Z 방향으로 비춘다. +Z를 해 쪽으로 돌린다
      const l = Math.hypot(...this.sunLight.dir), [x, y, z] = this.sunLight.dir.map(v => v / l), w = Math.hypot(-y, x, 1 + z); nodes.push({ name: 'sun', rotation: w > 1e-6 ? [-y / w, x / w, 0, (1 + z) / w] : [1, 0, 0, 0], extensions: { KHR_lights_punctual: { light: 0 } } });
      top.extensions = ext('KHR_lights_punctual', { lights: [{ type: 'directional', color: this.sunLight.color, intensity: this.sunLight.power }] });
    }
    const json = { asset: { version: '2.0', generator: 'take recorder' }, scene: 0, scenes: [{ nodes: nodes.map((_, i) => i), extras: { take: 1, seconds: this.seconds, exposure: this.exposure, events: this.events.filter(e => e.t >= this.first).map(e => ({ ...e, t: e.t - this.first })) } }], nodes, meshes, materials,
      cameras: [{ type: 'perspective', perspective: { yfov: this.lens.fov, aspectRatio: this.lens.aspect, znear: .01 } }], ...(channels.length && { animations: [{ samplers, channels }] }), accessors, bufferViews: views, buffers: [{ byteLength: size }], ...top, ...(used.size && { extensionsUsed: [...used] }) };
    let head = new TextEncoder().encode(JSON.stringify(json)); const pad = (4 - head.length % 4) % 4; if (pad) { const h = new Uint8Array(head.length + pad).fill(32); h.set(head); head = h; }
    const out = new Uint8Array(28 + head.length + size), dv = new DataView(out.buffer); [0x46546c67, 2, out.length, head.length, 0x4e4f534a].forEach((v, i) => dv.setUint32(i * 4, v, true)); out.set(head, 20);
    let o = 20 + head.length; dv.setUint32(o, size, true); dv.setUint32(o + 4, 0x004e4942, true); o += 8; for (const a of parts) { out.set(new Uint8Array(a.buffer, a.byteOffset, a.byteLength), o); o += a.byteLength; } return out;
  }
}
