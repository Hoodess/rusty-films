#!/bin/bash
# ./build.sh yarn | sand | ink   결과는 out/에 나온다
set -e; cd "$(dirname "$0")"; case "$1" in yarn|sand|ink) ;; *) echo "yarn, sand, ink 가운데 하나를 적는다"; exit 2;; esac
P=$(brew --prefix open-image-denoise); mkdir -p out
clang++ -std=c++20 -O2 -fobjc-arc $1.mm -I$P/include -L$P/lib -lOpenImageDenoise -framework Metal -framework Foundation -framework ImageIO -framework CoreGraphics -Wl,-rpath,$P/lib -o out/$1
./out/"$@"
