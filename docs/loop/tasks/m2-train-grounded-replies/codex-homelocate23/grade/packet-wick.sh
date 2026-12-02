#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?run root}")
stage=$(realpath "${2:?new preflight directory}")
capture="$root/capture"
store=$(dirname "$root")
prior="$store/20261123-codex-homevalue/writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
d11_hash=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
pieces_hash=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
prior_hash=749e31f2c9efb9c62b657b295cf746160cfc38993e8b23b3cdeaf311484bb86a
tokenizer_hash=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
reader_hash=9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b

cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
printf '%s  %s\n' "$prior_hash" "$prior" "$d11_hash" "$d11" "$pieces_hash" "$pieces" > "$stage/inherited.sha256"
sha256sum --strict -c "$stage/inherited.sha256" > "$stage/inherited.check"
(
  cd "$capture"
  sha256sum --strict --quiet -c SEAL-ROOTS.sha256 CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 \
    REFERENCES.sha256 WITNESSES.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
  blind=$(cat blind-seal.utc)
  start=$(cat capture-start.utc)
  end=$(cat capture-end.utc)
  [[ $blind < $start || $blind == "$start" ]]
  [[ $start < $end ]]
  test "$(grep -cx true training-novelty.check)" -eq 3
  test ! -s verify.stderr
  printf '%s\n' 'Verified nested capture seals, stock chronology, strict packet and novelty receipts.'
) > "$stage/capture.check"
jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > "$stage/scripts.json"
jq -n --slurpfile scripts "$stage/scripts.json" '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' "$capture"/transcripts/*.json > "$stage/transport.json"
awk 'NF!=4 || $2!="exit" || $3!="status:" || $4!="0" {exit 1} {print $1}' "$capture/exits.txt" |
  sort > "$stage/stock-ids.txt"
jq -r '.[].id' "$stage/transport.json" | sort | cmp - "$stage/stock-ids.txt"

args=(--arg d11 "$d11_hash" --arg tokenizer "$tokenizer_hash" --arg reader "$reader_hash"
      --slurpfile refs "$capture/reference-with-history.json" --slurpfile spans "$capture/source-spans.json"
      --slurpfile conditions "$capture/conditions.json" --slurpfile transport "$stage/transport.json"
      --slurpfile pieces "$pieces" -f packet.jq)
strict="$capture/home-writer-input.json"
blind="$capture/blind-writer-input.json"
jq -ec --slurpfile blind "$blind" "${args[@]}" "$strict" > "$stage/packet.json"
jq -ec --slurpfile values "$capture/value-addresses.jsonl" --slurpfile pieces "$pieces" '
  ($values|INDEX(.id)) as $value |
  select(($values|length)==length and ($value|keys)==(map(.id)|sort) and all(.[]; . as $row |
    $value[.id] as $v |
    .sources.job as [$j,$jp] | .sources.home as [$h,$hp] |
    [$v.prior_user_bounds,$v.current_user_bounds,$v.assistant_live,$v.first_differing_offset]==
       [.prior_user,.current_user,.auth_address,1] and
    $v.token==.prompt[$j] and $v.token==.prompt[$h] and
    $v.piece==($pieces[0][$v.token]|implode) and
    $v.job=={address:$j,period:$jp,ids:.prompt[$j:$jp],at_divergence:.prompt[$j+1]} and
    $v.home=={address:$h,period:$hp,ids:.prompt[$h:$hp],at_divergence:.prompt[$h+1]})) |
  {rows:length,distinct_physical_addresses:length,diverge_at_offset_one:length,
   token_census:([.[]|.prompt[.sources.home[0]]]|group_by(.)|map({token:.[0],rows:length}))}
' "$stage/packet.json" > "$stage/value-source-summary.json"
jq -ec --slurpfile witness "$capture/live-addresses.jsonl" --slurpfile pairs "$capture/matched-pairs.jsonl" '
  def pair_ids($axis): group_by(.[$axis]) | map(map(.id)|sort)|sort;
  def witness_pairs($axis): $pairs | map(select(.dimension==$axis)|[.members[].id]|sort)|sort;
  def per_place: group_by(.home_placement)|map({placement:.[0].home_placement,rows:length,
    absolute:(map(.sources.home[0])|unique),relative:(map(.home_relative_start)|unique),
    nondeclaration_live_tokens:(map((.rival_addresses|length)-1)|unique)});
  ($witness|INDEX(.id)) as $w |
  (map(select(.home_placement=="standard"))|pair_ids("order_pair")) as $order_pairs |
  (map(select(.home_placement_pair!=null))|pair_ids("home_placement_pair")) as $location_pairs |
  select(length==720 and ($w|keys)==(map(.id)|sort) and
  all(.[]; $w[.id] as $record |
    [$record.assistant_bounds,$record.assistant_live,$record.current_user_bounds,
      $record.current_user_live,$record.token]==[.assistant,.auth_address,.current_user,.rival_addresses,2097] and
    (.rival_addresses|length)>1) and
  $order_pairs==witness_pairs("opening_order") and ($order_pairs|length)==288 and
  pair_ids("terminal_pair")==witness_pairs("terminal_instruction") and (pair_ids("terminal_pair")|length)==360 and
  $location_pairs==witness_pairs("home_location") and ($location_pairs|length)==144 and (per_place|map(.placement))==
    ["after_clauses","before_opening","between_clauses","standard"]) |
  {rows:length,stop:map(select(.terminal=="stop"))|length,continuation:map(select(.terminal=="home"))|length,
   unique_authenticated_sources:map(.auth_address)|unique,unique_rival_addresses:map(.rival_addresses[-1])|unique,
   distinct_original_equal_token_addresses:length,
   shared_entry_tokens:[.[] | .prompt[.sources.home[0]]]|unique,
   literal_captured_exact:map(select(.ordinary_exact))|length,terminal_pairs:pair_ids("terminal_pair")|length,
   order_pairs:($order_pairs|length),location_pairs:($location_pairs|length),placement_census:per_place}
' "$stage/packet.json" > "$stage/packet-summary.json"

jq --slurpfile packet "$stage/packet.json" '.rows[0].prompt[$packet[0][0].auth_address]=315' \
  "$strict" > "$stage/wrong-history.json"
jq 'del(.rows[].home_entry_start)' "$stage/wrong-history.json" > "$stage/wrong-history-blind.json"
if jq -ec --slurpfile blind "$stage/wrong-history-blind.json" "${args[@]}" "$stage/wrong-history.json" \
    > "$stage/wrong-history.out" 2> "$stage/wrong-history.stderr"; then
  echo 'Independent packet accepted a changed actual-history token' >&2
  exit 1
fi
grep -F 'actual assistant history or role fences disagree' "$stage/wrong-history.stderr" > "$stage/packet-corruption.check"

jq '.rows[0].home_entry_start=.rows[0].job_entry_start' \
  "$strict" > "$stage/wrong-declaration.json"
if jq -ec --slurpfile blind "$blind" "${args[@]}" "$stage/wrong-declaration.json" \
    > "$stage/wrong-declaration.out" 2> "$stage/wrong-declaration.stderr"; then
  echo 'Independent packet accepted the original job address as the home declaration' >&2
  exit 1
fi
grep -F 'declaration, value or period does not match the original text' "$stage/wrong-declaration.stderr" >> "$stage/packet-corruption.check"

jq --slurpfile strict "$strict" '.rows[0].home_entry_start=$strict[0].rows[0].home_entry_start' \
  "$blind" > "$stage/leaked-offset.json"
if jq -ec --slurpfile blind "$stage/leaked-offset.json" "${args[@]}" "$strict" \
    > "$stage/leaked-offset.out" 2> "$stage/leaked-offset.stderr"; then
  echo 'Independent packet accepted a blind row containing an answer offset' >&2
  exit 1
fi
grep -F 'strict ordinary transport, actual assistant history or role fences disagree' \
  "$stage/leaked-offset.stderr" >> "$stage/packet-corruption.check"
