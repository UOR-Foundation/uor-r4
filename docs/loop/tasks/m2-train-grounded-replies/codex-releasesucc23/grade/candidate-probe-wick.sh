#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
exe=$(realpath "${2:?sealed candidate executable}")
store=$(dirname "$root")
previous="$store/20261123-codex-uniqueoperands"
raw="$previous/results"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
prior="$previous/writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
cd "$root/grade"
test ! -e candidate-probe.inputs.sha256
test ! -e candidate-probe.check
stage=$(mktemp -d "$PWD/candidate-probe.XXXXXX")
(cd "$previous/grade" && sha256sum --strict --quiet -c FIT.sha256)
(cd "$raw" && awk '$2=="unique.json"' raw.sha256 | sha256sum --strict -c -)
jq -ec --slurpfile packet "$previous/grade/packet.json" -f probe-select.jq \
  "$raw/unique.json" > "$stage/selection.json"
jq -c --slurpfile selected "$stage/selection.json" '
  ($selected[0]|INDEX(.id)) as $ids |
  .rows |= map(select($ids[.id]!=null))' "$previous/capture/home-writer-input.json" > "$stage/input.json"
jq -c --slurpfile strict "$stage/input.json" '
  ($strict[0].rows|INDEX(.id)) as $ids |
  .cases |= map(select($ids[.id]!=null))' "$previous/grade/packet.json" > "$stage/packet.json"
"$prior" "$d11" pending-opening-owner-unique both "$stage/input.json" > "$stage/prior.raw.json"
arms=(baseline block handoff both wrong address)
modes=(pending-opening-owner-unique pending-release-block pending-release-handoff pending-release-both pending-release-wrong pending-release-address)
files=()
for i in "${!arms[@]}"; do
  arm=${arms[$i]}
  receipt="$stage/$arm.raw.json"
  "$exe" "$d11" "${modes[$i]}" both "$stage/input.json" > "$receipt"
  files+=("$stage/$arm.json")
  jq -ec -L . --arg arm "$arm" --slurpfile packet "$stage/packet.json" --slurpfile pieces "$pieces" \
    -f score.jq "$receipt" > "$stage/$arm.json"
done
cmp "$stage/prior.raw.json" "$stage/baseline.raw.json"
join=(jq -esc -L . --slurpfile packet "$stage/packet.json" -f join.jq)
"${join[@]}" "${files[@]}" > "$stage/joined.json"
jq -e --slurpfile selected "$stage/selection.json" '
  (.cases|INDEX(.id)) as $cases |
  ([ $selected[0][]|select(.fixture=="held_verified_false") |
     $cases[.id].arms.both[-1] as $arm |
     select($arm.release.decision=="verified_false" and $arm.consumed==null and
            ($arm.release.applied_destination or $arm.release.receipt.destination.status=="stock_kept")) |
     {id,carrier,terminal,native_truth,applied_truth,read,destination:$arm.release.receipt.destination.status}
   ]) as $held |
  (.controls | {crossed,preserved_passing,accepted_repeat,refused_same_token,stop,home,unresolved}|map_values(length)) +
  {typed_veto_same_address:([.cases[].arms.block[]|select(.release.veto_reselected_address)]|length),
   address_veto_displaced:([.cases[].arms.address[]|select(.release.veto_displaced)]|length)} as $coverage |
  if ($held|length)==4 and all($coverage[]; .>0) then
    {coverage:$coverage, verified_false_held:$held}
  else error("Unexercised candidate control: "+({held:$held,coverage:$coverage}|tostring)) end
' "$stage/joined.json" > "$stage/check"
jq '.[0].arms[0].prefix.steps[0].incoming_cursor=99999' "$stage/block.json" > "$stage/bad-prefix.json"
files[1]="$stage/bad-prefix.json"
if "${join[@]}" "${files[@]}" > "$stage/bad-prefix.out" 2> "$stage/bad-prefix.stderr"; then
  echo 'Accepted a changed pre-gate cursor' >&2
  exit 1
fi
grep -F 'Common pre-gate path or selector changed' "$stage/bad-prefix.stderr" > "$stage/corruption.check"
sha256sum "$exe" "$prior" "$d11" "$previous/grade/FIT.sha256" "$raw/raw.sha256" \
  "$stage/selection.json" "$stage/input.json" "$stage/packet.json" "$stage"/*.raw.json "$stage/joined.json" \
  "$stage/bad-prefix.json" "$stage/bad-prefix.stderr" "$stage/corruption.check" > candidate-probe.inputs.sha256
cp "$stage/check" candidate-probe.check
cp "$stage/corruption.check" candidate-probe-corruption.check
cat candidate-probe.check candidate-probe-corruption.check
