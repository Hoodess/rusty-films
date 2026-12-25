// 엔진 본체: 경로 추적, 적응형 표본, 현상. 영상별 셰이더의 sky()와 material()을 부른다
struct MeshRef { uint v, i, kind; };
struct Vtx { packed_float3 p, n; };
struct CurvePt { packed_float3 p; float r; };
struct Grain { packed_float3 p; float r; packed_float3 v; uint col; };   // v: 셔터가 열린 동안 움직인 거리
struct Box { packed_float3 lo, hi; };

#define TAGS triangle_data, curve_data, instancing
typedef intersector<TAGS> Isect;
typedef intersection_function_table<TAGS> Table;
struct BoxHit { bool accept [[accept_intersection]]; float dist [[distance]]; };
// 입자: 셔터 안의 시각에 맞춰 옮긴 구와 교차시킨다
[[intersection(bounding_box, triangle_data, curve_data, instancing)]]
BoxHit grain_hit(float3 o [[origin]], float3 d [[direction]], float lo [[min_distance]], float hi [[max_distance]], uint id [[primitive_id]], device const Grain* g [[buffer(0)]], constant float& time [[buffer(1)]]) {
  float3 q = o - (float3(g[id].p) + float3(g[id].v) * time); float b = dot(q, d); float3 e = q - b * d; float h = g[id].r * g[id].r - dot(e, e); if (h < 0) return {false, 0}; h = sqrt(h); float t = -b - h; return {t > lo && t < hi, t}; }
kernel void grain_boxes(uint i [[thread_position_in_grid]], device const Grain* g [[buffer(0)]], device Box* b [[buffer(1)]]) { float3 p = g[i].p, q = p + float3(g[i].v); b[i].lo = min(p, q) - g[i].r; b[i].hi = max(p, q) + g[i].r; }

static Isect make_isect() { Isect i;
#if defined(HAS_CURVES) && defined(HAS_GRAINS)
  i.assume_geometry_type(geometry_type::triangle | geometry_type::curve | geometry_type::bounding_box);
#elif defined(HAS_CURVES)
  i.assume_geometry_type(geometry_type::triangle | geometry_type::curve);
#elif defined(HAS_GRAINS)
  i.assume_geometry_type(geometry_type::triangle | geometry_type::bounding_box);
#else
  i.assume_geometry_type(geometry_type::triangle);
#endif
#ifdef HAS_CURVES
  i.assume_curve_type(curve_type::round); i.assume_curve_basis(curve_basis::bspline); i.assume_curve_control_point_count(4);
#endif
  return i; }
#ifdef HAS_GRAINS
#define SHOOT(I, r, mask) I.intersect(r, as, mask, table)
#else
#define SHOOT(I, r, mask) I.intersect(r, as, mask)
#endif

static float3 cone(float3 ax, float cosM, float2 u) { float3 t, b; onb(ax, t, b); float c = mix(cosM, 1.f, u.x), s = sqrt(max(0.f, 1 - c*c)), f = 2*PI*u.y; return t*cos(f)*s + b*sin(f)*s + ax*c; }
static float smithL(float c, float a2) { return 2 * c / (c + sqrt(a2 + (1 - a2) * c * c)); }
static float3 evalB(Surf s, float3 v, float3 l) { // BSDF * cos
  float nl = dot(s.n, l), nv = max(1e-3f, dot(s.n, v)); if (nl <= 0) return 0; float3 h = normalize(v + l); float a = s.rough * s.rough, a2 = max(a * a, 1e-5f), nh = saturate(dot(s.n, h)), vh = saturate(dot(v, h));
  float dd = nh * nh * (a2 - 1) + 1, D = a2 / (PI * dd * dd); float3 F0 = mix(float3(s.spec), s.alb, s.metal), F = F0 + (1 - F0) * pow(1 - vh, 5.f);
  return F * D * smithL(nl, a2) * smithL(nv, a2) / (4 * nv) + (1 - s.metal) * s.alb / PI * (1 - F) * nl + s.sheen * s.alb * pow(1 - vh, 5.f) * nl / PI; }

