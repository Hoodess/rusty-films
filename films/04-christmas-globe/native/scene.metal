#include <metal_raytracing>
using namespace raytracing;
constant float PI = 3.14159265;
struct MeshRef { uint v, i; };
struct Vtx { packed_float3 p, n; };
struct Rng { uint2 px; uint idx, n, dim;
  static uint h(uint x) { x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; return x ^ (x >> 16); }
  float2 next() { uint s = h(px.x + 4096u * px.y + 0x9e3779b9u * (++dim)), s2 = h(s ^ 0x51f3a7u), i = ((idx ^ (s & (n - 1))) * (s2 | 1u) + (s >> 9)) & (n - 1);
    return fract(float2(s, s2) * 2.3283064e-10 + float(i) * float2(.7548776662, .5698402910)); } };
// ---------- 노이즈 ----------
static float h3(int3 p) { uint n = uint(p.x) * 73856093u ^ uint(p.y) * 19349663u ^ uint(p.z) * 83492791u; return float(Rng::h(n)) * 2.3283064e-10; }
static float vn(float3 p) { int3 i = int3(floor(p)); float3 f = fract(p); f = f*f*(3 - 2*f);
  return mix(mix(mix(h3(i), h3(i+int3(1,0,0)), f.x), mix(h3(i+int3(0,1,0)), h3(i+int3(1,1,0)), f.x), f.y), mix(mix(h3(i+int3(0,0,1)), h3(i+int3(1,0,1)), f.x), mix(h3(i+int3(0,1,1)), h3(i+int3(1,1,1)), f.x), f.y), f.z); }
static float fbm(float3 p, int o) { float a = .5, s = 0, w = 0; for (int i = 0; i < o; i++) { s += a * vn(p); w += a; p = p * 2.03 + 17.1; a *= .52; } return s / w; }
static float cell(float2 p, thread float& id) { int2 b = int2(floor(p)); float d1 = 9, d2 = 9; id = 0; // 보로노이 경계 거리 -> 균열
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { int2 c = b + int2(x, y); float2 q = float2(c) + float2(h3(int3(c, 1)), h3(int3(c, 2))) - p; float d = dot(q, q); if (d < d1) { d2 = d1; d1 = d; id = h3(int3(c, 3)); } else d2 = min(d2, d); }
  return sqrt(d2) - sqrt(d1); }
// ---------- 하늘 ----------
static float3 sky(float3 d, float3 sun, bool detail) {
  float y = max(d.y, 0.f), sd = max(0.f, dot(d, sun)), az = .5 + .5 * dot(normalize(float2(d.x, d.z) + 1e-5), normalize(sun.xz));
  float3 c = mix(mix(float3(.46,.64,.78), float3(1.80,1.18,.68), az * az), float3(.11,.35,.66), 1 - exp(-y * 4.2));
  c += float3(1.5,.86,.42) * (.55 * pow(sd, 12.f) + 1.6 * pow(sd, 90.f));
  if (detail && d.y > .015) { float2 q = d.xz / (d.y + .12) * 1.1; float n = fbm(float3(q, 3.1), 6), m = smoothstep(.50f, .74f, n) * smoothstep(.015f, .16f, d.y);
    float lit = smoothstep(.45f, .75f, fbm(float3(q + normalize(sun.xz) * .22, 3.1), 4)); c = mix(c, mix(float3(1.75,1.18,.78), float3(.44,.42,.48), lit) * (.7 + .9 * pow(sd, 4.f)), m * .85); }
  if (d.y < 0) c = mix(c, float3(.24,.21,.18), smoothstep(0.f, -.03f, d.y));
  return c;
}
// ---------- 스노볼 바깥의 방: 초점이 나간 트리 불빛 ----------
static float3 pal(uint s) { switch (s % 6u) { case 0: return float3(1,.62,.26); case 1: return float3(1,.085,.04); case 2: return float3(.10,.85,.22); case 3: return float3(.13,.34,1); case 4: return float3(1,.70,.18); default: return float3(1,.76,.48); } }
static float3 room(float3 d, float on, float dim) {
  float az = atan2(d.x, -d.z), el = asin(clamp(d.y, -1.f, 1.f)); float3 c = float3(.105,.050,.026) * (.30 + .9 * exp(-az*az*1.1) * exp(-(el-.1)*(el-.1)*1.6)); c = mix(float3(.012,.017,.034), c, dim);
  float tx = az - .06, top = .66 - el, tw = clamp(top * .46f, 0.f, .42f), tree = smoothstep(.05f, -.03f, abs(tx) - tw) * smoothstep(-.42f, -.3f, el); c = mix(c, float3(.012,.030,.016) * (.4 + .6 * dim), tree * .8);
  float2 q = float2(az, el) / .046; int2 b = int2(floor(q)); for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { int2 i = b + int2(x, y); float h = h3(int3(i, 31)); float2 jc = float2(i) + .5 + .55 * (float2(h3(int3(i, 32)), h3(int3(i, 33))) - .5), a = jc * .046; float t2 = clamp((.66f - a.y) * .46f, 0.f, .42f);
    bool in = abs(a.x - .06) < t2 && a.y > -.36 && a.y < .64; float pr = in ? .52 : (a.y > -.05 && a.y < .75 ? .055 : .0); if (h > pr) continue; float lv = smoothstep(0.f, .12f, on - h3(int3(i, 34)) * .88); if (lv <= 0) continue;
    float R = .30 + .12 * h3(int3(i, 35)), l = length(q - jc), m = smoothstep(R, R - .05, l) * (.72 + .5 * smoothstep(R * .55, R, l)); uint k = Rng::h(uint(h3(int3(i, 36)) * 4e9)); c += pal(k % 10u < 6u ? 5u * (k & 1u) : k) * m * lv * (in ? 1.0 : .5) * (.6 + .9 * h3(int3(i, 37))); }
  // 카메라 뒤의 창문: 유리와 금속에 비치는 하이라이트
  float2 w = float2(abs(az) - 2.15, el - .62); if (az < 0 && abs(w.x) < .27 && abs(w.y) < .33 && abs(w.x) > .018 && abs(w.y + .02) > .018) c += float3(1.0,.93,.82) * 5.5 * max(dim, .15f); w = float2(az - 1.9, el - .35); if (abs(w.x) < .10 && abs(w.y) < .42) c += float3(1.,.72,.42) * 3.2 * max(dim, .15f);
  return c; }
