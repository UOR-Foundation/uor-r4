#!/usr/bin/env bash
set -euo pipefail
umask 077
source_dir=$(cd "$(dirname "$0")" && pwd)
source "$source_dir/common.sh"
[[ $# == 2 ]] || { echo 'usage: stage.sh NEW_WICK_STAGE TRACKED_4337_FIT_SOURCE' >&2; exit 2; }
stage=$(realpath -m "$1")
[[ $(dirname "$stage") == "$runs" && $(basename "$stage") == private-question-span-device.* ]]
host_source=$(realpath "$2")
check_sha "$cuda_sha" "$measured/interval-cuda"
check_sha "$image_sha" "$measured/DEVICE-IMAGE.sha256"
(cd "$measured" && sha256sum --strict --status -c DEVICE-IMAGE.sha256)
mkdir "$stage"
cd "$stage"
mkdir host-source
cp -a "$host_source"/{Cargo.toml,Cargo.lock,src} host-source/
target=$(mktemp -d /tmp/question-span-fit-target.XXXXXXXX)
(
    export PATH="$HOME/.cargo/bin:$PATH"
    cargo --version
    cargo test --offline --locked --release --manifest-path host-source/Cargo.toml --target-dir "$target"
    cargo build --offline --locked --release --manifest-path host-source/Cargo.toml --target-dir "$target"
) > host-build.log 2>&1
install -m 700 "$target/release/interval-fit" interval-fit
install -m 700 "$measured/interval-cuda" interval-cuda
cp "$source_dir"/{common,stage,prepare,go,release,parity,package}.sh .
cp "$measured"/{DEVICE-IMAGE.sha256,cubin-entries.txt,sass-opcodes.txt,dynamic.txt,nvcc-version.txt} .
seal
sha members.sha256
