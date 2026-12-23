#!/bin/zsh
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 24-29 ]];then
    exec nice -n 10 taskset -c 24-29 zsh "$0" "$@"
fi
h=experiments/claimfall-models/halcyon
t=target/halcyon
n=$1
[[ $n == duelist-2 || $n == spindle-2 ]] || exit 1
d=$t/$n/r$2
mkdir -p $d
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1 RAYON_NUM_THREADS=6 LP_NUM_THREADS=6 OMP_NUM_THREADS=6
if [[ ${3:-} != photos ]]; then
   target/release/das_import $d/$n.pack most=1000000 pixels=100000 "$n=$t/$n.glb" >$d/import.log
   tail -11 $d/import.log
   if ! $t/review edges $d/$n.pack >$d/edges.log; then
       grep -E '>2 [1-9]' $d/edges.log | head -6
       exit 1
   fi
   cp $d/$n.pack $t/$n.pack
fi
python3 $h/opera/boxes.py $n $2
