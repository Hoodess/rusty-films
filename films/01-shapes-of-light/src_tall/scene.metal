// SDF 레이마칭 + 패스 트레이싱. 폴리곤도 이미지 텍스처도 없다.
constant float PI = 3.14159265;
constant float3 ROOM[5] = {float3(.74,.05,.022), float3(.022,.10,.56), float3(.88,.37,.012), float3(.012,.26,.13), float3(.17,.155,.21)};
constant float3 KEYDIR = float3(-.47,.74,.48);
constant float WALL = 4.2, CYC = 2.2, GD = .5;

struct Rng {
  uint2 px; uint idx, n, dim;
  static uint h(uint x) { x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; return x ^ (x >> 16); }
  float2 next() { // 픽셀·차원마다 순서를 섞은 R2 저불일치 수열
    uint s = h(px.x + 4096u * px.y + 0x9e3779b9u * (++dim)), s2 = h(s ^ 0x51f3a7u);
    uint i = ((idx ^ (s & (n - 1))) * (s2 | 1u) + (s >> 9)) & (n - 1);
    return fract(float2(s, s2) * 2.3283064e-10 + float(i) * float2(.7548776662, .5698402910));
  }
};
static float2 rot(float2 p, float a) { float c = cos(a), s = sin(a); return float2(c*p.x + s*p.y, c*p.y - s*p.x); }

static float sdShape(float3 p, constant Shape& h) {
  float3 q = p - h.pos.xyz; float amp = abs(h.wave.x) + abs(h.wave.y);
  float B = length(h.ext.xyz) + h.ext.w * max(1.f, h.pos.w) + amp + h.rot.z * 1.74;
  float far = length(q) - B; if (far > .6) return far;
  q.xz = rot(q.xz, h.rot.x); q.yz = rot(q.yz, h.rot.y);
  q.y /= h.pos.w;
  float w = sin(h.wave.z * q.x + h.wave.w);
  q.y -= h.wave.x * w; q.z -= h.wave.y * (w + .35 * sin(1.7 * q.y - .8 * h.wave.w));
  float sh = amp * h.wave.z * 1.1, k = 2 / (sh + sqrt(sh * sh + 4)); // 전단 변형의 최대 늘어남만큼 걸음을 줄인다
  if (h.rot.z > 0) {
    float g = h.rot.z, m = 1e9; // 층마다 따로 회전하므로 세 층을 모두 잰다
    for (int i = -1; i <= 1; i++) { float3 c = q; c.y -= g * i; c.xz = rot(c.xz, h.rot.w * i); c.xz -= g * clamp(round(c.xz / g), -1.f, 1.f);
      float3 a = abs(c) - h.ext.xyz; m = min(m, length(max(a, 0.f)) + min(max(a.x, max(a.y, a.z)), 0.f)); }
    return m - h.ext.w;
  }
  float3 a = abs(q) - h.ext.xyz;
  return (length(max(a, 0.f)) + min(max(a.x, max(a.y, a.z)), 0.f) - h.ext.w) * min(h.pos.w, 1.f) * k;
}
static float smax(float a, float b, float k) { float h = max(k - abs(a - b), 0.f) / k; return max(a, b) + h * h * k * .25; }
static float sdStage(float3 p, constant Sub& s, int k) { // k층: 바닥과 뒷벽이 둥글게 이어진 무대
  float u = p.y + k * s.lay.x, v = p.z + WALL - k * s.lay.y;
  return max(CYC, min(u, v)) - length(max(float2(CYC - u, CYC - v), 0.f));
}
static float sdRoom(float3 p, constant Sub& s) { // 계단: 아래층일수록 앞으로 나온다
  float d = sdStage(p, s, 0); for (int k = 1; k < 5; k++) d = smax(d, sdStage(p, s, k), .12); return d;
}
static int roomOf(float3 p, constant Sub& s) { int b = 0; float m = -1e9; for (int k = 0; k < 5; k++) { float d = sdStage(p, s, k); if (d > m) { m = d; b = k; } } return b; }
constexpr sampler smp(filter::linear, mip_filter::linear, address::clamp_to_edge);

