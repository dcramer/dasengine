#!/bin/zsh
set -euo pipefail
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
if (( $(ps -o ni= -p $$) < 10 )); then exec nice -n 10 zsh "$0" "$@"; fi
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=8 LP_NUM_THREADS=8 CARGO_BUILD_JOBS=8 PYTHONDONTWRITEBYTECODE=1
A=$0:h
T=target/glut
D=$T/pantomime
r=$1
mkdir -p $D/$r
py=(uv run --offline --no-project --with numpy --with pillow --with scipy python3 -B)
if [[ ${2:-build} != sheets ]]; then
if [[ ${2:-build} == build ]]; then
    $py $A/haberdashery.py
    $py $A/pantomime.py ${3:-960000} | tee $D/$r.shape
    cargo das import $T/pantomime.pack most=1000000 pantomime=$T/pantomime.glb > $D/$r.log 2>&1 || { tail -20 $D/$r.log; exit 1; }
    tail -15 $D/$r.log
fi
$py $A/dress_rehearsal.py $r | tee $D/$r.measure
zsh $A/sides.zsh stretch pantomime > $D/$r.stretch
zsh $A/sides.zsh portion
sg render -c "taskset -c 16-23 $T/portion/view pantomime frames $D/$r"
fi
cd $D/$r
montage front.png side.png back.png top.png -tile 2x2 -geometry 526x350+1+1 line.jpg
montage far?.png near?.png detail?.png -tile 4x3 -geometry 354x236+1+1 distance.jpg
montage team?.png -tile 2x2 -geometry 604x403+1+1 teams.jpg
montage face.png trainers.png weapon.png -tile 3x1 -geometry 420x280+1+1 props.jpg
montage pose-*.png -tile 4x5 -geometry 310x207+1+1 poses.jpg
