#!/bin/zsh
# Run after the hall, with the same importer.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 24-29 ]];then
  exec taskset -c 24-29 zsh "$0" "$@"
fi
export OMP_NUM_THREADS=6 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=6 RAYON_NUM_THREADS=6 PYTHONDONTWRITEBYTECODE=1
t=target/halcyon
h=experiments/claimfall-models/halcyon
b=(blender -t 6 -b --factory-startup --python-exit-code 1 -P)
$b $h/sanctum_solid.py
target/release/das_import $t/sanctum-solid.pack most=10000 pixels=100000 sanctum-solid=$t/sanctum-solid.glb
mkdir -p $t/sanctum-solid/proxy
$t/review edges $t/sanctum-solid.pack >$t/sanctum-solid/proxy/edges.log
for name in sanctum-solid sanctum;do
  $b $h/aisle.py -- $name
done
python3 $h/inspect_base.py sanctum-solid proxy films
python3 $h/inspect_base.py sanctum "$1" films
