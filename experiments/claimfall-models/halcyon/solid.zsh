#!/bin/zsh
set -eu
h=experiments/claimfall-models/halcyon
t=$PWD/target/halcyon
name=threshold-solid
taskset -c 24-29 blender -t 6 -b --factory-startup --python-exit-code 1 -P $h/solid.py
cd "${DAS_ENGINE_ROOT:-.}"
taskset -c 24-29 cargo das import $t/$name.pack most=10000 pixels=10000 "$name=$t/$name.glb"
