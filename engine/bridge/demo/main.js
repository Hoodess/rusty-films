// 구슬 놀이: 실시간으로 그리고, 녹화하면 움직임을 영상 엔진용 기록으로 남긴다
import { Recorder } from './recorder.js'; import { World, COLORS, BOWL } from './world.js';
const $ = id => document.getElementById(id), cv = $('c'), gl = cv.getContext('webgl2', { antialias: true, preserveDrawingBuffer: false }); if (!gl) { $('msg').textContent = '이 브라우저에서는 열 수 없습니다. 최신 브라우저로 열어 주세요.'; throw new Error('WebGL2 없음'); }

// ---------- 모형 ----------
function lathe(prof, seg) { // prof: [반지름, 높이, 법선의 바깥 성분, 법선의 위 성분]
  const pos = [], nrm = [], idx = [], n = prof.length; for (let i = 0; i <= seg; i++) { const a = i / seg * Math.PI * 2, c = Math.cos(a), s = Math.sin(a); for (const [r, y, u, v] of prof) { pos.push(c * r, y, s * r); nrm.push(c * u, v, s * u); } }
  for (let i = 0; i < seg; i++) for (let j = 0; j < n - 1; j++) { const q = i * n + j; idx.push(q, q + 1, q + n, q + 1, q + n + 1, q + n); } return { pos, nrm, idx };
}
const arc = (r, cy, a0, a1, n, sign, cx = 0) => Array.from({ length: n + 1 }, (_, i) => { const a = a0 + (a1 - a0) * i / n, s = Math.sin(a), c = -Math.cos(a); return [Math.max(0, cx + r * s), cy + r * c, s * sign, c * sign]; });
const { R, th, open, lift } = BOWL, cy = R + lift, mid = R + th / 2;
const GEO = [lathe(arc(1, 0, Math.PI, 0, 40, 1).reverse(), 72), // 구
  lathe([...arc(R + th, cy, 0, open, 40, 1), ...arc(th / 2, cy - mid * Math.cos(open), open, open + Math.PI, 12, 1, mid * Math.sin(open)), ...arc(R, cy, open, 0, 40, -1)], 128),
  lathe([[0, .03, 0, -1], [.36, 0, 0, -1], [.40, 0, 1, 0], [.37, .085, 1, 0]], 96), lathe([[60, 0, 0, 1], [0, 0, 0, 1]], 64)];
const MATS = [...COLORS, { name: 'bowl', color: [.60, .63, .61], rough: .32 }, { name: 'floor', color: [.40, .44, .42], rough: .62 }], M = Object.fromEntries(MATS.map((m, i) => [m.name, i]));
const SUN = { dir: [-.52, .78, .42].map((v, _, a) => v / Math.hypot(...a)), power: 2.4, color: [1, .93, .84] }, world = new World();
const FIXED = [[1, M.bowl], [2, M.bowl], [3, M.floor]];

