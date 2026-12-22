#!/bin/zsh
# From the repo root. "sculpt" regenerates the editable master.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
export OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=8 CARGO_BUILD_JOBS=8 PYTHONDONTWRITEBYTECODE=1
A=experiments/claimfall-models/glut
T=target/glut
model=nipper
if [[ ${1:-} == (needler|old-hunger|skimmer) ]]; then
    model=$1
    shift
fi
M=$HOME/.local/share/claimfall-models/$model/$model.blend
mkdir -p $T/$model
if [[ $model == old-hunger && ${HUNGER_SCALE:-1} != 1 ]]; then
    M=$T/$model/study.blend
fi
if [[ $model == skimmer && ${SKIMMER_SCALE:-1} != 1 ]]; then
    M=$T/$model/study.blend
fi
if [[ ${1:-} == sculpt ]]; then
    recreate=true
    shift
else
    recreate=false
fi
default=475000
case $model in
    old-hunger) default=995000;;
    needler) default=556000;;
    skimmer) default=648000;;
esac
count=${1:-$default}
if [[ $count != <-> ]] || (( count < 40 || count > 1000000 )); then
    echo 'Give a triangle count from 40 to 1000000, e.g. build.zsh 475000' >&2
    exit 1
fi
if $recreate; then
    blender -t 8 -b --factory-startup --python-exit-code 3 -P "$A/${model//-/_}.py"
elif [[ ! -s "$M" ]]; then
    echo "No master at $M. Run zsh $A/build.zsh ${model:#nipper} sculpt $count first." >&2
    exit 1
fi
dirs=(${CARGO_HOME:-$HOME/.cargo}/registry/src/*/meshopt-0.7.0/vendor/src(N))
if (( ! $#dirs )); then
    echo 'Install the MIT meshoptimizer sources in the Cargo cache with cargo info meshopt@0.7.0'
    exit 1
fi
g++ -std=c++17 -shared -fPIC -O3 -fopenmp "$A/project.cpp" "$dirs[1]/simplifier.cpp" -o "$T/project.so"
blender -t 8 -b "$M" --python-exit-code 3 -P "$A/bake.py" -- "$count"
cargo das import "$T/$model.pack" most="$count" "$model=$T/$model.glb"
