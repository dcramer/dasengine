#!/bin/zsh
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
export PYTHONDONTWRITEBYTECODE=1 OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=8 CARGO_BUILD_JOBS=8
A=$0:h
T=target/glut
n=$1
stage=$2
dest=$T/$n/${3:-$stage}
mkdir -p $T/portion $dest
view=$T/portion/view
if [[ ! -x $view || $view -ot $A/portion.rs ]]; then zsh $A/sides.zsh portion; fi
case $stage in
    levels|group|film|review|close|frames) ;;
    *)
    src=--factory-startup
    if [[ $stage == reduce ]]; then src=$HOME/.local/share/claimfall-models/$n/$n.blend; fi
    blender -t 8 -b "$src" --python-exit-code 3 -P $A/brood.py -- $n $stage ${4:-640000}
    cargo das import $T/$n.pack most=1000000 $n=$T/$n.glb
    ;;
esac
if [[ $stage != film && $stage != group && $stage != levels && $stage != frames ]]; then
    blender -b -t 8 --factory-startup --python-exit-code 3 -P $A/portion_check.py -- $n $dest
fi
sg render -c "taskset -c 16-23 $view $n $stage $dest"
if [[ $stage == film ]]; then
    for f in $dest/*-side-000.png; do
        take=${${f:t}%-side-000.png}
        for v in side rear above; do
            prefix=$dest/$take-$v
            ffmpeg -y -loglevel error -threads 3 -framerate 30 -i "$prefix-%03d.png" -vcodec libx264 -threads 8 -crf 15 -pix_fmt yuv420p "$prefix.mp4"
            montage $prefix-???.png -tile 10 -geometry 114x76+1+1 $prefix.jpg
        done
    done
elif [[ $stage == levels ]]; then
    montage $dest/lod*.png -tile 2 -geometry 384x288+1+1 $dest/steps.jpg
    montage $dest/pose*.png -tile 2 -geometry 384x256+1+1 $dest/moving.jpg
elif [[ $stage != group ]]; then
    convert $dest/front.png -colorspace Gray $dest/grey.png
    if [[ $stage != outline ]]; then
        convert $dest/detail0.png -gravity center -crop 190x190+0+0 +repage $dest/piece.png
        convert $dest/side[0-3].png -gravity center -crop 250x190+0+0 +repage +append $dest/tints.png
        convert $dest/forty.png -gravity center -crop 320x234+0+0 +repage $dest/range.png
    fi
fi
