#!/usr/bin/env bash
set -euo pipefail

# `UORBFY04` conversation look-back (`claude-454`): two arms on one 2 x RTX 5090 pod.
# Runs host unit tests, the AOT sm_<CC> release build, Gate 1 (embedded cubin PTX/SASS and
# static smem <= 48 KB audit), Gate 2 (0-diff GPU-vs-CPU parity on 5 V4 configs, each with
# band codes 0 and 1, both vocabulary tables and the look-back table off and on: 40 runs),
# then one arm per GPU on 200M unique TRAIN in two stages + 50M 4x-EOS SFT:
#   GPU 0: `c0`, the control (no look-back table).
#   GPU 1: `lb`, the same shape with the look-back table. Before it starts, the saved control's
#          own command runs on GPU 1 to its step-100 line and must print the saved lines.
# Both arms read the same told-fact slice in the fine-tune (ORDER Amendment 5): the last
# 10,157,943 tokens of the 50M fine-tune span are the slice, the rest is TRAIN as before. The
# pretrain is untouched. `UOR_454_RECALL_DIR` names the folder that holds the slice's two files.
# `UOR_454_STOP_AFTER=gate1|gate2|smoke` stops early; `smoke` runs both arms end to end on a
# small budget and checks what the long run relies on.
# This file is `../claude-448/full/dispatch.sh` with the arm table, the budget and the smoke
# stage changed; the build, audit, prefix and sealing sections are that file's, line for line.
# Sealed `dev-test.*` is NEVER opened and is not on the pod.

OUT_DIR="${1:?usage: dispatch.sh <OUT_DIR> <CORPUS_DIR> <HELDOUT_U16> <TOKENIZER_JSON> <M2_DIR> [ARM_GPU0=c0] [ARM_GPU1=lb]}"
CORPUS_DIR="${2:?missing CORPUS_DIR}"
HELDOUT_U16="${3:?missing HELDOUT_U16}"
TOKENIZER_JSON="${4:?missing TOKENIZER_JSON}"
M2_DIR="${5:?missing M2_DIR}"
ARM_GPU0="${6:-c0}"
ARM_GPU1="${7:-lb}"

# L-002: refuse writing into an existing/sealed report root
if [[ -e "$OUT_DIR" ]]; then
  echo "ERROR: OUT_DIR already exists (L-002 refuse overwrite): $OUT_DIR" >&2
  exit 1
fi

# Told-fact slice (ORDER Amendment 5). The trainer pins the two files by these hashes; they are
# checked here too, before the build and before OUT_DIR exists, so a wrong file stops the launch
# in its first second.
RECALL_DIR="${UOR_454_RECALL_DIR:?missing UOR_454_RECALL_DIR: the folder that holds the told-fact slice}"
RECALL_TOKENS=10157943
RECALL_TOKENS_SHA256=b6a2fbce62b89293ab8bf707689c6ef4f3a8ce13f96f88a46feb8026595f7ebb
RECALL_MASK_SHA256=a543b6b31ed7461e9d69cf4d606b8bef427639207440dd896831064ee75940f1
if ! printf '%s  %s\n%s  %s\n' "$RECALL_TOKENS_SHA256" "$RECALL_DIR/tokens.u16" "$RECALL_MASK_SHA256" "$RECALL_DIR/response_mask.u8" \
     | sha256sum -c - > /dev/null; then
  echo "FATAL: the told-fact slice in $RECALL_DIR does not hash to its pins" >&2
  exit 1
fi

export PATH="/usr/local/cuda/bin:$PATH"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# The crate sits beside this script.
CRATE_DIR="$(cd "$SCRIPT_DIR/butterfly-v4" && pwd)"
if [[ ! -f "$CRATE_DIR/Cargo.toml" ]]; then
  echo "FATAL: trainer crate not found at $CRATE_DIR" >&2
  exit 1
fi
# This script's own build folder: the stale-build delete below must never touch a folder another
# session builds into, so an inherited CARGO_TARGET_DIR is not used.
TARGET_DIR="${UOR_454_TARGET_DIR:-/workspace/claude-454-target}"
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

