#!/usr/bin/env bash
set -euo pipefail

# Phase P4 PR 2 Wick RTX 4090 qualification driver (antigravity-17, #4063).
# Runs Gates 1-4 on Wick RTX 4090 ($0.00 pod spend) and seals receipts.sha256.

REPO_ROOT="${REPO_ROOT:-/tmp/p4-qual-run/repo}"
OUT_DIR="${OUT_DIR:-/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p4-qual}"
LOCK_FILE="/tmp/uor-antigravity-p4-qual.lock"

TRUNK_PATH="/home/callard/uor-codex/20261118-diagnostics/inputs/seed1.d11"
TOKENIZER_PATH="/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json"
MANIFEST_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261125-antigravity-uorknc03/gate5-eval/fit/identity/a1s.manifest.json"
A1S_WEIGHTS_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261125-antigravity-uorknc03/gate5-eval/fit/identity/a1s.weights"
COUNTS_V3_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261125-antigravity-uorknc03/gate3-fullc/full-c.v3"
S3_T02_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261125-antigravity-p2-fallback-devtune/tables/golden_shell.uors3t02"
S3_ERR_P_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p5b-devtest/artifacts/p5b_s3_err_p.i8"
S3_ERR_B_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p5b-devtest/artifacts/p5b_s3_err_b.i8"
S2_S01_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p4-eval-r3/evidence/artifacts/s2_skip.uors2s01"
S2_ERRS_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p5b-devtest/artifacts/p5b_s2_skip_errs.i8"
S4_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p5a-s4-r3/artifacts/c_ppmi_s4.uors4p01"
S6_PATH="/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p5b-devtest/artifacts/p4_full_errwrite.uors6b01"
HELDOUT_PATH="/mnt/plexpool/uor-r4-corpus/inputs/chat-v0-p2/heldout.u16"

cleanup() {
    rm -f "$LOCK_FILE"
}
trap cleanup EXIT

if [[ -f "$LOCK_FILE" ]]; then
    echo "ERROR: lock $LOCK_FILE already exists" >&2
    exit 1
fi
printf "antigravity-17 pid=%s ts=%s\n" "$$" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$LOCK_FILE"

mkdir -p "$OUT_DIR/evidence" "$OUT_DIR/artifacts" "$OUT_DIR/audit"
CRATE_DIR="$REPO_ROOT/docs/loop/tasks/written-state-count-model/antigravity-17/p4-qual"
TARGET_DIR="/tmp/p4-qual-run/target"
export CARGO_TARGET_DIR="$TARGET_DIR"
export UOR_NVCC_ARCH="compute_89"

echo "=== Gate 1: Build AOT sm_89 CUDA binary & audit PTX/SASS for zero float/MMA ==="
(cd "$CRATE_DIR" && cargo build --release --offline --features cuda)
BIN="$TARGET_DIR/release/p4-qual"
CUBIN="$(find "$TARGET_DIR/release/build" -name 'p4_kernels.sm_89.cubin' | head -n 1)"
if [[ -z "$CUBIN" || ! -f "$CUBIN" ]]; then
    echo "ERROR: missing compiled sm_89 cubin" >&2
    exit 1
fi
CUBIN_SHA="$(sha256sum "$CUBIN" | awk '{print $1}')"
echo "cubin=$CUBIN sha256=$CUBIN_SHA"

nvcc -ptx -arch=sm_89 -O3 -I "$REPO_ROOT/crates/uor-r4-discrete/src" \
    -x cu "$CRATE_DIR/src/p4_kernels.cu" -o "$OUT_DIR/audit/p4_kernels.ptx"
cuobjdump --dump-sass "$CUBIN" > "$OUT_DIR/audit/p4_kernels.sass"

python3 - "$OUT_DIR/audit/p4_kernels.ptx" "$OUT_DIR/audit/p4_kernels.sass" "$CUBIN_SHA" "$OUT_DIR/evidence/gate1_audit.json" <<'PY'
import json, re, sys
ptx_path, sass_path, cubin_sha, out_path = sys.argv[1:5]
ptx = open(ptx_path).read()
sass = open(sass_path).read()

