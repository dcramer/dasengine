#!/bin/sh
# Standalone driver for the packed edge check and repeatable engine camera runs.
set -eu
D=target/outfit/review
A=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$D"
cat > "$D/Cargo.toml" <<EOF
[workspace]
[package]
name="yard"
edition="2024"
version="0.1.0"
[[bin]]
name="yard"
path="$A/review.rs"
[dependencies]
das_asset={path="$PWD/crates/asset"}
das_motion={path="$PWD/crates/motion"}
das_render={path="$PWD/crates/render"}
das_math={path="$PWD/crates/math"}
wgpu={version="31.0.1",default-features=false,features=["wgsl"]}
flate2="1.1.11"
EOF
cargo build --offline --release --manifest-path "$D/Cargo.toml" --target-dir "$D/out" -j 6