// ---------- 그리기 ----------
const LIGHT = `const vec3 SUN=vec3(${SUN.dir.map(v => v.toFixed(6))}),SC=vec3(${SUN.color.map(v => (v * SUN.power).toFixed(6))});
vec3 sky(vec3 d,float b){vec3 c=mix(vec3(.60,.58,.55),vec3(.36,.46,.60),smoothstep(-.1,.9,d.y))*.75;vec2 q=vec2(atan(d.x,d.z),asin(clamp(d.y,-1.,1.))),a=abs(q-vec2(-1.,.85));return c+vec3(6.,5.6,5.)*smoothstep(.55+b,.45-b,a.x)*smoothstep(.34+b,.26-b,a.y)*(.09/((.3+b)*(.3+b)));}
vec3 agx(vec3 c){c=mat3(.842479,.0423283,.0423756,.0784336,.878469,.0784336,.0792237,.0791661,.879143)*max(c,1e-6);c=clamp((log2(c)+12.47393)/16.5,0.,1.);vec3 x=c*c,y=x*x;c=15.5*y*x-40.14*y*c+31.96*y-6.868*x*c+.4298*x+.1191*c-.00232;c=pow(max(c,0.),vec3(1.42))*vec3(1.02,1.,.985);float l=dot(c,vec3(.2126,.7152,.0722));c=l+(c-l)*1.22;c+=vec3(-.006,.002,.012)*(1.-smoothstep(0.,.35,l));return mat3(1.19688,-.0528969,-.0529716,-.0980209,1.1519,-.0980434,-.0990297,-.0989612,1.15107)*c;}`;
function program(vs, fs) { const p = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) { const o = gl.createShader(t); gl.shaderSource(o, '#version 300 es\nprecision highp float;precision highp sampler2DShadow;\n' + s); gl.compileShader(o); if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(o)); gl.attachShader(p, o); } gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p)); const u = {}; for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(p, i).name.replace('[0]', ''); u[n] = gl.getUniformLocation(p, n); } return { p, u }; }
const main = program(`layout(location=0)in vec3 P;layout(location=1)in vec3 N;layout(location=2)in vec4 A;layout(location=3)in vec4 C;layout(location=4)in vec4 D;uniform mat4 VP,SM;out vec3 p,n;out vec4 s,c,d;void main(){p=P*A.w+A.xyz;n=N;s=SM*vec4(p+N*.012,1);c=C;d=D;gl_Position=VP*vec4(p,1);}`,
`in vec3 p,n;in vec4 s,c,d;uniform vec3 E;uniform float flat_,exposure;uniform vec4 B[48];uniform int nb;uniform sampler2DShadow T;out vec4 o;${LIGHT}
void main(){if(flat_>.5){o=vec4(vec3(d.x),1);return;}vec3 N=normalize(n),V=normalize(E-p),q=s.xyz*.5+.5;float sh=0.,ao=1.;for(int i=0;i<9;i++)sh+=texture(T,q+vec3(vec2(i%3-1,i/3-1)*.0011,-.0012));sh=mix(1.,sh/9.,step(max(abs(s.x),abs(s.y)),1.));
for(int i=0;i<nb;i++){vec3 e=B[i].xyz-p;float r=B[i].w,l=length(e);if(l<r*1.02)continue;ao*=1.-clamp(dot(N,e/l)*.5+.5,0.,1.)*r*r/(l*l)*.75;}
float bowl=length(vec2(p.x,p.z));if(d.y>.5)ao*=mix(1.,smoothstep(.2,1.5,bowl),.75);if(d.y<-.5&&N.y>0.)ao*=.72+.28*smoothstep(0.,1.1,bowl);
vec3 R=reflect(-V,N);float nv=max(dot(N,V),1e-3),fr=pow(1.-nv,5.),nl=max(dot(N,SUN),0.),a=c.w*c.w,a2=max(a*a,1e-4);vec3 H=normalize(V+SUN);float nh=max(dot(N,H),0.),D=nh*nh*(a2-1.)+1.;vec3 F0=mix(vec3(.04),c.rgb,d.z);
vec3 amb=mix(vec3(.40,.43,.42),vec3(.78,.80,.84),N.y*.5+.5)*ao,L=c.rgb*(1.-d.z)*(SC*nl*sh+amb);vec3 env=R.y<0.?mix(sky(R,.25)*.6,vec3(.30,.33,.31),smoothstep(0.,-.2,R.y)):sky(R,c.w*.5);L+=(F0+(1.-F0)*fr*(1.-c.w*.7))*env*mix(ao,1.,.3)+F0*min(a2/(3.14159*D*D),60.)*.25*SC*nl*sh;
if(d.w>.5){vec3 T2=refract(-V,N,1./1.5);T2=reflect(T2,N)*vec3(1,-1,1);L=mix(mix(vec3(.34,.37,.36),sky(T2,.2),smoothstep(-.4,.5,T2.y))*c.rgb*.95,env,.04+.96*fr)+min(a2/(3.14159*D*D),60.)*.02*SC*sh;}
if(d.y>.5)L=mix(L,sky(-V,.0),smoothstep(6.,13.,bowl));o=vec4(agx(L*exposure),1);}`);
const depth = program(`layout(location=0)in vec3 P;layout(location=2)in vec4 A;uniform mat4 SM;void main(){gl_Position=SM*vec4(P*A.w+A.xyz,1);}`, `out vec4 o;void main(){o=vec4(1);}`);
const back = program(`out vec2 u;void main(){vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1)*4.-1.;u=q;gl_Position=vec4(q,1,1);}`, `in vec2 u;uniform vec3 X,Y,Z;uniform float flat_,exposure;out vec4 o;${LIGHT}void main(){o=vec4(flat_>.5?vec3(0):agx(sky(normalize(X*u.x+Y*u.y-Z),0.)*exposure),1);}`);
const FLOATS = 12, inst = gl.createBuffer(), VAO = GEO.map(g => { const v = gl.createVertexArray(); gl.bindVertexArray(v); [g.pos, g.nrm].forEach((a, i) => { gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(a), gl.STATIC_DRAW); gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 0, 0); }); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(g.idx), gl.STATIC_DRAW); gl.bindBuffer(gl.ARRAY_BUFFER, inst); for (let i = 2; i < 5; i++) { gl.enableVertexAttribArray(i); gl.vertexAttribDivisor(i, 1); } return v; });
gl.bindBuffer(gl.ARRAY_BUFFER, inst); gl.bufferData(gl.ARRAY_BUFFER, (world.max + 3) * FLOATS * 4, gl.DYNAMIC_DRAW);
const SZ = 1024, smap = gl.createTexture(), sfb = gl.createFramebuffer(); gl.bindTexture(gl.TEXTURE_2D, smap); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, SZ, SZ); for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v); gl.bindFramebuffer(gl.FRAMEBUFFER, sfb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, smap, 0); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], unit = a => a.map(v => v / Math.hypot(...a));
function basis(eye, at) { const z = unit(eye.map((v, i) => v - at[i])), x = unit(cross([0, 1, 0], z)); return { x, y: cross(z, x), z }; }
const viewOf = (b, e) => [b.x[0], b.y[0], b.z[0], 0, b.x[1], b.y[1], b.z[1], 0, b.x[2], b.y[2], b.z[2], 0, -dot(b.x, e), -dot(b.y, e), -dot(b.z, e), 1], mul = (a, b) => Float32Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((s, k) => s + a[k * 4 + i % 4] * b[(i >> 2) * 4 + k], 0));
const quatOf = ({ x, y, z }) => { const t = x[0] + y[1] + z[2]; let q; if (t > 0) q = [y[2] - z[1], z[0] - x[2], x[1] - y[0], 1 + t]; else if (x[0] > y[1] && x[0] > z[2]) q = [1 + x[0] - y[1] - z[2], y[0] + x[1], z[0] + x[2], y[2] - z[1]]; else if (y[1] > z[2]) q = [y[0] + x[1], 1 - x[0] + y[1] - z[2], z[1] + y[2], z[0] - x[2]]; else q = [z[0] + x[2], z[1] + y[2], 1 - x[0] - y[1] + z[2], x[1] - y[0]]; return unit(q); };
const SE = SUN.dir.map(v => v * 8), sm = mul([1 / 2.6, 0, 0, 0, 0, 1 / 2.6, 0, 0, 0, 0, -1 / 8, 0, 0, 0, -1, 1], viewOf(basis(SE, [0, .4, 0]), SE));

