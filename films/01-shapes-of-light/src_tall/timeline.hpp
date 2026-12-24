// 시간 t(초) -> 장면 상태. 모든 프레임은 t만의 순수 함수다.
#pragma once
#include "shared.h"
#include <cmath>
#include <algorithm>
namespace tl {
constexpr float kDur = 21.5f;
constexpr float kLand[5] = {1, 4, 7, 10, 13};         // 공이 각 방에 떨어지는 순간 (120BPM)
constexpr float kLamp = 14, kPull = 15, kDrop[4] = {17, 17.5f, 18, 18.5f}, kText = 19;
constexpr float kFly = 0.62f;

inline float sat(float x) { return std::clamp(x, 0.f, 1.f); }
inline float mix(float a, float b, float k) { return a + (b - a) * k; }
inline float ss(float a, float b, float x) { x = sat((x - a) / (b - a)); return x * x * x * (x * (x * 6 - 15) + 10); }
inline float spring(float t, float w = 13, float d = 5.5f) { return t <= 0 ? 0 : 1 - std::exp(-d * t) * std::cos(w * t); }
inline float pulse(float t, float w, float d) { return t <= 0 ? 0 : std::exp(-d * t) * std::sin(w * t); }

inline Shape lerp(const Shape& a, const Shape& b, float k) {
  return {a.pos + (b.pos - a.pos) * k, a.ext + (b.ext - a.ext) * k, a.wave + (b.wave - a.wave) * k, a.rot + (b.rot - a.rot) * k};
}
constexpr float R = 0.72f, HZ = 1.0f, XR = 3.9f, HOV = 2.6f;  // XR, HOV: 마지막 장면에서 전시물 위치
inline Shape ball(float x, float y, float sq = 1) { return {{x, y, HZ, sq}, {0, 0, 0, R}, {0, 0, 1.6f, 0}, {0, 0, 0, 0}}; }

// k층에서 공이 변신한 모습 (좌표는 그 층 바닥 기준)
inline Shape form(int k, float x, float t) {
  float u = t - kLand[k];
  switch (k) {
    case 1: return {{x, 2.0f, HZ + .3f, 1}, {3.05f, 0, 0, .23f}, {.95f * ss(.5f, 1.3f, u), 0, 2.15f, -5.2f * u}, {0, 0, 0, 0}};
    case 2: return {{x, 2.3f, HZ - .2f, 1}, {1.95f, 1.8f, 0, .08f}, {0, .42f, 1.5f, -4.4f * u}, {-.42f, 0, 0, 0}};
    case 3: {
      float open = ss(.95f, 1.3f, u) - ss(2.0f, 2.25f, u), g = .74f + .30f * open;
      return {{x, 2.35f, HZ - .1f, 1}, {.28f, .28f, .28f, .085f}, {0, 0, 1, 0}, {.62f + .9f * ss(.3f, 2.3f, u), .42f, g, 1.5707963f * ss(1.3f, 1.62f, u)}};
    }
    default: return ball(x, R);
  }
}
inline Shape exhibit(int k, float t) {                 // 오른쪽에서 미끄러져 들어온다
  float x = t < kDrop[k] - .22f ? 60 : mix(XR + 13, XR, spring(t - kDrop[k] + .22f, 9, 6.5f)), y = HOV;
  Shape s;
  switch (k) {
    case 0: s = ball(x, y); s.ext.w = 1.4f; break;
    case 1: s = {{x, y, HZ, 1}, {2.2f, 0, 0, .2f}, {.75f, 0, 2.5f, -4 * t}, {0, 0, 0, 0}}; break;
    case 2: s = {{x, y, HZ, 1}, {1.45f, 1.35f, 0, .07f}, {0, .3f, 2.0f, -3.5f * t}, {-.45f, .1f, 0, 0}}; break;
    default: s = {{x, y, HZ, 1}, {.31f, .31f, .31f, .085f}, {0, 0, 1, 0}, {.6f + .5f * (t - 17), .5f, .86f, 0}};
  }
  s.pos.z = -1.2f; return s;
}

inline Sub eval(float t) {
  Sub s{};
  float pull = ss(kPull, kPull + 2.f, t), Y = mix(16.f, 4.95f, pull), D = mix(14.f, 4.3f, pull); // 층 높이, 층 깊이
  auto on = [&](Shape h, float k) { h.pos.y -= k * Y; h.pos.z += k * D; return h; };
  // --- 주인공 ---
  if (t < kLand[0]) {                                   // 자유낙하
    float u = kLand[0] - t; s.hero = ball(0, R + 13.f * u, 1 + .12f * sat(u * 8));
  } else {
    int k = 0; while (k < 4 && t >= kLand[k + 1] - kFly) k++;
    bool fly = k > 0 && t < kLand[k];
    if (fly) {                                          // 한 층 아래로 뛰어내린다
      float u = (t - (kLand[k] - kFly)) / kFly, v = 13;  // 앞으로 먼저 나가 모서리를 넘고, 그다음 떨어진다
      s.hero = ball(0, R + v * u - (v + Y) * u * u, 1 + .22f * ss(0, 1, u) * std::sin(u * 3.14159f)); s.hero.pos.z += D * u * (2 - u); s.hero = on(s.hero, k - 1);
      if (k == 1) { float c = .3f * (1 - ss(0, .16f, u)); s.hero.pos.w -= c; s.hero.pos.y -= R * c; } // 웅크렸다 펴지며 도약
    } else {
      float u = t - kLand[k];
      float sq = 1 - .55f * pulse(u, 16, 7.5f);
      float hop = k == 0 ? std::fabs(std::sin(std::min(u / .5f, 2.f) * 3.14159f)) * (u < .5f ? .85f : u < 1 ? .28f : 0) : 0;
      Shape b = ball(0, R * sq + hop, sq);
      if (k == 0) {                                     // 점: 제자리에서 튀다가 도약 준비
        float a = ss(1.95f, 2.3f, u); b.pos.w *= 1 - .3f * a; b.pos.y = R * b.pos.w + hop;
      }
      if (k >= 1 && k <= 3) {
        float in = ss(.18f, k == 1 ? .75f : .62f, u), out = ss(2.02f, 2.38f, u);
        Shape f = form(k, 0, t);
        if (k == 2) {                                   // 면: 선에서 위로 펼쳐진다
          float up = spring(u - .5f, 8, 5); f.ext.y = 1.8f * std::max(up, 0.f); f.pos.y = .5f + 1.8f * std::max(up, 0.f);
          in = ss(.12f, .5f, u);
        }
        if (k == 3 && in < 1) { f.rot.z = 0; f.ext = {1.02f, 1.02f, 1.02f, .085f}; }
        float m = in * (1 - out); s.hero = lerp(b, f, m);
        s.hero.rot.z = (k == 3 && in >= 1 && out <= 0) ? f.rot.z : 0;
        if (k == 3 && in >= 1 && out > 0) { f.ext = {1.02f, 1.02f, 1.02f, .085f}; s.hero = lerp(b, f, m); s.hero.rot.z = 0; }
      } else s.hero = b;
      if (k == 4) {                                     // 빛: 램프가 떠오른다
        float up = ss(kPull - .3f, kPull + 1.9f, t);
        s.hero.pos.y = mix(s.hero.pos.y, HOV, up); s.hero.ext.w = mix(R, 1.4f, up); s.hero.pos.x = XR * pull; s.hero.pos.z = mix(HZ, -1.2f, pull);
      }
      s.hero = on(s.hero, k);
    }
  }
  for (int k = 0; k < 4; k++) s.ex[k] = on(exhibit(k, t), k);
  // --- 글자 ---
  float r[5]; for (int k = 0; k < 5; k++) r[k] = spring(t - kLand[k] - .02f);
  s.rise = {r[0], r[1], r[2], r[3]};
  s.misc = {r[4], 0, t > kDrop[0] - .3f ? 1.f : 0.f, 0};
  s.lay = {Y, D, mix(0, -3.7f, pull), mix(5.15f, .65f, pull)};
  s.lay2 = {mix(1.32f, .96f, pull), std::max(12.5f, s.hero.pos.y + 1.6f)};
  // --- 조명 ---
  float night = ss(12.35f, 12.95f, t), dawn = ss(15.5f, 17.0f, t);
  float lamp = t < kLamp ? 0 : (t < kLamp + .07f ? .7f : t < kLamp + .16f ? .12f : ss(kLamp + .1f, kLamp + .7f, t));
  float day = std::max(1 - night, dawn * .92f);
  s.light = {1.62f * day, mix(.12f, .31f, day), lamp * mix(60 * std::pow(R / s.hero.ext.w, 2.f), 9, dawn), 0};
  // --- 카메라 ---
  int k = 0; while (k < 4 && t >= kLand[k + 1] - kFly - .13f) k++;
  float c = k == 0 ? 0 : k - 1 + ss(kLand[k] - kFly - .13f, kLand[k] + .13f, t);
  float since = 0; for (int i = 0; i <= k; i++) since = mix(since, t - (i ? kLand[i] : 0), i ? ss(kLand[i] - kFly - .13f, kLand[i] + .13f, t) : 1); // 층 사이에서도 끊기지 않게
  float push = .28f * since;
  float shake = 0; for (float L : kLand) shake += .055f * pulse(t - L, 42, 9);
  F4 p = {.5f - .16f * since, 5.4f - c * Y, 23.f - push + c * D, .322f}, q = {0, 4.5f + shake - c * Y, c * D, .06f};
  float dist = 120.f - .8f * std::max(t - 17.f, 0.f), el = .20f, cy = -2 * Y + 4.4f, cz = 2 * D - 2; // 마지막: 계단 전체를 살짝 내려다본다
  F4 pw = {0, cy + dist * std::sin(el), cz + dist * std::cos(el), .160f}, qw = {0, cy, cz, .02f};
  auto view = [&](F4 a, F4 b, simd_float3 o) {       // 점 o가 화면 세로 어디에 보이나 (-1 아래 ~ 1 위)
    simd_float3 f = simd_normalize(b.xyz - a.xyz), u = simd_cross(simd_normalize(simd_cross(f, simd_float3{0, 1, 0})), f), d = o - a.xyz; return simd_make_float3(simd_dot(d, u) / (simd_dot(d, f) * a.w), simd_dot(d, f) * a.w / u.y, 0); };
  s.camPos = p + (pw - p) * pull; s.camTgt = q + (qw - q) * pull;
  if (pull > 0) {                                     // 물러나는 내내 램프가 화면 밖으로 나가지 않게 높이를 맞춘다
    float want = mix(view(p, q, s.hero.pos.xyz).x, -.72f, pull); auto v = view(s.camPos, s.camTgt, s.hero.pos.xyz);
    float dy = (v.x - want) * v.y; s.camPos.y += dy; s.camTgt.y += dy;
  }
  simd_float3 F = {0, s.camTgt.y, mix(c * D + HZ, cz, pull)}, o = s.camPos.xyz; s.misc.w = simd_dot(F - o, simd_normalize(s.camTgt.xyz - o));
  return s;
}
} // namespace tl
