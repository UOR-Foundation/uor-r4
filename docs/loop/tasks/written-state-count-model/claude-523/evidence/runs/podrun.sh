#!/bin/bash
# claude-523 (zero layers, 2^22 rows; claude-521 podrun.sh with root /workspace/c523 and BIN bin22). usage: podrun.sh NAME SEED PRETRAIN_TOKENS PRETRAIN_STAGES SFT_TOKENS [extra train-int flags]
# claude-508 podrun.sh with --layers 0 in place of --layers 6 and the work root /workspace/c523.
# Z0: NOCTX=1. Z18: default build. Z22: the rows-2p22 build (C521_BIN).
set -euo pipefail
NAME=$1 SEED=$2 PT=$3 PS=$4 ST=$5
shift 5
W=/workspace/c523; OUT=$W/runs/$NAME; IN=$W/in
BIN=${C523_BIN:-$W/bin22/butterfly-v4}
if [[ -e $OUT ]]; then echo "ERROR: $OUT exists" >&2; exit 1; fi
mkdir -p $OUT/artifacts $OUT/evidence $OUT/stages
export CUDA_DISABLE_PTX_JIT=1
( while true; do nvidia-smi -i ${CUDA_GPU:-0} --query-gpu=memory.used --format=csv,noheader,nounits; sleep 5; done ) > $OUT/gpumem.log 2>&1 &
SAMP=$!
trap "kill $SAMP 2>/dev/null || true" EXIT
CTX=(--context-rows)
if [[ ${NOCTX:-0} == 1 ]]; then CTX=(); fi
CUDA_VISIBLE_DEVICES=${CUDA_GPU:-0} $BIN train-int \
  --corpus-dir $IN/corpus --heldout $IN/heldout.u16 --tokenizer $IN/tokenizer.json --m2-dir $IN/m2 \
  --dim 1024 --layers 0 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 16 \
  --carry-band 0 --vocab-table sorted --lookback 0 \
  --loss-k 64 --pretrain-tokens "$PT" --pretrain-stages "$PS" --sft-tokens "$ST" --sft-eos-shift 2 \
  --batch 170 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed "$SEED" \
  "${CTX[@]}" "$@" \
  --stage-ckpt-dir $OUT/stages \
  --out-ckpt $OUT/artifacts/$NAME.uorbfy04 \
  --out-replay $OUT/evidence/${NAME}_replay_fixture.json \
  --out-report $OUT/evidence/${NAME}_report.json > $OUT/train.log 2>&1 && RC=0 || RC=$?
echo "PEAK_GPU_MIB $(sort -n $OUT/gpumem.log | tail -1)" >> $OUT/train.log
echo "RUN_DONE $NAME rc=$RC" >> $OUT/train.log
