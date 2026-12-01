#!/usr/bin/env bash
set -euo pipefail
umask 077

[[ $# == 2 ]] || { echo 'usage: build-fitter-v4.sh GIT_CHECKOUT NEW_BUILD_ROOT' >&2; exit 2; }
repo=$(realpath "$1")
mkdir "$2"
root=$(realpath "$2")
patch="$(dirname "$(realpath "$0")")/fitter-v4.patch"
parent=814b5012eee76def3496ff8a497fef5aa4d53c0e
baseline=2360c496d3aa7bd1850b585606d897701a9148f3
trainer=docs/loop/tasks/end-to-end-integration/codex-4406/trainer
expected_patch=de194afb21e6650be55ddecb6df02c8593ca741e8f0350615199ab5fa0e75733
expected_cubin=fa3afe5329aef1775171933676ecedcce1cf2fc28d579920b5793832863176eb
[[ $(sha256sum "$patch" | cut -d' ' -f1) == "$expected_patch" ]]
mkdir "$root/source"
git -C "$repo" archive "$parent" crates/uor-r4-native-vector third_party/cudarc-0.19.10 | tar -xf - -C "$root/source"
git -C "$repo" archive "$baseline" "$trainer" | tar -xf - -C "$root/source"
cd "$root/source"
git apply --check "$patch"
git apply "$patch"
export CARGO_TARGET_DIR="$root/target"
export NVCC=${NVCC:-/usr/local/cuda/bin/nvcc}
cargo=${CARGO:-cargo}
g++ -std=c++17 -Werror -Wall -Wextra -O2 "$trainer/kernel/integer_division_test.cpp" -o "$root/division-test"
"$root/division-test"
"$cargo" test --locked --release --features cuda --manifest-path "$trainer/Cargo.toml"
"$cargo" build --locked --release --features cuda --manifest-path "$trainer/Cargo.toml"
binary="$root/target/release/v4-native-answer-fit"
cubin=$(strings "$binary" | grep -oE '/[^[:space:]]+/answer-fit\.sm_89\.cubin' | sort -u)
[[ $cubin == "$root"/target/release/build/v4-native-answer-fit-*/out/answer-fit.sm_89.cubin ]]
[[ $(sha256sum "$cubin" | cut -d' ' -f1) == "$expected_cubin" ]]
bash "$trainer/kernel/scan_sm89.sh" "$cubin" "$root/scan"
"$binary" --version
sha256sum "$binary" "$cubin"
