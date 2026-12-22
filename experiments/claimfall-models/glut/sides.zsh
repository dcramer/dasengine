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
for crate in das_math das_render wgpu flate2; do
    files=($root/$crate/*/out/lib${crate}-*.rlib(Nom))
    (( $#files )) || { echo "Missing $crate. Run cargo das shot with mbx first." >&2; exit 1; }
    paths+=(--extern "$crate=$files[1]")
done
rustc --edition 2024 "${paths[@]}" "$0:h/sides.rs" -o target/glut/sides
dest=target/glut/${GLUT_MODEL:-nipper}/${1:-review}
mkdir -p "$dest"
target/glut/sides "$dest"
convert "$dest/sides.png" -gravity center -crop 384x108+0+0 +repage "$dest/sides.png"
