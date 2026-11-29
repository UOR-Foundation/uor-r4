#!/usr/bin/env bash
set -euo pipefail
umask 077
export LC_ALL=C
[[ $# == 1 ]] || { echo 'usage: restore-build.sh NEW_WICK_ZFS_DIRECTORY' >&2; exit 2; }
bundle=$(dirname "$(realpath "$0")")
base=/mnt/plexpool/uor-r4-corpus/runs
a="$base/private-kv-omission-aot.VGc3lgec"
f="$base/private-real-kv-fitter-v2.1.FSQonpvR"
o="$base/private-kv-ordinary-replay.JKoF8ryQ"
l="$base/private-kv-linear-five-arm-v2.oXAmoa8Z"
client="$base/codex-4406-native-answer-fit.6sW4mgan/audit-source"
chat="$base/codex-4404-carry-question.lZ8zI7Zr/client-source"
nvcc=${NVCC:-/usr/local/cuda/bin/nvcc}
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
same(){ [[ $(sha "$1") == "$2" ]] || { printf 'digest mismatch %s\n' "$1" >&2; return 1; }; }
[[ $(dirname "$1") == "$base" ]]
(cd "$bundle" && sha256sum --strict --quiet -c bundle-members.sha256)
same "$a/members.sha256" bea418c2fd34c58969aec97202a743c082354ca7188885bcbcae5f8e680590a0
same "$f/source-closure.sha256" 0edfe44524ac30c708928d8e6cd2184071bab3f08f6908b260b154b0dde07587
same "$o/vendor.sha256" f06588c3508e251f24df1b9c9457ef9bf555f70126aaabc5c67a1f75f234a9ff
same "$l/source-closure.sha256" 87e1e8c992db1d85529a9cfe9223d5b38dd80ae25622de9c57be889e09de7d51
(cd "$a" && sha256sum --strict --quiet -c driver-upstream.sha256)
(cd "$f" && sha256sum --strict --quiet -c source-closure.sha256)
(cd "$o" && sha256sum --strict --quiet -c vendor.sha256)
(cd "$l" && sha256sum --strict --quiet -c source-closure.sha256)
(cd "$chat" && sha256sum --strict --quiet -c "$bundle/ordinary/uor-chat-source.sha256")
mkdir "$1"
dest=$(realpath "$1")
[[ $(stat -f -c %T "$dest") == zfs ]]
cp -a "$bundle"/{omission,fitter,ordinary,linear} "$dest/"

cd "$dest/omission"
cp "$bundle/shared/aot/"{stock.cu,stock-backend.rs,observer-v2.cu,omit-kv.patch} .
cp "$a"/{observer-driver-reference.rs,fitter-driver-reference.rs,stock.sm89.cubin,observer-v2.sm89.cubin} .
cp -a "$a"/{crates,third_party} .
cp -a "$f/vendor" .
mkdir .cargo
cp "$bundle/fitter/.cargo/config.toml" .cargo/
patch --batch --fuzz=0 -o omit-kv.cu stock.cu <omit-kv.patch
same omit-kv.cu 1d9224a10e27afed94e3700204560063c879129a98514d68de05bf1b61567782
"$nvcc" -cubin -arch=sm_89 -O3 -x cu -Xptxas=-v omit-kv.cu -o omit-kv.sm89.cubin >build-aot.log 2>&1
same omit-kv.sm89.cubin c650119d7b634992d6431d5f07d966c9d55ba49c2ea1684552a5a28eb1174e04
bash audit-kv.sh omit-kv.sm89.cubin restored-audit
bash audit-post.sh stock.sm89.cubin omit-kv.sm89.cubin restored-audit
bash driver/build-wick.sh
driver/target/release/v4-kv-omission-qualifier host-controls

cd "$dest/fitter"
cp -a "$f"/{crates,third_party,vendor} .
mkdir aot
cp "$dest/omission/"{stock.cu,stock-backend.rs,observer-v2.cu,omit-kv.cu,stock.sm89.cubin,observer-v2.sm89.cubin,omit-kv.sm89.cubin} aot/
cp aot-compile.log aot/nvcc.log
sha256sum --strict --quiet -c source-closure.sha256
bash build-offline.sh
bash launcher-host-tests.sh

cd "$dest/ordinary"
cp -a "$o/vendor" .
sha256sum --strict --quiet -c vendor.sha256
cargo test --offline --locked --release
cargo build --offline --locked --release

# The existing authenticated reader restores its exact standalone workspace layout.
standalone="$dest/ordinary-native"
code=docs/loop/tasks/end-to-end-integration/codex-4404/client
stock_mod=docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src
mkdir -p "$standalone/$code" "$standalone/$stock_mod" "$standalone/.cargo"
cp -a "$client"/{crates,third_party} "$standalone/"
cp -a "$f/vendor" "$standalone/"
cp "$bundle/fitter/.cargo/config.toml" "$standalone/.cargo/"
cp -a "$bundle/ordinary/authenticated-client/." "$standalone/$code/"
cp "$bundle/shared/aot/stock-backend.rs" "$standalone/$stock_mod/cuda_backend.rs"
(cd "$standalone" && cargo build --offline --locked --release --bin v4-carry-client --manifest-path "$code/Cargo.toml")

cd "$dest/linear"
cp -a "$l"/{crates,third_party,vendor} .
sha256sum --strict --quiet -c source-closure.sha256
cp "$bundle/shared/observer/"{parent.cu,generate.rs} .
rustc --edition 2021 -O generate.rs -o generate-sequential
./generate-sequential parent.cu sequential.cu
same sequential.cu 64c3d169b7b168f4b924e88f75b3522745e7704a25d7cde6b10d88b7d040df53
"$nvcc" -std=c++17 -O3 -arch=sm_89 --cubin -Xptxas=-v sequential.cu -o sequential.sm89.cubin >build-aot.log 2>&1
same sequential.sm89.cubin 5563858dbc7502572fc2bfa9ae8961fdb8a78bba8ca10d5f816ff5363dac0e74
bash "$bundle/shared/observer/scan.sh" sequential.sm89.cubin observer restored-audit
CARGO_TARGET_DIR=target-host cargo test --offline --locked
CARGO_TARGET_DIR=target-host cargo build --offline --locked --release
CARGO_TARGET_DIR=target-device cargo build --offline --locked --release --features cuda
bash host-controls.sh
bash verify-existing-finite.sh

bash fit-gate-host-tests.sh