// ---------- 재질 ----------
struct Surf { float3 alb, n, emi; float rough, metal, spec; };
static float floorPuddle(float3 p) { return smoothstep(.575f, .615f, fbm(float3(p.x * .33, 0, p.z * .55) + 4.7, 4)); }
struct Panel { float groove, bolt, tone, tread; };
static Panel panel(float2 q) { float2 c = floor(q / 3.2), f = fract(q / 3.2) * 3.2; float h = h3(int3(int2(c), 5)), sz = 3.2; if (h > .42) { sz = h > .80 ? .8 : 1.6; } float2 c2 = floor(f / sz), g = f - c2 * sz; float2 e = min(g, sz - g); Panel p; p.groove = min(e.x, e.y); float2 b = abs(e - .085); p.bolt = length(e - .085); p.tone = h3(int3(int2(c * 8 + c2), 9)); p.tread = h3(int3(int2(c * 8 + c2), 13)) > .74 ? 1 : 0; return p; }
static float2 planeUV(float3 p, float3 n) { return abs(n.y) > .6 ? p.xz : abs(n.x) > .6 ? p.zy : p.xy; }
static float height(uint mat, float3 p, float3 lp, float3 nrm) {
  switch (mat) {
    case 0: { float id, c = cell(p.xz * .42 + .35 * float2(vn(p * 2.1), vn(p * 2.3 + 9)), id); float crack = smoothstep(.0075f, .0f, c) * step(.52f, vn(float3(p.xz * .3, 8)));
      return (.0028 * fbm(p * 9, 4) + .0009 * vn(p * 130) - .006 * crack) * (1 - floorPuddle(p)); }
    case 1: return .0030 * fbm(p * 5, 4) + .0008 * vn(p * 90) - .003 * smoothstep(.80f, .86f, vn(p * 31));
    case 2: return .0018 * fbm(lp * 38, 3) + .0008 * vn(lp * 230) - .0025 * smoothstep(.74f, .8f, vn(lp * 60));
    case 3: return .0011 * fbm(lp * 3.1, 3) + .00016 * vn(lp * 75) - .0012 * smoothstep(.62f, .95f, vn(lp * 6.5)) - .00035 * smoothstep(.72f, .8f, vn(lp * float3(5, 120, 22)));
    case 4: return .0012 * fbm(lp * 7, 3);
    case 12: case 16: { bool fl = mat == 12; float2 q = fl ? lp.xz + 1.6 : planeUV(p, nrm) + float2(0, .2); Panel k = panel(q); float3 pl = fl ? lp : p; float2 t = q * 26; float dia = max(smoothstep(.34f, .22f, length((fract(float2(t.x + t.y, t.x - t.y) * .5) - .5) * float2(2.4, .8))), 0.f);
      return .0010 * fbm(pl * 2.4, 3) + .0003 * vn(pl * 60) - .005 * smoothstep(.016f, .006f, k.groove) + .0032 * smoothstep(.018f, .012f, k.bolt) + .0011 * dia * k.tread * step(.05f, k.groove); }
    case 18: return .0009 * vn(float3(lp.xy * 210, lp.z * 5)) + .0010 * vn(float3(lp.xy * 70, lp.z * 2.4));
    case 6: case 7: case 13: return .0012 * fbm(lp * 90, 2);
    case 10: return .02 * fbm(p * 1.7, 4);
    case 27: return .012 * fbm(p * 2.6, 4) + .0022 * vn(p * 34) + .004 * vn(float3(p.x * 5.5 + p.z * 2, 1, p.z * 1.3));
    case 24: { return .006 * vn(float3(p.x * 15, p.z * .55, 1)); }
    default: return 0; }
}
static Surf shadeBase(uint mat, float3 p, float3 lp, float3 n, float3 ln, uint seed, float prm, bool detail) {
  Surf s; s.n = n; s.emi = 0; s.metal = 0; s.spec = .04; float sd = float(Rng::h(seed)) * 2.3283064e-10, sd2 = float(Rng::h(seed + 77u)) * 2.3283064e-10; int o = detail ? 5 : 2;
  switch (mat) {
    case 0: { // 콘크리트 바닥
      float a = fbm(p * .55, o), b = fbm(p * 3.1 + 5, o), pu = floorPuddle(p), damp = smoothstep(.50f, .60f, fbm(float3(p.x * .33, 0, p.z * .55) + 4.7, 4));
      s.alb = mix(float3(.23,.215,.195), float3(.42,.40,.37), a * .65 + b * .35); s.rough = .62 + .25 * b;
      if (detail) { s.alb *= .82 + .3 * vn(p * 60); float id, c = cell(p.xz * .42 + .35 * float2(vn(p * 2.1), vn(p * 2.3 + 9)), id); s.alb *= 1 - .60 * smoothstep(.0075f, .0f, c) * step(.52f, vn(float3(p.xz * .3, 8))); }
      float jx = abs(fract(p.x / 5) - .5) * 5; s.alb *= 1 - .7 * smoothstep(.012f, .004f, abs(jx - 2.5));
      s.alb *= 1 - .5 * smoothstep(.56f, .8f, fbm(float3(p.x * .12, 1, p.z * 2.4), 4)) * step(abs(p.z), 3.4f); // 타이어 자국
      float lane = smoothstep(.055f, .045f, abs(abs(fract(p.x / 2.5) - .5) * 2.5 - 1.25)) * step(p.z, -1.7f) * step(-3.9f, p.z) + smoothstep(.055f, .045f, abs(p.z + 1.7f));
      float wear = smoothstep(.40f, .58f, fbm(p * 4.3 + 30, o + 1)); s.alb = mix(s.alb, float3(.72,.69,.60), saturate(lane) * wear * .85);
      s.alb *= 1 - .52 * damp; s.rough = mix(s.rough, .30, damp * .7); s.rough = mix(s.rough, .035, pu); s.alb = mix(s.alb, s.alb * .55, pu); break; }
    case 1: { // 구조 콘크리트: 거푸집 자국, 물때, 위험 표시 도색
      float2 u = abs(n.y) > .7 ? p.xz : abs(n.x) > .7 ? p.zy : p.xy; float a = fbm(p * .8 + 11, o), b = fbm(p * 6, o);
      s.alb = mix(float3(.30,.285,.265), float3(.50,.48,.45), a * .7 + b * .3); s.rough = .82;
      float2 g = abs(fract(u / float2(2.5, 1.53)) - .5) * float2(2.5, 1.53), e = float2(1.25, .765) - g; s.alb *= 1 - .45 * smoothstep(.014f, .003f, min(e.x, e.y));
      if (detail) { float2 t = abs(abs(fract(u / float2(1.25, 1.53)) - .5) * float2(1.25, 1.53) - float2(.31, .38)); s.alb *= 1 - .75 * smoothstep(.024f, .017f, length(t)); s.alb *= 1 - .3 * smoothstep(.83f, .87f, vn(p * 64)); }
      if (abs(n.y) < .5) { float st = fbm(float3(u.x * 3.2, u.y * .16, 5), 4); s.alb *= 1 - .55 * smoothstep(.52f, .75f, st) * smoothstep(.2f, 4.4f, p.y); s.alb = mix(s.alb, s.alb * float3(.55,.5,.42), smoothstep(.55f, .0f, p.y + .35 * b)); }
      if (prm > .5 && p.y < 1.25 && abs(n.y) < .5) { float w = smoothstep(.36f, .50f, fbm(p * 5.5 + 3, o + 1)), k = step(.5f, fract((u.x + u.y) * 2.1)); s.alb = mix(s.alb, k > 0 ? float3(.78,.47,.035) : float3(.035,.034,.033), w * step(.12f, p.y)); s.rough = mix(s.rough, .5, w); } break; }
    case 2: case 6: { // 벽돌과 파편
      float a = fbm(lp * 26 + sd * 90, o), sp = vn(lp * 190 + sd * 50); float3 c = mix(float3(.29,.080,.045), float3(.43,.155,.085), sd); c = mix(c, float3(.13,.055,.045), step(.84f, sd2)); c = mix(c, float3(.42,.24,.15), step(sd2, .10f) * .7);
      s.alb = c * (.62 + .65 * a) * (.86 + .28 * sp); s.rough = .9;
      if (mat == 2) { float e = min(.0497 - abs(lp.y), prm - abs(lp.z)), jo = vn(lp * 70 + sd * 20) * .0045, mort = max(smoothstep(.0085f, .0062f, e + jo - .002), max(smoothstep(.6f, .9f, abs(ln.y)), smoothstep(.6f, .9f, abs(ln.z))) * smoothstep(.36f, .5f, fbm(lp * 19 + sd * 40, 3))); s.alb = mix(s.alb, float3(.40,.38,.35) * (.65 + .5 * sp), mort * .92);
        s.alb = mix(s.alb, float3(.52,.49,.45), .30 * smoothstep(.58f, .74f, fbm(lp * 9 + sd * 77, 4))); }
      break; }
    case 3: { // 강철 구: 긁힘, 녹, 용접선, 충돌할수록 쌓이는 먼지
      float a = fbm(lp * 2.2, o), b = fbm(lp * 9 + 3, o + 1), fine = fbm(lp * 34, o), rust = smoothstep(.585f, .64f, a * .60 + b * .26 + fine * .14), seam = smoothstep(.030f, .018f, abs(lp.x + .004 * vn(lp * 40)));
      float scr = smoothstep(.70f, .9f, vn(lp * float3(3, 90, 12))) + smoothstep(.72f, .9f, vn(lp * float3(70, 5, 17)));
      s.metal = 1; s.alb = float3(.60,.585,.565) * (.78 + .3 * b); s.rough = .15 + .20 * smoothstep(.35f, .7f, b) + .14 * scr + .10 * smoothstep(.45f, .7f, fine);
      s.alb = mix(s.alb, float3(.30,.27,.25), seam * .8); s.rough = mix(s.rough, .5, seam);
      s.metal = mix(s.metal, 0.f, rust); s.alb = mix(s.alb, mix(float3(.035,.021,.016), float3(.078,.038,.023), smoothstep(.3f, .7f, fine)), rust); s.rough = mix(s.rough, .85, rust);
      float du = prm * smoothstep(.42f, .62f, fbm(lp * 5.3 + 21, o + 1)) * (.55 + .6 * fine); du = saturate(du * 1.1) * mix(.35f, 1.f, smoothstep(.5f, .75f, vn(lp * float3(2, 14, 14)))) * .8; s.metal *= 1 - du; s.alb = mix(s.alb, float3(.125,.103,.088) * (.6 + .7 * fine), du); s.rough = mix(s.rough, .95, du); break; }
    case 4: { // 도색 드럼통
      float3 c = prm < .34 ? float3(.035,.13,.33) : prm < .67 ? float3(.52,.045,.028) : float3(.66,.36,.03); float a = fbm(lp * 5 + sd * 60, o), b = fbm(lp * 21 + sd * 31, o);
      float rib = smoothstep(.022f, .008f, min(abs(abs(lp.y) - .15f), abs(abs(lp.y) - .435f))), rust = smoothstep(.60f, .68f, a * .7 + b * .3 + rib * .10 + .1 * smoothstep(.25f, .45f, abs(lp.y)));
      s.alb = c * (.75 + .4 * a); s.rough = .32 + .25 * b; s.spec = .05; if (abs(lp.y) < .1 && ln.y < .5) s.alb = mix(s.alb, float3(.7), .85 * smoothstep(.4f, .5f, b + .1));
      s.alb = mix(s.alb, mix(float3(.13,.05,.024), float3(.33,.14,.06), b), rust); s.rough = mix(s.rough, .9, rust); break; }
case 13: s.alb = mix(float3(.045,.024,.016), float3(.17,.075,.038), vn(lp * 5 + sd * 40)) * (.7 + .5 * vn(lp * 21 + sd * 9)); s.rough = .92; break;
    case 14: s.alb = float3(.76,.84,.81); s.rough = .32; s.spec = .06; break; // 유리의 깨진 단면
    case 15: s.alb = float3(.74,.74,.71); s.rough = .6; break;                 // 유리의 띠 시트지와 먼지
    case 18: { // 목재: 나이테와 결, 부러진 속살은 밝다
      float3 w = prm > 0 ? lp * prm * 4 : lp; if (prm < 0) w.z += -prm - 10; float2 c = w.xy + float2(.10 + .16 * sd, .07 + .14 * sd2); float wob = .010 * fbm(float3(w.xy * 9, w.z * 1.1 + sd * 30), 3), rr = length(c) + wob, ring = pow(.5 + .5 * sin(rr * 420), 2.f), fine = vn(float3(w.xy * 240, w.z * 5)), bl = fbm(float3(w.xy * 5, w.z * .9) + sd * 70, o);
      s.alb = mix(float3(.52,.335,.170), float3(.300,.155,.066), ring * .62 + .22 * fine) * (.66 + .50 * bl) * (.80 + .35 * sd2); if (sd > .72 && prm <= 0) s.alb = mix(s.alb, float3(.245,.225,.200) * (.7 + .5 * fine), .75); if (prm > 0) s.alb = mix(s.alb, float3(.62,.43,.235), .55); if (abs(ln.z) > .7) s.alb *= .82; s.rough = .72 + .15 * fine; break; }
    case 7: s.alb = mix(float3(.10,.095,.09), float3(.36,.33,.30), sd * sd) * (.55 + .6 * vn(lp * 9 + sd * 9) + .35 * vn(lp * 44)); s.rough = .85; break;
    case 8: s.alb = 0; s.rough = 1; s.emi = float3(1, .42, .10) * prm; break;
    case 9: { float a = fbm(p * 7, o); s.alb = mix(float3(.16,.155,.15), float3(.20,.085,.04), smoothstep(.45f, .65f, a)); s.metal = 1 - smoothstep(.45f, .65f, a); s.rough = .42 + .3 * a; break; }
    case 10: { float a = fbm(p * .35, o + 1), b = fbm(p * 5, o); s.alb = mix(float3(.19,.155,.115), float3(.21,.20,.10), smoothstep(.45f, .6f, a)) * (.65 + .7 * b); s.rough = .95; break; }
    case 19: case 27: { float a = fbm(p * 1.3, o); s.alb = mix(float3(.80,.85,.93), float3(.93,.945,.965), a) * (.94 + .06 * vn(p * 60)); s.rough = .72; s.spec = .035; break; }
    case 20: { uint k = uint(prm + .5); float2 u = planeUV(lp, ln); float3 A, B; int pt = 0; switch (k % 7u) { case 0: A = float3(.56,.018,.022); B = float3(.88,.85,.80); pt = 1; break; case 1: A = float3(.020,.17,.075); B = float3(.80,.52,.13); pt = 0; break; case 2: A = float3(.86,.82,.74); B = float3(.56,.022,.025); pt = 2; break; case 3: A = float3(.030,.075,.28); B = float3(.85,.87,.92); pt = 1; break; case 4: A = float3(.72,.44,.09); B = float3(.58,.03,.02); pt = 0; break; case 5: A = float3(.018,.12,.055); B = float3(.52,.02,.02); pt = 2; break; default: A = float3(.84,.84,.86); B = float3(.03,.20,.10); pt = 1; }
      float m = 0; if (pt == 0) m = step(.62f, fract((u.x + u.y) * 1.55)); else if (pt == 1) { float2 g = fract(float2(u.x + u.y, u.x - u.y) * 1.25) - .5; m = smoothstep(.20f, .17f, length(g)); } else { float2 g = abs(fract(u * 1.15) - .5); m = saturate(.55 * step(g.x, .15f) + .55 * step(g.y, .15f)); }
      s.alb = mix(A, B, m) * (.90 + .12 * vn(lp * 40)); s.rough = .30; s.spec = .05; break; }
    case 21: { uint k = uint(prm + .5); s.rough = .22; s.spec = .05; switch (k) { case 0: s.alb = float3(.58,.020,.018); break; case 1: s.alb = float3(1.0,.68,.25); s.metal = 1; s.rough = .24; break; case 2: s.alb = float3(.030,.030,.034); s.rough = .32; break; case 3: s.alb = float3(.018,.16,.070); break; case 4: s.alb = float3(.86,.83,.76); s.rough = .4; break; case 5: s.alb = float3(.62,.62,.64); s.metal = 1; s.rough = .28; break; case 6: s.alb = float3(.16,.075,.035); s.rough = .65; break; default: s.alb = float3(.80,.045,.040); s.rough = .16; } break; }
    case 23: { float cr = .36 * pow(max(1 - lp.y, .001f), .9f) + .02, t = length(lp.xz) / cr, w = vn(lp * 34 + sd * 40); s.alb = mix(float3(.008,.035,.018), float3(.030,.150,.060), smoothstep(.25f, .95f, t)) * (.7 + .6 * w); float fr = smoothstep(.80f, 1.02f, t + .22 * (w - .5)); s.alb = mix(s.alb, float3(.86,.90,.94), fr * .85); s.rough = .7; break; }
    case 24: { // 월넛 원목: 넓은 판, 멀어지는 방향으로 흐르는 가는 결과 물결무늬
      float w0 = 700, bd = floor(p.x / w0 + .37), f = abs(fract(p.x / w0 + .37) - .5) * w0, id = h3(int3(int(bd), 3, 1)); float3 q = float3((fract(p.x / w0 + .37) - .5) * w0, p.z + id * 900, id * 60); float bend = 5.5 * (fbm(float3(q.x * .035, q.y * .010, q.z), 4) - .5), cx = q.x * .30 + bend * 2.4 + 5, rr = sqrt(cx * cx + pow(9 + 7 * vn(float3(q.y * .006, 2, q.z)), 2.f)), ring = .5 + .5 * sin(rr * 6.2 + 1.7 * vn(q * float3(.3, .05, 1)));
      float fine = fbm(float3(q.x * 3.6, q.y * .10, q.z), 4), pore = smoothstep(.66f, .80f, vn(float3(q.x * 15, q.y * .55, q.z + 4))), tone = fbm(float3(q.x * .05, q.y * .015, q.z + 9), 3); s.alb = mix(float3(.034,.019,.012), float3(.098,.056,.033), saturate(.10 + .46 * pow(ring, 1.5f) + .36 * fine + .35 * (tone - .4))) * (.86 + .28 * id); s.alb *= 1 - .22 * pore; s.alb *= 1 - .75 * smoothstep(w0 * .5 - .30, w0 * .5 - .10, f); s.rough = .25 + .13 * fine + .12 * pore; s.spec = .045; break; }
    case 25: case 26: { float th = atan2(lp.z, lp.x), a = fbm(float3(th * 3, lp.y * 1.3, 2), 5), g = fbm(float3(th * 7, lp.y * 7.5, 5), 4); s.alb = mix(float3(.022,.0085,.0055), float3(.088,.034,.019), a * .45 + g * .55); s.rough = .27 + .10 * g; s.spec = .05; break; }
    case 28: { float2 u = abs(n.x) > .6 ? p.zy : p.xy, g = fract(u / float2(.72, .86)); int3 c = int3(floor(float3(u / float2(.72, .86), sd * 99))); float win = step(.24f, g.x) * step(g.x, .76f) * step(.26f, g.y) * step(g.y, .80f) * step(abs(n.y), .4f); s.alb = mix(float3(.30,.22,.18) * (.5 + .8 * sd), float3(.05), win); s.rough = .8; s.emi = float3(3.4, 1.75, .62) * win * smoothstep(0.f, .1f, prm - .9 * h3(c)) * step(.30f, h3(c + 5)); break; }
    default: { float2 u = abs(n.x) > .5 ? p.zy : p.xy; float2 g = fract(u / float2(3.1, 3.3)); float lit = step(.86f, h3(int3(floor(float3(u / float2(3.1, 3.3), sd * 99))))); float win = step(.22f, g.x) * step(g.x, .8f) * step(.3f, g.y) * step(g.y, .82f) * step(abs(n.y), .5f); s.alb = mix(float3(.36,.33,.31) * (.6 + .6 * sd), float3(.05,.06,.07), win); s.rough = mix(.9f, .12f, win); s.emi = float3(1.6, 1.0, .5) * lit * win; s.alb *= .8 + .4 * fbm(p * .3, 3); }
  }
  s.rough = clamp(s.rough, .03f, 1.f); return s;
}
// 격납고 강철 패널. q = 패널 평면 좌표(m). 큰 판이 무작위로 잘게 나뉘고, 홈과 볼트, 미끄럼 방지 무늬가 있다
static Surf shade(uint mat, float3 p, float3 lp, float3 n, float3 ln, uint seed, float prm, bool detail, bool xm) { if (mat == 17) { Surf s = shadeBase(1, p, lp, n, ln, seed, 0, false); s.alb = .02; s.emi = prm > .5 ? float3(14, 5.2, 1.1) : float3(8.5, 10.6, 12); return s; }
  if (mat != 12 && mat != 16) return shadeBase(mat, p, lp, n, ln, seed, prm, detail);
  Surf s; s.n = n; s.emi = 0; s.spec = .04; int o = detail ? 5 : 2; bool fl = mat == 12; float3 pl = fl ? lp : p; float2 q = fl ? lp.xz : planeUV(p, n); Panel k = panel(q + (fl ? float2(1.6, 1.6) : float2(0, .2)));
  float a = fbm(pl * .7 + 3, o), b = fbm(pl * 4.6 + 8, o), c = fbm(pl * 22, o); s.metal = 1; s.alb = float3(.36,.385,.41) * (.55 + .42 * k.tone + .30 * a); s.rough = .23 + .12 * k.tone + .20 * b + .08 * c;
  if (prm > 2.5 && !fl) { float3 paint = prm < 3.5 ? float3(.035,.115,.125) : prm < 4.5 ? float3(.42,.135,.025) : float3(.46,.46,.44); float wear = smoothstep(.72f, .68f, b * .6 + c * .4); s.metal = 1 - wear; s.alb = mix(s.alb, paint * (.75 + .4 * a), wear); s.rough = mix(s.rough, .42, wear); }
  float grime = smoothstep(.48f, .72f, a * .6 + b * .4 + .10 * exp(-k.groove * 16)); s.alb *= 1 - .45 * grime; s.rough = mix(s.rough, .62, grime * .6); float ox = smoothstep(.62f, .70f, b * .55 + c * .25 + .16 * exp(-k.groove * 22)); s.metal *= 1 - ox; s.alb = mix(s.alb, float3(.11,.055,.032) * (.6 + .8 * c), ox); s.rough = mix(s.rough, .85, ox);
  float mark = 0; float3 mc = xm ? float3(.60,.022,.022) : float3(.70,.43,.035), mk = xm ? float3(.86,.86,.84) : float3(.030); float wear = smoothstep(.36f, .50f, fbm(pl * 3.7 + 17, o + 1));
  if (fl) { float r = length(lp.xz), th = atan2(lp.z, lp.x); mark = smoothstep(.19f, .17f, abs(r - 5.2)) + smoothstep(.075f, .06f, abs(r - 6.0)) * step(.35f, fract(th * 6 / PI)); float2 d = abs(lp.xz); mark = max(mark, smoothstep(.13f, .115f, min(d.x, d.y)) * step(3.6f, r) * step(r, 4.7f)); float g = min(abs(d.y - 12.6), 9.f); if (g < .30 && d.y > 6.4) { mark = 1; if (fract((lp.x + lp.z) * .8) < .5) mc = mk; }
    float hot = prm > 0 ? 1 - smoothstep(.75f, 1.6f, r + .3 * (b - .5)) : 0; if (hot > 0) { float sc = smoothstep(.55f, .8f, vn(float3(th * 19 + 2 * vn(float3(r * 4, th * 3, 2)), r * 3.1, 1))); s.metal = mix(s.metal, 1.f, hot); s.alb = mix(s.alb, float3(.60,.60,.59), hot * (.6 + .16 * sc)); s.rough = mix(s.rough, .36 + .14 * sc, hot); s.alb *= mix(1.f, .30f + .75f * smoothstep(.15f, 1.35f, r), hot); wear *= 1 - hot; } s.rough *= .80; }
  else if (prm > .5 && prm < 1.5) { mark = 1; if (fract((q.x + q.y) * 1.05) < .5) mc = mk; }
  else if (prm > 1.5 && prm < 2.5) { float2 z = float2(abs(p.z), p.y + 9); float v = fract((z.y - z.x * .8) * .42); mark = step(v, .20f) * step(z.x, 4.6f) * step(.8f, z.y) * step(z.y, 5.6f); if (z.x < .035) { s.alb *= .12; mark = 0; } }
  else if (prm < .5 && abs(n.y) < .5 && p.y > -.62 && p.y < 0) { mark = 1; if (fract((q.x + q.y) * .9) < .5) mc = mk; }
  mark = saturate(mark) * wear * .92; s.metal *= 1 - mark; s.alb = mix(s.alb, mc * (.8 + .3 * b), mark); s.rough = mix(s.rough, .48, mark);
  s.alb *= 1 - .82 * smoothstep(.016f, .007f, k.groove) - .35 * smoothstep(.020f, .013f, k.bolt); s.rough = clamp(s.rough, .06f, 1.f); return s; }
