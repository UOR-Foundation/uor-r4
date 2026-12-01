#!/usr/bin/env bash
set -euo pipefail

# `UORBFY04` carry retention bands (`claude-448`), two arms on a 2 x RTX 5090 pod.
# Runs host unit tests, the AOT sm_<CC> release build, Gate 1 (embedded cubin PTX/SASS and
# static smem <= 48 KB audit), Gate 2 (0-diff GPU-vs-CPU parity on 5 V4 configs, each with
# band codes 0 and 1), then both arms in parallel on 200M unique TRAIN + 50M 4x-EOS SFT:
#   Arm A (GPU 0): D=1024 L=6 H=8 sk=16 with bands (the saved control shape, one change).
#   Arm B (GPU 1): D=1024 L=8 H=8 sk=8 with bands (PKM budget moved into depth).
# The control is the saved `antigravity-7` Arm 2 file; it is not retrained.
# Sealed `dev-test.*` is NEVER opened and is not on the pod.

OUT_DIR="${1:?usage: dispatch.sh <OUT_DIR> <CORPUS_DIR> <HELDOUT_U16> <TOKENIZER_JSON> <M2_DIR>}"
CORPUS_DIR="${2:?missing CORPUS_DIR}"
HELDOUT_U16="${3:?missing HELDOUT_U16}"
TOKENIZER_JSON="${4:?missing TOKENIZER_JSON}"
M2_DIR="${5:?missing M2_DIR}"

# L-002: refuse writing into an existing/sealed report root
if [[ -e "$OUT_DIR" ]]; then
  echo "ERROR: OUT_DIR already exists (L-002 refuse overwrite): $OUT_DIR" >&2
  exit 1
fi

export PATH="/usr/local/cuda/bin:$PATH"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CRATE_DIR="$SCRIPT_DIR/butterfly-v4"
# This script's own build folder: the stale-build delete below must never touch a folder another
# session builds into, so an inherited CARGO_TARGET_DIR is not used.
TARGET_DIR="${UOR_448_TARGET_DIR:-/workspace/claude-448-target}"
export CARGO_TARGET_DIR="$TARGET_DIR"
mkdir -p "$OUT_DIR/audit" "$OUT_DIR/evidence" "$OUT_DIR/artifacts"

export CUDA_DISABLE_PTX_JIT=1

CAP_RAW="$(nvidia-smi --query-gpu=compute_cap --format=csv,noheader | head -n1 | tr -d '[:space:].')"
if [[ -z "$CAP_RAW" ]]; then
  echo "FATAL: could not detect GPU compute capability" >&2
  exit 1
fi
export UOR_NVCC_ARCH="compute_${CAP_RAW}"
SM_ARCH="sm_${CAP_RAW}"
echo "=== Detected GPU arch: $SM_ARCH ($UOR_NVCC_ARCH), CUDA_DISABLE_PTX_JIT=1 ==="

echo "=== Running host tests & building butterfly-v4 (--release --features cuda) ==="
rm -rf "$TARGET_DIR/release/build"/butterfly-v4-*
(cd "$CRATE_DIR" && cargo test --bins && cargo build --release --features cuda)
BIN="$TARGET_DIR/release/butterfly-v4"

mapfile -t INT_CUBINS < <(find "$TARGET_DIR/release/build" -name "butterfly_kernels_v4.${SM_ARCH}.cubin" | sort)
if [[ "${#INT_CUBINS[@]}" -ne 1 || ! -f "${INT_CUBINS[0]}" ]]; then
  echo "ERROR: expected 1 compiled ${SM_ARCH} pure-int v4 cubin, found ${#INT_CUBINS[@]}" >&2
  exit 1
fi

INT_CUBIN="${INT_CUBINS[0]}"
cp "$INT_CUBIN" "$OUT_DIR/audit/butterfly_kernels_v4.cubin"

