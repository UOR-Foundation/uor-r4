#!/usr/bin/env bash
# claude-488 Stage 2: arm A pretrain on D87 (SHEET.md). Runs on Wick.
# usage: stage2.sh <pretrain_tokens> <stages> <outdir>
#   tiny check (rule 1g): stage2.sh 8388608 2 $C/run-tiny
#   real run:             stage2.sh 300000000 6 $C/run-A300
set -euo pipefail
TOK=$1; STAGES=$2; OUT=$3
C=$HOME/work/claude/c488
export TMPDIR=$C/tmp
CORP=/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus
mkdir -p "$OUT/snap"
exec $C/target-cuda/release/butterfly-v4 train-int \
  --corpus-dir $CORP --heldout /mnt/plexpool/uor-r4-corpus/inputs/chat-v0-p2/heldout.u16 \
  --tokenizer $HOME/work/claude/c453/chat/tokenizer.json \
  --dim 512 --layers 10 --reglu-branches 4 --pkm-heads 8 --pkm-sub-keys 32 \
  --loss-k 64 --pretrain-tokens "$TOK" --pretrain-stages "$STAGES" --sft-tokens 0 \
  --stage-ckpt-dir "$OUT/snap" \
  --batch 64 --seq-len 512 --lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128 \
  --exit-head kv-ptr-adv --kv-trunk-grad --attn-layers 2,4,6,8 --smoke \
  --step-log "$OUT/steps.log" --g-log-steps 10 \
  --out-ckpt "$OUT/model.uorbfy04" --out-report "$OUT/report.json"