const cam = { yaw: .35, pitch: .62, dist: 5.6, tyaw: .35, tpitch: .62, fov: .66 }, FOCUS = [0, .38, 0], EXPO = .82;
function camera() { const c = Math.cos(cam.pitch), far = cam.dist * Math.max(1, .66 / (cv.width / cv.height)), eye = [FOCUS[0] + Math.sin(cam.yaw) * c * far, FOCUS[1] + Math.sin(cam.pitch) * far, FOCUS[2] + Math.cos(cam.yaw) * c * far]; return { eye, ...basis(eye, FOCUS), fov: cam.fov, aspect: cv.width / cv.height }; }
function draw(flat = false) {
  const C = camera(), t = 1 / Math.tan(C.fov / 2), n = .1, f = 60, vp = mul([t / C.aspect, 0, 0, 0, 0, t, 0, 0, 0, 0, (f + n) / (n - f), -1, 0, 0, 2 * f * n / (n - f), 0], viewOf(C, C.eye)), balls = [...world.balls].sort((a, b) => a.id - b.id), data = [], groups = [];
  const row = (p, r, m, kind, ball) => { const k = MATS[m]; data.push(...p, r, ...k.color, k.rough, flat ? ball : 0, kind, k.metal ?? 0, k.glass ? 1 : 0); }; balls.forEach(b => row(b.p, b.r, b.mat, 0, 1)); if (balls.length) groups.push([0, 0, balls.length]); FIXED.forEach(([g, m]) => { groups.push([g, data.length / FLOATS, 1]); row([0, 0, 0], 1, m, m === M.floor ? 1 : -1, 0); });
  gl.bindBuffer(gl.ARRAY_BUFFER, inst); gl.bufferSubData(gl.ARRAY_BUFFER, 0, new Float32Array(data)); const go = skip => { for (const [g, at, count] of groups) { if (g === skip) continue; gl.bindVertexArray(VAO[g]); gl.bindBuffer(gl.ARRAY_BUFFER, inst); for (let i = 0; i < 3; i++) gl.vertexAttribPointer(2 + i, 4, gl.FLOAT, false, FLOATS * 4, (at * FLOATS + i * 4) * 4); gl.drawElementsInstanced(gl.TRIANGLES, GEO[g].idx.length, gl.UNSIGNED_INT, 0, count); } };
  gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); gl.bindTexture(gl.TEXTURE_2D, null); gl.bindFramebuffer(gl.FRAMEBUFFER, sfb); gl.viewport(0, 0, SZ, SZ); gl.clear(gl.DEPTH_BUFFER_BIT); gl.useProgram(depth.p); gl.uniformMatrix4fv(depth.u.SM, false, sm); go(3);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, cv.width, cv.height); gl.clear(gl.DEPTH_BUFFER_BIT | gl.COLOR_BUFFER_BIT); gl.bindTexture(gl.TEXTURE_2D, smap); gl.useProgram(main.p); const u = main.u; gl.uniformMatrix4fv(u.VP, false, vp); gl.uniformMatrix4fv(u.SM, false, sm); gl.uniform3fv(u.E, C.eye); gl.uniform1f(u.flat_, +flat); gl.uniform1f(u.exposure, EXPO); gl.uniform1i(u.nb, balls.length); if (balls.length) gl.uniform4fv(u.B, balls.flatMap(b => [...b.p, b.r])); go(-1);
  gl.useProgram(back.p); gl.bindVertexArray(null); gl.uniform3fv(back.u.X, C.x.map(v => v * C.aspect / t)); gl.uniform3fv(back.u.Y, C.y.map(v => v / t)); gl.uniform3fv(back.u.Z, C.z); gl.uniform1f(back.u.flat_, +flat); gl.uniform1f(back.u.exposure, EXPO); gl.drawArrays(gl.TRIANGLES, 0, 3);
}