INT_CU="$CRATE_DIR/src/butterfly_kernels_v4.cu"
INT_PTX="$OUT_DIR/audit/butterfly_kernels_v4.ptx"
INT_SASS="$OUT_DIR/audit/butterfly_kernels_v4.sass"
INT_RES="$OUT_DIR/audit/butterfly_kernels_v4.res"

nvcc -ptx -arch="$SM_ARCH" -O3 -x cu "$INT_CU" -o "$INT_PTX"
cuobjdump --dump-sass "$INT_CUBIN" > "$INT_SASS"
cuobjdump --dump-resource-usage "$INT_CUBIN" > "$INT_RES"

# ---------------------------------------------------------------------------
# Gate 1: Strict AOT PTX/SASS + Static SMEM Audit
# (0 PTX float/div/MMA, 0 arithmetic SASS float/MMA, static smem <= 49,152 B)
# ---------------------------------------------------------------------------
python3 - "$INT_PTX" "$INT_SASS" "$INT_RES" "$INT_CUBIN" "$OUT_DIR/evidence/gate1_audit.json" "$CAP_RAW" <<'PY'
import hashlib, json, re, sys

int_ptx_p, int_sass_p, int_res_p, int_cubin_p, out_p, cap_digits = sys.argv[1:7]
sm_arch = f"sm_{cap_digits}"

def sha256_file(p):
    return hashlib.sha256(open(p, 'rb').read()).hexdigest()

def ptx_code_lines(text):
    out = []
    for raw in text.splitlines():
        line = raw.split("//", 1)[0].strip()
        if not line:
            continue
        if line.startswith((".file", ".loc", ".section", ".version", ".target", ".address_size")):
            continue
        out.append(line)
    return out

int_ptx = open(int_ptx_p).read()
int_sass = open(int_sass_p).read()
int_res = open(int_res_p).read()

req_int = ["bfy_v4_batch_fwd_bwd_kernel", "bfy_v4_adamw_update_kernel", "bfy_v4_eval_records_kernel"]
miss_int_ptx = [k for k in req_int if not re.search(rf'\.entry\s+{re.escape(k)}\b', int_ptx)]
miss_int_sass = [k for k in req_int if not re.search(rf'Function\s*:\s*{re.escape(k)}\b', int_sass)]

ptx_float_re = re.compile(r'\.(?:f16|f16x2|bf16|bf16x2|f32|f64|tf32|e4m3|e5m2|e4m3x2|e5m2x2|approx|ftz)\b')
ptx_div_re = re.compile(r'\b(?:div|rem)\.(?:u|s|b)(?:16|32|64)\b')
ptx_mma_re = re.compile(r'\b(?:mma|wmma|wgmma|tcgen05\.mma)\b')
sass_float_re = re.compile(
    r'\b(?:FADD|FMUL|FFMA|FMA|FSET|FSETP|FSEL|FCHK|FMNMX|FRND|FCMP|FSWZADD|'
    r'F2I|I2F|F2F|F2FP|UF2FP|DADD|DMUL|DFMA|DSET|DSETP|DMNMX|DCHK|DMOV|'
    r'HADD|HMUL|HFMA|HSET|HSETP|HMNMX|HADD2|HMUL2|HFMA2|HSET2|HSETP2|HMNMX2|MUFU|RRO)[A-Z0-9_]*\b'
)
sm120_mov_alias_re = re.compile(r'\bHFMA2\s+R\d+,\s*-RZ,\s*RZ,')
sass_mma_re = re.compile(r'\b(?:HMMA|IMMA|BMMA|DMMA|QMMA|GMMA|WMMA|UTCMMA)[A-Z0-9_]*\b')

int_ptx_lines = ptx_code_lines(int_ptx)
int_ptx_float = [l for l in int_ptx_lines if ptx_float_re.search(l)]
int_ptx_div = [l for l in int_ptx_lines if ptx_div_re.search(l)]
int_ptx_mma = [l for l in int_ptx_lines if ptx_mma_re.search(l)]

