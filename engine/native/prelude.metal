// 엔진 공통 도구: 난수, 노이즈, 표면 정보. 영상별 셰이더는 이 뒤에 붙는다
#include <metal_raytracing>
using namespace raytracing;
constant float PI = 3.14159265;

struct Rng { uint2 px; uint idx, n, dim;
  static uint h(uint x) { x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; return x ^ (x >> 16); }
  // R2 수열을 픽셀과 차원마다 섞는다. n(전체 표본 수)은 2의 거듭제곱
  float2 next() { uint s = h(px.x + 4096u * px.y + 0x9e3779b9u * (++dim)), s2 = h(s ^ 0x51f3a7u), i = ((idx ^ (s & (n - 1))) * (s2 | 1u) + (s >> 9)) & (n - 1);
    return fract(float2(s, s2) * 2.3283064e-10 + float(i) * float2(.7548776662, .5698402910)); } };

// 노이즈: 128^3 격자의 난수를 텍스처에 구워 두고 하드웨어 보간으로 읽는다. 128칸마다 되풀이된다
struct NZ { texture3d<float> t; int cap; };
constexpr sampler nzs(filter::linear, address::repeat, coord::normalized);
static float h3(int3 p) { uint n = uint(p.x) * 73856093u ^ uint(p.y) * 19349663u ^ uint(p.z) * 83492791u; return float(Rng::h(n)) * 2.3283064e-10; }
static float vn(NZ nz, float3 p) { float3 i = floor(p), f = p - i; f = f*f*(3 - 2*f); return nz.t.sample(nzs, (float3(int3(i) & 127) + f + .5f) * (1 / 128.f), level(0)).x; }
constant float SD[7] = {1, 1, .741, .647, .605, .588, .580};
// 간접광에서는 옥타브를 줄이되(nz.cap) 분산을 맞춰 얼룩의 넓이를 유지한다
static float fbm(NZ nz, float3 p, int o) { int m = min(o, nz.cap); float a = .5, s = 0, w = 0; for (int i = 0; i < m; i++) { s += a * vn(nz, p); w += a; p = p * 2.03 + 17.1; a *= .52; } s /= w; return m < o ? .5 + (s - .5) * SD[min(o, 6)] / SD[m] : s; }

static void onb(float3 n, thread float3& t, thread float3& b) { float s = n.z >= 0 ? 1.f : -1.f, a = -1 / (s + n.z), c = n.x * n.y * a; t = float3(1 + s*n.x*n.x*a, s*c, -s*n.x); b = float3(c, s + n.y*n.y*a, -n.y); }

enum Shape : uint { TRIANGLE = 0, CURVE = 1, GRAIN = 2 };
// 광선이 닿은 곳. 영상별 material()이 받는다
struct Hit {
  float3 p, n, ng;      // 위치, 부드러운 법선, 실제 면의 법선
  float3 lp, ln;        // 모형 좌표계의 위치와 법선(무늬가 물체를 따라다니게 할 때)
  float3 v;             // 보는 쪽 방향
  float3 tangent;       // 곡선의 결 방향
  float3 tint;          // 곡선과 입자에 지정한 색(삼각형은 1)
  float dist, prm;      // 광선이 지나온 거리, 물체에 넘긴 값
  uint mat, seed, prim, shape;
  bool primary;         // 카메라에서 바로 보이는 면인가
};
// material()이 돌려주는 표면
struct Surf {
  float3 alb, n, emi;   // 색, 요철을 반영한 법선, 스스로 내는 빛
  float rough, metal, spec, sheen;
  float glass;          // 0보다 크면 투명한 유리이고 값은 굴절률
};
static Surf surf(Hit h, float3 alb, float rough) { Surf s; s.alb = alb; s.n = h.n; s.emi = 0; s.rough = rough; s.metal = 0; s.spec = .04; s.sheen = 0; s.glass = 0; return s; }