kernel void trace(uint2 id [[thread_position_in_grid]], constant FrameU& f [[buffer(0)]], constant Cam& cam [[buffer(1)]], device const Inst* inst [[buffer(2)]], device const MeshRef* mref [[buffer(3)]],
                  device const Vtx* vtx [[buffer(4)]], device const uint* idx [[buffer(5)]], device float4* oC [[buffer(6)]], device float4* oA [[buffer(7)]], device float4* oN [[buffer(8)]],
                  instance_acceleration_structure as [[buffer(9)]], device const CurvePt* cpt [[buffer(10)]], device const uint* cix [[buffer(11)]], device const uchar4* ccol [[buffer(12)]], device const Grain* grains [[buffer(13)]], constant float& time [[buffer(14)]],
#ifdef HAS_GRAINS
                  Table table [[buffer(15)]],
#endif
                  texture3d<float> nzt [[texture(0)]]) {
  uint px = id.y * f.w + id.x; if (f.sub == 0) { oC[px] = 0; oA[px] = 0; oN[px] = 0; } if (oN[px].w < 0) return; // 이미 깨끗한 픽셀
  NZ nz{nzt, 9}; float3 sumC = 0, sumA = 0, sumN = 0, sun = f.sun.xyz; Isect is = make_isect(), sh = is; sh.accept_any_intersection(true); int maxDiff = int(f.quality.z);
  for (uint k = 0; k < f.spp; k++) {
    Rng r{id, f.sub * f.spp + k, f.spp * f.subs, f.frame * 97u}; float2 j = r.next(), l = r.next();
    float2 uv = (2 * (float2(id) + j) - float2(f.w, f.h)) / float(f.h) * cam.pos.w; float3 pd = cam.fwd.xyz + cam.right.xyz * uv.x - cam.up.xyz * uv.y;
    l = sqrt(l.x) * float2(cos(2*PI*l.y), sin(2*PI*l.y)) * cam.right.w; float3 o = cam.pos.xyz + cam.right.xyz * l.x + cam.up.xyz * l.y, d = normalize(cam.pos.xyz + pd * cam.up.w - o);
    float3 th = 1, L = 0, aA = 0, aN = 0; bool first = true, inGlass = false; int diff = 0; float far = 1e5;
    for (int b = 0; b < 16 && diff < maxDiff; b++) {
      auto h = SHOOT(is, ray(o, d, 0.f, far), 0xFF);
      nz.cap = diff > 0 ? int(f.quality.y) : 9;
      if (h.type == intersection_type::none) { float3 c = sky(nz, d, f, diff == 0); if (diff > 0) c = min(c, f.quality.w); else if (!first) c += f.sunCol.xyz * f.sun.w * 40 * smoothstep(.9996f, .9999f, dot(d, sun)); L += th * c; if (first) aA = saturate(c); break; }
      device const Inst& I = inst[h.instance_id]; Hit s; s.dist = h.distance; s.p = o + d * h.distance; s.v = -d; s.mat = I.mat; s.seed = I.seed; s.prm = I.prm; s.prim = h.primitive_id; s.tint = 1; s.tangent = 0; s.primary = diff == 0; s.shape = TRIANGLE;
      float3 lg; bool closed = false;
#ifdef HAS_GRAINS
      if (h.type == intersection_type::bounding_box) { device const Grain& g = grains[h.primitive_id]; float3 c = float3(g.p) + float3(g.v) * time; s.shape = GRAIN; s.mat = f.grainMat; s.seed = h.primitive_id; s.n = s.ng = s.ln = normalize(s.p - c); s.lp = s.p - c; float3 t = float3(unpack_unorm4x8_to_float(g.col).xyz); s.tint = t * t; closed = true; }
      else
#endif
      { MeshRef m = mref[I.mesh];
#ifdef HAS_CURVES
        if (h.type == intersection_type::curve) { uint q = cix[m.i + h.primitive_id]; float t = h.curve_parameter, t2 = t*t, t3 = t2*t; float4 B = float4(1 - 3*t + 3*t2 - t3, 4 - 6*t2 + 3*t3, 1 + 3*t + 3*t2 - 3*t3, t3) / 6, D = float4(-1 + 2*t - t2, -4*t + 3*t2, 1 + 2*t - 3*t2, t2) * .5f; float3 c = 0, g = 0; for (int e = 0; e < 4; e++) { c += B[e] * float3(cpt[q + e].p); g += D[e] * float3(cpt[q + e].p); }
          float3 cw = float3(dot(I.r0.xyz, c) + I.r0.w, dot(I.r1.xyz, c) + I.r1.w, dot(I.r2.xyz, c) + I.r2.w), tw = normalize(float3(dot(I.r0.xyz, g), dot(I.r1.xyz, g), dot(I.r2.xyz, g))); float3 n = s.p - cw; n = normalize(n - tw * dot(n, tw)); s.shape = CURVE; s.n = s.ng = n; s.ln = n; s.lp = c; s.tangent = tw; float3 col = float3(ccol[q].xyz) / 255; s.tint = col * col; s.seed = I.seed ^ q; closed = true; }
        else
#endif
        { uint3 tri = uint3(idx[m.i + h.primitive_id*3], idx[m.i + h.primitive_id*3 + 1], idx[m.i + h.primitive_id*3 + 2]) + m.v; float2 bc = h.triangle_barycentric_coord; float3 w = float3(1 - bc.x - bc.y, bc.x, bc.y), a0 = vtx[tri.x].p, a1 = vtx[tri.y].p, a2 = vtx[tri.z].p;
          s.lp = a0*w.x + a1*w.y + a2*w.z; s.ln = normalize(float3(vtx[tri.x].n)*w.x + float3(vtx[tri.y].n)*w.y + float3(vtx[tri.z].n)*w.z); lg = cross(a1 - a0, a2 - a0);
          float3 c0 = cross(I.r1.xyz, I.r2.xyz), c1 = cross(I.r2.xyz, I.r0.xyz), c2 = cross(I.r0.xyz, I.r1.xyz); // 여인수 행렬: 크기를 찌그러뜨려도 법선이 맞다
          s.n = normalize(float3(dot(c0, s.ln), dot(c1, s.ln), dot(c2, s.ln))); s.ng = normalize(float3(dot(c0, lg), dot(c1, lg), dot(c2, lg))); if (dot(s.ng, s.n) < 0) s.ng = -s.ng; } }
      bool inside = dot(s.ng, d) > 0; float eps = (closed ? 2e-5f : 2e-4f) + 1e-5f * h.distance;
      if (inside) { s.ng = -s.ng; s.n = -s.n; } if (dot(s.n, d) > -.02) s.n = normalize(s.n - d * (dot(s.n, d) + .03));
      Surf m = material(nz, s, f); if (dot(m.n, d) > -.01) m.n = s.n; m.rough = clamp(m.rough, .03f, 1.f);
      if (m.glass > 0) { // 유리: 프레넬 비율로 반사와 굴절 가운데 하나를 고른다
        if (inside) th *= exp(-h.distance * (1 - m.alb)); float eta = inside ? m.glass : 1 / m.glass, c = -dot(d, m.n), k2 = 1 - eta*eta*(1 - c*c), F = 1; if (k2 > 0) { float ct = sqrt(k2), rs = (eta*c - ct) / (eta*c + ct), rp = (c - eta*ct) / (c + eta*ct); F = .5 * (rs*rs + rp*rp); }
        if (first) { aA = 1; aN = m.n; first = false; } if (r.next().x < F) { d = reflect(d, m.n); o = s.p + s.ng * eps; } else { d = normalize(eta * d + (eta*c - sqrt(max(0.f, k2))) * m.n); o = s.p - s.ng * eps; } continue; }
      L += th * min(m.emi, diff > 0 ? float3(f.quality.w) : float3(1e4)); if (first) { aA = m.alb; aN = m.n; first = false; }
      float3 v = -d, po = s.p + s.ng * eps, ls = cone(sun, f.sunCol.w, r.next());
      if (f.sun.w > 0) { float3 fs = evalB(m, v, ls); if (max(fs.x, max(fs.y, fs.z)) > 0 && dot(s.ng, ls) > 0 && SHOOT(sh, ray(po, ls, 0.f, 1e4f), 0xFF).type == intersection_type::none) L += min(th * fs * f.sunCol.xyz * f.sun.w * PI, diff > 0 ? float3(f.quality.w * 2) : float3(60)); }
      // 다음 방향: 거울 반사(VNDF)와 난반사 가운데 하나를 고른다
      float3 F0 = mix(float3(m.spec), m.alb, m.metal); float fr = pow(1 - saturate(dot(m.n, v)), 5.f), ps = m.metal > .99 ? 1 : clamp(max(F0.x, max(F0.y, F0.z)) + (1 - F0.x) * fr * (1 - .7 * m.rough), .08f, .95f); if (m.metal > .3) ps = max(ps, m.metal);
      float2 u = r.next(), q = r.next();
      if (q.x < ps) { float a = m.rough * m.rough, a2 = max(a*a, 1e-5f); float3 t, bt; onb(m.n, t, bt); float3 ve = normalize(float3(a*dot(v, t), a*dot(v, bt), dot(v, m.n)));
        float ph = 2*PI*u.x, z = (1 - u.y) * (1 + ve.z) - ve.z, st = sqrt(saturate(1 - z*z)); float3 c = float3(st*cos(ph), st*sin(ph), z) + ve, hh = normalize(t*c.x*a + bt*c.y*a + m.n*max(1e-6f, c.z)); d = reflect(-v, hh);
        float nl = dot(m.n, d); if (nl <= 0 || dot(s.ng, d) <= 0) break; float3 F = F0 + (1 - F0) * pow(1 - saturate(dot(v, hh)), 5.f); th *= F * smithL(nl, a2) / ps; if (m.rough > .25 || b > 6) diff++; }
      else { float ph = 2*PI*u.y, sr = sqrt(u.x); float3 t, bt; onb(m.n, t, bt); d = t*cos(ph)*sr + bt*sin(ph)*sr + m.n*sqrt(1 - u.x); if (dot(s.ng, d) <= 0) break; th *= m.alb * (1 - m.metal) * (1 - F0) / (1 - ps); diff++; }
      o = po; if (diff > 1) { float pc = clamp(max(th.x, max(th.y, th.z)), .05f, .95f); if (q.y > pc) break; th /= pc; }
    }
    if (any(isnan(L)) || any(isinf(L))) L = 0; sumC += min(L, 90.f); sumA += aA; sumN += aN;
  }
  float inv = 1.f / float(f.spp), y = dot(sumC * inv, float3(.3,.6,.1)) * cam.fwd.w; y = sqrt(y / (1 + y));
  oC[px] += float4(sumC * inv, y); oA[px] += float4(sumA * inv, y * y); oN[px] += float4(sumN * inv, 1); // w: 밝기 합, 제곱합, 횟수
}