ptx_float_re = re.compile(r'\.(?:f16|f16x2|bf16|bf16x2|f32|f64)\b')
ptx_mma_re = re.compile(r'\b(?:mma|wmma|wgmma)\.')
sass_float_re = re.compile(r'\b(?:FADD|FMUL|FFMA|FSETP|FSEL|FCHK|FMNMX|F2I|I2F|F2F|DADD|DMUL|DFMA|DSETP|DMNMX|HADD2|HMUL2|HFMA2|MUFU)\b')
sass_mma_re = re.compile(r'\b(?:HMMA|IMMA|BMMA|DMMA|QMMA|GMMA|WMMA)\b')

ptx_f = [l.strip() for l in ptx.splitlines() if not l.strip().startswith('//') and ptx_float_re.search(l)]
ptx_m = [l.strip() for l in ptx.splitlines() if not l.strip().startswith('//') and ptx_mma_re.search(l)]
sass_f = [l.strip() for l in sass.splitlines() if sass_float_re.search(l)]
sass_m = [l.strip() for l in sass.splitlines() if sass_mma_re.search(l)]

res = {
    "cubin_sha256": cubin_sha,
    "ptx_float_hits": len(ptx_f),
    "ptx_mma_hits": len(ptx_m),
    "sass_float_hits": len(sass_f),
    "sass_mma_hits": len(sass_m),
    "pass": (len(ptx_f) == 0 and len(ptx_m) == 0 and len(sass_f) == 0 and len(sass_m) == 0),
}
with open(out_path, "w") as f:
    json.dump(res, f, indent=2)
print(json.dumps(res, indent=2))
if not res["pass"]:
    print("PTX floats:", ptx_f[:10])
    print("SASS floats:", sass_f[:10])
    sys.exit(1)
PY

echo "=== Gate 2: Synthetic finite GPU-vs-CPU parity ==="
"$BIN" finite --out "$OUT_DIR/evidence/finite.json"

echo "=== Gate 3a: Pack frozen Stage B5b/B5a/B4/B1a artifacts into p4.d11 (<= 4 GB) ==="
"$BIN" pack \
    --trunk "$TRUNK_PATH" \
    --tokenizer "$TOKENIZER_PATH" \
    --manifest "$MANIFEST_PATH" \
    --a1s-weights "$A1S_WEIGHTS_PATH" \
    --counts-v3 "$COUNTS_V3_PATH" \
    --s3-t02 "$S3_T02_PATH" \
    --s3-err-p "$S3_ERR_P_PATH" \
    --s3-err-b "$S3_ERR_B_PATH" \
    --s2-s01 "$S2_S01_PATH" \
    --s2-errs "$S2_ERRS_PATH" \
    --s4 "$S4_PATH" \
    --s6 "$S6_PATH" \
    --out "$OUT_DIR/artifacts/p4.d11" \
    --report "$OUT_DIR/evidence/pack_manifest.json"

echo "=== Gate 3b: Generate & verify 96-prompt CUDA-vs-CPU parity fixture ==="
"$BIN" parity-fixture \
    --p4 "$OUT_DIR/artifacts/p4.d11" \
    --heldout "$HELDOUT_PATH" \
    --out "$OUT_DIR/artifacts/cuda_parity_96.json" \
    --summary "$OUT_DIR/evidence/parity_fixture_summary.json"

echo "=== Gate 4: Bar A (chat-v0-p2 heldout.u16) GPU PRLL scoring ==="
"$BIN" bar-a \
    --p4 "$OUT_DIR/artifacts/p4.d11" \
    --heldout "$HELDOUT_PATH" \
    --tokenizer "$TOKENIZER_PATH" \
    --out "$OUT_DIR/evidence/bar_a_report.json"

echo "=== Seal receipts.sha256 ==="
(cd "$OUT_DIR" && find artifacts evidence audit -type f | sort | xargs sha256sum > receipts.sha256)
(cd "$OUT_DIR" && sha256sum -c receipts.sha256)
echo "ALL WICK GATES 1-4 COMPLETE"
