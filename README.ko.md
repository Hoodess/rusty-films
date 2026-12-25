[English](README.md) | **한국어**

# Rusty Films

코드로만 만든 짧은 영상 모음입니다. 모든 화면과 소리를 C++, Rust, Metal로 계산합니다.

AI 영상 모델, 이미지, 음원, 3D 모델 파일을 쓰지 않았습니다. 모형, 재질, 물리, 소리를 모두 Claude(Opus 5.6)와 대화하며 코드로 썼습니다.

![크리스마스 영상의 눈 덮인 격납고, 장난감 기차, 스노볼, 금빛 눈보라](docs/images/04-christmas-globe.jpg)

## 영상

### 04 · 크리스마스 스노볼

강철 공이 눈 덮인 격납고에 떨어집니다. 눈이 개면 장난감 기차와 선물, 불 켜진 트리가 나타나고, 카메라가 유리를 통과해 나오면 모두 스노볼 속 세상이었습니다.

30초, 세로 · 패스 트레이싱, 연기 시뮬레이션, 직접 합성한 종소리 · [`films/04-christmas-globe`](films/04-christmas-globe)

### 03 · 강철 공

드럼통, 벽돌, 목재, 유리를 뚫고 달려 땅속 강철 격납고에 떨어지는 극실사 추격 장면입니다.

![강철 공이 드럼통, 벽돌, 목재, 유리를 부수고 격납고에 떨어지는 장면](docs/images/03-steel-ball.jpg)

20초, 가로와 세로 · 강체 물리, 하드웨어 레이트레이싱, 충돌 기록에서 나온 소리 · [`films/03-steel-ball`](films/03-steel-ball)

### 02 · 지휘하고 그린다

작은 선들이 움직이는 점을 따라 돌며 글자를 그립니다.

![선들이 RUST, C++, 재생 버튼 모양을 이루는 장면](docs/images/02-conductor.jpg)

12초, 가로 · Rust 2D 모션그래픽과 C++ 신시사이저, 720프레임에 약 4.5초 · [`films/02-conductor`](films/02-conductor)

### 01 · 점·선·면·입체·빛

공 하나가 점, 선, 면, 입체, 빛으로 차례차례 변합니다.

![색색의 방에서 흰 공이 선과 입체로 변하고, 마지막에 다섯이 나란히 선 장면](docs/images/01-shapes-of-light.jpg)

21.5초, 가로와 세로 · 거리 함수와 패스 트레이싱, 약 430줄 · [`films/01-shapes-of-light`](films/01-shapes-of-light)

## 만드는 방식

- **영상은 시간의 함수입니다.** "t초에 무엇이 어디에 있는가"를 코드로 계산해 ffmpeg에 넘깁니다. 같은 코드는 같은 영상을 내므로, 한 부분만 고치고 나머지는 그대로 둘 수 있습니다.
- **소리도 같은 시간표에서 나옵니다.** 03번의 충돌음은 대부분 물리 계산에 기록된 충돌 시각과 세기로 만듭니다.
- **시험은 가볍게, 렌더링은 마지막에 한 번.** 정지 화면은 몇 초, 저화질 미리보기는 1~2분이면 나옵니다.

더 자세한 내용은 [제작 방식](docs/how-it-works.ko.md)과 [다음 스타일 아이디어](docs/style-ideas.ko.md)에 있습니다.

## 실행하기

애플 실리콘 맥, Xcode 명령줄 도구, ffmpeg가 필요합니다. 02~04번에는 Rust가, 03번과 04번에는 Open Image Denoise도 필요합니다.

```bash
brew install ffmpeg rust open-image-denoise
```

```bash
cd films/04-christmas-globe && ./render.sh preview
```

| 명령 | 결과 |
|---|---|
| `./render.sh still 12.9,18.7` | 해당 시각의 최종 화질 정지 화면 |
| `./render.sh preview` | 소리가 있는 저화질 전체 영상 |
| `./render.sh part 26.0 30.0` | 일부 구간만 최종 화질로, 소리 없음 |
| `./render.sh final` | 최종본, M5 Pro에서 약 20~40분 |

`render.sh`는 03번과 04번용이고, 결과는 `out/`에 나옵니다. 01번은 `./build.sh`, 02번은 `cargo run --release -- render`를 씁니다.

## 폴더

| 경로 | 내용 |
|---|---|
| [`films/`](films) | 영상별 코드 |
| [`engine/`](engine) | **Rust++ Engine for Claude**. 새 영상이 함께 쓸 렌더러와, 웹 실시간 콘텐츠를 영상으로 내보내는 도구 |
| [`experiments/`](experiments/style-tests) | 털실, 모래, 먹 실험 |
| [`tools/`](tools) | 완성된 영상을 점검하는 스크립트 |
| [`docs/`](docs) | 제작 방식, 스타일 아이디어, [엔진 기록과 비교](docs/engine-report.ko.md) |

렌더링한 영상은 레포에 넣지 않습니다.

## 다음 계획

종이 공작, 점토 애니메이션, 수묵화, 미니어처 세계, 무한 루프 등 여러 스타일을 시험합니다. 윈도우의 NVIDIA GPU에서도 돌아가도록 렌더러를 옮기는 것도 계획에 있습니다.

## 사용한 것

물리 계산은 [rapier](https://github.com/dimforge/rapier), 노이즈 제거는 [Open Image Denoise](https://github.com/RenderKit/oidn), 02번은 [fframes](https://github.com/dmtrKovalenko/fframes), 인코딩은 ffmpeg를 썼습니다. DM Sans 글꼴은 [SIL 오픈 폰트 라이선스](films/02-conductor/DMSans-OFL.txt)에 따라 포함했습니다. 04번의 멜로디는 저작권이 끝난 「징글벨」(1857)입니다.

## 라이선스

[MIT](LICENSE) 라이선스입니다. DM Sans 글꼴만 [SIL 오픈 폰트 라이선스](films/02-conductor/DMSans-OFL.txt)를 따릅니다.