// ---------- 적응형 표본: 주변까지 깨끗해진 픽셀은 횟수를 음수로 바꿔 멈춘다 ----------
kernel void err(uint2 id [[thread_position_in_grid]], constant FrameU& f [[buffer(0)]], device const float4* oC [[buffer(6)]], device const float4* oA [[buffer(7)]], device const float4* oN [[buffer(8)]], device float* oE [[buffer(9)]]) { uint px = id.y * f.w + id.x; float n = abs(oN[px].w), a = oC[px].w / n; oE[px] = sqrt(max(0.f, oA[px].w / n - a * a) / max(1.f, n - 1)); }
kernel void conv(uint2 id [[thread_position_in_grid]], constant FrameU& f [[buffer(0)]], device float4* oN [[buffer(8)]], device const float* oE [[buffer(9)]]) {
  uint px = id.y * f.w + id.x; if (oN[px].w < 0) return; float s = 0, w = 0, m = 0; for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) { int2 q = int2(id) + int2(x, y); if (any(q < 0) || q.x >= int(f.w) || q.y >= int(f.h)) continue; float e = oE[q.y * f.w + q.x]; s += e; w++; m = max(m, e); }
  if (s / w < f.quality.x && m < f.quality.x * 3) oN[px].w = -oN[px].w; }
kernel void resolve(uint2 id [[thread_position_in_grid]], constant FrameU& f [[buffer(0)]], device float4* oC [[buffer(6)]], device float4* oA [[buffer(7)]], device float4* oN [[buffer(8)]]) { uint px = id.y * f.w + id.x; float n = abs(oN[px].w); oC[px].xyz /= n; oA[px].xyz /= n; oN[px].xyz /= n; }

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
  c = mix(c, bl, f.look.y) * cam.fwd.w; c *= 1 / pow(1 + r2 * f.look.z, 2.f); c = agx(c);
  Rng g{id, f.frame, 4096, 5}; float2 n = g.next(); float gr = n.x + n.y - 1, lum = dot(c, float3(.3,.6,.1)); c += gr * f.look.x * (.35 + 1.3 * sqrt(saturate(lum)) * (1 - saturate(lum)));
  c *= f.look.w; out[id.y * f.w + id.x] = uchar4(uint4(saturate(c).bgrr * 255 + .5)); }
