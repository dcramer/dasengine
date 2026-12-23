#!/bin/zsh
# A single review reel from four engine cameras.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
if (( $(ps -o ni= -p $$) < 10 )); then
    exec nice -n 10 zsh "$0" "$@"
fi
D=target/glut/nipper-2
if [[ ! -x target/glut/portion/view || target/glut/portion/view -ot $0:h/portion.rs ]]; then
    zsh $0:h/sides.zsh portion
fi
if [[ ${1:-} == history ]]; then
    mkdir -p $D/history
    cargo das import $D/study.pack most=70000 nipper-study=$D/nipper.glb
    for n in nipper-study nipper nipper-2; do
        sg render -c "taskset -c 16-23 target/glut/portion/view $n history $D/history"
    done
    montage $D/history/{nipper-study,nipper,nipper-2}.png -tile 3x1 -geometry 830x554+2+2 -background '#181817' -quality 96 $D/history.jpg
    sg render -c "taskset -c 16-23 target/glut/portion/view nipper-2 clean-history $D/history"
    montage $D/history/{nipper,nipper-2-clean,nipper-2}.png -tile 3x1 -geometry 830x554+2+2 -background '#181817' -quality 96 $D/lineage.jpg
    exit
fi
if [[ ! -e $D/films/fall-insert-042.png || $D/films/fall-insert-042.png -ot $D.pack || $D/films/fall-insert-042.png -ot target/glut/portion/view ]]; then
    sg render -c "taskset -c 16-23 target/glut/portion/view nipper-2 insert $D/films"
fi
cd $D
r=${1:-8}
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
        -threads 2 -framerate 30 -i "$clip-insert-%03d.png" \
        -filter_complex "[0:v][3:v]hstack=inputs=2[a];[1:v][2:v]hstack=inputs=2[b];[a][b]vstack=inputs=2,${trim}pad=1152:824:0:0:color=0x1c1714,drawtext=text='NIPPER  2     /     $label':x=22:y=787:fontsize=21:fontcolor=white,drawtext=text='SIDE     /     DETAIL                 REAR     /     ABOVE':x=1130-tw:y=789:fontsize=16:fontcolor=0xbcb3ae" \
        -c:v libx264 -threads 6 -crf 15 -pix_fmt yuv420p "$clip-panel.mp4"
    repeat $count print "file '$clip-panel.mp4'" >> takes.txt
done
ffmpeg -y -loglevel error -f concat -safe 0 -i takes.txt -c copy -movflags +faststart ../movements.mp4
