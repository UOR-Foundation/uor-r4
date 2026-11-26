#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
control=$(realpath "${1:?sealed ordinary control grades}")
learned=$(realpath "${2:?sealed ordinary learned grades}")
out=$(realpath -m "${3:?new compact output}")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
(cd "$control" && sha256sum --quiet --strict -c SHA256SUMS)
(cd "$learned" && sha256sum --quiet --strict -c SHA256SUMS)
mkdir "$out"
jq -s '[(.[0].lanes[],(.[1].lanes[]|select(.arm!="native")))|
  {arm,cohort,all:(.all|del(.first_error_reasons,.returned_error_reasons)),
   pairs,quartets,delta_native,paired_intervention}]' \
    "$control/summary.json" "$learned/summary.json" > "$out/ordinary.json"
jq -e 'length==30 and (map([.arm,.cohort])|unique|length)==30 and
  all(.[]; .all.issued==(if .cohort=="dev" then 512 elif .cohort=="natural" then 128 else 16 end)
    and .all.reached<=.all.issued and .all.genuine_history<=.all.issued)' "$out/ordinary.json" >/dev/null
for cohort in dev natural; do
    for arm in native correct scope-swap role-swap pending-swap invalid learned-scope learned-first-role learned-pending learned; do
        case "$arm" in learned*) grades=$learned ;; *) grades=$control ;; esac
        jq -nc --slurpfile native "$control/native/$cohort.json" --slurpfile candidate "$grades/$arm/$cohort.json" \
            -f "$here/readout.jq"
    done | jq -s . > "$out/first-error-$cohort.json"
    for arm in native correct learned-scope learned-first-role learned-pending learned; do
        case "$arm" in learned*) grades=$learned ;; *) grades=$control ;; esac
        # Two preflight examples, plus the first natural row for each polarity.
        jq -c --arg cohort "$cohort" 'if $cohort=="dev" then
          map(select(.id|startswith("e74b0d7b73b13469") or startswith("ce3cc2d")))
          else [first(.[]|select(.expected_scope=="take")),first(.[]|select(.expected_scope=="defer"))] end |
          if length!=2 then error("expected both example polarities") else .[] end |
          {arm,cohort,id,expected_scope,role,horizon,observed_scope,genuine_history,retry,
           correct_binding:.original_bound_locations_exact,fields:.bound.fields,
           expected_first_source:.returned.first_registered_source,actual_first_source:.returned.first_original_copy,
           release:.returned.boundary.chosen,verified_third:.returned.boundary.verified_third,
           first_error:.first.first_wrong,returned_error:.returned.first_wrong,
           returned_ids:.returned.ids,returned_stop:.second_turn.stop,original_grounded_eos_exact,
           original_defer_eos_exact,literal_eos_exact:.returned.exact_through_eos}' "$grades/$arm/$cohort.json"
    done | jq -s . > "$out/examples-$cohort.json"
done
# Keep the artifact tokenizer's literal spellings alongside example error IDs.
source "$(dirname "$control")/panel-input/predecessor-paths.sh"
jq -s '[.[][] | if has("grounded") then
      (.grounded,.excluded).first_token_confusions[]?.value | .expected,.actual
    else (.first_error,.returned_error) | .expected_id,.actual_id end] |
    map(select(.!=null))|unique' "$out"/first-error-*.json "$out"/examples-*.json > "$out/error-ids.json"
jq --slurpfile ids "$out/error-ids.json" '[.model.vocab|to_entries[] |
    select(.value as $word | $ids[0]|index($word))|{id:.value,piece:.key}]|sort_by(.id)' \
    "$codec" > "$out/error-pieces.json"
sha256sum "$control/SHA256SUMS" "$learned/SHA256SUMS" "$codec" "$here/readout.jq" "$0" > "$out/inputs.sha256"
(cd "$out" && sha256sum *.json inputs.sha256 > SHA256SUMS)
