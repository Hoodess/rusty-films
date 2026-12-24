#!/bin/zsh
# 완성 파일 점검: ./check.sh 영상.mp4 [그림이름]  → 프레임 수, 음량, 검은 구간, 한 프레임만 깨진 곳 후보, 한눈에 보기 그림
set -e; f=$1; o=${2:-${f:r}_check}; ffprobe -v error -count_frames -show_entries stream=codec_name,width,height,nb_read_frames,duration -of csv=p=0 "$f"
R=$(ffmpeg -hide_banner -i "$f" -vf blackdetect=d=0.08:pix_th=0.05 -af ebur128=peak=true -f null - 2>&1); print -r -- "$R" | grep -oE "black_start.*" || true; print -r -- "$R" | grep -E "^ +(I|Peak): " 
# 한 프레임만 깨지면 그 프레임과 다음 프레임의 변화량이 나란히 솟는다(컷은 하나만 솟는다). 빠른 장면은 후보가 섞이니 눈으로 확인한다
echo "한 프레임만 깨졌을 수 있는 곳:"; ffmpeg -v error -i "$f" -an -vf "scale=270:-1,signalstats,metadata=print:key=lavfi.signalstats.YDIF:file=-" -f null - | awk -F= '/YDIF/{d[n++]=$2} END{for(i=2;i<n-2;i++){r=(d[i]+d[i+1])/(d[i-1]+d[i+2]+.01); q=d[i+1]/(d[i]+.01); if(r>1.15&&q>.75&&q<1.33&&d[i]>2) printf "  %d번 프레임 %.2f초 (%.2f배)\n",i,i/24,r}}'
N=$(ffprobe -v error -select_streams v -show_entries stream=nb_frames -of csv=p=0 "$f"); ffmpeg -v error -y -i "$f" -vf "select='not(mod(n,$((N/32+1))))',scale=200:-1,tile=8x4" -frames:v 1 -update 1 "$o.png"; echo "$o.png"
