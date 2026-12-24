#!/bin/zsh
# 사용법: ./render.sh still 12.9,18.7      정지 화면(최종 화질)
#         ./render.sh preview              저화질 전체 미리보기(소리 포함, 2~3분)
#         ./render.sh final                최종본: 원본 + 공유용(수십 분)
#         ./render.sh part 26.0 30.0       일부 구간만 최종 화질로(소리 없음)
# 가로로 뽑으려면 앞에 WIDE=1 을 붙인다(강철구만 가로 구도가 있다)
set -e; cd "${0:a:h}"; mkdir -p out; cargo build --release 2>&1 | grep -E "^error" -A9 || true
B=./target/release/real; if [[ -n $WIDE ]]; then T=(); W=1920; P=960; else T=(-tall 1); W=1080; P=540; fi
V=(-pix_fmt yuv420p -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv -movflags +faststart); A=(-f s16le -ar 48000 -ac 2 -i out/sound.raw)
case $1 in
  still) $B -w $W $T -spp 4 -subs 32 -strip $2 -o out/still ;;
  part) caffeinate -i $B -w $W $T -spp 4 -subs 32 -from $2 -to $3 -o out/part_$2.mp4 ;;
  preview) $B -sound out/sound.raw & $B -w $P $T -spp 2 -subs 12 -o out/preview_v.mp4; wait
    ffmpeg -v error -y -i out/preview_v.mp4 $A -map 0:v -map 1:a -c:v libx264 -crf 19 $V -c:a aac -b:a 192k -shortest out/preview.mp4 ;;
  final) $B -sound out/sound.raw; caffeinate -i $B -w $W $T -spp 4 -subs 32 -o out/final_v.mp4
    ffmpeg -v error -y -i out/final_v.mp4 $A -map 0:v -map 1:a -c:v libx264 -preset slow -crf 14 $V -c:a aac -b:a 320k -shortest out/original.mp4
    ffmpeg -v error -y -i out/original.mp4 -c:v libx264 -preset slow -b:v 7150k -maxrate 13M -bufsize 20M $V -c:a aac -b:a 192k out/share.mp4 ;;
  *) sed -n '2,7p' "$0" ;;
esac