if [[ "${UOR_454_STOP_AFTER:-}" == "gate1" ]]; then
  echo "STOPPED_AFTER_GATE1: $OUT_DIR"
  exit 0
fi

# ---------------------------------------------------------------------------
# Gate 2: Finite Pure-Int GPU-vs-CPU Exact Parity (`0` diffs: 5 V4 configs x band codes 0 and 1
# x both vocabulary tables x the look-back table off and on, 40 runs)
# ---------------------------------------------------------------------------
echo "=== Gate 2: Finite GPU-vs-CPU Exact Parity (UORBFY04 D=32/64/256/512/1024 + carry + BOS + 4x-EOS + look-back) ==="
CUDA_VISIBLE_DEVICES=0 "$BIN" finite --out "$OUT_DIR/evidence/finite.json"

if [[ "${UOR_454_STOP_AFTER:-}" == "gate2" ]]; then
  echo "STOPPED_AFTER_GATE2: $OUT_DIR"
  exit 0
fi

# ---------------------------------------------------------------------------
# Run: one arm per GPU, 200M unique TRAIN in two stages + 50M 4x-EOS SFT each, same data, seed
# and schedule; the one difference between the arms is `--lookback`. The arm table:
#   c0  D=1024 L=6 sk=16  band 0  sorted table  no look-back table   (the control)
#   lb  D=1024 L=6 sk=16  band 0  sorted table  look-back table
# Both arms get the same three `--sft-mix-*` flags, so both fine-tune on the same told-fact
# slice. The prefix command further down does not: it is the saved control's own command.
# ---------------------------------------------------------------------------
BATCH=170
PRETRAIN_TOKENS=200000000
PRETRAIN_STAGES=2
SFT_TOKENS=50000000

arm_params() {
  case "$1" in
    c0) echo "0 v4k_d1024_l6_h8sk16_lookback0" ;;
    lb) echo "1 v4k_d1024_l6_h8sk16_lookback1" ;;
    *) return 1 ;;
  esac
}

for ARM in "$ARM_GPU0" "$ARM_GPU1"; do
  if [[ "$ARM" != "none" ]] && ! arm_params "$ARM" > /dev/null; then
    echo "FATAL: unknown arm '$ARM' (c0 lb, or none)" >&2
    exit 1
  fi
done
if [[ "$ARM_GPU0" == "$ARM_GPU1" ]]; then
  echo "FATAL: the two GPUs were given the same arm" >&2
  exit 1
fi

N_GPUS="$(nvidia-smi -L | wc -l | tr -d '[:space:]')"
echo "=== Detected $N_GPUS GPU(s); arms: GPU 0 = $ARM_GPU0, GPU 1 = $ARM_GPU1, batch $BATCH ==="
if [[ "$N_GPUS" -lt 2 && "$ARM_GPU1" != "none" ]]; then
  echo "FATAL: two arms need two GPUs" >&2
  exit 1
fi

# run_arm DEV ARM ROOT PRETRAIN_TOKENS PRETRAIN_STAGES SFT_TOKENS
run_arm() {
  local DEV="$1" ARM="$2" ROOT="$3" PT="$4" PS="$5" ST="$6" LOOK NAME
  read -r LOOK NAME <<< "$(arm_params "$ARM")"
  echo "=== [GPU $DEV] Arm $ARM: $NAME ($PT unique TRAIN in $PS stages + $ST 4x-EOS SFT with the told-fact slice, batch $BATCH) ==="
  mkdir -p "$ROOT/artifacts" "$ROOT/evidence"
  CUDA_VISIBLE_DEVICES="$DEV" "$BIN" train-int \
    --corpus-dir "$CORPUS_DIR" --heldout "$HELDOUT_U16" --tokenizer "$TOKENIZER_JSON" --m2-dir "$M2_DIR" \
    --dim 1024 --layers 6 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 16 \
    --carry-band 0 --vocab-table sorted --lookback "$LOOK" \
    --loss-k 64 --pretrain-tokens "$PT" --pretrain-stages "$PS" --sft-tokens "$ST" --sft-eos-shift 2 \
    --sft-mix-dir "$RECALL_DIR" --sft-mix-tokens-sha256 "$RECALL_TOKENS_SHA256" --sft-mix-mask-sha256 "$RECALL_MASK_SHA256" \
    --batch "$BATCH" --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128 \
    --stage-ckpt-dir "$ROOT/stages/$NAME" \
    --out-ckpt "$ROOT/artifacts/$NAME.uorbfy04" \
    --out-replay "$ROOT/evidence/${NAME}_replay_fixture.json" \
    --out-report "$ROOT/evidence/${NAME}_report.json"
}

