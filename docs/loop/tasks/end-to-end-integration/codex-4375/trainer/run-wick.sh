#!/usr/bin/env bash
# Fixed synthetic finite fixture. Run from an existing Wick checkout of this source.
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
cases=$(realpath -- "${1:?verified #4374 cases directory}")
out=$(realpath -m -- "${2:?new local receipt directory}")
[[ "$(hostname -s)" == wick ]]
mkdir -- "$out"
cd -- "$out"
cubin_pin=d7594dab97fd490bee2cad35d595a12054f64b2cdebe1eb628ac96ac8f56328a
case_pin=bfbab45ae0ff7a5a758115318434dfa20da46e39d038d71aec8b3232e0d34cf1
case_manifest=b1ab9897266b001b1c0b4cb558069f10031ca681da000c90171e77ff345bf041
printf '%s  %s\n' "$case_manifest" "$cases/members.sha256" | sha256sum --strict -c - > inputs.log
(cd -- "$cases" && sha256sum --strict -c members.sha256) > case-members.log
source="$here/../../antigravity-5/butterfly-v3/src/butterfly_kernels_v3.cu"
printf '%s  %s\n' d703e9b224bdf005e447ca318a330eaccff299b768511a331593443fab69f939 "$source" |
    sha256sum --strict -c - >> inputs.log
cp -- "$source" input.cu
nvcc=${NVCC:-/usr/local/cuda-13.1/bin/nvcc}
"$nvcc" --version > nvcc-version.txt
"$nvcc" -cubin -arch=sm_89 -O3 input.cu -o base.sm89.cubin > nvcc.log 2>&1
printf '%s  base.sm89.cubin\n' "$cubin_pin" | sha256sum --strict -c - >> inputs.log
export UOR_RELEASE_CUBIN="$out/base.sm89.cubin"
export CARGO_TARGET_DIR="$out/target"
"${CARGO:-$HOME/.cargo/bin/cargo}" build --offline --locked --release --features cuda     --manifest-path "$here/Cargo.toml" > build.log 2>&1
sha256sum target/release/release-mask-finite > executable.sha256
exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || { echo 'Wick GPU lease occupied' >&2; exit 75; }
nvidia-smi --query-gpu=name,uuid,compute_cap,memory.free --format=csv,noheader > device.csv
grep -q 'RTX 4090.*8.9' device.csv
test "$(wc -l < device.csv)" -eq 1
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
target/release/release-mask-finite "$cases/cases.jsonl" "$case_pin" > finite.json 2> finite.stderr
jq -e '.finite=="PASS" and .release_labels==2 and .ordinary_native_release_ids_and_masses_match==2' finite.json >/dev/null
cat finite.json