// ---------- BSDF ----------
static void onb(float3 n, thread float3& t, thread float3& b) { float s = n.z >= 0 ? 1.f : -1.f, a = -1 / (s + n.z), c = n.x * n.y * a; t = float3(1 + s*n.x*n.x*a, s*c, -s*n.x); b = float3(c, s + n.y*n.y*a, -n.y); }
static float3 cone(float3 ax, float cosM, float2 u) { float3 t, b; onb(ax, t, b); float c = mix(cosM, 1.f, u.x), s = sqrt(max(0.f, 1 - c*c)), f = 2*PI*u.y; return t*cos(f)*s + b*sin(f)*s + ax*c; }
static float smithL(float c, float a2) { return 2 * c / (c + sqrt(a2 + (1 - a2) * c * c)); }
static float3 evalB(Surf s, float3 v, float3 l) { // BSDF * cos
  float nl = dot(s.n, l), nv = max(1e-3f, dot(s.n, v)); if (nl <= 0) return 0; float3 h = normalize(v + l); float a = s.rough * s.rough, a2 = max(a * a, 1e-5f), nh = saturate(dot(s.n, h)), vh = saturate(dot(v, h));
  float dd = nh * nh * (a2 - 1) + 1, D = a2 / (PI * dd * dd); float3 F0 = mix(float3(s.spec), s.alb, s.metal), F = F0 + (1 - F0) * pow(1 - vh, 5.f);
  return F * D * smithL(nl, a2) * smithL(nv, a2) / (4 * nv) + (1 - s.metal) * s.alb / PI * (1 - F) * nl; }