# ---------------------------------------------------------------------------
# Smoke (`UOR_454_STOP_AFTER=smoke`): both arms end to end on 2M + 20.4M tokens, one per GPU.
# The fine-tune is 20.4M because the trainer refuses a slice longer than half of the fine-tune
# and the smoke reads the real slice (10,157,943 tokens).
# It proves before the long run that each arm trains, saves, reloads, replays and writes its
# report, and it checks four things the long run relies on:
#   1. the look-back report says the table is there, and the control report says it is not;
#   2. untrained, the two arms print the same stage-0 losses (the table starts at zero);
#   3. every report field the sheet reads is present in both reports;
#   4. both arms print the same fine-tune span line and both reports record the slice.
# ---------------------------------------------------------------------------
if [[ "${UOR_454_STOP_AFTER:-}" == "smoke" ]]; then
  if [[ "$N_GPUS" -lt 2 ]]; then
    echo "FATAL: the smoke needs two GPUs" >&2
    exit 1
  fi
  SMOKE="$OUT_DIR/smoke"
  mkdir -p "$SMOKE"
  run_arm 0 c0 "$SMOKE" 2000000 1 20400000 > "$SMOKE/c0.log" 2>&1 &
  SPID0=$!
  run_arm 1 lb "$SMOKE" 2000000 1 20400000 > "$SMOKE/lb.log" 2>&1 &
  SPID1=$!
  SFAIL=0
  wait "$SPID0" || { echo "SMOKE_ARM_FAILED: c0" >&2; tail -n 20 "$SMOKE/c0.log" >&2; SFAIL=1; }
  wait "$SPID1" || { echo "SMOKE_ARM_FAILED: lb" >&2; tail -n 20 "$SMOKE/lb.log" >&2; SFAIL=1; }
  if [[ "$SFAIL" -ne 0 ]]; then
    exit 1
  fi
  RC0="$SMOKE/evidence/v4k_d1024_l6_h8sk16_lookback0_report.json"
  RLB="$SMOKE/evidence/v4k_d1024_l6_h8sk16_lookback1_report.json"
  S0C="$(grep -F -m1 '[v4 stage 0]' "$SMOKE/c0.log" | sed -E 's/ params=.*//')"
  S0L="$(grep -F -m1 '[v4 stage 0]' "$SMOKE/lb.log" | sed -E 's/ params=.*//')"
  echo "smoke stage 0, control:   $S0C"
  echo "smoke stage 0, look-back: $S0L"
  if [[ -z "$S0C" || "$S0C" != "$S0L" ]]; then
    echo "SMOKE_FAILED: untrained, the two arms do not print the same stage-0 losses" >&2
    exit 1
  fi
  FIELDS='
    def need(p): if (getpath(p) == null) then error("missing " + (p | map(tostring) | join("."))) else . end;
    . as $r
    | ($r.stages[$r.best_stage]) as $s
    | ($s | need(["bar_a","stream_basis_micro_bpb"])
          | need(["e1_devtune","all_answer","micro_bpb"])
          | need(["e1_devtune","counterfactual_prompt_shuffle","delta_micro_bpb"])
          | need(["e1_devtune","counterfactual_prompt_shuffle","ci95_lo_micro_bpb"])
          | need(["e1_devtune","counterfactual_prompt_shuffle","ci95_hi_micro_bpb"]))
    | ($r | need(["unwrapped_eval_best_cold","e2_freerun","gate_e2_pass"])
          | need(["unwrapped_eval_best_cold","e3_m2_unwrapped","active","complete"])
          | need(["unwrapped_eval_best_cold","e3_m2_unwrapped","no_memory","complete"])
          | need(["unwrapped_eval_best_cold","e3_m2_unwrapped","role_swapped","complete"])
          | need(["unwrapped_eval_best_cold","e2_freerun","natural_eos"])
          | need(["unwrapped_eval_best_cold","e2_freerun","fourgram_loops"])
          | need(["config","artifact_bytes"])
          | need(["config","lookback"])
          | need(["config","lookback_table_values"]))
    | "ok"'
  for REP in "$RC0" "$RLB"; do
    if ! jq -e -r "$FIELDS" "$REP" > /dev/null; then
      echo "SMOKE_FAILED: a report field the sheet reads is missing in $REP" >&2
      exit 1
    fi
  done
  if [[ "$(jq -r '.config.lookback' "$RC0")" != "false" || "$(jq -r '.config.lookback_table_values' "$RC0")" != "0" ]]; then
    echo "SMOKE_FAILED: the control report says it has a look-back table" >&2
    exit 1
  fi
  if [[ "$(jq -r '.config.lookback' "$RLB")" != "true" || "$(jq -r '.config.lookback_table_values' "$RLB")" != "12582912" ]]; then
    echo "SMOKE_FAILED: the look-back report does not show a 3 x 4096 x 1024 table" >&2
    exit 1
  fi
  MIXC="$(grep -F -m1 '[v4 sft-mix] SFT span' "$SMOKE/c0.log" || true)"
  MIXL="$(grep -F -m1 '[v4 sft-mix] SFT span' "$SMOKE/lb.log" || true)"
  echo "smoke fine-tune span, control:   $MIXC"
  echo "smoke fine-tune span, look-back: $MIXL"
  if [[ -z "$MIXC" || "$MIXC" != "$MIXL" || "$MIXC" != *" $RECALL_TOKENS from the slice" ]]; then
    echo "SMOKE_FAILED: the two arms do not print the same fine-tune span with the whole slice in it" >&2
    exit 1
  fi
  for REP in "$RC0" "$RLB"; do
    if [[ "$(jq -r '.config.sft_mix.tokens' "$REP")" != "$RECALL_TOKENS" \
       || "$(jq -r '.config.sft_mix.tokens_sha256' "$REP")" != "$RECALL_TOKENS_SHA256" \
       || "$(jq -r '.config.sft_mix.mask_sha256' "$REP")" != "$RECALL_MASK_SHA256" ]]; then
      echo "SMOKE_FAILED: $REP does not record the told-fact slice" >&2
      exit 1
    fi
  done
  for F in "$SMOKE/artifacts/v4k_d1024_l6_h8sk16_lookback0.uorbfy04" "$SMOKE/artifacts/v4k_d1024_l6_h8sk16_lookback1.uorbfy04" \
           "$SMOKE/evidence/v4k_d1024_l6_h8sk16_lookback0_replay_fixture.json" "$SMOKE/evidence/v4k_d1024_l6_h8sk16_lookback1_replay_fixture.json"; do
    if [[ ! -s "$F" ]]; then
      echo "SMOKE_FAILED: missing $F" >&2
      exit 1
    fi
  done
  echo "smoke bytes: control $(stat -c %s "$SMOKE/artifacts/v4k_d1024_l6_h8sk16_lookback0.uorbfy04"), look-back $(stat -c %s "$SMOKE/artifacts/v4k_d1024_l6_h8sk16_lookback1.uorbfy04")"
  grep -F 'tok/s=' "$SMOKE/c0.log" | tail -n 1 || true
  grep -F 'tok/s=' "$SMOKE/lb.log" | tail -n 1 || true
  echo "SMOKE_OK: $OUT_DIR"
  exit 0