int_sass_mov_aliases = 0
int_sass_float = []
int_sass_mma = []
for line in int_sass.splitlines():
    if sass_mma_re.search(line):
        int_sass_mma.append(line.strip())
    if sass_float_re.search(line):
        if cap_digits == "120" and sm120_mov_alias_re.search(line):
            int_sass_mov_aliases += 1
        else:
            int_sass_float.append(line.strip())

# Parse per-kernel static shared memory from cuobjdump --dump-resource-usage
smem_by_kernel = {}
cur_fn = None
for line in int_res.splitlines():
    m_fn = re.search(r'Function\s+(\S+):', line)
    if m_fn:
        cur_fn = m_fn.group(1)
    m_sm = re.search(r'SHARED:(\d+)', line)
    if m_sm and cur_fn in req_int:
        smem_by_kernel[cur_fn] = int(m_sm.group(1))

smem_ok = len(smem_by_kernel) == len(req_int) and all(v <= 49152 for v in smem_by_kernel.values())

int_pass = (
    not miss_int_ptx and not miss_int_sass
    and len(int_ptx_float) == 0 and len(int_ptx_div) == 0 and len(int_ptx_mma) == 0
    and len(int_sass_float) == 0 and len(int_sass_mma) == 0
    and smem_ok
)

res = {
    "arch": sm_arch,
    "gate1_pure_int_v4": {
        "cubin_path": int_cubin_p,
        "cubin_sha256": sha256_file(int_cubin_p),
        "required_kernels": req_int,
        "missing_ptx_kernels": miss_int_ptx,
        "missing_sass_kernels": miss_int_sass,
        "ptx_float_hits": len(int_ptx_float),
        "ptx_div_hits": len(int_ptx_div),
        "ptx_mma_hits": len(int_ptx_mma),
        "sass_sm120_mov_aliases": int_sass_mov_aliases,
        "sass_float_hits": len(int_sass_float),
        "sass_mma_hits": len(int_sass_mma),
        "static_smem_bytes": smem_by_kernel,
        "static_smem_le_48kb": smem_ok,
        "pass": int_pass,
    },
    "pass": int_pass,
}
open(out_p, 'w').write(json.dumps(res, indent=2) + "\n")
print(json.dumps(res, indent=2))
if not int_pass:
    if int_ptx_float:
        print("INT PTX FLOAT SAMPLE:", int_ptx_float[:10], file=sys.stderr)
    if int_ptx_div:
        print("INT PTX DIV SAMPLE:", int_ptx_div[:10], file=sys.stderr)
    if int_sass_float:
        print("INT SASS FLOAT SAMPLE:", int_sass_float[:10], file=sys.stderr)
    if not smem_ok:
        print("SMEM CHECK FAILED:", smem_by_kernel, file=sys.stderr)
    sys.exit(1)
PY

if [[ "${UOR_448_STOP_AFTER:-}" == "gate1" ]]; then
  echo "STOPPED_AFTER_GATE1: $OUT_DIR"
  exit 0
fi

# ---------------------------------------------------------------------------
# Gate 2: Finite Pure-Int GPU-vs-CPU Exact Parity (`0` diffs, 5 V4 configs x band codes 0 and 1)
# ---------------------------------------------------------------------------
echo "=== Gate 2: Finite GPU-vs-CPU Exact Parity (UORBFY04 D=32/64/256/512/1024 + carry + BOS + 4x-EOS) ==="
CUDA_VISIBLE_DEVICES=0 "$BIN" finite --out "$OUT_DIR/evidence/finite.json"

if [[ "${UOR_448_STOP_AFTER:-}" == "gate2" ]]; then
  echo "STOPPED_AFTER_GATE2: $OUT_DIR"
  exit 0
fi

# ---------------------------------------------------------------------------
# Run: two banded arms, 200M unique TRAIN + 50M SFT each, same data, seed and schedule
# Arm A (GPU 0): D=1024 L=6 ReGLU4 H=8 sk=16 band 1 (21,734,468 B)
# Arm B (GPU 1): D=1024 L=8 ReGLU4 H=8 sk=8 band 1 (20,047,940 B)
# ---------------------------------------------------------------------------
N_GPUS="$(nvidia-smi -L | wc -l | tr -d '[:space:]')"
echo "=== Detected $N_GPUS GPU(s) for 2-arm UORBFY04 claude-448 run ==="

