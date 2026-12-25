// Rust(repr C), C++, Metal이 함께 쓰는 구조체. 바꾸면 src/lib.rs의 구조체도 같이 바꾼다
#ifdef __METAL_VERSION__
typedef float4 F4;
#else
#include <simd/simd.h>
typedef simd_float4 F4; typedef uint32_t uint;
#endif
struct Inst { F4 r0, r1, r2; uint mesh, mat, seed; float prm; };  // 3x4 변환행렬, 재질 번호, 난수 씨앗, 재질에 넘길 값
struct Cam { F4 pos, right, up, fwd; };                           // w: tan(세로 화각/2), 조리개 반지름, 초점거리, 노출
struct FrameU {
  uint w, h, spp, subs, frame, sub, ninst, grainMat;
  F4 sun;      // 해의 방향, 세기
  F4 sunCol;   // 해의 색, 해의 크기(각반지름의 코사인)
  F4 look;     // 필름 입자, 번짐, 비네팅, 밝기 배율
  F4 quality;  // 적응형 문턱(0이면 끔), 간접광 옥타브 수, 최대 난반사 횟수, 간접광 밝기 상한
  F4 user[4];  // 영상별 셰이더가 마음대로 쓰는 값
};
