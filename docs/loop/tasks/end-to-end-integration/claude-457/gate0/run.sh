#!/usr/bin/env bash
# [claude] claude-457 Gate 0 on Wick: the three arms of SHEET.md, one after another.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_457_BIN (the CUDA build),
# UOR_457_CHAT (uor-chat from this branch), UOR_457_TOKENIZER, UOR_457_F0.
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_457_BIN:?}; T=${UOR_457_TOKENIZER:?}; F0=${UOR_457_F0:?}; : "${UOR_457_CHAT:?}"
P="$HERE/passages.json"
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
mkdir -p "$RUN"; cd "$RUN"
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv
for ARM in kv nokv swap; do
  echo "=== arm $ARM $(date -u +%FT%TZ)"
  "$B" gate0-train --base "$F0" --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f \
    --passages "$P" --tokenizer "$T" --arm "$ARM" --steps 600 --lr-q8 8192 --sft-eos-shift 2 \
    --wd-shift 20 --eps 16 --seed 20261130 --out-ckpt "$ARM.uorbfy04" --out-report "$ARM-train.json"
  "$B" gate0-replay --ckpt "$ARM.uorbfy04" --passages "$P" --tokenizer "$T" --out "$ARM-replay.json" --gpu
  bash "$HERE/score.sh" "$ARM" "$ARM.uorbfy04" "$ARM-client"
  jq -c '[.replies[] | .fact_reply, .partner_reply]' "$ARM-client/score.json" > "$ARM-client-replies.json"
  jq -c '[.conversations[] | .fact_reply, .partner_reply]' "$ARM-replay.json" > "$ARM-replay-replies.json"
  if cmp -s "$ARM-client-replies.json" "$ARM-replay-replies.json"; then echo "[$ARM] client == replay"; else echo "[$ARM] CLIENT DIFFERS FROM REPLAY"; fi
done
sha256sum ./*.uorbfy04 > artifacts.sha256
echo "GATE0_RUN_DONE $(date -u +%FT%TZ)"