run_arm_a() {
  echo "=== [GPU 0] Arm A: v4_d1024_l6_reglu4_h8sk16_band1 (bands, 200M unique TRAIN + 50M 4x-EOS SFT) ==="
  CUDA_VISIBLE_DEVICES=0 "$BIN" train-int \
    --corpus-dir "$CORPUS_DIR" --heldout "$HELDOUT_U16" --tokenizer "$TOKENIZER_JSON" --m2-dir "$M2_DIR" \
    --dim 1024 --layers 6 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 16 --carry-band 1 \
    --loss-k 64 --pretrain-tokens 200000000 --pretrain-stages 2 --sft-tokens 50000000 --sft-eos-shift 2 \
    --batch 192 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128 \
    --out-ckpt "$OUT_DIR/artifacts/v4_d1024_l6_reglu4_h8sk16_band1.uorbfy04" \
    --out-replay "$OUT_DIR/evidence/v4_d1024_l6_reglu4_h8sk16_band1_replay_fixture.json" \
    --out-report "$OUT_DIR/evidence/v4_d1024_l6_reglu4_h8sk16_band1_report.json"
}

run_arm_b() {
  local DEV="$1"
  echo "=== [GPU $DEV] Arm B: v4_d1024_l8_reglu4_h8sk8_band1 (bands + depth, 200M unique TRAIN + 50M 4x-EOS SFT) ==="
  CUDA_VISIBLE_DEVICES="$DEV" "$BIN" train-int \
    --corpus-dir "$CORPUS_DIR" --heldout "$HELDOUT_U16" --tokenizer "$TOKENIZER_JSON" --m2-dir "$M2_DIR" \
    --dim 1024 --layers 8 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 8 --carry-band 1 \
    --loss-k 64 --pretrain-tokens 200000000 --pretrain-stages 2 --sft-tokens 50000000 --sft-eos-shift 2 \
    --batch 192 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128 \
    --out-ckpt "$OUT_DIR/artifacts/v4_d1024_l8_reglu4_h8sk8_band1.uorbfy04" \
    --out-replay "$OUT_DIR/evidence/v4_d1024_l8_reglu4_h8sk8_band1_replay_fixture.json" \
    --out-report "$OUT_DIR/evidence/v4_d1024_l8_reglu4_h8sk8_band1_report.json"
}

# Band-off replay prefix: the control's exact command (band code 0) must print the control's
# own stage-0 line and its step-100 loss, taken from the saved `antigravity-7` Arm 2 log.
# It proves on the real model and data that band code 0 changes nothing. Fail-closed.
EXPECT_STAGE0='[v4 stage 0] chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180 params=10863104 bytes=21734468 D=1024 L=6 ReGLU=4 H=8 sk=16'
EXPECT_STEP100='100/1013 gstep=100] win_loss_q15=1154802 st_loss_q15=1154802 '
# The control reached its step-100 line about 16 minutes after start on an RTX 5090.
PREFIX_DEADLINE_S="${UOR_448_PREFIX_DEADLINE_S:-3600}"

