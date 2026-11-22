#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
prev=$(realpath "$2")
artifact=$(realpath "$3")
c="$r/capture"
old_writer="$prev/writer/target/release/direct-retry-writer"
new_writer="$r/writer/target/release/direct-retry-writer"
writer_src="$r/writer/source/crates/uor-r4-discrete/src"
prev_src="$prev/writer/source/crates/uor-r4-discrete/src"
cd "$r/audit"
test ! -e FIT.sha256
(cd "$prev/audit"; sha256sum -c FIT.sha256 dispatch-inputs.sha256) > prior-fit.check
(cd "$r/writer"
 sha256sum -c CANDIDATE.sha256 predecessor.sha256 inherited-tables.sha256
 sha256sum -c --quiet source-tree.sha256
 (cd source; git apply --check --reverse ../writer.patch)
 LC_ALL=C find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | cmp - source-tree.sha256
 LC_ALL=C find source -type l -printf '%p -> %l\n' | LC_ALL=C sort | cmp - source-tree-symlinks.txt
 LC_ALL=C sort "$prev/writer/source-tree-symlinks.txt" | cmp - source-tree-symlinks.txt
 LC_ALL=C comm -3 <(LC_ALL=C sort "$prev/writer/source-tree.sha256") <(LC_ALL=C sort source-tree.sha256) |
   sed 's/.*  //' | LC_ALL=C sort -u | cmp - changed-paths.txt
 (cd calibration; sha256sum -c calibration.sha256 inputs.sha256)
) > writer-source.check
(cd "$c"; sha256sum -c --quiet PRESEAL.sha256 BLIND.sha256 NEGATOR-ACTION-CAPTURE.sha256 STOCK.sha256 CAPTURE.sha256 QUESTION.sha256 SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 REFERENCE-CROSSING.sha256 git-novelty.sha256) > packet-seals.check
cmp "$prev_src/instruction_prototypes.rs" "$writer_src/instruction_prototypes.rs"
cmp "$prev_src/instruction_token_pieces.rs" "$writer_src/instruction_token_pieces.rs"
cp "$prev/audit/bank.json" bank.json
sed -n 's/^    \&\(\[.*\]\),$/\1/p' "$prev_src/instruction_token_pieces.rs" | jq -es 'select(length==4096)' > token-pieces.json
cmp "$prev/audit/token-pieces.json" token-pieces.json
sha256sum "$old_writer" "$new_writer" "$artifact" "$c/home-writer-input.json" > dispatch-inputs.sha256
diff -u <(sed -n '2p;3p' "$prev/audit/dispatch-inputs.sha256") <(sed -n '1p;3p' dispatch-inputs.sha256)
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
artifact_hash=$(sed -n '3s/ .*//p' dispatch-inputs.sha256)
expected=512
jq -es 'map(. as $r|($r.transcript|fromjson)+{id:$r.id,script:($r.script|fromjson)})' "$c/records.jsonl" > stock-index.json
jq -e --arg artifact "$artifact_hash" --slurpfile strict "$c/home-writer-input.json" --slurpfile manifest "$c/manifest.json" \
  -f stock.jq stock-index.json > stock-checked.json
jq -e -L "$PWD" --argjson expected "$expected" --slurpfile refs "$c/reference-final.json" --slurpfile bounds "$c/question-bounds.json" \
  --slurpfile spans "$c/terminal-role-spans.json" --slurpfile stock stock-index.json --slurpfile checked_stock stock-checked.json \
  --slurpfile planned "$c/action-annotations-planned.json" --slurpfile annotations "$c/action-annotations.json" \
  --slurpfile pieces token-pieces.json -f packet.jq "$c/home-writer-input.json" > packet-checked.json
jq -e --argjson expected "$expected" --slurpfile old "$prev/capture/prior-index.json" \
  --slurpfile supplementary "$prev/capture/supplementary-prior-index.json" --slurpfile precursor "$prev/capture/manifest.json" \
  -f novelty.jq "$c/manifest.json" > novelty-checked.json
