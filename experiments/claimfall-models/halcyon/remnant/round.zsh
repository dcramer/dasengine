#!/bin/zsh
set -eu
h=experiments/claimfall-models/halcyon
t=target/halcyon
d=$t/duelist-3/r$1
mkdir -p $d
target/release/das_import $d/duelist-3.pack most=1000000 pixels=100000 duelist-3=$t/duelist-3.glb >$d/import.log
tail -11 $d/import.log
cp $d/duelist-3.pack $t/duelist-3.pack
failed=0
$t/review edges $d/duelist-3.pack >$d/edges.log || { grep -E ">2 [1-9]" $d/edges.log | head -3; failed=1; }
python3 -B $h/remnant/cameras.py $1
exit $failed
