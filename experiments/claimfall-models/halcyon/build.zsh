#!/bin/zsh
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 24-29 ]]; then
    exec taskset -c 24-29 zsh "$0" "$@"
fi
export OMP_NUM_THREADS=6 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=6 CARGO_BUILD_JOBS=6 RAYON_NUM_THREADS=6
A=experiments/claimfall-models/halcyon
T=$PWD/target/halcyon
M=$HOME/.local/share/claimfall-models/duelist/duelist.blend
mkdir -p $T/duelist ${M:h}
if [[ ${1:-} == sculpt ]]; then
    blender -t 6 -b --factory-startup --python-exit-code 1 -P $A/duelist.py
    shift
fi
count=${1:-398000}
if [[ $count != <-> ]] || (( count<40 || count>1000000 )); then
    echo "Give a triangle count from 40 to 1000000, e.g. build.zsh 398000" >&2
    exit 1
fi
blender -t 6 -b "$M" --python-exit-code 1 -P $A/ship.py -- "$count"
cd "${DAS_ENGINE_ROOT:-.}"
cargo das import "$T/duelist.pack" most=$count pixels=100000 duelist="$T/duelist.glb"