typedef intersector<triangle_data, instancing> Isect;
static float vis(instance_acceleration_structure as, float3 o, float3 d, float tmax) { Isect i; i.assume_geometry_type(geometry_type::triangle); i.force_opacity(forced_opacity::opaque); i.accept_any_intersection(true);
  ray r(o, d, 0.f, tmax); if (i.intersect(r, as, 1).type != intersection_type::none) return 0; return i.intersect(r, as, 2).type != intersection_type::none ? .72 : 1; }
constexpr sampler vs(filter::linear, address::clamp_to_zero);
static float dust(float3 p, constant FrameU& f, texture3d<float> vol, bool detail) { float3 u = (p - f.volMin.xyz) / (f.volMax.xyz - f.volMin.xyz); if (any(u < 0) || any(u > 1)) return 0; float d = vol.sample(vs, u).x; if (d < .002) return 0;
  if (detail) { float3 q = p * 2.1 + float3(-f.misc.x * .9, -f.misc.x * .25, 0); q += 1.3 * float3(vn(q * 1.3 + 7), vn(q * 1.3 + 31), vn(q * 1.3 + 57)); float n = fbm(q, 5); d *= smoothstep(.36f, .66f, n + min(d, 2.f) * .07) * 1.9; } return d * f.misc.z; }
