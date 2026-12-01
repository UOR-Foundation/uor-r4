#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
[[ $# == 3 ]] || { echo 'usage: restore-build.sh GIT_BASE_BLOB DEPENDENCY_STAGE NEW_BUILD_DIR' >&2; exit 2; }
bundle=$(dirname "$(realpath "$0")")
base=$(realpath "$1")
deps=$(realpath "$2")
out=$3
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
matches(){ [[ $(sha "$1") == "$2" ]] || { printf 'SHA-256 mismatch: %s\n' "$1" >&2; return 1; }; }
(cd "$bundle" && sha256sum --strict --quiet -c members.sha256)
matches "$base" 889b046d44cdedecf7683819a0229aafd5919cdc0bcf40606456c1e35bf32c6e
matches "$deps/source-closure.sha256" 87e1e8c992db1d85529a9cfe9223d5b38dd80ae25622de9c57be889e09de7d51
(cd "$deps" && sha256sum --strict --quiet -c source-closure.sha256)
mkdir "$out"
cd "$out"
mkdir -p .cargo src
cp "$bundle"/{Cargo.toml,Cargo.lock,fixture.json,dispatch.sh,host-controls.sh} .
cp "$bundle/.cargo/config.toml" .cargo/
cp "$bundle/src/"*.rs src/
cp -a "$deps"/{crates,third_party,vendor} .
native=crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs
cp "$base" "$native"
patch --batch --fuzz=0 --no-backup-if-mismatch "$native" "$bundle/patches/historical-4409-observer.diff"
matches "$native" ced61cb865babc75742d1833f3399e3135021f298825eaa78570d9fbca8a895c
patch --batch --fuzz=0 --no-backup-if-mismatch "$native" "$bundle/patches/rust-observer.diff"
sha256sum --strict --quiet -c "$bundle/pins/source-closure.sha256"
cp "$bundle/cuda/"{parent.cu,generate.rs,stock.cu} .
rustc --edition 2021 --test generate.rs -o generate-tests
./generate-tests
rustc --edition 2021 -O generate.rs -o generate-sequential
./generate-sequential parent.cu sequential.cu
matches sequential.cu 64c3d169b7b168f4b924e88f75b3522745e7704a25d7cde6b10d88b7d040df53
matches stock.cu d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181
nvcc=${NVCC:-/usr/local/cuda/bin/nvcc}
"$nvcc" -std=c++17 -O3 -arch=sm_89 --cubin -Xptxas=-v sequential.cu -o sequential.sm89.cubin >nvcc-sequential.log 2>&1
matches sequential.sm89.cubin 5563858dbc7502572fc2bfa9ae8961fdb8a78bba8ca10d5f816ff5363dac0e74
bash "$bundle/cuda/scan.sh" sequential.sm89.cubin observer sequential-audit
CARGO_TARGET_DIR=target-host cargo test --offline --locked
CARGO_TARGET_DIR=target-host cargo build --offline --locked --release
CARGO_TARGET_DIR=target-device cargo build --offline --locked --release --features cuda
target-host/release/kv-sequential-driver dry-run "$PWD/fixture.json"
sha256sum sequential.sm89.cubin target-{host,device}/release/kv-sequential-driver
