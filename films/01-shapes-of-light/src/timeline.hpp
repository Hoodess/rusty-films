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
constexpr float R = 0.72f, HX = 2.45f, HZ = 1.0f;
inline Shape ball(float x, float y, float sq = 1) { return {{x, y, HZ, sq}, {0, 0, 0, R}, {0, 0, 1.6f, 0}, {0, 0, 0, 0}}; }

// 방 k에서 공이 변신한 모습
inline Shape form(int k, float x, float t) {
  float u = t - kLand[k];
  switch (k) {
    case 1: return {{x - HX, 1.55f, HZ + .55f, 1}, {4.3f, 0, 0, .2f}, {.62f * ss(.5f, 1.3f, u), 0, 1.75f, -5.2f * u}, {0, 0, 0, 0}};
    case 2: return {{x + .1f, 2.05f, HZ - .2f, 1}, {1.45f, 1.55f, 0, .07f}, {0, .34f, 1.9f, -4.4f * u}, {-.42f, 0, 0, 0}};
    case 3: {
      float open = ss(.95f, 1.3f, u) - ss(2.0f, 2.25f, u), g = .60f + .27f * open;
      float tw = 1.5707963f * (ss(1.3f, 1.62f, u) + 0.f);
      return {{x + .15f, 1.95f, HZ - .1f, 1}, {.225f, .225f, .225f, .07f}, {0, 0, 1, 0}, {.62f + .9f * ss(.3f, 2.3f, u), .42f, g, tw}};
    }
    default: return ball(x, R);
  }
}
inline Shape exhibit(int k, float x, float t) {
  float y = mix(24, 8.1f, spring(t - kDrop[k] + .22f, 9, 6.5f));
  if (t < kDrop[k] - .22f) y = 60;
  Shape s;
  switch (k) {
    case 0: s = ball(x, y); s.ext.w = 1.25f; break;
    case 1: s = {{x, y, HZ, 1}, {2.3f, 0, 0, .2f}, {.7f, 0, 2.4f, -4 * t}, {0, 0, 0, 0}}; break;
    case 2: s = {{x, y, HZ, 1}, {1.35f, 1.35f, 0, .07f}, {0, .3f, 2.0f, -3.5f * t}, {-.45f, .1f, 0, 0}}; break;
    default: s = {{x, y, HZ, 1}, {.29f, .29f, .29f, .08f}, {0, 0, 1, 0}, {.6f + .5f * (t - 17), .5f, .84f, 0}};
  }
  s.pos.z = -1.2f; return s;
}

