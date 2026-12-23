#!/bin/zsh
# A single review reel from the three engine cameras.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
if (( $(ps -o ni= -p $$) < 10 )); then
    exec nice -n 10 zsh "$0" "$@"
fi
D=target/glut/nipper-2
if [[ ${1:-} == history ]]; then
    mkdir -p $D/history
    cargo das import $D/study.pack most=70000 nipper-study=$D/nipper.glb
    for n in nipper-study nipper nipper-2; do
        sg render -c "taskset -c 16-23 target/glut/portion/view $n history $D/history"
    done
    montage $D/history/{nipper-study,nipper,nipper-2}.png -tile 3x1 -geometry 830x554+2+2 -background '#181817' -quality 96 $D/history.jpg
    exit
fi
cd $D
r=${1:-5}
montage $r/face.png $r/weapon.png $r/detail1.png -tile 3x1 -geometry 720x480+2+2 -background '#1c1714' -quality 95 $r/close.jpg
cd films
: > takes.txt
for clip in idle walk run attack fall; do
    label=$clip
    count=1
    trim=''
    case $clip in
        walk) label='Walk    0.56 m/s'; count=2 ;;
        run) label='Run    9 m/s'; count=8 ;;
        idle) label='Idle' ;;
        attack) label='Strike    horn then pick'; count=3 ;;
        fall) label='Fall' ;;
    esac
    # Loop without repeating the end pose.
    if (( count > 1 )); then
        frames=$(ffprobe -v error -select_streams v:0 -show_entries stream=nb_frames -of csv=p=0 $clip-side.mp4)
        trim="trim=end_frame=$((frames-1)),"
    fi
    ffmpeg -y -loglevel error -filter_complex_threads 4 \
        -threads 2 -i "$clip-side.mp4" -threads 2 -i "$clip-rear.mp4" -threads 2 -i "$clip-above.mp4" \
        -filter_complex "[0:v][1:v][2:v]hstack=inputs=3,${trim}scale=1800:400:flags=lanczos,pad=1800:456:0:0:color=0x1c1714,drawtext=text='NIPPER  2     /     $label':x=22:y=418:fontsize=21:fontcolor=white,drawtext=text='SIDE':x=578-tw:y=420:fontsize=16:fontcolor=0xbcb3ae,drawtext=text='REAR':x=1178-tw:y=420:fontsize=16:fontcolor=0xbcb3ae,drawtext=text='ABOVE':x=1778-tw:y=420:fontsize=16:fontcolor=0xbcb3ae" \
        -c:v libx264 -threads 6 -crf 15 -pix_fmt yuv420p "$clip-panel.mp4"
    repeat $count print "file '$clip-panel.mp4'" >> takes.txt
done
ffmpeg -y -loglevel error -f concat -safe 0 -i takes.txt -c copy -movflags +faststart ../movements.mp4
