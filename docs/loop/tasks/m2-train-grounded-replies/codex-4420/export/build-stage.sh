#!/usr/bin/env bash
# Stage a release candidate on Wick. This script does not open CUDA or dispatch.
set -euo pipefail
umask 077
[[ $# == 1 ]] || { echo 'usage: build-stage.sh STAGE_WITH_NEW_SOURCE' >&2; exit 2; }
root=/mnt/plexpool/uor-r4-corpus/runs
parent="$root/private-4419-cross-device.4wT218nx"
stage=$(realpath "$1")
[[ $(dirname "$stage") == "$root" && $(basename "$stage") == private-4420-full-prior.* ]]
(
    cd "$parent"
    printf '%s  members.sha256\n' '368bca075bb55e28f582ed3b08af87060b1b40ba6a9128806892e531ef408472' | sha256sum --check --strict --status
    sha256sum --check --strict --status members.sha256
)
cd "$stage"
test ! -e members.sha256
cp -a "$parent"/{crates,docs,objects,third_party} .
runner=docs/loop/tasks/written-state-count-model/codex-4353/runner
cp main.rs prior_export.rs "$runner/src/"
target=$(mktemp -d /tmp/codex-4420-full-prior-build.XXXXXXXX)
(
    cd "$runner"
    CARGO_TARGET_DIR="$target" cargo test --offline --locked --release --features cuda
    CARGO_TARGET_DIR="$target" cargo build --offline --locked --release --features cuda
) > host-build-and-tests.log 2>&1
install -m 700 "$target/release/uor-lexical-fit" ./uor-full-prior-export
readelf -d ./uor-full-prior-export > elf-dynamic.txt
nm -u ./uor-full-prior-export > undefined-imports.txt
if rg -iq 'nvrtc|cublas|cudnn|torch|libcudart' elf-dynamic.txt undefined-imports.txt; then
    echo 'unexpected runtime import' >&2
    exit 1
fi
find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
sha256sum --check --status --strict members.sha256
sha256sum members.sha256
