#!/usr/bin/env bash
# [claude] claude-475 smoke on Wick, before the SHEET's run. Two 30-step runs from fa, then discarded:
#   A. no --replay-corpus, claude-474's smoke flags (batch 32): the checkpoint, both snapshots and the
#      batch order must equal claude-474's smoke byte for byte (the flag changes nothing when absent);
#   B. the SHEET's arm (batch 64, 32 D87 rows): the freeze check, the GPU replay on m2-fresh256 with 0
#      token, read and gate diffs on all four heads, the client equal to the replay on 256/256, P.
# usage: smoke.sh SMOKE_DIR (refuses an existing one). Same environment as run-dev.sh.
set -euo pipefail
DIR=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_475_BIN:?}; T=${UOR_462_TOKENIZER:?}; FA=${UOR_474_FA:?}; DIALOGS=${UOR_470_DATA:?}
D87=${UOR_475_D87:?}; PANEL=${UOR_466_PANEL:?}; export UOR_462_CHAT=${UOR_475_CHAT:?}
E="$HERE/../.."
FA_SHA=c69d339d7a7c7a3fea7141cba016d389a262e60d3a2a5f02d9db7046e9f17eae
D87_SHA=ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670
if [[ -e "$DIR" ]]; then echo "refusing to overwrite $DIR" >&2; exit 1; fi
if [[ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]]; then echo "THE GPU IS IN USE" >&2; exit 9; fi
mkdir -p "$DIR"; cd "$DIR"
COMMON=(--base "$FA" --base-sha256 "$FA_SHA" --dialogs "$DIALOGS" --tokenizer "$T" --arm kv-ptr-adv --steps 30
  --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --kv-trunk-grad
  --snapshot-at 10,20 --freeze-below 4 --kv-heads 4)
"$B" gate0b-train --unit claude-474 "${COMMON[@]}" --batch 32 --out-ckpt a.uorbfy04 --out-report a-train.json > a-train.log
jq -e '.checkpoint_sha256 == "0d4963bdb5a436a0ac4aa8d256563f45733ef8ec5fa5ea69d00092d5c81c87ef"
  and .batch_order_sha256 == "40bf663b9c315cc3520640bc2fa417db9c220bf5d77ea96ef583a7143588ed5a"
  and [.snapshots[].checkpoint_sha256] == ["af712322ec85326646f7e5207b3018731ce3d03cbcdea8fc3e6a6af4e865e8f3",
    "857bdece4ffa70919212822b463ab9c56616e04258456fe83ad3521c9f43a8fb"] and (has("replay") | not)' a-train.json > /dev/null \
  || { echo "A: WITHOUT THE FLAG THE RUN IS NOT claude-474's SMOKE" >&2; exit 4; }
echo "A: no flag == claude-474 smoke (checkpoint, both snapshots, batch order)"
( while sleep 5; do nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits; done ) > b-gpu-mem.txt &
MEM=$!
trap 'kill $MEM 2>/dev/null || true' EXIT
"$B" gate0b-train --unit claude-475 "${COMMON[@]}" --batch 64 --replay-corpus "$D87" --replay-sha256 "$D87_SHA" \
  --replay-rows 32 --out-ckpt b.uorbfy04 --out-report b-train.json > b-train.log
kill $MEM
# The replay rows reached the batch: more tokens than dialogues (each row is longer than its BOS) and
# a batch order that is not the no-flag run's.
jq -e '.replay.rows_per_step == 32 and .replay.dialog_rows_per_step == 32 and .replay.dialogues_used == 960 and .batch == 64
  and .replay.tokens_used > 960 and .batch_order_sha256 != "40bf663b9c315cc3520640bc2fa417db9c220bf5d77ea96ef583a7143588ed5a"' b-train.json > /dev/null \
  || { echo "B: THE REPLAY IS NOT IN THE TRAIN REPORT" >&2; exit 4; }
"$B" gate0b-freeze-check --base "$FA" --ckpt b.uorbfy04 --freeze-below 4 --out b-freeze.json
"$B" fresh256-replay --unit claude-475 --ckpt b.uorbfy04 --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
  --tokenizer "$T" --out b-fresh-replay.json --conv-dir b-fresh-conv --gpu > b-replay.log 2>&1
jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' b-fresh-replay.json > /dev/null \
  || { echo "B: GPU REPLAY DIFFERS" >&2; exit 5; }
bash "$E/claude-466/gate0f/fresh-client.sh" b.uorbfy04 b-fresh-conv b-fresh-client > b-client.log 2>&1
jq -c '[.[] | [.k, .reply, .stop]]' b-fresh-client/replies.json > b-client-replies.json
jq -c '[.arms.active.replies[] | [.k, .reply, .stop]]' b-fresh-replay.json > b-replay-replies.json
cmp -s b-client-replies.json b-replay-replies.json || { echo "B: CLIENT DIFFERS FROM REPLAY" >&2; exit 6; }
"$B" gate0b-replay --unit claude-475 --split P --ckpt b.uorbfy04 --data "$E/claude-461/gate0d/data.json" --tokenizer "$T" \
  --out b-P-replay.json --gpu > b-P.log 2>&1
jq -e '.gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' b-P-replay.json > /dev/null || { echo "B: P GPU DIFFERS" >&2; exit 5; }
jq -c '{replay, seconds, curve: [.curve[] | .loss_q15]}' b-train.json
jq -c '{gpu, complete: .arms.active.complete, pairs: .arms.active.pairs_both_complete_distinct}' b-fresh-replay.json
echo "B: freeze pass, GPU 0 diffs, client == replay on 256/256; peak GPU MiB $(sort -n b-gpu-mem.txt | tail -1)"
echo SMOKE_DONE