fi

# Band-off replay prefix: the saved control's exact command (band code 0, sorted table, batch
# 192, 200M + 50M) must print the control's own stage-0 line and its step-100 loss, taken from
# the saved `antigravity-7` Arm 2 log. It proves on the real model and data that this build,
# with every switch added since left off, trains as the control did. Fail-closed. It runs on
# every launch; `UOR_454_PREFIX=0` skips it and is for a relaunch on a pod where it already
# matched for the same build.
EXPECT_STAGE0='[v4 stage 0] chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180 params=10863104 bytes=21734468 D=1024 L=6 ReGLU=4 H=8 sk=16'
EXPECT_STEP100='100/1013 gstep=100] win_loss_q15=1154802 st_loss_q15=1154802 '
# The control reached its step-100 line about 18 minutes after start on an RTX 5090.
PREFIX_DEADLINE_S="${UOR_454_PREFIX_DEADLINE_S:-3600}"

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

PID0=""
PID1=""
if [[ "$ARM_GPU0" != "none" ]]; then
  run_arm 0 "$ARM_GPU0" "$OUT_DIR" "$PRETRAIN_TOKENS" "$PRETRAIN_STAGES" "$SFT_TOKENS" > "$OUT_DIR/gpu0.log" 2>&1 &
  PID0=$!
