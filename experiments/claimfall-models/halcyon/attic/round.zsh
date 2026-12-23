#!/bin/zsh
set -eu
h=experiments/claimfall-models/halcyon
t=target/halcyon
d=$t/tubes/r$1
mkdir -p $d
target/release/das_import $d/tubes.pack most=1000000 pixels=100000 tubes=$t/tubes.glb >$d/import.log
tail -11 $d/import.log
cp $d/tubes.pack $t/tubes.pack
$t/review edges $d/tubes.pack >$d/edges.log || { grep -E '>2 [1-9]' $d/edges.log |head -3; }
python3 -B $h/attic/cameras.py $1
