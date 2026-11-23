#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
cd "$root/grade"
test ! -e grade-finite.check
test ! -e grade-finite-inputs.sha256
stage=$(mktemp -d "$PWD/grade-finite.XXXXXX")
jq -n -f release-fixture.jq > "$stage/fixture.json"
score=(jq -ec -L . -f release-finite.jq)
"${score[@]}" "$stage/fixture.json" > "$stage/finite.json"
jq -e '[.[].applied_destination]==[true,true,false,false,false,false] and
  [.[].veto]==[true,false,true,false,true,false] and
  [.[].foil_rejected]==[false,false,true,false,false,false] and
  .[-1].raw_crossing and (.[-1].crossing|not)' "$stage/finite.json" >/dev/null
check_rejection() {
  local name=$1
  local filter=$2
  local message=$3
  jq "$filter" "$stage/fixture.json" > "$stage/$name.json"
  if "${score[@]}" "$stage/$name.json" > "$stage/$name.out" 2>"$stage/$name.stderr"; then
    echo "Accepted malformed release fixture: $name" >&2
    exit 1
  fi
  grep -F "$message" "$stage/$name.stderr" >/dev/null
  printf '%s\n' "Rejected $name: $message"
}
{
  printf '%s\n' 'Independent release fixtures exercised veto, destination, both, wrong address, unresolved and protected retention.'
  check_rejection bad-crossing '.[0].current.release_successor.stock.source-=1' 'Initial stock lookup'
  check_rejection authentic-as-foil '.[2].current.release_successor.destination.proposed_source=2' 'same-token foil'
  check_rejection wrong-as-authentic '.[0].current.release_successor.destination.expected_source=5 |
    .[0].current.release_successor.destination.proposed_source=5' 'same-token foil'
  check_rejection unresolved-veto '.[3].current.release_successor.block_applied=true' 'Veto request'
  check_rejection protected-fact-veto '.[5].current.release_successor.stock_crossing=true' 'period+1'
  check_rejection final-source-corruption '.[5].current.release_successor.final.source=1' 'Final source address'
} > "$stage/check"
sha256sum "$stage/fixture.json" "$stage/finite.json" "$stage"/*.stderr > grade-finite-inputs.sha256
cp "$stage/check" grade-finite.check
cat grade-finite.check