fi
FAIL=0
PREFIX_OK=1
if [[ "${UOR_454_PREFIX:-1}" == "1" ]]; then
  if ! run_band0_prefix 1; then
    # Fail-closed: the GPU 0 arm is stopped (its own process and that process's children, by
    # pid) and the GPU 1 arm never starts. The script still seals what exists and ends on its
    # failure line.
    PREFIX_OK=0
    FAIL=1
    echo "PREFIX_FAILED: GPU 0 arm stopped, GPU 1 arm not started" >&2
    if [[ -n "$PID0" ]]; then
      pkill -P "$PID0" 2>/dev/null || true
      kill "$PID0" 2>/dev/null || true
    fi
  fi
fi
if [[ "$PREFIX_OK" -eq 1 && "$ARM_GPU1" != "none" ]]; then
  run_arm 1 "$ARM_GPU1" "$OUT_DIR" "$PRETRAIN_TOKENS" "$PRETRAIN_STAGES" "$SFT_TOKENS" > "$OUT_DIR/gpu1.log" 2>&1 &
  PID1=$!
fi

# Each arm is waited for on its own: one arm failing does not stop the other.
if [[ -n "$PID0" ]]; then
  if wait "$PID0"; then echo "ARM_DONE: $ARM_GPU0 (GPU 0)"; else echo "ARM_FAILED: $ARM_GPU0 (GPU 0)" >&2; FAIL=1; fi
fi
if [[ -n "$PID1" ]]; then
  if wait "$PID1"; then echo "ARM_DONE: $ARM_GPU1 (GPU 1)"; else echo "ARM_FAILED: $ARM_GPU1 (GPU 1)" >&2; FAIL=1; fi
fi

# ---------------------------------------------------------------------------
# Seal receipts.sha256 over every result file that exists, the stage saves included
# ---------------------------------------------------------------------------
echo "=== Sealing receipts.sha256 ==="
(
  cd "$OUT_DIR"
  mapfile -t SEALED < <(find evidence artifacts stages -type f 2>/dev/null | sort)
  for ARM_LOG in gpu0.log gpu1.log; do
    if [[ -f "$ARM_LOG" ]]; then SEALED+=("$ARM_LOG"); fi
  done
  if (( ${#SEALED[@]} == 0 )); then
    echo "FATAL: nothing to seal" >&2
    exit 1
  fi
  sha256sum "${SEALED[@]}" > receipts.sha256
  sha256sum -c receipts.sha256 > /dev/null
  echo "sealed $(wc -l < receipts.sha256) files"
)
if [[ "$FAIL" -ne 0 ]]; then
  echo "CLAUDE_454_ENDED_WITH_FAILURE: $OUT_DIR" >&2
  exit 1
fi
echo "CLAUDE_454_COMPLETE: $OUT_DIR"
