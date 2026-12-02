#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
prev=$(realpath "$2")
artifact=$(realpath "$3")
audit="$r/audit"
c="$r/capture"
writer_src="$r/writer/source/crates/uor-r4-discrete/src"
prev_src="$prev/writer/source/crates/uor-r4-discrete/src"
candidate="$r/writer/target/release/direct-retry-writer"
frozen="$prev/writer/target/release/direct-retry-writer"
artifact_hash=$(sha256sum "$artifact" | cut -d' ' -f1)
cd "$audit"
(cd "$prev/writer"; sha256sum -c CANDIDATE.sha256) > frozen-writer.check
(cd "$r/writer"; sha256sum -c CANDIDATE.sha256) > candidate-writer.check
(cd "$r/writer"; sha256sum -c --quiet source-tree.sha256; sha256sum -c codec.sha256 bank.sha256; \
  (cd source; git apply --check --reverse ../writer.patch)) > source-identity.check
(cd "$r/writer/calibration"; sha256sum -c calibration.sha256) > calibration-identity.check
for arm in native nothing home carry disabled inverted carry-stop carry-home; do
  cmp "$prev/results/$arm.json" "$r/writer/calibration/$arm.json"
  printf '%s: byte-identical\n' "$arm"
done > calibration-legacy.check
(cd "$c"; sha256sum -c PRESEAL.sha256 CAPTURE-IDENTITIES.sha256 STOCK.sha256 INTENT-NOVELTY.sha256 SUPPLEMENTARY.sha256) > capture-seal.check
cmp "$prev_src/instruction_prototypes.rs" "$writer_src/instruction_prototypes.rs"
cmp "$prev/writer/prototypes.json" "$prev/audit/observed-prototypes.json"
cp "$prev/writer/prototypes.json" bank.json
jq -e '(keys==["home","stop"]) and (.home|length)==52 and (.stop|length)==22' bank.json >/dev/null
sed -n 's/^    \&\(\[.*\]\),$/\1/p' "$writer_src/instruction_token_pieces.rs" | jq -es '(length==4096) as $ok|if $ok then . else error("piece count") end' > token-pieces.json
(cd "$c"; jq -es 'map(. as $r | ($r.transcript|fromjson)+{id:$r.id,script:($r.script|fromjson)})' records.jsonl) > stock-index.json
jq -e --arg artifact "$artifact_hash" --slurpfile strict "$c/home-writer-input.json" --slurpfile manifest "$c/manifest.json" \
  -f stock.jq stock-index.json > stock-checked.json
jq -e --argjson expected 512 --slurpfile refs "$c/reference-final.json" --slurpfile bounds "$c/question-bounds.json" \
  --slurpfile spans "$c/terminal-role-spans.json" --slurpfile diffs "$c/user-intent-diff.json" \
  --slurpfile stock stock-index.json -f capture.jq "$c/home-writer-input.json" > capture-checked.json
jq -e -L "$audit" --slurpfile strict "$c/home-writer-input.json" --slurpfile stock stock-index.json \
  --slurpfile refs "$c/reference-final.json" --slurpfile planned "$c/clause-annotations-planned.json" \
  --slurpfile pieces token-pieces.json -f annotation.jq "$c/clause-annotations.json" > annotations-checked.json
jq -e --slurpfile old "$c/prior-index.json" --slurpfile supplementary "$c/supplementary-prior-index.json" \
  --slurpfile precursor "$prev/capture/manifest.json" -f novelty.jq "$c/manifest.json" > novelty-checked.json
jq -e --slurpfile old "$prev/capture/user-intent-diff.json" \
  -f clause-novelty.jq "$c/clause-annotations-planned.json" > clause-novelty-checked.json
sha256sum "$frozen" "$candidate" "$artifact" "$c/home-writer-input.json" > dispatch-inputs.sha256
cmp <(head -1 dispatch-inputs.sha256) <(grep -F "  $frozen" "$prev/audit/dispatch-inputs.sha256")
sha256sum -c dispatch-inputs.sha256
