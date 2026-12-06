#!/bin/bash
# claude-506 U3 run script: claude-505 podrun.sh (sha256 7e0114ee...e99c6dc) with --layers 0,
# the u3-trainer binary, and the output root as an argument (scratch for the throwaway).
# usage: podrun-u3.sh ROOT NAME SEED PRETRAIN_TOKENS PRETRAIN_STAGES SFT_TOKENS
set -euo pipefail
ROOT=$1 NAME=$2 SEED=$3 PT=$4 PS=$5 ST=$6
W=/workspace/c506; OUT=$ROOT/$NAME; IN=$W/inputs
BIN=$W/bin/butterfly-v4
if [[ -e $OUT ]]; then echo "ERROR: $OUT exists" >&2; exit 1; fi
mkdir -p $OUT/artifacts $OUT/evidence $OUT/stages
export CUDA_DISABLE_PTX_JIT=1
( while true; do nvidia-smi --id=0 --query-gpu=memory.used --format=csv,noheader,nounits; sleep 5; done ) > $OUT/gpumem.log 2>&1 &
SAMP=$!
trap "kill $SAMP 2>/dev/null || true" EXIT
ARGS=(--corpus-dir $IN/corpus --heldout $IN/heldout.u16 --tokenizer $IN/tokenizer.json --m2-dir $IN/m2-fresh256
  --dim 1024 --layers 0 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 16
  --carry-band 0 --vocab-table sorted --lookback 0
  --loss-k 64 --pretrain-tokens "$PT" --pretrain-stages "$PS" --sft-tokens "$ST" --sft-eos-shift 2
  --batch 170 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed "$SEED"
  --stage-ckpt-dir $OUT/stages
  --out-ckpt $OUT/artifacts/$NAME.uorbfy04
  --out-replay $OUT/evidence/${NAME}_replay_fixture.json
  --out-report $OUT/evidence/${NAME}_report.json)
printf '%s\n' "${ARGS[@]}" > $OUT/config.args
sha256sum $OUT/config.args | cut -c1-64 > $OUT/config.sha256
echo "BIN $(sha256sum $BIN | cut -c1-64) CONFIG $(cat $OUT/config.sha256)" > $OUT/train.log
CUDA_VISIBLE_DEVICES=0 $BIN train-int "${ARGS[@]}" >> $OUT/train.log 2>&1 && RC=0 || RC=$?
echo "PEAK_GPU_MIB $(sort -n $OUT/gpumem.log | tail -1)" >> $OUT/train.log
echo "RUN_DONE $NAME rc=$RC" >> $OUT/train.log
