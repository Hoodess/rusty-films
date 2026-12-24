#!/bin/sh
# 설치 불필요: macOS 기본 clang++ 와 ffmpeg 만 사용
cd "$(dirname "$0")" && mkdir -p out
LINES=$(cat src/* | wc -l | tr -d ' ')
clang++ -std=c++20 -O3 -fobjc-arc -DSRC_LINES=$LINES src/main.mm -o out/film -framework Metal -framework Foundation -framework CoreText -framework CoreGraphics && echo "build ok, $LINES lines"
