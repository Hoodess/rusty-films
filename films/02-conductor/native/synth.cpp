// Rust가 extern "C"로 호출하는 C++ 신디사이저. 악기는 첫 번째 영상의 src/audio.hpp를 그대로 쓴다.
#include "audio.hpp"
extern "C" int synth_render(int16_t* out, int frames, const float* cues, int ncues) {
  Synth s(float(frames) / Synth::SR); const float dur = float(frames) / Synth::SR;
  const float lead[5] = {74, 78, 81, 85, 86}, root[3] = {38, 35, 31};
  const float arp[8] = {62, 69, 66, 74, 69, 78, 74, 81};
  for (int b = 0; b * .5f < cues[2]; b++) { float t = b * .5f;               // 지휘봉의 박
    s.hat(t, b % 2 ? .3f : .16f, b % 2 ? .35f : -.35f); s.hat(t + .25f, .1f, 0);
    if (b) s.mallet(t, arp[b % 8], .13f, b % 2 ? .4f : -.4f, .5f); if (b % 4 == 0 && b) s.thump(t, .4f); }
  for (int k = 0; k < ncues; k++) { float T = cues[k];                       // 글자가 정렬되는 순간
    s.whoosh(T - .55f, .7f, .34f); s.thump(T, .95f); s.bass(T, 1.4f, root[k % 3], .32f);
    for (int i = 0; i < 7; i++) s.mallet(T + i * .055f, lead[k % 5] - 12 + arp[i] - 62, .1f, i * .28f - .84f, .7f);
    s.mallet(T, lead[k % 5], .26f); }
  float last = cues[2]; s.pad(last, dur - last, {38, 50, 57, 62, 66, 73}, .085f, .5f);
  s.reverb(); float pk = 0;
  for (int i = 0; i < s.N; i++) { float e = tl::ss(dur, dur - 1.2f, float(i) / Synth::SR); s.L[i] = std::tanh(s.L[i] * 1.3f * e); s.R[i] = std::tanh(s.R[i] * 1.3f * e); pk = std::max({pk, std::fabs(s.L[i]), std::fabs(s.R[i])}); }
  for (int i = 0; i < s.N; i++) { out[2*i] = int16_t(s.L[i] / pk * 28000); out[2*i+1] = int16_t(s.R[i] / pk * 28000); }
  return s.N;
}