run_band0_prefix() {
  local DEV="$1"
  local LOG="$OUT_DIR/evidence/band0_prefix.log"
  mkdir -p "$OUT_DIR/prefix"
  echo "=== [GPU $DEV] Band-off replay prefix: control command, stopped after its step-100 line ==="
  CUDA_VISIBLE_DEVICES="$DEV" "$BIN" train-int \
    --corpus-dir "$CORPUS_DIR" --heldout "$HELDOUT_U16" --tokenizer "$TOKENIZER_JSON" --m2-dir "$M2_DIR" \
    --dim 1024 --layers 6 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 16 --carry-band 0 \
    --loss-k 64 --pretrain-tokens 200000000 --pretrain-stages 2 --sft-tokens 50000000 --sft-eos-shift 2 \
    --batch 192 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128 \
    --out-ckpt "$OUT_DIR/prefix/unused.uorbfy04" \
    --out-report "$OUT_DIR/prefix/unused_report.json" > "$LOG" 2>&1 &
  local PFX_PID=$!
  local T0=$SECONDS
  until grep -q 'gstep=100\]' "$LOG"; do
    if ! kill -0 "$PFX_PID" 2>/dev/null; then
      echo "FATAL: band-off prefix exited before step 100" >&2
      tail -n 20 "$LOG" >&2
      return 1
    fi
    if (( SECONDS - T0 > PREFIX_DEADLINE_S )); then
      echo "FATAL: band-off prefix printed no step-100 line within ${PREFIX_DEADLINE_S} s" >&2
      kill "$PFX_PID" 2>/dev/null || true
      wait "$PFX_PID" 2>/dev/null || true
      tail -n 20 "$LOG" >&2
      return 1
    fi
    sleep 15
  done
  kill "$PFX_PID" 2>/dev/null || true
  wait "$PFX_PID" 2>/dev/null || true
  rm -rf "$OUT_DIR/prefix"
  if grep -F -q -- "$EXPECT_STAGE0" "$LOG" && grep -F -q -- "$EXPECT_STEP100" "$LOG"; then
    echo "BAND0_PREFIX_MATCH: stage-0 line and step-100 loss equal the saved control log"
    return 0
  fi
  echo "FATAL: band-off prefix differs from the saved control log" >&2
  cat "$LOG" >&2
  return 1
}

if [[ "$N_GPUS" -ge 2 ]]; then
  run_arm_a > "$OUT_DIR/gpu0.log" 2>&1 &
  PID0=$!
  if ! run_band0_prefix 1; then
    pkill -P "$PID0" 2>/dev/null || true
    kill "$PID0" 2>/dev/null || true
    wait "$PID0" 2>/dev/null || true
    exit 1
  fi
  run_arm_b 1 > "$OUT_DIR/gpu1.log" 2>&1 &
  PID1=$!
  FAIL=0
  wait "$PID0" || FAIL=1
  wait "$PID1" || FAIL=1
  echo "--- GPU 0 LOG ---"
  cat "$OUT_DIR/gpu0.log"
  echo "--- GPU 1 LOG ---"
  cat "$OUT_DIR/gpu1.log"
  if [[ "$FAIL" -ne 0 ]]; then
    echo "FATAL: one or more parallel GPU arms failed" >&2
    exit 1
  fi
else
  run_band0_prefix 0
  run_arm_a
  run_arm_b 0
fi

# ---------------------------------------------------------------------------
# Seal receipts.sha256
# ---------------------------------------------------------------------------
echo "=== Sealing receipts.sha256 ==="
(
  cd "$OUT_DIR"
  SEALED=(
    evidence/finite.json
    evidence/gate1_audit.json
    evidence/band0_prefix.log
    evidence/v4_d1024_l6_reglu4_h8sk16_band1_replay_fixture.json
    evidence/v4_d1024_l6_reglu4_h8sk16_band1_report.json
    evidence/v4_d1024_l8_reglu4_h8sk8_band1_replay_fixture.json
    evidence/v4_d1024_l8_reglu4_h8sk8_band1_report.json
    artifacts/v4_d1024_l6_reglu4_h8sk16_band1.uorbfy04
    artifacts/v4_d1024_l8_reglu4_h8sk8_band1.uorbfy04
  )
  for ARM_LOG in gpu0.log gpu1.log; do
    if [[ -f "$ARM_LOG" ]]; then SEALED+=("$ARM_LOG"); fi
  done
  sha256sum "${SEALED[@]}" > receipts.sha256
  sha256sum -c receipts.sha256
)
echo "CLAUDE_448_COMPLETE: $OUT_DIR"
