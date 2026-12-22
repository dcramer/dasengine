#!/bin/zsh
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 24-29 ]]; then
    exec taskset -c 24-29 zsh "$0" "$@"
fi
export OMP_NUM_THREADS=6 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=6 CARGO_BUILD_JOBS=6 RAYON_NUM_THREADS=6 PYTHONDONTWRITEBYTECODE=1
h=experiments/claimfall-models/halcyon
t=target/halcyon
model=$1
version=$2
dir=$t/$model/$version
mkdir -p $dir
budget=${3:-880000}
master=$HOME/.local/share/claimfall-models/$model
opts=()
if [[ $version == outline ]];then
    opts=(grey)
    master=$dir
    budget=105000
fi
[[ -x target/release/das_import ]] || cargo build --release -p das_import
blender -t 6 -b --factory-startup --python-exit-code 1 -P $h/portion.py -- $model $version $opts
blender -t 6 -b $master/$model.blend --python-exit-code 1 -P $h/ship.py -- $opts $budget
target/release/das_import $t/$model.pack most=$budget pixels=100000 "$model=$t/$model.glb"
$t/review edges $t/$model.pack >$dir/edges.log || { grep -v '>2 0 ' $dir/edges.log | head; exit 1; }
python3 $h/inspect_base.py $model $version
blender -t 6 -b --factory-startup --python-exit-code 1 -P $h/proof.py -- $model $version
