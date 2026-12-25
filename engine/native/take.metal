// 기록을 되살릴 때 쓰는 기본 하늘과 재질. 표(TAKE)와 재질 이름(M_이름)은 take.rs가 앞에 붙인다.
// 같은 하늘이 bridge/demo/main.js에도 있다. 한쪽을 바꾸면 같이 바꾼다
static float3 take_sky(float3 d) {
  float3 c = mix(float3(.60,.58,.55), float3(.36,.46,.60), smoothstep(-.1f, .9f, d.y)) * .75; float2 q = float2(atan2(d.x, d.z), asin(clamp(d.y, -1.f, 1.f)));
  float2 a = abs(q - float2(-1.0, .85)); return c + float3(6.0, 5.6, 5.0) * smoothstep(.55f, .45f, a.x) * smoothstep(.34f, .26f, a.y); }
static Surf take_material(Hit h) { constant TakeMat& m = TAKE[h.mat]; Surf s = surf(h, m.color.xyz, m.prm.y); s.metal = m.prm.x; s.glass = m.prm.z; s.emi = m.emit.xyz; return s; }
#ifndef TAKE_CUSTOM
static float3 sky(NZ nz, float3 d, constant FrameU& f, bool primary) { return take_sky(d); }
static Surf material(NZ nz, Hit h, constant FrameU& f) { return take_material(h); }
#endif