// 전구 직접광: 가까운 전구일수록 자주 고른다(가중 표본)
static int pickLamp(device const Inst* I, uint n, float3 p, float3 nr, bool iso, float u, thread float3& l, thread float& dist, thread float3& E) { float W = 0, wk = 0; int k = -1; for (uint i = 0; i < n; i++) { float P = I[i].p; if (P <= 0) continue; float3 v = float3(I[i].r0.w, I[i].r1.w, I[i].r2.w) - p; float d2 = max(dot(v, v), .02f), c = iso ? 1.f : max(0.f, dot(v, nr) / sqrt(d2)) + .02f, w = P * c / d2; W += w; float q = w / W; if (u < q) { k = i; wk = w; u /= q; l = v; dist = sqrt(d2); } else u = (u - q) / max(1e-6f, 1 - q); }
  if (k < 0) return -1; l /= dist; E = pal(I[k].seed) * I[k].p / (dist * dist) * (W / wk); return k; }
kernel void trace(uint2 id [[thread_position_in_grid]], constant FrameU& f [[buffer(0)]], constant Cam& cam [[buffer(1)]], device const Inst* inst [[buffer(2)]], device const MeshRef* mref [[buffer(3)]],
                  device const Vtx* vtx [[buffer(4)]], device const uint* idx [[buffer(5)]], device float4* oC [[buffer(6)]], device float4* oA [[buffer(7)]], device float4* oN [[buffer(8)]],
                  instance_acceleration_structure as [[buffer(9)]], texture3d<float> vol [[texture(0)]]) {
  float3 sumC = 0, sumA = 0, sumN = 0, sun = f.sun.xyz, sunC = (f.flags == 2 ? float3(1, .84, .66) : float3(1, .76, .50)) * f.sun.w; bool xm = f.flags == 2; float far = xm ? 1600 : 400, sunR = xm ? .9965 : .99996; Isect is; is.assume_geometry_type(geometry_type::triangle); is.force_opacity(forced_opacity::opaque);
  for (uint k = 0; k < f.spp; k++) {
    Rng r{id, f.sub * f.spp + k, f.spp * f.subs, f.frame * 97u}; float2 j = r.next(), l = r.next();
    float2 uv = (2 * (float2(id) + j) - float2(f.w, f.h)) / float(f.h) * cam.pos.w; float3 pd = cam.fwd.xyz + cam.right.xyz * uv.x - cam.up.xyz * uv.y;
    l = sqrt(l.x) * float2(cos(2*PI*l.y), sin(2*PI*l.y)) * cam.right.w; float3 o = cam.pos.xyz + cam.right.xyz * l.x + cam.up.xyz * l.y, d = normalize(cam.pos.xyz + pd * cam.up.w - o);
    float3 th = 1, L = 0, aA = 0, aN = 0; bool first = true, delta = true; int diff = 0; float primT = 1e9; float3 volL = 0; float volT = 1, lastR = 0; bool vd = false, fk = false; float r0 = length(o - f.g.xyz); bool slab = xm && r0 > f.g.w - .02 && r0 < f.g.w + .42; // 카메라가 유리 두께 안에 있는 순간
    for (int b = 0; b < 14 && diff < 5; b++) {
      auto h = is.intersect(ray(o, d, 0.f, far), as, 0xFF); bool miss = h.type == intersection_type::none; if (b == 0) primT = miss ? 90 : h.distance;
      if (xm ? (!vd && delta && length(o - f.g.xyz) < f.g.w) : b == 0) { vd = true; if (xm) primT = miss ? 90 : h.distance; // 먼지와 안개: 카메라 광선을 따라 투과율을 쌓고, 한 지점을 확률적으로 골라 빛을 계산
        float T = 1, wsum = 0, tm = min(primT, 70.f), pick = r.next().x, js = r.next().x, tp = 0; const int NS = 26; float prevt = 0;
        for (int i = 0; i < NS; i++) { float a = (i + js) / NS, t = tm * a * (.25 + .75 * a), dt = t - prevt; prevt = t; float sg = dust(o + d * t, f, vol, true) + f.misc.y, ab = 1 - exp(-sg * dt), w = T * ab; wsum += w; T *= 1 - ab; if (wsum > 0 && pick < w / wsum) { tp = t; pick /= w / wsum; } else if (wsum > 0) pick = (pick - w / wsum) / max(1e-5f, 1 - w / wsum); }
        volT = T; if (wsum > 1e-4) { float3 q = o + d * tp; float s = 0, od = 0; if (sun.y > 0) s = vis(as, q, sun, 90); if (s > 0) { float jt = r.next().x; for (int i = 0; i < 6; i++) od += dust(q + sun * ((i + jt) * .33), f, vol, false) * .33; }
          float dn = saturate(dust(q, f, vol, false) / (f.misc.y + 1e-3)); float3 salb = mix(float3(.95,.93,.90), float3(.88,.79,.70), dn); float g = .55, c = dot(d, sun), ph = (1 - g*g) / (4 * PI * pow(1 + g*g - 2*g*c, 1.5f)) * .75 + .25 / (4 * PI);
          if (f.flags) { float day = f.x.y, wo = xm ? 1 : saturate(f.misc.y * .6), rise = saturate((f.misc.y - .007) * 14), th0 = xm ? 1 : saturate(rise * 2 + dn); float3 amb = mix(float3(.030,.042,.075), float3(1.12,1.26,1.46) * (.72 + .56 * fbm(d * 3.4 + float3(f.misc.x * .8 + f.x.x * 1.9, f.x.x * .7, 3), 4)), day) * (xm ? mix(1.f, 1.14f, day) : 1 + .9 * rise); amb = mix(float3(.060,.069,.087), amb, th0); volL = wsum * .96 * (sunC * s * (xm ? .10 + .04 * day : mix(ph, .16 + ph * 1.3, th0) * (1 - .92 * rise)) * (exp(-od) + .6 * exp(-od * .2)) + amb); if (xm && f.nmesh) { float3 l, E; float ds; if (pickLamp(inst, f.nmesh, q, 0, true, r.next().x, l, ds, E) >= 0) volL += wsum * min(E, 6.f) * vis(as, q, l, ds - .2) * .10; } } else volL = wsum * salb * (sunC * s * ph * (exp(-od) + .50 * exp(-od * .25)) + mix(float3(.20,.23,.29) * .30, float3(.265,.232,.198) * 1.15, dn)); }
      }
      if (miss) { float3 c = xm ? room(d, f.x.z, f.x.w) : sky(d, sun, diff == 0); if (xm && diff > 0) c = min(c, 1.6f); if (delta && !xm) c += sunC * 60 * smoothstep(.99985f, .99993f, dot(d, sun)); L += th * c; if (first) { aA = saturate(c); aN = 0; } break; }
      device const Inst& I = inst[h.instance_id]; MeshRef m = mref[I.mesh]; uint3 tri = uint3(idx[m.i + h.primitive_id*3], idx[m.i + h.primitive_id*3 + 1], idx[m.i + h.primitive_id*3 + 2]) + m.v; float2 bc = h.triangle_barycentric_coord; float3 w = float3(1 - bc.x - bc.y, bc.x, bc.y);
      float3 a0 = vtx[tri.x].p, a1 = vtx[tri.y].p, a2 = vtx[tri.z].p, lp = a0*w.x + a1*w.y + a2*w.z, ln = normalize(float3(vtx[tri.x].n)*w.x + float3(vtx[tri.y].n)*w.y + float3(vtx[tri.z].n)*w.z), lg = cross(a1 - a0, a2 - a0);
      float3 n = normalize(float3(dot(I.r0.xyz, ln), dot(I.r1.xyz, ln), dot(I.r2.xyz, ln))), ng = normalize(float3(dot(I.r0.xyz, lg), dot(I.r1.xyz, lg), dot(I.r2.xyz, lg))); if (dot(ng, n) < 0) ng = -ng;
      float3 p = o + d * h.distance; bool inside = dot(ng, d) > 0; float eps = 2e-4 + 1e-5 * h.distance;
      uint mat = I.mat; bool dome = mat == 5 && I.p < -.5; if (mat == 27 && I.p >= 0) { float rr = length(p.xz - f.g.xz), fr = I.p * 42 - .8 * vn(float3(p.xz * 1.7, 3)) - .5; if (rr < fr) { o = p + d * eps; continue; } }
      if (mat == 29) { if (!delta || r.next().x < smoothstep(0.f, 2.6f, I.p - (lp.x - .3 * (lp.y + 6.5)))) { o = p + d * eps; continue; } mat = 25; } // 매끈한 나무가 왼쪽부터 스러지며 아래의 금빛 음각이 드러난다
      if (mat == 5 && !dome) { bool chip = I.p < .5, edge = !chip && abs(ln.x) < .5; float2 dc = float2(fract((lp.z + floor(I.p / 8) * .01 - 3) / .13) - .5, (lp.y + fmod(I.p, 8.f) - 1 - 1.40) / .13); dc.y = abs(abs(dc.y) - .5); float pf = chip ? .42 : edge ? .60 : max(.88 * step(length(dc), .27f), .035 + .16 * smoothstep(.45f, .8f, fbm(float3(p.y, p.z, 2) * 2.3, 4))); if (r.next().x < pf) mat = chip || edge ? 14 : 15; }
      if (dome && slab) { slab = false; o = p + d * eps; continue; } // 유리 속에서 나가는 첫 면은 굴절시키지 않는다(두 겹으로 보이는 것을 막는다)
      if (mat == 5) { // 유리: 해가 반사되어 번쩍이는 빛을 따로 더한다
        if (!dome) { Surf g; g.alb = 0; g.n = dot(ng, d) > 0 ? -ng : ng; g.rough = I.p < .5 ? .20 : .035; g.metal = 0; g.spec = .05; float3 ls = cone(sun, .9998, r.next()), fs = evalB(g, -d, ls); if (fs.x > 1e-3) L += min(th * fs * sunC * PI * vis(as, p + g.n * eps, ls, 200), diff > 0 ? float3(3) : float3(I.p < .5 ? 26 : 1.5)); }
        float3 nn = dome ? (dot(n, d) > 0 ? -n : n) : inside ? -ng : ng; float eta = inside ? 1.5f : 1 / 1.5f, c = -dot(d, nn), k2 = 1 - eta*eta*(1 - c*c), F = 1; if (inside) th *= exp(-h.distance * (dome ? float3(.016, .006, .008) : float3(3.2, .7, 1.5)));
        if (k2 > 0) { float ct = sqrt(k2), rs = (eta*c - ct) / (eta*c + ct), rp = (c - eta*ct) / (c + eta*ct); F = .5 * (rs*rs + rp*rp); } if (dome) F *= (dot(n, d) < 0 && length(o - f.g.xyz) < f.g.w ? .42f : 1.f) * mix(.15f, 1.f, xm ? smoothstep(.12f, .8f, f.x.w) : 1.f);
        if (r.next().x < F) { d = reflect(d, nn); o = p + nn * eps; } else { d = normalize(eta * d + (eta*c - sqrt(max(0.f, k2))) * nn); o = p - nn * eps; }
        delta = true; continue; }
      if (inside) { ng = -ng; n = -n; }
      if (dot(n, d) > -.02) n = normalize(n - d * (dot(n, d) + .03));
      float glow = 1, ink = I.p - (lp.x - .3 * (lp.y + 6.5));
      if (mat == 12 && I.p > 0) { float2 q = lp.xz; float r = max(length(q), .05f), t = I.p, front = smoothstep(t * 42, t * 42 - 1.2, r), sl = .42 * exp(-t * .75) * exp(-r * .060) * front * (cos(4.2 * r - 62 * t) + .5 * cos(7.7 * r - 91 * t + 1)); n = normalize(n + float3(q.x, 0, q.y) / r * sl); glow = 1 + 1.3 * sl; } // 징처럼 바닥을 타고 퍼지는 진동
      Surf s = shade(mat, p, lp, n, ln, I.seed, I.p, diff == 0, xm); s.alb *= glow;
      if (mat == 22) { s.emi = pal(I.seed) * (I.p > 0 ? 14 * saturate(I.p * 40) : 0) * ((diff > 0 && lastR > .22) ? 0.f : 1.f); s.alb = pal(I.seed) * .5; }
      if (xm && mat == 8) s.emi = (length(p - f.g.xyz) > f.g.w + .3 ? float3(1,.53,.185) : pal(I.seed)) * I.p; if (xm && mat == 17) s.emi = float3(6.5, 3.4, 1.25) * I.p;
      if (mat == 26) { float dep = 23.4 + saturate((-3 - lp.y) / 7) - length(lp.xz), au = smoothstep(.13f, .24f, dep); s.metal = au; s.alb = mix(s.alb * mix(1.f, .45f, smoothstep(.02f, .13f, dep)), float3(1.0,.71,.32) * (.86 + .22 * vn(lp * 5)), au); s.rough = mix(s.rough, .33 + .08 * vn(lp * 11), au); float tm = f.x.x, gr = vn(lp * 13), ph = vn(lp * 5.5 + 40) * 6.283 * 3, tw = pow(.5 + .5 * sin(ph + tm * 2.1), 14.f) * smoothstep(.58f, .80f, gr); s.emi = float3(1.,.62,.22) * au * (.05 + .42 * exp(-max(ink - .6f, 0.f) * max(ink - .6f, 0.f) / 5.f) + .75 * tw * smoothstep(.5f, 3.f, ink)); }
      if (f.flags && mat != 3 && mat != 8 && mat != 19 && mat != 17 && mat != 21 && mat != 22 && mat != 23 && mat != 24 && mat != 25 && mat != 26 && mat != 27) { bool pit = p.y < -.7, hall = p.x < 76.2 && p.y < 4.7 && abs(p.z) < 4.5, in = !xm || length(p - f.g.xyz) < f.g.w; float cv = smoothstep(.50f, .78f, n.y + .5 * (fbm(p * 1.4, 3) - .5)); if (!xm && pit) { float gone = f.x.x < 0 ? 0 : smoothstep(-1.f, 0.f, f.x.x * 42 - length(p.xz - f.g.xz)); cv *= mat == 12 ? 1 - gone * smoothstep(.40f, .52f, fbm(p * .8 + 3, 4)) : 1 - .85 * gone; } if (mat == 12 && xm) cv = .75 * smoothstep(.50f, .62f, fbm(lp * .9 + 3, 4)); if (hall || !in) cv = 0; if (cv > 0) { float a = fbm(p * 1.3, 3); s.alb = mix(s.alb, mix(float3(.80,.85,.93), float3(.93,.945,.965), a), cv); s.metal *= 1 - cv; s.rough = mix(s.rough, .75, cv); } }
      if (diff == 0) { float e = max(.0012f, .0009f * h.distance); float h0 = height(mat, p, lp, n); float3 t, bt; onb(n, t, bt); // 높이장 범프
        float3 lt = float3(I.r0.x*t.x + I.r1.x*t.y + I.r2.x*t.z, I.r0.y*t.x + I.r1.y*t.y + I.r2.y*t.z, I.r0.z*t.x + I.r1.z*t.y + I.r2.z*t.z), lb = float3(I.r0.x*bt.x + I.r1.x*bt.y + I.r2.x*bt.z, I.r0.y*bt.x + I.r1.y*bt.y + I.r2.y*bt.z, I.r0.z*bt.x + I.r1.z*bt.y + I.r2.z*bt.z);
        float hx = height(mat, p + t*e, lp + lt*e, n), hy = height(mat, p + bt*e, lp + lb*e, n); s.n = normalize(n - (t * (hx - h0) + bt * (hy - h0)) / e); if (dot(s.n, d) > -.01) s.n = n; }
      float fog = xm ? 0 : 1 - exp(-max(0.f, h.distance - 45) * .015); if (b == 0 && fog > 0) { L += th * fog * sky(normalize(float3(d.x, .02, d.z)), sun, false) * .85; th *= 1 - fog; }
      L += th * min(s.emi, diff > 0 ? float3(2) : float3(1e4));
      if (first) { aA = s.metal > .5 ? mix(s.alb, float3(1), .0) : s.alb; aN = s.n; if (s.rough > .12) first = false; else first = false; }
      if (I.mat == 8 || I.mat == 22) { fk = b == 0 && length(p - f.g.xyz) > f.g.w + 1; break; }
      float3 v = -d, po2 = p + ng * eps, ls = cone(sun, sunR, r.next()); float3 fs = evalB(s, v, ls); if (max(fs.x, max(fs.y, fs.z)) > 0 && dot(ng, ls) > 0) { float vv = vis(as, po2, ls, 200); if (vv > 0) L += min(th * fs * sunC * vv * PI, diff > 0 ? float3(4) : float3(60)); }
      if (xm && f.nmesh && s.rough > .22 && length(p - f.g.xyz) < f.g.w + 6) { float3 l, E; float ds; if (pickLamp(inst, f.nmesh, p, s.n, false, r.next().x, l, ds, E) >= 0 && dot(ng, l) > 0) { float3 fb = evalB(s, v, l) * E; if (max(fb.x, max(fb.y, fb.z)) > 1e-4) L += min(th * fb * vis(as, po2, l, ds - .16), diff > 0 ? float3(1.5) : float3(20)); } }
      lastR = s.rough;
      // 다음 방향
      float3 F0 = mix(float3(s.spec), s.alb, s.metal); float fr = pow(1 - saturate(dot(s.n, v)), 5.f), ps = s.metal > .99 ? 1 : clamp(max(F0.x, max(F0.y, F0.z)) + (1 - F0.x) * fr * (1 - .7 * s.rough), .08f, .95f); if (s.metal > .3) ps = max(ps, s.metal);
      float2 u = r.next(), q = r.next();
      if (q.x < ps) { float a = s.rough * s.rough, a2 = max(a*a, 1e-5f); float3 t, bt; onb(s.n, t, bt); float3 ve = normalize(float3(a*dot(v, t), a*dot(v, bt), dot(v, s.n))); // VNDF
        float ph = 2*PI*u.x, z = (1 - u.y) * (1 + ve.z) - ve.z, st = sqrt(saturate(1 - z*z)); float3 c = float3(st*cos(ph), st*sin(ph), z) + ve, hh = normalize(t*c.x*a + bt*c.y*a + s.n*max(1e-6f, c.z)); d = reflect(-v, hh);
        float nl = dot(s.n, d); if (nl <= 0 || dot(ng, d) <= 0) break; float3 F = F0 + (1 - F0) * pow(1 - saturate(dot(v, hh)), 5.f); th *= F * smithL(nl, a2) / ps; delta = false; if (s.rough > .25) diff++; else if (b > 5) diff++; }
      else { float ph = 2*PI*u.y, sr = sqrt(u.x); float3 t, bt; onb(s.n, t, bt); d = t*cos(ph)*sr + bt*sin(ph)*sr + s.n*sqrt(1 - u.x); if (dot(ng, d) <= 0) break; th *= s.alb * (1 - s.metal) * (1 - F0) / (1 - ps); delta = false; diff++; }
      o = po2; if (diff > 1) { float pc = clamp(max(th.x, max(th.y, th.z)), .05f, .95f); if (q.y > pc) break; th /= pc; }
    }
    L = min(L, 90.f) * volT + volL;
    if (xm && f.volMax.w > 0) { // 화면을 덮는 금빛 눈보라: 격납고 조명과 글자의 색을 잇는다
      float G = f.volMax.w, tm = f.x.x; float2 q = uv / cam.pos.w * float2(1, 1); float al = -.94 * q.x - .342 * q.y, ac = .342 * q.x - .94 * q.y; float3 np = float3(al * 1.45 - tm * 2.3, ac * 2.5, tm * .45); /* al: 바람 방향(왼쪽 위 20도) */ np += .9 * float3(vn(np * 1.4 + 5), vn(np * 1.4 + 25), 0); float n = fbm(np, 5), th = mix(.98f, -.12f, G) - .45 * smoothstep(.72f, .98f, G) + .24 * al * (1 - G), cv = smoothstep(th, th + .36, n) * (fk ? .35 : 1.f);
      float lum = .62 + .95 * smoothstep(.25f, .75f, fbm(np * 1.7 + 9, 4)); L = mix(L, float3(1.30,.64,.215) * lum, cv); } if (any(isnan(L)) || any(isinf(L))) L = 0; sumC += min(L, 90.f); sumA += mix(float3(.8), aA, volT); sumN += aN * volT;
  }
  uint px = id.y * f.w + id.x; float inv = 1.f / float(f.spp * f.subs); if (f.sub == 0) { oC[px] = 0; oA[px] = 0; oN[px] = 0; }
  oC[px] += float4(sumC * inv, 0); oA[px] += float4(sumA * inv, 0); oN[px] += float4(sumN * inv, 0);
}
// ---------- 현상: 렌즈와 필름 ----------
constexpr sampler ps(filter::linear, mip_filter::linear, address::clamp_to_edge);
kernel void load(uint2 id [[thread_position_in_grid]], constant FrameU& f [[buffer(0)]], device const float4* c [[buffer(1)]], texture2d<float, access::write> t [[texture(0)]]) { t.write(max(c[id.y * f.w + id.x], 0.f), id); }
static float3 agx(float3 c) { // AgX 계열 필름 톤
  c = float3x3(float3(.842479,.0423283,.0423756), float3(.0784336,.878469,.0784336), float3(.0792237,.0791661,.879143)) * max(c, 1e-6f); c = saturate((log2(c) + 12.47393) / 16.5);
  float3 x2 = c*c, x4 = x2*x2; c = 15.5*x4*x2 - 40.14*x4*c + 31.96*x4 - 6.868*x2*c + .4298*x2 + .1191*c - .00232;
  float l = dot(c, float3(.2126,.7152,.0722)); c = pow(max(c, 0.f), 1.42f) * float3(1.02, 1.0, .985); l = dot(c, float3(.2126,.7152,.0722)); c = l + (c - l) * 1.22; c += float3(-.006, .002, .012) * (1 - smoothstep(0.f, .35f, l));
  return float3x3(float3(1.19688,-.0528969,-.0529716), float3(-.0980209,1.1519,-.0980434), float3(-.0990297,-.0989612,1.15107)) * c; }