// ---------- 기록 ----------
const rec = new Recorder({ exposure: EXPO }); GEO.forEach(g => rec.geometry(g.pos, g.nrm, g.idx)); MATS.forEach(m => rec.material(m)); rec.sun(SUN.dir, SUN.power, SUN.color);
FIXED.forEach(([g, m]) => rec.node(MATS[m].name, g, m)); const slots = Array.from({ length: world.max }, (_, i) => rec.node('ball' + i, 0, i % COLORS.length, { s: 0 })); let on = false;
function record() { const c = camera(); rec.frame(world.t, { camera: { p: c.eye, q: quatOf(c), fov: c.fov, aspect: c.aspect }, focus: FOCUS }); const by = new Map(world.balls.map(b => [b.id, b])); slots.forEach((n, i) => { const b = by.get(i); b ? rec.move(world.t, n, b.p, b.q, b.r) : rec.move(world.t, n, [0, 0, 0], undefined, 0); }); for (const { t, name, ...d } of world.hits) rec.event(t, name, d); }
function tick(dt) { const k = 1 - Math.exp(-dt * 9); cam.yaw += (cam.tyaw - cam.yaw) * k; cam.pitch += (cam.tpitch - cam.pitch) * k; world.advance(dt); if (on) record(); world.hits.length = 0; }
async function send() {
  const file = rec.finish(), msg = $('msg'); msg.textContent = '영상 엔진으로 보내는 중입니다.'; const r = await fetch('take', { method: 'POST', body: file, headers: { 'content-type': 'model/gltf-binary' } }); if (!r.ok) throw new Error(await r.text()); const { id, rendering } = await r.json();
  if (!rendering) { msg.textContent = `저장했습니다 (${id}.glb). 앞 영상을 만드는 중이라 렌더링은 시작하지 않았습니다.`; return id; }
  for (;;) { await new Promise(r => setTimeout(r, 700)); const s = await (await fetch('status')).json(); if (s.id !== id) return id; if (s.state === 'done') { msg.textContent = ''; $('v').src = `out/${id}.mp4`; $('v').hidden = false; $('rec').textContent = '돌아가기'; $('kick').hidden = true; return id; } if (s.state === 'failed') throw new Error('영상을 만들지 못했습니다. 서버 창의 내용을 확인해 주세요.'); msg.textContent = s.total ? `영상 만드는 중 ${s.done} / ${s.total}` : '영상 만들 준비를 하고 있습니다.'; }
}
$('rec').onclick = async () => { const b = $('rec'); if (!$('v').hidden) { $('v').hidden = true; $('v').pause(); $('kick').hidden = false; b.textContent = '녹화'; return; }
  if (!on) { rec.reset(); on = true; b.textContent = '녹화 끝내기'; b.classList.add('on'); $('msg').textContent = ''; return; } on = false; b.classList.remove('on'); b.textContent = '녹화'; b.disabled = true; try { await send(); } catch (e) { $('msg').textContent = e.message; } b.disabled = false; };
