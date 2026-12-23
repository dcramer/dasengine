#!/bin/sh
# From the repository root. Pass rN and optionally "check" or "film".
set -eu
A=experiments/claimfall-models/outfit
D=target/outfit/bucket
Y=target/outfit/review/out/release/yard
H=$HOME/.local/share/claimfall-models/bucket
export CHECK="$PWD/$D/$1"
export PYTHONDONTWRITEBYTECODE=1 MAP_SIZE=1024 TARGET=995000
export OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=8
export DAS_BLENDER="$PWD/target/outfit/blender"
mkdir -p "$CHECK"
job() {
    nice -n 10 taskset -c 8-15 "$@"
}
draw() {
    sg render -c "nice -n 10 taskset -c 8-15 python3 $A/$1 $2"
}
if [ "${2:-}" = film ]; then
    draw bucket_film.py films
    exit
fi
if [ "${2:-}" != check ]; then
    job cargo das art "$D.pack" most=1000000 pixels=9000 "$A/bucket.py" > "$CHECK/log" 2>&1
    cp "$H/bucket.blend" "$H/$1.blend"
    draw bucket_views.py "$1" > "$CHECK/views.log" 2>&1
fi
job "$Y" edges "$D.pack" > "$CHECK/edges"
job "$Y" poses "$D.pack" "$CHECK" > "$CHECK/poses"
job "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 -P "$A/shaft_check.py" > "$CHECK/audit"
draw bucket_film.py "$1" > "$CHECK/acting.log" 2>&1
cat "$CHECK/audit"
