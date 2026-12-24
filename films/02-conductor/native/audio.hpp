// 파형을 식으로 직접 계산하는 사운드트랙. 샘플 파일 없음.
#pragma once
#include "timeline.hpp"
#include <vector>
#include <cstdio>
#include <cstdint>
#include <random>
struct Synth {
  static constexpr int SR = 48000; int N; std::vector<float> L, R, S; // S = 리버브 센드
  std::mt19937 rng{7}; std::uniform_real_distribution<float> nd{-1, 1};
  explicit Synth(float dur) : N(int(dur * SR)), L(N), R(N), S(N) {}
  void put(int i, float v, float pan, float send) { if (i < 0 || i >= N) return; L[i] += v * std::sqrt(.5f - pan * .5f); R[i] += v * std::sqrt(.5f + pan * .5f); S[i] += v * send; }
  static float hz(float midi) { return 440 * std::pow(2.f, (midi - 69) / 12); }
  void thump(float t, float g) { double ph = 0; for (int i = 0; i < SR * .5f; i++) { float u = float(i) / SR; ph += 6.2831853 * (44 + 95 * std::exp(-u * 28)) / SR;
    put(int(t * SR) + i, g * (float(std::sin(ph)) * std::exp(-u * 8.5f) + .25f * nd(rng) * std::exp(-u * 240)), 0, .12f); } }
  void mallet(float t, float m, float g, float pan = 0, float len = 1) { float f = hz(m); for (int i = 0; i < SR * 2.2f * len; i++) { float u = float(i) / SR, w = 6.2831853f * f * u;
    put(int(t * SR) + i, g * std::min(u * 900, 1.f) * (std::sin(w) * std::exp(-u * 3.4f / len) + .32f * std::sin(w * 3.93f) * std::exp(-u * 11) + .1f * std::sin(w * 9.2f) * std::exp(-u * 32)), pan, .4f); } }
  void whoosh(float t0, float d, float g) { float lp = 0, bp = 0; for (int i = 0; i < d * SR; i++) { float u = i / (d * SR), e = std::pow(std::sin(3.14159f * std::pow(u, .8f)), 2.f), fc = 350 + 2600 * e, k = 2 * std::sin(3.14159f * fc / SR);
    float hp = nd(rng) - lp - .55f * bp; bp += k * hp; lp += k * bp; put(int(t0 * SR) + i, g * e * bp, u * 1.4f - .7f, .25f); } }
  void hat(float t, float g, float pan) { float y = 0, x1 = 0; for (int i = 0; i < SR * .06f; i++) { float x = nd(rng); y = .55f * (y + x - x1); x1 = x; put(int(t * SR) + i, g * y * std::exp(-i / (SR * .011f)), pan, .06f); } }
  void bass(float t, float d, float m, float g) { float f = hz(m), lp = 0; for (int i = 0; i < d * SR; i++) { float u = float(i) / SR, s = 2 * std::fmod(f * u, 1.f) - 1; lp += (.03f + .09f * std::exp(-u * 14)) * (s - lp);
    put(int(t * SR) + i, g * (lp + .6f * std::sin(6.2831853f * f * u)) * std::min(1.f, std::min(u * 300, (d - u) * 60)), 0, .02f); } }
  void pad(float t, float d, std::initializer_list<float> ch, float g, float at) { int j = 0; for (float m : ch) for (float dt : {-.07f, .06f}) { float f = hz(m + dt), lp = 0, l2 = 0, p0 = .37f * ++j, pan = (j % 2 ? -.6f : .6f);
    for (int i = 0; i < d * SR; i++) { float u = float(i) / SR, s = 2 * std::fmod(f * u + p0, 1.f) - 1, c = .02f + .13f * tl::sat(u / (at * 1.6f)); lp += c * (s - lp); l2 += c * (lp - l2);
      put(int(t * SR) + i, g * l2 * tl::ss(0, at, u) * tl::ss(d, d - 1.6f, u), pan, .35f); } } }
  void reverb() { const int D[8] = {1687, 1933, 2251, 2503, 2837, 3163, 3547, 3911}; std::vector<float> b[8]; float lp[8]{}; int p[8]{}; for (int k = 0; k < 8; k++) b[k].assign(D[k], 0);
    for (int i = 0; i < N; i++) { float o[8], sum = 0; for (int k = 0; k < 8; k++) { lp[k] += .42f * (b[k][p[k]] - lp[k]); o[k] = lp[k]; sum += o[k]; }
      for (int k = 0; k < 8; k++) { b[k][p[k]] = S[i] * .35f + .86f * (o[k] - sum * .25f); p[k] = (p[k] + 1) % D[k]; } L[i] += .5f * (o[0] + o[2] - o[4] + o[6]); R[i] += .5f * (o[1] + o[3] - o[5] + o[7]); } }
  void write(const char* path) { float pk = 0; for (int i = 0; i < N; i++) { float e = tl::ss(tl::kDur, tl::kDur - 1.f, float(i) / SR); L[i] = std::tanh(L[i] * e); R[i] = std::tanh(R[i] * e); pk = std::max({pk, std::fabs(L[i]), std::fabs(R[i])}); }
    std::vector<int16_t> o(N * 2); for (int i = 0; i < N; i++) { o[2*i] = int16_t(L[i] / pk * 29000); o[2*i+1] = int16_t(R[i] / pk * 29000); }
    FILE* f = fopen(path, "wb"); fwrite(o.data(), 2, o.size(), f); fclose(f); }
};
inline void soundtrack(const char* path) {
  using namespace tl; Synth s(kDur);
  const float root[4] = {38, 35, 31, 33}, lead[5] = {74, 78, 81, 85, 86};
  const float arp[4][4] = {{62, 66, 69, 73}, {62, 66, 71, 73}, {62, 67, 71, 74}, {61, 64, 69, 76}};
  for (int k = 0; k < 4; k++) { float T = kLand[k];
    s.thump(T, .95f); s.mallet(T, lead[k], .34f); s.mallet(T, lead[k] - 12, .22f, -.2f);
    for (int e = 1; e < 10; e++) { float t = T + e * .25f; s.mallet(t, arp[k][(e * 3 + k) % 4] + (e % 4 == 3 ? 12 : 0), .11f, e % 2 ? .5f : -.5f, .45f); }
    for (int e = 0; e < 10; e++) s.hat(T + e * .25f, e % 2 ? .22f : .1f, e % 2 ? .3f : -.3f);
    for (float b : {0.f, .75f, 1.5f}) s.bass(T + b, b == 1.5f ? .8f : .5f, root[k], .3f);
    if (k) s.thump(T + 1.5f, .45f);
    s.whoosh(T + 3 - kFly - .1f, kFly + .25f, k == 3 ? .3f : .5f); }
  s.whoosh(.25f, .85f, .22f);
  s.thump(1.5f, .3f); s.thump(2.f, .16f);                       // 공이 다시 튀는 소리
  for (int i = 0; i < 4; i++) s.mallet(11.3f + i * .08f, 81 + i * 4, .1f, i * .3f - .4f, .4f); // 큐브 회전
  s.thump(13, .8f); s.mallet(13, 50, .16f);                      // 어둠
  s.hat(kLamp, .6f, 0); s.hat(kLamp + .1f, .4f, 0);
  for (int i = 0; i < 5; i++) s.mallet(kLamp + .12f + i * .045f, std::initializer_list<float>{62, 69, 74, 78, 85}.begin()[i], .15f, i * .3f - .6f, 1.6f);
  s.pad(kLamp + .1f, 7.4f, {38, 50, 57, 62, 66, 73}, .095f, 1.9f);
  s.whoosh(15, 2.0f, .2f);
  for (int k = 0; k < 4; k++) { s.thump(kDrop[k], .7f); s.mallet(kDrop[k], lead[k], .28f, -.6f + k * .4f, 1.3f); s.bass(kDrop[k], .45f, 38, .22f); }
  s.thump(kText, 1); s.bass(kText, 1.6f, 38, .34f); for (float m : {62.f, 69.f, 74.f, 78.f, 86.f}) s.mallet(kText, m, .17f, (m - 74) / 14, 1.6f);
  for (int e = 0; e < 8; e++) s.hat(17 + e * .25f, e % 2 ? .2f : .1f, e % 2 ? .3f : -.3f);
  s.reverb(); s.write(path);
}
