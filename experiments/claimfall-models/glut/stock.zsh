#!/bin/zsh
# Build a local variant of the current importer with a persistent skin cache.
set -eu
D=target/glut/nipper-2
mkdir -p $D/cache
root=target/release/build
args=()
for dir in $root/*/*/out(N/); do args+=(-L "dependency=$dir"); done
for crate in das_asset das_math das_sound das_model flate2 lewton claxon png serde_json zune-jpeg; do
    files=($root/$crate/*/out/lib${crate//-/_}-*.rlib(Nom))
    (( $#files )) || { echo "Missing $crate. Build cargo das import first." >&2; exit 1; }
    args+=(--extern "${crate//-/_}=$files[1]")
done
sed -E -e "s|^mod ([a-z]+);|#[path=\"$PWD/tools/import/src/\\1.rs\"] mod \\1;|" \
    -e 's/skins.push.*skin[(].*worn.pictures.*;/skins.push(cached(\&worn.pictures()));/' tools/import/src/lib.rs > $D/import.rs
cat "$0:h/stock.rs" >> $D/import.rs
rustc -O --edition 2024 "${args[@]}" $D/import.rs -o $D/import
