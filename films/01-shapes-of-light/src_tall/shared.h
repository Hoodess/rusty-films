// C++(CPU)와 Metal(GPU)이 함께 쓰는 데이터 구조
#ifdef __METAL_VERSION__
using namespace metal;
typedef float4 F4; typedef uint4 U4;
#else
#include <simd/simd.h>
typedef simd_float4 F4; typedef simd_uint4 U4;
#endif
struct Shape {
  F4 pos;   // xyz 중심, w 세로 눌림(squash)
  F4 ext;   // xyz 반크기, w 모서리 반지름
  F4 wave;  // y진폭, z진폭, 주파수, 위상
  F4 rot;   // yaw, pitch, 27분할 간격(0=없음), 층별 비틀림
};
struct Sub {      // 셔터가 열린 동안의 한 순간
  F4 camPos;      // w = tan(fov/2)
  F4 camTgt;      // w = 조리개 반지름
  F4 light;       // 키, 필, 램프
  F4 rise;        // 글자 0~3 솟아오름
  F4 misc;        // 글자4 솟아오름, -, 전시물 표시, 초점거리
  F4 lay;         // 층 높이, 층 깊이, 글자 x, 글자 y
  F4 lay2;        // 글자 배율, 이 위로는 벽뿐인 높이
  Shape hero;
  Shape ex[4];
};
struct FrameInfo { U4 dim; F4 post; }; // w,h,sub번호,spp / 총샘플,자막알파,프레임,블룸
