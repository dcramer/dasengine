#!/bin/zsh
set -euo pipefail
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
if (( $(ps -o ni= -p $$) < 10 )); then exec nice -n 10 zsh "$0" "$@"; fi
export OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1 CARGO_BUILD_JOBS=8 LP_NUM_THREADS=8 PYTHONDONTWRITEBYTECODE=1
A=$0:h
D=target/glut/nipper-2
r=$1
mode=${2:-build}
mkdir -p $D/$r
py=(uv run --offline --no-project --with numpy --with pillow --with scipy python3 -B)
if [[ $mode == build ]]; then
    if [[ ! -x $D/import || $D/import -ot $A/stock.rs || $D/import -ot tools/import/src/lib.rs ]]; then zsh $A/stock.zsh; fi
    $py $A/stray_finish.py
    $py $A/nipper-2.py ${3:-828000} |tee $D/$r.shape
    $D/import $D.pack most=1000000 nipper-2=$D.glb >$D/$r.log 2>&1 || { tail -18 $D/$r.log; exit 1; }
    tail -17 $D/$r.log
fi
if [[ $mode != render ]]; then
    $py $A/stray_check.py $r |tee $D/$r.measure
    levels=$(awk '/triangles,/{print n+0; n++}' $D/$r.log|paste -sd, -)
    zsh $A/sides.zsh distant nipper-2:$levels > $D/$r.weights
    zsh $A/sides.zsh stretch nipper-2 > $D/$r.stretch
    awk '/over$/ {if ($4+0>max) {max=$4+0; line=$0}} END{print line}' $D/$r.stretch
fi
if [[ ! -x target/glut/portion/view || target/glut/portion/view -ot $A/portion.rs ]]; then zsh $A/sides.zsh portion; fi
sg render -c "taskset -c 16-23 target/glut/portion/view nipper-2 frames $D/$r"
cd $D/$r
montage front.png side.png back.png top.png -tile 2x2 -geometry 555x370+1+1 -quality 95 angles.jpg
montage far?.png -tile 4x1 -gravity center -crop 202x152+0+0 -geometry +1+1 far.jpg
montage near?.png detail?.png -tile 4x2 -geometry 360x240+1+1 distance.jpg
montage team?.png -tile 2x2 -geometry 680x453+1+1 -quality 95 teams.jpg
montage face.png collar.png weapon.png pick.png -tile 2x2 -geometry 568x379+1+1 details.jpg
montage pose-*.png -tile 4x5 -geometry 302x201+1+1 poses.jpg
montage ten?.png -tile 2x2 -gravity center -crop 470x300+0+0 -geometry +1+1 -quality 96 ten.jpg
montage ear.png ragged.png flank.png tailbite.png toes.png binding.png -tile 2x3 -geometry 568x379+1+1 -quality 96 damage.jpg
cd - >/dev/null
mkdir -p $D/$r/clean
cp $D/$r/cameras $D/$r/clean/
sg render -c "taskset -c 16-23 target/glut/portion/view nipper-2 clean $D/$r/clean"
cd $D/$r
for camera in snout wear quarter side cross; do
    montage clean/$camera.png $camera.png -tile 2x1 -geometry 920x614+1+1 -quality 96 $camera-pair.jpg
done

montage clean/ten1.png ten1.png -gravity center -crop 392x278+0+0 -tile 2x1 -geometry +1+1 -quality 97 ten-pair.jpg
montage scratch?.png -tile 2x2 -geometry 508x338+1+1 -quality 96 scratch.jpg
montage side-pair.jpg snout-pair.jpg -tile 1x2 -geometry +0+1 -quality 97 comparison.jpg