kernel void post(uint2 id [[thread_position_in_grid]], constant FrameU& f [[buffer(0)]], constant Cam& cam [[buffer(1)]], device uchar4* out [[buffer(2)]], texture2d<float> t [[texture(0)]]) {
  float2 sz = float2(f.w, f.h), uv = (float2(id) + .5) / sz, q = uv - .5; q.x *= sz.x / sz.y; float r2 = dot(q, q); float2 ca = (uv - .5) * r2 * .0007;
  float3 c = float3(t.sample(ps, uv - ca, level(0)).r, t.sample(ps, uv, level(0)).g, t.sample(ps, uv + ca, level(0)).b), bl = 0;
  for (int m = 2; m < 8; m++) { float3 a = 0; float2 px = exp2(float(m)) / sz * .75; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) a += t.sample(ps, uv + float2(x, y) * px, level(m)).rgb * (2 - abs(x)) * (2 - abs(y)) / 16.; bl += a / 6; }
  c = mix(c, bl, .055) * cam.fwd.w * mix(.25f, 1.f, f.volMin.w); c *= 1 / pow(1 + r2 * .55, 2.f); c = agx(c);
  Rng g{id, f.frame, 4096, 5}; float2 n = g.next(); float gr = (n.x + n.y - 1), lum = dot(c, float3(.3,.6,.1)); c += gr * f.misc.w * (.35 + 1.3 * sqrt(saturate(lum)) * (1 - saturate(lum)));
  c *= f.volMin.w; out[id.y * f.w + id.x] = uchar4(uint4(saturate(c).bgrr * 255 + .5)); }
