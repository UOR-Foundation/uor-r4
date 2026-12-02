#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?new residence reader Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
capture="$root/capture"
writer="$root/writer"
prior="$store/20261123-codex-homelocate"
prior_writer="$prior/writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
d11_hash=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
pieces_hash=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
prior_hash=d0aba228773e960c483276af3ef52e7b41c6e165c5bd43ca0f07f859649939ad
tokenizer_hash=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
reader_hash=9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b
prior_bin="$prior_writer/target/release/direct-retry-writer"
candidate="$writer/target/release/direct-retry-writer"

printf '%s  %s\n' "$d11_hash" "$d11" "$pieces_hash" "$pieces" "$prior_hash" "$prior_bin" > "$stage/inherited.sha256"
sha256sum --strict -c "$stage/inherited.sha256" > "$stage/inherited.check"
(
  cd "$capture"
  sha256sum --strict --quiet -c SEAL-ROOTS.sha256 CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 \
    frozen-inputs.sha256 token-pieces.sha256 predecessor.sha256 prior-manifests.sha256
  [[ ! $(cat blind-seal.utc) > $(cat capture-start.utc) && $(cat capture-start.utc) < $(cat capture-end.utc) ]]
  test "$(rg -cx true training-novelty.check)" -eq 2
  test ! -s verify.stderr
  jq -e '.prior_rows>0 and [.common_values,.common_full_turns,.common_ids]==[[],[],[]]' prior-overlap.json >/dev/null
  printf '%s\n' 'Nested seals, source packet chronology, both training-novelty scans and prior-capture exclusion checked.'
) > "$stage/capture.check"
(
  cd "$prior/grade"
  sha256sum --strict --quiet -c FIT.sha256
)
(
  cd "$writer"
  sha256sum --strict --quiet -c CANDIDATE.sha256 predecessor.sha256 source-tree.sha256
  (cd finite && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
  cmp changed-paths.txt <(printf '%s\n' 'crates/uor-r4-discrete/src/home_entry.rs' 'docs/labs/question-causal-state/direct-retry/main.rs')
  for path in pending_home_value.rs pending_action.rs role_handoff.rs fourth_home.rs persistent_cursor_diagnostic.rs instruction_carry.rs; do
    cmp "$prior_writer/source/crates/uor-r4-discrete/src/$path" "source/crates/uor-r4-discrete/src/$path"
    printf 'Unchanged downstream source %s\n' "$path"
  done
  diff -u <(sed -n '/^pub fn valid_home_entry(/,/^}/p' "$prior_writer/source/crates/uor-r4-discrete/src/home_entry.rs") \
    <(sed -n '/^pub fn valid_home_entry(/,/^}/p' 'source/crates/uor-r4-discrete/src/home_entry.rs')
  jq -ec 'select(.historical.legacy_streams_byte_identical and .historical.oracle_matches_old_supplied_bytes and .relabeled_id_parity) | .fixture | select(.relation_matches_supplied_without_receipt and
     any(.admitted[];.id=="finite-canonical" and .initial_home_physical) and
     any(.admitted[];.id=="finite-possessive" and .initial_home_physical==false)
     and any(.statuses[];.status=="ambiguous") and any(.statuses[];.status=="missing")) |
     {cases,relation_matches_supplied_without_receipt,admitted,statuses}' finite/finite-check.json
  printf '%s\n' 'Reviewed scope for literal, relation and supplied intake and compared the inherited live-in source guard.'
) > "$stage/source.check"

jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > "$stage/scripts.json"
jq -n --slurpfile scripts "$stage/scripts.json" '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' "$capture"/transcripts/*.json > "$stage/transport.json"
awk 'NF!=4 || $2!="exit" || $3!="status:" || $4!="0" {exit 1} {print $1}' "$capture/exits.txt" |
  sort > "$stage/stock-ids.txt"
jq -r '.[].id' "$stage/transport.json" | sort | cmp - "$stage/stock-ids.txt"

strict="$capture/home-writer-input.json"
blind="$capture/blind-writer-input.json"
negative="$capture/blind-negative-input.json"
args=(--arg d11 "$d11_hash" --arg tokenizer "$tokenizer_hash" --arg reader "$reader_hash"
  --slurpfile manifest "$capture/manifest.json" --slurpfile conditions "$capture/conditions.json"
  --slurpfile positive_ref "$capture/reference-with-history.json"
  --slurpfile negative_ref "$capture/negative-reference-with-history.json"
  --slurpfile negative "$negative" --slurpfile pieces "$pieces" -f packet.jq)
packet() {
  jq -nec "${args[@]}" --slurpfile strict "$1" --slurpfile blind "$2" --slurpfile transport "$3"
}
packet "$strict" "$blind" "$stage/transport.json" > "$stage/packet.json"
jq -ec --slurpfile spans "$capture/source-spans.json" --slurpfile pairs "$capture/matched-pairs.jsonl" \
  --slurpfile conditions "$capture/conditions.json" '
  ($spans[0]|INDEX(.id)) as $s |
  ($conditions[0]|INDEX(.id)) as $c |
  length as $rows |
  if ($s|keys)==(map(.id)|sort) and ($spans[0]|length)==$rows and
    (group_by(.terminal_pair)|map(map(.id)|sort)|sort)==($pairs|map([.members[].id]|sort)|sort) and
    all(.[]; . as $w | $s[.id] as $sp | $c[.id] as $co |
      [.job,.home.value_start,.home.value_end,.foil.value_start,.foil.value_end,.frozen_gate_eligible,.current_user]
      ==[[$sp.job.entry_start,$sp.job.period_at],$sp.home.entry_start,$sp.home.period_at,
         $sp.foil.entry_start,$sp.foil.punctuation_at,$co.frozen_supplied_admissible,$co.current_user])
  then
    {rows:$rows,positive:(map(select(.home!=null))|length),negative:(map(select(.home==null))|length),
     terminal_pairs:(group_by(.terminal_pair)|length),
     independent_sources_match:true,ordinary_exact_through_eos:(map(select(.ordinary_exact))|length),
     distinct_assistant_witnesses:(map(.assistant_live)|unique),unique_value_starts:(map(.home.value_start)|unique),
     assertion_gate:(map(select(.home!=null))|group_by([.assertion,.frozen_gate_eligible])|
       map({assertion:.[0].assertion,old_gate:.[0].frozen_gate_eligible,rows:length})),
     total_positive_foil:(map(select(.home!=null and .foil!=null))|length)}
  else error("independent source bounds or pair census disagrees with sealed capture") end
' "$stage/packet.json" > "$stage/preflight.json"
jq --slurpfile s "$strict" '.rows[0].home_entry_start=$s[0].rows[0].home_entry_start' "$blind" > "$stage/leaked.json"
jq '.[0].transcript.turns[1].prompt_ids[(.[0].transcript.turns[0].prompt_ids|length)]=315' \
  "$stage/transport.json" > "$stage/phony-history.json"
jq '.rows[0].home_entry_start=.rows[0].job_entry_start' "$strict" > "$stage/phony-source.json"
for defect in leak history wrong_source; do
  defect_strict=$strict
  defect_blind=$blind
  defect_transport=$stage/transport.json
  case "$defect" in
    leak) defect_blind=$stage/leaked.json ;;
    history) defect_transport=$stage/phony-history.json ;;
    wrong_source) defect_strict=$stage/phony-source.json ;;
  esac
  if packet "$defect_strict" "$defect_blind" "$defect_transport" > "$stage/$defect.stdout" 2> "$stage/$defect.stderr"; then
    printf 'Independent packet accepted %s defect.\n' "$defect" >&2
    exit 1
  fi
  rg -o 'mismatched stock transport, original role fences, actual assistant history or blind row|incorrect assertion, equal-token foil, current-user span or matched command' \
    "$stage/$defect.stderr" >> "$stage/packet-corruption.check"
done
bash calibration-wick.sh "$stage/calibration" "$PWD/score.jq" "$prior" > "$stage/calibration.check"

# Publish the manifest only after the checks above have passed.
sha256sum "$prior_bin" "$candidate" "$d11" "$strict" "$blind" "$negative" \
  "$root/analysis/dispatch-wick.sh" > "$stage/dispatch-inputs.sha256"
sha256sum "$capture/SEAL-ROOTS.sha256" "$writer/CANDIDATE.sha256" > "$stage/capture-and-writer.sha256"
sha256sum --strict --quiet -c "$stage/dispatch-inputs.sha256" "$stage/capture-and-writer.sha256"
date -u +%FT%T.%NZ > "$stage/FIT.utc"
receipts=(inherited.sha256 inherited.check capture.check source.check packet.json preflight.json packet-corruption.check
  calibration.check dispatch-inputs.sha256 capture-and-writer.sha256 FIT.utc)
for file in "${receipts[@]}"; do cp "$stage/$file" "$file"; done
sha256sum FIT.md preflight-wick.sh calibration-wick.sh grade-wick.sh score.jq summary.jq packet.jq \
  "${receipts[@]}" > "$stage/FIT.sha256"
sha256sum --strict --quiet -c "$stage/FIT.sha256"
chmod a-w "${receipts[@]}" "$stage/FIT.sha256"
ln "$stage/FIT.sha256" FIT.sha256
