#!/usr/bin/env bash
set -euo pipefail
historical=$(realpath "${1:?historical experiment root}")
candidate=$(realpath "${2:?authenticated historical home results}")
out=$(realpath -m "${3:?new challenge output directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$out"
jq -ce '[.[0]|select(.baseline.passes[0].is_witness.outcome=="accepted")] | select(length==1)' "$candidate" > sample.json
id=$(jq -er '.[0].id' sample.json)
jq --arg id "$id" '[.[]|select(.id==$id)]' "$historical/capture/reference-final.json" > gold.json
jq --arg id "$id" '{rows:[.rows[]|select(.id==$id)]}' "$historical/capture/home-writer-input.json" > wire.json
grade() {
  jq -e --arg mode authenticated --slurpfile gold gold.json --slurpfile writer wire.json \
    -f "$recipes/readback.jq" "$1"
}
grade sample.json > sample-grade.json
jq -e '.[0] | .passes[0].target.ordinal as $target | .retry and .passes[0].target.proof!=null and
   (.passes[0].retry_reasons|length)>0 and
   all(.passes[0].retry_reasons[]; .ordinal!=$target)' sample-grade.json > positive.check
reject() {
  local name="$1" edit="$2" reason="$3"
  jq "$edit" sample.json > "$name.json"
  if grade "$name.json" > "$name.out" 2> "$name.err"; then
    echo "Accepted forged $name trace" >&2
    exit 1
  fi
  rg -F "$reason" "$name.err" > "$name.check"
}
reject wrong-source '.[0].baseline.passes[0].is_witness.presented_source=10' 'authenticated address was not physically presented'
reject wrong-witness-token '.[0].baseline.passes[0].is_witness.presented_token=1541' 'authenticated address was not physically presented'
reject corrupt-physical-read '
  .[0].baseline.passes[0] |= (.job_is.event.index as $i | .steps[$i].raw[21]=10)' 'raw integer source/cursor mismatch'
reject wrong-row '
  .[0].baseline.passes[0] |= (.is_witness.candidate_event as $i | .miss_events[$i].history[0]=1)' 'independent miss resolution or discard mismatch'
reject wrong-boundary '
  .[0].baseline.passes[0].form_order.event.assistant_sentence[1] += 1' 'independent miss resolution or discard mismatch'
reject erased-retry '.[0].baseline.passes[0].is_witness.retry_event_ordinals=[]' 'policy or retry evidence mismatch'
sha256sum "$recipes/challenge.sh" *.check *.json *.err > CHALLENGE.sha256
sha256sum -c CHALLENGE.sha256 >/dev/null
