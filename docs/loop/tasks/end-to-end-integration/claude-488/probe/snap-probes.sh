#!/usr/bin/env bash
# [claude] claude-488 per-snapshot checks on Wick (SHEET rules 3, 4, 4b): probe479 and attn-stats on one
# Stage 2 snapshot. CPU only, niced; the training run keeps the GPU. Pins as gate-probes.sh.
# usage: snap-probes.sh <N> OUT_DIR   (snapshot run-A300/snap/stageN.uorbfy04; refuses an existing OUT_DIR)
set -Eeuo pipefail
N=$1; OUT=$2; [[ -e $OUT ]] && { echo "refusing to overwrite $OUT" >&2; exit 1; }
W=$HOME/work/claude; C=$W/c488; B=$C/target-probe/release/butterfly-v4; TB=$C/target-cuda/release/butterfly-v4
T=$W/c453/chat/tokenizer.json; P=$W/c479/run1/panels.json; PR=$W/c485/o4/prompts.json
F=$C/run-A300/snap/stage$N.uorbfy04
for pair in "$B 840d0f098dcc1d1a794baecbda6354a869fff1c1f027a84c788bc5ae89d8efbf" \
            "$TB c995ad6dd326c0f2132b41dc2dffdc3c08e1e4f741898468c2606cd5625b0fb4" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$P 0cd7ba72f8836d895b6ba669aed97837395da9201af2731d13e5571253ee9e66"; do
  f=${pair% *}; want=${pair##* }
  [[ "$(sha256sum "$f" | cut -c1-64)" == "$want" ]] || { echo "INPUT OFF ITS PIN: $f" >&2; exit 10; }
done
mkdir -p "$OUT"
sha256sum "$B" "$TB" "$T" "$P" "$PR" "$F" > "$OUT/inputs.sha256"
nice "$B" probe479 --ckpt "$F" --tokenizer "$T" --panels "$P" --out "$OUT/probe479.json" --vectors "$OUT/vectors.json" > "$OUT/probe479.log" 2>&1
echo "probe479 exit $?"
nice "$TB" attn-stats --ckpt "$F" --prompts "$PR" --out "$OUT/attn-stats.json" > "$OUT/attn-stats.log" 2>&1
echo "attn-stats exit $?"
