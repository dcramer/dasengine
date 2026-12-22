#!/bin/zsh
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
export PYTHONDONTWRITEBYTECODE=1 OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=8 CARGO_BUILD_JOBS=8
A=$0:h
T=target/glut
mkdir -p $T/nest
M=$HOME/.local/share/claimfall-models/nest/nest.blend
if [[ ${1:-} == sculpt ]]; then
    blender -t 8 -b --factory-startup --python-exit-code 3 -P $A/nest.py
    shift
fi
if [[ ${1:-} == study ]]; then
    M=--factory-startup
    shift
fi
blender -t 8 -b "$M" --python-exit-code 3 -P $A/nest_bake.py -- ${1:-970000}
cargo das import $T/nest.pack most=1000000 nest=$T/nest.glb nest-hull=$T/nest-hull.glb nest-gate=$T/nest-gate.glb
