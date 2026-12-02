#!/bin/sh
# Rebuild the stock and hooked paths independently, then compare 18 exact native steps.
set -eu
if test "$#" -ne 2; then
    printf 'usage: sh %s MODEL NEW_SCRATCH_DIRECTORY\n' "$0" >&2
    exit 2
fi
unit=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
repo=$(git -C "$unit" rev-parse --show-toplevel)
model=$1
tree=0a5f10fda40e84163b06dcb188bd6db7fc9afb3d
model_sha=672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e
actual_sha=$(shasum -a 256 < "$model")
test "${actual_sha%% *}" = "$model_sha" || { echo 'Original checkpoint digest mismatch' >&2; exit 1; }
mkdir "$2"
scratch=$(CDPATH='' cd -- "$2" && pwd)
git -C "$repo" archive -o "$scratch/source.tar" "$tree"
for arm in stock hook; do
    dir="$scratch/$arm"
    mkdir -p "$dir/driver/src" "$dir/native-vector"
    tar -xf "$scratch/source.tar" -C "$dir/native-vector"
    cp "$unit/parity-driver.rs" "$dir/driver/src/main.rs"
    cat > "$dir/driver/Cargo.toml" <<'MANIFEST'
[package]
name = "latch-parity"
version = "0.1.0"
edition = "2021"
publish = false
[workspace]
[features]
hook = []
[dependencies]
sha2 = "=0.10.9"
uor-r4-native-vector = { path = "../native-vector" }
MANIFEST
    if test "$arm" = hook; then
        (cd "$dir/native-vector" && patch -s -F0 -p1 < "$unit/native-overlay.patch")
        cp "$unit/latch/src/readout.rs" "$dir/driver/src/readout.rs"
        set -- --features hook
    else
        set --
    fi
    CARGO_TARGET_DIR="$dir/target" cargo generate-lockfile --offline --manifest-path "$dir/driver/Cargo.toml"
    CARGO_TARGET_DIR="$dir/target" cargo build --release --locked --offline --manifest-path "$dir/driver/Cargo.toml" "$@"
    "$dir/target/release/latch-parity" "$model" > "$scratch/$arm.trace"
done
"$scratch/hook/target/release/latch-parity" "$model" force-score > "$scratch/forced.trace"
cmp "$scratch/stock.trace" "$scratch/hook.trace"
(cd "$scratch" && shasum -a 256 -c "$unit/evidence/parity.sha256")
