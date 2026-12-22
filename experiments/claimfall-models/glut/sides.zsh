#!/bin/zsh
# Link against the same libraries as cargo das shot, already built by mbx.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
export LP_NUM_THREADS=8
root=${DAS_ENGINE_ROOT:-.}/target/release/build
paths=()
for dir in $root/*/*/out(N/); do paths+=(-L "dependency=$dir"); done
for crate in das_asset das_math das_motion das_render wgpu flate2; do
    files=($root/$crate/*/out/lib${crate}-*.rlib(Nom))
    (( $#files )) || { echo "Missing $crate. Run cargo das shot with mbx first." >&2; exit 1; }
    paths+=(--extern "$crate=$files[1]")
done
if [[ ${1:-} == distant || ${1:-} == skins ]]; then
    mkdir -p target/glut/portion
    tool=$1
    shift
    rustc -O --edition 2024 "${paths[@]}" "$0:h/$tool.rs" -o target/glut/portion/$tool
    exec target/glut/portion/$tool "$@"
fi
if [[ ${1:-} == portion ]]; then
    rustc --edition 2024 "${paths[@]}" "$0:h/portion.rs" -o target/glut/portion/view
    exit
fi
if [[ ${1:-} == stretch ]]; then
    shift
    rustc -O --edition 2024 "${paths[@]}" "$0:h/stretch.rs" -o target/glut/stretch
    exec target/glut/stretch "$@"
fi
if [[ ${1:-} == hall ]]; then
    rustc --edition 2024 "${paths[@]}" "$0:h/hall.rs" -o target/glut/hall
    dest=target/glut/nest/${2:-review}
    mkdir -p "$dest"
    sg render -c "taskset -c 16-23 target/glut/hall '$dest'"
    exit
fi
rustc --edition 2024 "${paths[@]}" "$0:h/sides.rs" -o target/glut/sides
dest=target/glut/${GLUT_MODEL:-nipper}/${1:-review}
mkdir -p "$dest"
sg render -c "taskset -c 16-23 target/glut/sides '$dest'"
if [[ -n ${CONTACT_ONLY:-} ]]; then exit 0; fi
crop=384x108
if [[ ${GLUT_MODEL:-} == old-hunger ]]; then crop=1620x422; fi
if [[ ${GLUT_MODEL:-} == skimmer ]]; then crop=1060x256; fi
convert "$dest/sides.png" -gravity center -crop "${crop}+0+0" +repage "$dest/sides.png"
