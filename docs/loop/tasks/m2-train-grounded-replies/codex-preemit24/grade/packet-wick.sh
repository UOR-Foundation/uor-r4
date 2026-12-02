#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?sealed Wick root}")
out=$(realpath -m "${2:?new input check directory}")
mkdir "$out"
cd "$root/grade"
store=$(dirname "$root")
c="$root/capture"
p="$store/20261122-codex-negator-action/audit/token-pieces.json"
(cd "$c" && sha256sum --strict --quiet -c SEAL-ROOTS.sha256 CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 frozen-inputs.sha256 token-pieces.sha256 predecessor.sha256 prior-manifests.sha256 &&
  test "$(rg -cx true training-novelty.check)" -eq 2 && test ! -s verify.stderr &&
  jq -e '.prior_rows>0 and [.common_values,.common_full_turns,.common_ids]==[[],[],[]]' prior-overlap.json)
jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' "$c"/scripts/*.json > "$out/scripts.json"
jq -n --slurpfile scripts "$out/scripts.json" '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' "$c"/transcripts/*.json > "$out/transport.json"
awk 'NF!=4 || $2!="exit" || $3!="status:" || $4!="0" {exit 1} {print $1}' "$c/exits.txt" | sort > "$out/stock-ids"
jq -r '.[].id' "$out/transport.json" | sort | cmp - "$out/stock-ids"
packet() {
  jq -nec --arg d11 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 \
    --arg tokenizer a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 \
    --arg reader 9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b \
    --slurpfile pieces "$p" --slurpfile manifest "$c/manifest.json" --slurpfile conditions "$c/conditions.json" \
    --slurpfile reference "$c/reference-with-history.json" --slurpfile pairs "$c/matched-pairs.jsonl" \
    --slurpfile spans "$1" --slurpfile blind "$2" --slurpfile transport "$3" -f "$store/20261123-codex-openis/grade/packet.jq"
}
blind="$c/blind-writer-input.json"
spans="$c/source-spans.json"
packet "$spans" "$blind" "$out/transport.json" > "$out/packet.json"
jq '.rows[0].home_entry_start=5' "$blind" > "$out/leaked.json"
jq '.[0].home.entry_start=.[0].foil.entry_start' "$spans" > "$out/wrong-source.json"
jq '.[0].transcript.turns[1].prompt_ids[(.[0].transcript.turns[0].prompt_ids|length)]=315' "$out/transport.json" > "$out/history.json"
for check in leak wrong-source history; do
  span_input="$spans"
  blind_input="$blind"
  transport_input="$out/transport.json"
  case "$check" in
    leak) blind_input="$out/leaked.json" ;;
    wrong-source) span_input="$out/wrong-source.json" ;;
    history) transport_input="$out/history.json" ;;
  esac
  if packet "$span_input" "$blind_input" "$transport_input" > /dev/null 2> "$out/$check.stderr"; then exit 1; fi
  rg -o 'stock transcript, role tape or blind input disagreement|invalid source bounds, trailing equal-token rival or matched condition' "$out/$check.stderr"
done
jq -ec '{rows:length,pairs:(group_by(.pair)|length),actual_source_bounds_verified:true,
  distinct_fact_blocks:(map(.fact)|unique|length),identical_first_piece_distinct_tails:length,
  ordinary_text_exact:(map(select(.ordinary_exact))|length)}' "$out/packet.json"
labels="$c/original-openers.json"
jq -e --slurpfile labels "$labels" -f "$store/20261123-codex-openis/grade/opener-packet.jq" "$out/packet.json"
jq '.[0].is_at=.[0].neutral_is_at' "$labels" > "$out/swapped-openers.json"
if jq -e --slurpfile labels "$out/swapped-openers.json" -f "$store/20261123-codex-openis/grade/opener-packet.jq" "$out/packet.json"; then exit 1; fi
echo 'correct successor, neutral rival and address-swap sensitivity checked'
jq -e --slurpfile labels "$labels" -f original-sources.jq "$out/packet.json"
jq '.[0].assistant_live_at=.[0].user_live_at' "$labels" > "$out/swapped-live.json"
if jq -e --slurpfile labels "$out/swapped-live.json" -f original-sources.jq "$out/packet.json"; then exit 1; fi
echo 'rejected equal-token user substitution for original assistant successor'
jq -e --slurpfile labels "$labels" -f endpoint-sources.jq "$out/packet.json"
jq '.[0].assistant_in_at=.[0].user_in_at' "$labels" > "$out/swapped-in.json"
if jq -e --slurpfile labels "$out/swapped-in.json" -f endpoint-sources.jq "$out/packet.json"; then exit 1; fi
echo 'reconstructed assistant endpoint, following token, distinct user in and both complete value intervals'
extra="$c/post-home-boundary.json"
jq -e --slurpfile labels "$extra" -f boundary.jq "$out/packet.json"
jq '.[0].after_first_home_step+=1' "$extra" > "$out/shifted-boundary.json"
if jq -e --slurpfile labels "$out/shifted-boundary.json" -f boundary.jq "$out/packet.json"; then exit 1; fi
echo 'authenticated first home suffix position, expected token, command and wrong job source'
labels="$c/counterpart-map.json"
jq -ce --slurpfile labels "$labels" --slurpfile words "$p" -f counterparts.jq "$out/packet.json" > "$out/paired.json"
jq '.[0].counterpart_id=.[0].id' "$labels" > "$out/self-pair.json"
if jq -e --slurpfile labels "$out/self-pair.json" --slurpfile words "$p" -f counterparts.jq "$out/packet.json" > /dev/null 2>"$out/self-pair.stderr"; then exit 1; fi
rg -o 'counterpart, terminal clause, source tape or actual divergence disagreement' "$out/self-pair.stderr"
cp "$out/paired.json" "$out/packet.json"
(cd "$c" && sha256sum --strict --quiet -c WITNESSES.sha256)
jq -e --slurpfile live "$c/current-instruction-prompts.json" --slurpfile opposite "$c/opposite-instruction-prompts.json" -f sidecars.jq "$out/packet.json"
jq '.rows[0].prompt=.rows[1].prompt' "$c/opposite-instruction-prompts.json" > "$out/unpaired.json"
if jq -e --slurpfile live "$c/current-instruction-prompts.json" --slurpfile opposite "$out/unpaired.json" -f sidecars.jq "$out/packet.json" > /dev/null; then exit 1; fi
echo 'both blind sidecars bound to full original and distinct ordinary counterpart role tapes; rejected unpaired donor'
jq -ce -f witness-packet.jq "$out/packet.json" > "$out/witness-packet.json"
cp "$out/witness-packet.json" "$out/packet.json"
