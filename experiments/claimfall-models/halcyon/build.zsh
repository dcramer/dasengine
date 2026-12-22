#!/bin/zsh
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 24-29 ]]; then
    exec taskset -c 24-29 zsh "$0" "$@"
fi
export OMP_NUM_THREADS=6 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=6 CARGO_BUILD_JOBS=6 RAYON_NUM_THREADS=6
A=experiments/claimfall-models/halcyon
T=$PWD/target/halcyon
model=duelist
default_count=515000
if [[ ${1:-} == threshold ]]; then
    model=threshold
    default_count=998000
    shift
elif [[ ${1:-} == kite ]]; then
    model=kite
    default_count=940000
    shift
elif [[ ${1:-} == bulwark ]]; then
    model=bulwark
    default_count=935000
    shift
elif [[ ${1:-} == strider ]]; then
    model=strider
    default_count=655000
    shift
fi
M=$HOME/.local/share/claimfall-models/$model/$model.blend
mkdir -p $T/$model ${M:h}
if [[ ${1:-} == sculpt ]]; then
    blender -t 6 -b --factory-startup --python-exit-code 1 -P $A/$model.py
    shift
fi
count=${1:-$default_count}
if [[ $count != <-> ]] || (( count<40 || count>1000000 )); then
    echo "Give a triangle count from 40 to 1000000, e.g. build.zsh strider 542000" >&2
    exit 1
fi
blender -t 6 -b "$M" --python-exit-code 1 -P $A/ship.py -- "$count"
cd "${DAS_ENGINE_ROOT:-.}"
cargo das import "$T/$model.pack" most=$count pixels=100000 "$model=$T/$model.glb"