static float sdGlyph(float3 p, constant Sub& s, texture2d_array<float> gl) {
  float Y = s.lay.x, sc = s.lay2.x, top = 4.4 * sc; // 글자는 벽에서 앞으로 밀려 나온다
  int k = int(clamp(round((s.lay.w + top * .5 - p.y) / Y), 0.f, 4.f)); float r = k < 4 ? s.rise[k] : s.misc.x;
  float dy = p.y + k * Y - s.lay.w - top * .5;
  float side = max(min(k > 0 ? Y - dy : 99.f, k < 4 ? Y + dy : 99.f) - top * .5f - .1f, abs(p.z - k * s.lay.y + WALL) - s.lay.y - 3.5f); // 옆 층 글자까지의 하한
  float3 q = (p - float3(s.lay.z, s.lay.w - k * Y, k * s.lay.y - WALL + (r - 1) * 2.2 + GD * .9 * sc)) / sc;
  float3 bx = max(abs(q - float3(0, 2.1, 0)) - float3(2.5, 2.2, GD), 0.f); float far = length(bx);
  if (far > .25) return min(far * sc, side); // 경계 상자 밖이면 텍스처를 읽지 않는다
  float2 uv = float2(q.x + 2.7, q.y + .4), c = clamp(uv, 0.f, 5.4f);
  float len = length(uv - c), d = gl.sample(smp, float2(c.x, 5.4 - c.y) / 5.4, k, level(0)).x;
  if (len > 0) d = max(len, d - len);
  float2 w = float2(d + .035, abs(q.z) - GD + .035);
  float g = min(max(w.x, w.y), 0.f) + length(max(w, 0.f)) - .035;
  return min(g * sc, side);
}
static float sdHeroes(float3 p, constant Sub& s) {
  float d = sdShape(p, s.hero);
  if (s.misc.z > 0) for (int k = 0; k < 4; k++) d = min(d, sdShape(p, s.ex[k]));
  return d;
}
static float map(float3 p, constant Sub& s, texture2d_array<float> gl, bool hero) {
  float d = min(sdRoom(p, s), sdGlyph(p, s, gl)); return hero ? min(d, sdHeroes(p, s)) : d;
}
static float march(float3 o, float3 d, float tmax, constant Sub& s, texture2d_array<float> gl, bool hero, float e) {
  float top = s.lay2.y, wall = -1; // top 위에는 벽뿐이라 해석적으로 푼다
  if (d.z < 0) { float tw = (-WALL - o.z) / d.z; if (tw > 0 && o.y + d.y * tw > CYC) wall = tw; }
  float lim = tmax; if (d.y > 1e-4) lim = min(lim, max(0.f, (top - o.y) / d.y)); if (wall > 0) lim = min(lim, wall);
  float t = 0; if (d.y < -1e-4 && o.y > top) t = (top - o.y) / d.y;
  for (int i = 0; i < 160 && t < lim; i++) {
    float h = map(o + d * t, s, gl, hero); if (abs(h) < e * (1 + t * .35)) return t; t += h;
  }
  return t >= lim && wall > 0 && wall < tmax ? wall : -1;
}
static float3 basis(float3 n, float3 v) {
  float s = n.z >= 0 ? 1.f : -1.f, a = -1 / (s + n.z), b = n.x * n.y * a;
  return v.x * float3(1 + s*n.x*n.x*a, s*b, -s*n.x) + v.y * float3(b, s + n.y*n.y*a, -n.y) + v.z * n;
}
static float3 cone(float3 ax, float cosM, float2 u) {
  float c = mix(cosM, 1.f, u.x), s = sqrt(max(0.f, 1 - c*c)), f = 2*PI*u.y; return basis(ax, float3(cos(f)*s, sin(f)*s, c));
}
static float3 sky(float3 d, constant Sub& s, bool spec) {
  float3 c = s.light.y * mix(float3(.62,.66,.74), float3(1.05,1.03,1.0), smoothstep(-.1f, .9f, d.y));
  if (spec) { // 유광 표면에 비치는 소프트박스
    float3 k = normalize(KEYDIR), x = normalize(cross(float3(0,1,0), k)), y = cross(k, x); float z = dot(d, k);
    if (z > 0) { float2 q = abs(float2(dot(d, x), dot(d, y)) / z); c += s.light.x * 3.2 * (1 - smoothstep(.12f, .55f, q.x)) * (1 - smoothstep(.08f, .42f, q.y)); }
  }
  return c;
}
kernel void trace(uint2 id [[thread_position_in_grid]], constant Sub& s [[buffer(0)]], constant FrameInfo& f [[buffer(1)]],
                  texture2d_array<float> gl [[texture(0)]], texture2d<float, access::read_write> acc [[texture(1)]]) {
  float3 sum = 0, key = normalize(KEYDIR), lampC = float3(1, .73, .42);
  float3 fw = normalize(s.camTgt.xyz - s.camPos.xyz), rt = normalize(cross(fw, float3(0,1,0))), up = cross(rt, fw);
  for (uint k = 0; k < f.dim.w; k++) {
    Rng r{id, f.dim.z * f.dim.w + k, uint(f.post.x), uint(f.post.z) * 64u};
    float2 j = r.next(), l = r.next();
    float2 uv = (2 * (float2(id) + j) - float2(f.dim.xy)) / float(f.dim.y) * s.camPos.w; uv.y = -uv.y;
    float3 foc = s.camPos.xyz + (fw + rt*uv.x + up*uv.y) * s.misc.w;
    l = sqrt(l.x) * float2(cos(2*PI*l.y), sin(2*PI*l.y)) * s.camTgt.w;
    float3 o = s.camPos.xyz + rt*l.x + up*l.y, d = normalize(foc - o), th = 1, L = 0; bool spec = true;
    for (int b = 0; b < 4; b++) {
      float t = march(o, d, 190, s, gl, true, b ? .0016 : .0005);
      if (t < 0) { L += th * sky(d, s, spec && b > 0); break; }
      float3 p = o + d * t; float e = .0012 + .00025 * t;
      const float2 h = float2(1, -1);
      float dg = sdGlyph(p, s, gl), dr = sdRoom(p, s), da = sdHeroes(p, s);
      float3 n = 0; for (int i = 0; i < 4; i++) { float3 v = i == 0 ? h.xyy : i == 1 ? h.yyx : i == 2 ? h.yxy : h.xxx, w = p + v * e;
        n += v * (dr <= min(dg, da) ? sdRoom(w, s) : dg < da ? sdGlyph(w, s, gl) : sdHeroes(w, s)); }
      n = normalize(n);
      float lampOn = s.light.z, dh = sdShape(p, s.hero);
      bool isHero = da < min(dg, dr);
      if (lampOn > 0 && dh < min(dg, dr)) { // 램프 표면
        if (spec) L += th * lampC * min(lampOn, b ? 4.f : 99.f) * (.45 + .55 * max(0.f, dot(n, -d)));
        break;
      }
      float3 alb = isHero ? float3(.86,.85,.83) : ROOM[roomOf(p, s)] * (dg < dr && roomOf(p, s) == 4 ? 1.8f : 1.f); // '빛'만 벽보다 밝게
      float F0 = isHero ? .05 : dg < dr ? .035 : .0, F = F0 + (F0 > 0 ? (1 - F0) * pow(1 - max(0.f, dot(n, -d)), 5.f) * (isHero ? 1.f : .5f) : 0.f);
      float2 u = r.next(), ch = r.next(), kn = r.next();
      float3 q = p + n * (.004 + .0006 * t);
      if (ch.x < F) { // 클리어코트 반사
        float3 m = normalize(n + basis(n, float3((u - .5) * (isHero ? .03f : .28f), 0))); d = reflect(d, m); o = q; spec = true; continue;
      }
      th *= alb;
      if (s.light.x > .001) {
        float3 ld = cone(key, .9925, kn); float c = dot(n, ld);
        if (c > 0 && march(q, ld, 45, s, gl, true, .002) < 0) L += th * c * s.light.x * float3(1,.965,.91);
      }
      if (lampOn > 0) {
        float3 v = s.hero.pos.xyz - q; float D = length(v), R = s.hero.ext.w;
        if (D > R) { float cm = sqrt(1 - R*R/(D*D)); float3 ld = cone(v / D, cm, r.next()); float c = dot(n, ld);
          if (c > 0 && march(q, ld, D - R, s, gl, false, .002) < 0) L += th * c * lampC * lampOn * 2 * (1 - cm) * 2.2; }
      }
      float ph = 2*PI*u.y, sr = sqrt(u.x); d = basis(n, float3(cos(ph)*sr, sin(ph)*sr, sqrt(1 - u.x))); o = q; spec = false;
      if (b == 1) { float pc = clamp(max(th.x, max(th.y, th.z)), .1f, 1.f); if (ch.y > pc) break; th /= pc; }
    }
    sum += L * min(1.f, 26.f / max(1e-4f, max(L.x, max(L.y, L.z))));
  }
  float4 prev = f.dim.z ? acc.read(id) : 0; acc.write(prev + float4(sum, 0), id);
}
static float3 neutral(float3 c) { // Khronos PBR Neutral: 원색의 채도를 지키는 톤매핑
  float x = min(c.r, min(c.g, c.b)), off = x < .08 ? x - 6.25*x*x : .04; c -= off;
  float pk = max(c.r, max(c.g, c.b)), st = .76; if (pk < st) return c;
  float dd = 1 - st, np = 1 - dd*dd/(pk + dd - st); c *= np / pk; return mix(c, float3(np), 1 - 1/(.15*(pk - np) + 1));
}
kernel void post(uint2 id [[thread_position_in_grid]], constant FrameInfo& f [[buffer(1)]], device uchar4* out [[buffer(2)]],
                 texture2d<float> acc [[texture(0)]], texture2d<float> txt [[texture(1)]]) {
  float2 uv = (float2(id) + .5) / float2(f.dim.xy); float3 c = acc.read(id).rgb, bl = 0;
  for (int m = 3; m < 8; m++) { float2 px = exp2(float(m)) / float2(f.dim.xy); float3 a = 0; // 블룸
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) a += acc.sample(smp, uv + float2(x, y)*px*.75, level(m)).rgb * (2 - abs(x)) * (2 - abs(y)) / 16.;
    bl += a / 5; }
  c = mix(c, bl, .055) / f.post.x;
  float2 q = uv - .5; c *= 1 - .32 * dot(q, q);
  c = neutral(c * 1.0);
  c = select(1.055 * pow(max(c, 0.f), 1/2.4) - .055, c * 12.92, c < .0031308);
  float4 T = txt.sample(smp, uv); c = mix(c, float3(1), T.r * f.post.y);
  Rng r{id, uint(f.post.z), 1024, 7}; float2 g = r.next(); c += (g.x + g.y - 1) * .012;
  out[id.y * f.dim.x + id.x] = uchar4(uint4(clamp(c, 0.f, 1.f).bgrr * 255 + .5));
}
