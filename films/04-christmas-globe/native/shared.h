// Rust(repr C), C++, Metal이 함께 쓰는 구조체
#ifdef __METAL_VERSION__
typedef float4 F4;
#else
#include <simd/simd.h>
typedef simd_float4 F4; typedef uint32_t uint;
#endif
struct Inst { F4 r0, r1, r2; uint mesh, mat, seed; float p; };       // 3x4 변환행렬, 재질
struct Cam { F4 pos, right, up, fwd; };                               // w: tan(fov/2), 조리개, 초점거리, 노출
struct FrameU { uint w, h, spp, subs, frame, sub, nmesh, flags; F4 sun, volMin, volMax, misc, x, g; }; // misc: 시뮬레이션 시각, 안개, 먼지 배율, 그레인
// flags: 0 원래 장면, 1 눈 덮인 낮, 2 스노볼 속 밤. nmesh: 조명 개수. x: 새 장면 시각, 낮 밝기, 방 불빛, 띠조명. g: 유리 돔 중심과 반지름
