#!/usr/bin/env bash
# [claude] claude-488 instrument gate 1(d)/(e) and baselines on Wick: probe479 (ported binary) on f0, fa (must reproduce
# claude-479's counts), and on claude-485's smoke checkpoints A s1000 and C s1000. CPU only. No training, no new panel:
# claude-479's panels.json of the four spent panels, pinned.
# usage: gate-probes.sh OUT_DIR   (refuses an existing OUT_DIR)
set -Eeuo pipefail
OUT=$1; [[ -e $OUT ]] && { echo "refusing to overwrite $OUT" >&2; exit 1; }
W=$HOME/work/claude; C=$W/c488; B=$C/target-probe/release/butterfly-v4
ART=/mnt/plexpool/uor-r4-corpus/runs/20261129-claude-448-full-f0-fa-r2/artifacts
T=$W/c453/chat/tokenizer.json; P=$W/c479/run1/panels.json
for pair in "$B 840d0f098dcc1d1a794baecbda6354a869fff1c1f027a84c788bc5ae89d8efbf" \
            "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$P 0cd7ba72f8836d895b6ba669aed97837395da9201af2731d13e5571253ee9e66" \
            "$ART/v4f_d1024_l6_h8sk16_band0_sorted.uorbfy04 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f" \
            "$ART/v4f_d1024_l6_h8sk16_band1_sorted.uorbfy04 c69d339d7a7c7a3fea7141cba016d389a262e60d3a2a5f02d9db7046e9f17eae"; do
  f=${pair% *}; want=${pair##* }
  [[ "$(sha256sum "$f" | cut -c1-64)" == "$want" ]] || { echo "INPUT OFF ITS PIN: $f" >&2; exit 10; }
done
mkdir -p "$OUT"
sha256sum "$B" "$T" "$P" $W/c485/run-A/model.uorbfy04 $W/c485/run-C/model.uorbfy04 > "$OUT/inputs.sha256"
for spec in "f0:$ART/v4f_d1024_l6_h8sk16_band0_sorted.uorbfy04" "fa:$ART/v4f_d1024_l6_h8sk16_band1_sorted.uorbfy04" \
            "a1000:$W/c485/run-A/model.uorbfy04" "c1000:$W/c485/run-C/model.uorbfy04"; do
  A=${spec%%:*}; F=${spec#*:}
  nice "$B" probe479 --ckpt "$F" --tokenizer "$T" --panels "$P" --out "$OUT/$A.json" --vectors "$OUT/$A-vectors.json" > "$OUT/$A.log" 2>&1
  echo "$A exit $?"
done
