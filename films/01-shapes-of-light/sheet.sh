#!/bin/sh
# usage: sheet.sh name cols t...
name=$1; cols=$2; shift 2; rm -f out/s_*.png; i=10
for t in "$@"; do ./out/film -w 640 -subs 16 -spp 2 -from $t -still out/s_$i.png 2>&1 | grep -i error; i=$((i+1)); done
ffmpeg -y -loglevel error -pattern_type glob -i 'out/s_*.png' -vf "tile=${cols}x$(( ($# + cols - 1) / cols ))" -frames:v 1 -q:v 2 -pix_fmt yuvj444p out/$name.jpg
