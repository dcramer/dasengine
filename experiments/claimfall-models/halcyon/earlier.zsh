#!/bin/zsh
# Reimport the accepted full GLBs from their masters' previous export.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 24-29 ]];then
    exec taskset -c 24-29 zsh "$0" "$@"
fi
export OMP_NUM_THREADS=6 RAYON_NUM_THREADS=6 LP_NUM_THREADS=6 CARGO_BUILD_JOBS=6 PYTHONDONTWRITEBYTECODE=1
h=experiments/claimfall-models/halcyon
t=target/halcyon
cargo build --release --offline -p das_import
failed=0
for name in duelist strider bulwark kite threshold threshold-solid;do
    mkdir -p $t/$name/joins
    target/release/das_import $t/$name.pack most=1000000 pixels=100000 "$name=$t/$name.glb"
    if ! $t/review edges $t/$name.pack >$t/$name/joins/edges.log; then
        grep -v '>2 0 ' $t/$name/joins/edges.log
        failed=1
    fi
    JOINS=1 python3 $h/levels.py $name
done
exit $failed
