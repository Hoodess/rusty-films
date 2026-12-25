// 예제 장면의 하늘과 재질. 새 영상은 이 두 함수를 자기 것으로 바꾼다
static float3 sky(NZ nz, float3 d, constant FrameU& f, bool primary) {
  float3 c = mix(float3(.62,.56,.52), float3(.34,.42,.56), smoothstep(-.05f, .8f, d.y)) * .55; float2 q = float2(atan2(d.x, d.z), asin(clamp(d.y, -1.f, 1.f)));
  float2 a = abs(q - float2(-1.2, .75)); c += float3(7, 6.2, 5.2) * smoothstep(.42f, .34f, a.x) * smoothstep(.30f, .24f, a.y);   // 큰 조명
  a = abs(q - float2(2.3, .5)); c += float3(1.6, 2.2, 3.2) * smoothstep(.14f, .10f, a.x) * smoothstep(.6f, .5f, a.y); return c; } // 가장자리 조명
static Surf material(NZ nz, Hit h, constant FrameU& f) {
  switch (h.mat) {
    case 0: { // 젖은 콘크리트 바닥. 멀어지면 배경에 녹아든다
      float a = fbm(nz, h.p * 1.3, 5), b = fbm(nz, h.p * 9, 4), wet = smoothstep(.52f, .60f, fbm(nz, h.p * float3(.8, 1, 1.3) + 7, 4)); Surf s = surf(h, mix(float3(.30,.28,.26), float3(.50,.47,.43), a * .6 + b * .4) * (1 - .45 * wet), mix(.55f + .3f * b, .06f, wet));
      if (h.primary && wet < .99) { float e = .004; float3 q = h.p * 14; float n0 = fbm(nz, q, 3), nx = fbm(nz, q + float3(e * 14, 0, 0), 3), ny = fbm(nz, q + float3(0, 0, e * 14), 3); s.n = normalize(h.n - float3(nx - n0, 0, ny - n0) / e * .010 * (1 - wet)); } return s; }
    case 1: { Surf s = surf(h, h.tint, .75); s.sheen = 1.2; return s; }                                    // 실
    case 2: { Surf s = surf(h, h.tint, .55); return s; }                                                   // 모래알
    case 3: { Surf s = surf(h, float3(.78,.77,.75), .10 + .16 * fbm(nz, h.lp * 9, 4)); s.metal = 1; return s; } // 강철
    case 4: { Surf s = surf(h, float3(.93,.97,.96), .05); s.glass = 1.5; return s; }                       // 유리
    default: { float cr = smoothstep(.45f, .62f, fbm(nz, h.lp * 7, 5)); Surf s = surf(h, mix(float3(.075,.23,.24), float3(.17,.42,.38), cr), .16 + .12 * cr); s.spec = .05; return s; } // 파일에서 읽은 도자기
  } }