$('kick').onclick = () => world.kick();

// ---------- 조작 ----------
let ptr = null; cv.onpointerdown = e => { if (ptr) return; cv.setPointerCapture(e.pointerId); ptr = { id: e.pointerId, x: e.clientX, y: e.clientY, far: 0 }; }; cv.onpointercancel = () => ptr = null;
cv.onpointermove = e => { if (ptr?.id !== e.pointerId) return; const dx = e.clientX - ptr.x, dy = e.clientY - ptr.y; ptr.far += Math.hypot(dx, dy); ptr.x = e.clientX; ptr.y = e.clientY; if (ptr.far > 8) { cam.tyaw -= dx * .008; cam.tpitch = Math.min(1.35, Math.max(.16, cam.tpitch + dy * .006)); } };
cv.onpointerup = e => { if (ptr?.id !== e.pointerId) return; const tap = ptr.far <= 8; ptr = null; if (!tap) return; const C = camera(), h = Math.tan(C.fov / 2), x = (e.clientX / innerWidth * 2 - 1) * h * C.aspect, y = (1 - e.clientY / innerHeight * 2) * h, d = C.x.map((v, i) => v * x + C.y[i] * y - C.z[i]), k = (.35 - C.eye[1]) / d[1]; k > 0 ? world.drop(C.eye[0] + d[0] * k, C.eye[2] + d[2] * k) : world.drop(0, 0); };
const fit = () => { const k = Math.min(devicePixelRatio, 2); cv.width = Math.round(innerWidth * k); cv.height = Math.round(innerHeight * k); }; addEventListener('resize', fit); fit();

// 검사용: ?auto=8 은 정해진 조작을 화면 속도와 상관없이 8초 동안 되풀이하고, 비교할 화면을 함께 보낸다
const auto = +new URLSearchParams(location.search).get('auto');
if (auto) {
  cv.width = 540; cv.height = 960; const shots = [1.5, 3.2, 4.35, 6].filter(t => t < auto), save = async (name, w, h) => { const px = new Uint8Array(w * h * 4); gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, px); const r = await fetch('check/' + name, { method: 'POST', body: px }); if (!r.ok) throw new Error('검사 화면을 저장하지 못했다'); };
  rec.reset(); on = true; let n = 0, seed = 5; const rnd = () => (seed = seed * 48271 % 2147483647) / 2147483647; const marks = [];
  for (let f = 0; f < auto * 60; f++) { // 실제 기기처럼 프레임 간격을 일부러 흔든다
    if (f % 7 === 0 && n < 42 && f > 6) { const a = rnd() * 6.28, l = rnd() * .6; world.drop(Math.cos(a) * l, Math.sin(a) * l); n++; } if (f === 250) world.kick(); cam.tyaw = .35 + .9 * Math.sin(f / 60 * .45); cam.tpitch = .62 - .16 * Math.sin(f / 60 * .6); tick((.6 + .8 * rnd()) / 60);
    if (shots.length && rec.seconds >= shots[0]) { shots.shift(); const i = marks.push(rec.seconds) - 1; draw(true); await save(`mask${i}.raw`, 540, 960); draw(); await save(`real${i}.raw`, 540, 960); }
  }
  on = false; await fetch('check/marks.txt', { method: 'POST', body: marks.join('\n') }); const file = rec.finish(); const r = await fetch('check/take.glb', { method: 'POST', body: file }); document.title = r.ok ? `끝 ${rec.seconds.toFixed(2)}초 ${file.length}바이트` : '실패'; draw();
} else { let last = 0; const loop = now => { tick(Math.min(.05, (now - last) / 1000)); last = now; draw(); requestAnimationFrame(loop); }; requestAnimationFrame(t => { last = t; loop(t); }); [[-.3, .1], [.2, -.2], [.1, .35], [-.1, -.3], [.4, .2], [0, 0]].forEach(p => world.drop(...p)); }
