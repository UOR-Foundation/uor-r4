#!/usr/bin/env bash
# [claude] claude-461 on Wick: score the three saved claude-459 files (kv-ptr, nokv, kv-ptr-ablated),
# unchanged, on m2-fresh256 (three arms) and on the held-out sets M, W and P, through the replay
# (--gpu) and the ordinary client. No training. Fails closed: any GPU token, read or gate diff,
# any client error, or any client/replay difference in reply text or stop stops the script.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR). Needs UOR_461_BIN (the CUDA build),
# UOR_461_CHAT (uor-chat from this branch), UOR_461_TOKENIZER, UOR_461_CKPTS (the claude-459
# run1 folder), UOR_461_PANEL (a folder holding the pinned inputs.json and labels.json).
set -euo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
B=${UOR_461_BIN:?}; T=${UOR_461_TOKENIZER:?}; C=${UOR_461_CKPTS:?}; PANEL=${UOR_461_PANEL:?}; : "${UOR_461_CHAT:?}"
P="$HERE/data.json"
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
mkdir -p "$RUN"; cd "$RUN"
# The claude-459 checkpoints, by pinned sha (REPORT.md of claude-459).
declare -A PIN=(
  [kv-ptr]=672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e
  [nokv]=e7836ee0e154ff6bfd067b0ee9e52f4ec4be3380f8a34fbf9538da0c330441af
  [kv-ptr-ablated]=25f73e2ad9a19ebec9dc47b1b977a01dbef8f79a5e3833481ce9c46d52febfd5
)
for ARM in kv-ptr nokv kv-ptr-ablated; do
  got=$(sha256sum "$C/$ARM.uorbfy04" | cut -c1-64)
  [[ $got == "${PIN[$ARM]}" ]] || { echo "$ARM sha $got is not the pinned file" >&2; exit 2; }
done
sha256sum "$C"/kv-ptr.uorbfy04 "$C"/nokv.uorbfy04 "$C"/kv-ptr-ablated.uorbfy04 "$P" "$T" "$PANEL"/inputs.json "$PANEL"/labels.json > inputs.sha256
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-before.csv
gpu_ok() { # report.json label
  if ! jq -e '.gpu.positions > 0 and .gpu.token_diffs == 0 and .gpu.read_diffs == 0 and .gpu.gate_diffs == 0' "$1" > /dev/null; then
    echo "[$2] GPU REPLAY DIFFERS: $(jq -c .gpu "$1")" >&2; exit 5; fi
}
quad='[.[] | [.fact_reply, .fact_stop, .partner_reply, .partner_stop]]'
for ARM in kv-ptr nokv kv-ptr-ablated; do
  echo "=== panel $ARM $(date -u +%FT%TZ)"
  conv=(); [[ $ARM == kv-ptr ]] && conv=(--conv-dir "$ARM-panel-conv")
  "$B" fresh256-replay --unit claude-461 --ckpt "$C/$ARM.uorbfy04" --inputs "$PANEL/inputs.json" --labels "$PANEL/labels.json" \
    --tokenizer "$T" --out "$ARM-panel.json" --gpu "${conv[@]}"
  gpu_ok "$ARM-panel.json" "$ARM panel"
  for SPLIT in M W P; do
    echo "=== $SPLIT $ARM $(date -u +%FT%TZ)"
    "$B" gate0b-replay --unit claude-461 --split "$SPLIT" --ckpt "$C/$ARM.uorbfy04" --data "$P" --tokenizer "$T" \
      --out "$ARM-$SPLIT-replay.json" --gpu
    gpu_ok "$ARM-$SPLIT-replay.json" "$ARM $SPLIT"
    bash "$HERE/score.sh" "$ARM" "$C/$ARM.uorbfy04" "$ARM-$SPLIT-client" "$SPLIT"
    jq -c ".replies | $quad" "$ARM-$SPLIT-client/score.json" > "$ARM-$SPLIT-client-replies.json"
    jq -c ".conversations | $quad" "$ARM-$SPLIT-replay.json" > "$ARM-$SPLIT-replay-replies.json"
    cmp -s "$ARM-$SPLIT-client-replies.json" "$ARM-$SPLIT-replay-replies.json" || { echo "[$ARM $SPLIT] CLIENT != REPLAY" >&2; exit 6; }
  done
done
echo "=== panel client kv-ptr $(date -u +%FT%TZ)"
bash "$HERE/panel-client.sh" "$C/kv-ptr.uorbfy04" kv-ptr-panel-conv kv-ptr-panel-client
jq -c '[.arms.active.replies[] | [.reply, .stop]]' kv-ptr-panel.json > kv-ptr-panel-replay-replies.json
cmp -s kv-ptr-panel-client/replies.json kv-ptr-panel-replay-replies.json || { echo "[kv-ptr panel] CLIENT != REPLAY" >&2; exit 6; }
nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu --format=csv > gpu-after.csv
# The summary (SHEET.md section 4 reads these numbers).
jq -n --slurpfile a kv-ptr-panel.json --slurpfile n nokv-panel.json --slurpfile x kv-ptr-ablated-panel.json '
  def arm(r): {active: r.arms.active | {complete, pairs_both_complete_distinct, eos, value_in_reply},
               no_memory: r.arms.no_memory | {complete, pairs_both_complete_distinct, value_in_reply},
               role_swapped: r.arms.role_swapped | {complete, pairs_both_complete_distinct, value_in_reply},
               digest: r.replay_digest, tok_per_s_x1000: r.decode_tok_per_s_x1000};
  {"kv-ptr": arm($a[0]), nokv: arm($n[0]), "kv-ptr-ablated": arm($x[0])}' > summary-panel.json
for ARM in kv-ptr nokv kv-ptr-ablated; do for SPLIT in M W P; do
  jq -c --arg a "$ARM" --arg s "$SPLIT" '{arm: $a, split: $s, fact_hits, fact_turns, value_copied, fact_pairs_both_exact,
    partner_hits, eos_count, g_fact: .copy_gate.fact_step_mean_g, g_frame: .copy_gate.frame_step_mean_g,
    fact_mass: .fact_mass_q15_mean_at_fact_step, forced: .forced_fact_step, digest: .replay_digest}' "$ARM-$SPLIT-replay.json"
done; done | jq -s . > summary-heldout.json
sha256sum ./*.json > artifacts.sha256
echo "=== done $(date -u +%FT%TZ)"; cat summary-panel.json; jq -c '.[] | [.arm, .split, .fact_hits, .value_copied, .fact_pairs_both_exact]' summary-heldout.json
