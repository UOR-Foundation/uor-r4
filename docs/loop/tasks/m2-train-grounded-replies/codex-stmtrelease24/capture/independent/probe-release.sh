#!/usr/bin/env bash
set -euo pipefail
base=$(cd "$(dirname "$0")" && pwd)
grade=$(cd "${1:?common grader directory}" && pwd)
out="${2:?new release probe}"
mkdir "$out"
cd "$out"
jq -n -f "$base/fixture.jq" | jq -f "$base/common-fixture.jq" > fixture.json
jq '{rows:.reference.rows[:2]}' fixture.json > ref.json
jq '{rows:.raw.rows[:2]}' fixture.json > native.json
jq '{rows:[.rows[]|{id,pending}]}' ref.json > pending.json
jq '.rows[].pending |= if .=="home" then "stop" else "home" end' pending.json > opposite.json
make() {
    jq -ne --slurpfile n native.json --slurpfile a "$1" '
    (. as $root | $n[0].rows) as $rows | ($a[0].rows|INDEX(.id)) as $actions |
    {rows:[$rows[] as $row | $actions[$row.id].pending as $state |
        ($rows[if $state=="stop" then 0 else 1 end].passes[0]) as $good |
        $row | .passes=[$good | .release_receipts=[{index:6,period_index:5,period_source:2,first_role:"job",
             status:"selected",lookup:"finite_fixture",pending:$state,
             desired_token:(if $state=="stop" then 1 else 617 end)}]] |
        .reply=$good.reply | .terminal=$good.terminal] }'
}
make pending.json > selected.json
make opposite.json > swapped.json
check() {
    jq -e -f "$grade/release-check.jq" --slurpfile native native.json --slurpfile gold "$1" \
        --slurpfile swap swapped.json --slurpfile pending pending.json --slurpfile opposite opposite.json ref.json
}
check selected.json > positive.json
jq -e 'length==2 and all(.[]; .correct.first_prefix_equal and .swapped.first_prefix_equal and
   (.correct.receipts|length)==1 and (.swapped.receipts|length)==1 and
   .correct.receipts[0].emitted!=.swapped.receipts[0].emitted)' positive.json > outcome.check
jq '.rows[0].passes[0].release_receipts += .rows[0].passes[0].release_receipts' selected.json > duplicate.json
jq '.rows[0].passes[0].release_receipts[0].index=5' selected.json > early.json
jq '.rows[0].passes[0].reply[6]=617' selected.json > wrong-selected-token.json
jq '.rows[0].passes[0].steps[3].raw[21]=6|.rows[0].passes[0].steps[3].source=6' selected.json > wrong-first-address.json
for case in duplicate early wrong-selected-token wrong-first-address; do
    if check "$case.json" > "$case.stdout" 2> "$case.stderr"; then exit 1; fi
done
rg -F 'duplicate release receipt' duplicate.stderr > duplicate.check
rg -F 'receipt before verified first period or wrong action' early.stderr wrong-selected-token.stderr > bad-receipt.check
rg -F 'changed first-pass source, role, or pre-release prefix' wrong-first-address.stderr > wrong-first-address.check
sha256sum "$grade/release-check.jq" *.json *.check > probe.sha256
