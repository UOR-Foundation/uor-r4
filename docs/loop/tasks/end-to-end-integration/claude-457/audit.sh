#!/usr/bin/env bash
set -euo pipefail

# claude-457: the in-context read in `UORBFY04`. Host tests, the AOT sm_<CC> build, Gate 1 (the
# embedded cubin: 0 float, 0 MUFU, 0 integer divide, 0 MMA, static smem <= 48 KB per kernel) and
# Gate 2 (0-diff GPU-vs-CPU finite parity, including two live-read configs that also compare
# every step's read choices). The patterns are claude-448's Gate 1, written in bash and jq.

OUT_DIR="${1:?usage: audit.sh <OUT_DIR>}"
if [[ -e "$OUT_DIR" ]]; then
  echo "ERROR: OUT_DIR already exists (L-002 refuse overwrite): $OUT_DIR" >&2
  exit 1
fi
export PATH="/usr/local/cuda/bin:$HOME/.cargo/bin:$PATH"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CRATE_DIR="$SCRIPT_DIR/butterfly-v4"
TARGET_DIR="${UOR_457_TARGET_DIR:?set UOR_457_TARGET_DIR to the build folder of this unit}"
export CARGO_TARGET_DIR="$TARGET_DIR"
export CUDA_DISABLE_PTX_JIT=1
mkdir -p "$OUT_DIR/audit" "$OUT_DIR/evidence"

CAP_RAW="$(nvidia-smi --query-gpu=compute_cap --format=csv,noheader | head -n1 | tr -d '[:space:].')"
test -n "$CAP_RAW"
export UOR_NVCC_ARCH="compute_${CAP_RAW}"
SM_ARCH="sm_${CAP_RAW}"
echo "=== arch $SM_ARCH ==="

rm -rf "$TARGET_DIR/release/build"/butterfly-v4-*
(cd "$CRATE_DIR" && cargo test --bins && cargo build --release --features cuda)
BIN="$TARGET_DIR/release/butterfly-v4"
mapfile -t CUBINS < <(find "$TARGET_DIR/release/build" -name "butterfly_kernels_v4.${SM_ARCH}.cubin" | sort)
test "${#CUBINS[@]}" -eq 1
CUBIN="${CUBINS[0]}"
CU="$CRATE_DIR/src/butterfly_kernels_v4.cu"
PTX="$OUT_DIR/audit/butterfly_kernels_v4.ptx"
SASS="$OUT_DIR/audit/butterfly_kernels_v4.sass"
RES="$OUT_DIR/audit/butterfly_kernels_v4.res"
cp "$CUBIN" "$OUT_DIR/audit/butterfly_kernels_v4.cubin"
nvcc -ptx -arch="$SM_ARCH" -O3 -x cu "$CU" -o "$PTX"
cuobjdump --dump-sass "$CUBIN" > "$SASS"
cuobjdump --dump-resource-usage "$CUBIN" > "$RES"

# PTX code lines: comments and directives dropped.
PTX_CODE="$OUT_DIR/audit/ptx-code.txt"
sed -e 's://.*$::' "$PTX" | grep -vE '^\s*(\.file|\.loc|\.section|\.version|\.target|\.address_size)' \
  | grep -vE '^\s*$' > "$PTX_CODE"
count() { grep -cE "$1" "$2" || true; }
ptx_float=$(count '\.(f16|f16x2|bf16|bf16x2|f32|f64|tf32|e4m3|e5m2|e4m3x2|e5m2x2|approx|ftz)\b' "$PTX_CODE")
ptx_div=$(count '\b(div|rem)\.(u|s|b)(16|32|64)\b' "$PTX_CODE")
ptx_mma=$(count '\b(mma|wmma|wgmma|tcgen05\.mma)\b' "$PTX_CODE")
sass_float=$(count '\b(FADD|FMUL|FFMA|FMA|FSET|FSETP|FSEL|FCHK|FMNMX|FRND|FCMP|FSWZADD|F2I|I2F|F2F|F2FP|UF2FP|DADD|DMUL|DFMA|DSET|DSETP|DMNMX|DCHK|DMOV|HADD|HMUL|HFMA|HSET|HSETP|HMNMX|HADD2|HMUL2|HFMA2|HSET2|HSETP2|HMNMX2|MUFU|RRO)[A-Z0-9_]*\b' "$SASS")
sass_mma=$(count '\b(HMMA|IMMA|BMMA|DMMA|QMMA|GMMA|WMMA|UTCMMA)[A-Z0-9_]*\b' "$SASS")
kernels=(bfy_v4_batch_fwd_bwd_kernel bfy_v4_adamw_update_kernel bfy_v4_eval_records_kernel)
smem_json="{}"
for k in "${kernels[@]}"; do
  grep -qE "\.entry\s+$k\b" "$PTX"
  grep -qE "Function\s*:\s*$k\b" "$SASS"
  s=$(awk -v k="$k" '/Function/ { cur = ($0 ~ ("Function " k ":")) } cur && match($0, /SHARED:[0-9]+/) { print substr($0, RSTART + 7, RLENGTH - 7); exit }' "$RES")
  test -n "$s"
  smem_json=$(jq -c --arg k "$k" --argjson s "$s" '. + {($k): $s}' <<< "$smem_json")
done
smem_ok=$(jq '[.[]] | all(. <= 49152)' <<< "$smem_json")
pass=false
if [[ "$ptx_float$ptx_div$ptx_mma$sass_float$sass_mma" == "00000" && "$smem_ok" == "true" ]]; then
  pass=true
fi
jq -n --arg arch "$SM_ARCH" --arg sha "$(sha256sum "$CUBIN" | cut -d' ' -f1)" \
  --argjson pf "$ptx_float" --argjson pd "$ptx_div" --argjson pm "$ptx_mma" \
  --argjson sf "$sass_float" --argjson sm "$sass_mma" --argjson smem "$smem_json" --argjson pass "$pass" \
  '{arch: $arch, cubin_sha256: $sha, ptx_float: $pf, ptx_div: $pd, ptx_mma: $pm,
    sass_float_or_mufu: $sf, sass_mma: $sm, static_smem_bytes: $smem, pass: $pass}' \
  | tee "$OUT_DIR/evidence/gate1_audit.json"
test "$pass" = true

echo "=== Gate 2: finite GPU-vs-CPU parity ==="
"$BIN" finite --out "$OUT_DIR/evidence/finite.json"
jq -e '.pass == true and ([.cases[] | select(.kv == true)] | length) == 12
       and ([.cases[] | select(.kv == true) | .reads_nonempty] | min) > 0' "$OUT_DIR/evidence/finite.json"
echo "AUDIT_PASS $OUT_DIR"