inline Sub eval(float t) {
  Sub s{};
  float pull = ss(kPull, kPull + 2.f, t), S = mix(17.5f, 6.5f, pull);
  float hx = HX * (1 - pull);
  auto rest = [&](int k) { return k * S + hx; };
  // --- 주인공 ---
  if (t < kLand[0]) {                                   // 자유낙하
    float u = kLand[0] - t; s.hero = ball(rest(0), R + 12.f * u - 5.f * u * u * .0f, 1 + .12f * sat(u * 8));
  } else {
    int k = 0; while (k < 4 && t >= kLand[k + 1] - kFly) k++;
    bool fly = k > 0 && t < kLand[k];
    if (fly) {                                          // 다음 방으로 도약
      float u = (t - (kLand[k] - kFly)) / kFly, ex = mix(u, ss(0, 1, u), .55f);
      s.hero = ball(mix(rest(k - 1), rest(k), ex), R + 4 * 1.55f * u * (1 - u), 1 + .16f * std::sin(u * 3.14159f));
      if (k == 1) { float c = .3f * (1 - ss(0, .16f, u)); s.hero.pos.w -= c; s.hero.pos.y -= R * c; } // 웅크렸다 펴지며 도약
    } else {
      float u = t - kLand[k];
      float sq = 1 - .55f * pulse(u, 16, 7.5f);
      float hop = k == 0 ? std::fabs(std::sin(std::min(u / .5f, 2.f) * 3.14159f)) * (u < .5f ? .85f : u < 1 ? .28f : 0) : 0;
      Shape b = ball(rest(k), R * sq + hop, sq);
      if (k == 0) {                                     // 점: 제자리에서 튀다가 도약 준비
        float a = ss(1.95f, 2.3f, u); b.pos.w *= 1 - .3f * a; b.pos.y = R * b.pos.w + hop;
      }
      if (k >= 1 && k <= 3) {
        float in = ss(.18f, k == 1 ? .75f : .62f, u), out = ss(2.02f, 2.38f, u);
        Shape f = form(k, rest(k), t);
        if (k == 2) {                                   // 면: 선에서 위로 펼쳐진다
          float up = spring(u - .5f, 8, 5); f.ext.y = 1.55f * std::max(up, 0.f); f.pos.y = .5f + 1.55f * std::max(up, 0.f);
          in = ss(.12f, .5f, u);
        }
        if (k == 3 && in < 1) { f.rot.z = 0; f.ext = {.825f, .825f, .825f, .07f}; }
        float m = in * (1 - out); s.hero = lerp(b, f, m);
        s.hero.rot.z = (k == 3 && in >= 1 && out <= 0) ? f.rot.z : 0;
        if (k == 3 && in >= 1 && out > 0) { f.ext = {.825f, .825f, .825f, .07f}; s.hero = lerp(b, f, m); s.hero.rot.z = 0; }
      } else s.hero = b;
      if (k == 4) {                                     // 빛: 램프가 떠오른다
        float up = ss(kPull - .3f, kPull + 1.9f, t);
        s.hero.pos.y = mix(s.hero.pos.y, 8.1f, up); s.hero.ext.w = mix(R, 1.25f, up);
      }
    }
  }
  for (int k = 0; k < 4; k++) s.ex[k] = exhibit(k, k * S, t);
  // --- 글자 ---
  float r[5]; for (int k = 0; k < 5; k++) r[k] = spring(t - kLand[k] - .02f);
  s.rise = {r[0], r[1], r[2], r[3]};
  s.misc = {r[4], -2.35f * (1 - pull), 0, 0};
  // --- 조명 ---
  float night = ss(12.35f, 12.95f, t), dawn = ss(15.5f, 17.0f, t);
  float lamp = t < kLamp ? 0 : (t < kLamp + .07f ? .7f : t < kLamp + .16f ? .12f : ss(kLamp + .1f, kLamp + .7f, t));
  float day = std::max(1 - night, dawn * .92f);
  s.light = {1.62f * day, mix(.12f, .31f, day), lamp * mix(34, 13, dawn), S};
  // --- 카메라 ---
  int k = 0; while (k < 4 && t >= kLand[k + 1] - kFly - .13f) k++;
  float c = k == 0 ? 0 : k - 1 + ss(kLand[k] - kFly - .13f, kLand[k] + .13f, t);
  float since = 0; for (int i = 0; i <= k; i++) since = mix(since, t - (i ? kLand[i] : 0), i ? ss(kLand[i] - kFly - .13f, kLand[i] + .13f, t) : 1); // 방 사이에서도 끊기지 않게
  float push = .28f * since;
  float shake = 0; for (float L : kLand) shake += .055f * pulse(t - L, 42, 9);
  F4 p = {c * S + .35f - .12f * since, 2.75f, 12.2f - push, .268f}, q = {c * S + .05f, 2.2f + shake, 0, .05f};
  F4 pw = {2 * S, 6.2f, 74.f - .5f * std::max(t - 17.f, 0.f), .134f}, qw = {2 * S, 6.9f, 0, .02f};
  s.camPos = p + (pw - p) * pull; s.camTgt = q + (qw - q) * pull;
  if (t > kPull) for (auto& e : s.ex) if (e.pos.y < 40) s.misc.z = std::max(s.misc.z, e.pos.y + 2.6f);
  s.misc.w = s.camPos.z - HZ;
  return s;
}
} // namespace tl
