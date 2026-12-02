#!/usr/bin/env bash
set -euo pipefail

store=/mnt/plexpool/uor-r4-corpus/runs
prior="$store/20261122-codex-first-role"
source_finish="$store/20261122-codex-source-finish"
negator="$store/20261122-codex-negator-action"
run="$store/20261122-codex-role-handoff"
capture="$run/capture"
writer="$run/writer"
predecessor="$prior/writer/target/release/direct-retry-writer"
candidate="$writer/target/release/direct-retry-writer"
artifact="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
strict="$capture/home-writer-input.json"
pieces="$negator/audit/token-pieces.json"

cd "$run/audit"
test ! -e FIT.sha256
test ! -e "$run/results"
test -x "$predecessor"
awk -v old="$predecessor" -v d11="$artifact" '$2==old || $2==d11' \
  "$prior/audit/dispatch-inputs.sha256" > inherited.sha256
test "$(wc -l < inherited.sha256)" -eq 2
sha256sum --strict -c inherited.sha256 > inherited.check

manifests=("$prior/capture/manifest.json" "$source_finish/capture-combined/manifest.json" "$negator/capture/manifest.json")
sha256sum "$pieces" "${manifests[@]}" > packet-sources.sha256
sha256sum --strict -c packet-sources.sha256 > packet-sources.check
(
  cd "$capture"
  shopt -s nullglob
  seals=(*.sha256)
  test "${#seals[@]}" -ge 3
  sha256sum --strict -c "${seals[@]}"
) > capture.check
jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > script-index.json
jq -n --slurpfile scripts script-index.json '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id|
  {id:$id,script:$scripts[0][$id],transcript:.}]' \
  "$capture"/transcripts/*.json > transport.json
jq -e '.|type=="array" and length==28416' "$capture/prior-rows.json" > prior-rows.check
jq -se 'map(.turn_occurrences|length) as $counts | length==3 and ($counts[1]==8) and
  all(.[]; (.turn_occurrences|length)>0 and all(.turn_occurrences[]; .bare==0 and .leading_space==0))' \
  "$capture/train-overlap.json" "$capture/train-opening-overlap.json" "$capture/train-value-overlap.json" > training.check
jq -e --argjson script_count "$(jq length script-index.json)" \
  --slurpfile references "$capture/reference-final.json" --slurpfile sources "$capture/source-spans.json" \
  --slurpfile manifest "$capture/manifest.json" --slurpfile actions "$capture/action-annotations.json" \
  --slurpfile transport transport.json --slurpfile ordinary "$capture/ordinary-replies.json" \
  --slurpfile orders "$capture/order-annotations.json" --slurpfile prior "$capture/prior-rows.json" \
  --slurpfile pieces "$pieces" -f packet.jq "$strict" > packet-checked.json

if [[ ${1:-} == packet-only ]]; then exit 0; fi
test -x "$candidate"
(
  cd "$writer"
  sha256sum --strict -c CANDIDATE.sha256
  (cd calibration && sha256sum --strict -c calibration.sha256 inputs.sha256)
) > candidate.check
for arm in source-finish first-neutral first-role first-inverted first-job first-home first-stored; do
  cmp "$writer/calibration/$arm.json" "$prior/writer/calibration/$arm.json"
  printf '%s byte-identical\n' "$arm"
done > calibration-frozen-parity.check
(
  prior_source="$prior/writer/source"
  current_source="$writer/source"
  status=0
  diff -qr "$prior_source" "$current_source" > writer-source-delta.check || status=$?
  test "$status" -eq 1
  sed -n -e "s|^Files $prior_source/\(.*\) and .* differ$|\1|p" \
    -e "s|^Only in $current_source/\(.*\): \(.*\)$|\1/\2|p" \
    writer-source-delta.check | LC_ALL=C sort > writer-source-paths.txt
  diff -u - writer-source-paths.txt <<'PATHS'
crates/uor-r4-discrete/src/conjunction.rs
crates/uor-r4-discrete/src/instruction_first_role.rs
crates/uor-r4-discrete/src/persistent_cursor_diagnostic.rs
crates/uor-r4-discrete/src/role_handoff.rs
crates/uor-r4-discrete/src/third_period.rs
docs/labs/question-causal-state/direct-retry/main.rs
PATHS
  cmp "$prior_source/crates/uor-r4-discrete/src/instruction_token_pieces.rs" \
    "$current_source/crates/uor-r4-discrete/src/instruction_token_pieces.rs"
  cat writer-source-paths.txt
) > writer-source-review.check
sha256sum "$predecessor" "$candidate" "$artifact" "$strict" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-inputs.check
