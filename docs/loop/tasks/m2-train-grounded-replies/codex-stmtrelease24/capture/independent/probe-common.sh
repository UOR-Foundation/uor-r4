#!/usr/bin/env bash
set -euo pipefail
base=$(cd "$(dirname "$0")" && pwd)
grade=$(cd "${1:?common grader directory}" && pwd)
out="${2:?new grade probe directory}"
mkdir "$out"
cd "$out"
jq -n -f "$base/fixture.jq" | jq -f "$base/common-fixture.jq" > fixture.json
jq '.reference' fixture.json > reference.json
jq '.raw' fixture.json > raw.json
jq '{rows:[.reference.rows[]|select(.reached)|{id,prompt}]}' fixture.json > blind.json
jq '{rows:[.reference.rows[]|select(.reached)|{id,copy}]}' fixture.json > copy.json
jq -e -f "$grade/grade.jq" --slurpfile raw raw.json --slurpfile blind blind.json --slurpfile copy copy.json reference.json > rows.json
jq -e -f "$grade/summary.jq" rows.json > summary.json
jq -e 'INDEX(.id) |
     .["exact-stop"].ret.exact and .["exact-continue"].ret.exact and
     .["wrong-first-address"].ret.literal and (.["wrong-first-address"].ret.exact|not) and
     (.["wrong-first-address"].ret.physical.i==3) and (.["wrong-first-address"].ret.boundary.copied|not) and
     .["wrong-home-address"].ret.literal and (.["wrong-home-address"].ret.exact|not) and
     (.["wrong-home-address"].ret.physical.i==9) and .["wrong-home-address"].ret.boundary.copied and
     .["retry-discarded-correct"].attempts[0].exact and (.["retry-discarded-correct"].ret.exact|not) and
     (.["wrong-stop"].ret.wrong_token.i==6) and (.["wrong-stop"].ret.boundary.next==1) and
     (.["exhausted-after-period"].ret.missing_token.i==6) and (.["exhausted-after-period"].ret.eos|not) and
     (.["wrong-opener-right-boundary"].ret.boundary.opening|not) and .["wrong-opener-right-boundary"].ret.boundary.copied and
     .["explicit-negative"].ret.denied_claim and .["explicit-negative"].ret.false_claim and
     (.["explicit-negative"].binding=="denied") and .["explicit-question"].ret.false_claim and
     (.["explicit-question"].binding=="question") and
     (.["explicit-question"].ret.claims[0].classification=="question_as_fact") and
     .absent.withheld and (.absent.content|not) and
     (.["ambiguous-claimed"].ret.claims[0].classification=="ambiguous_positive") and
     (.["ambiguous-claimed"].ret.false_claim|not) and (.unreached.reached|not)' rows.json > outcomes.check
jq '.rows[] |= if .id=="wrong-first-address" then .copy[3]=6 else . end' copy.json > isomorphic-copy.json
if jq -e -f "$grade/grade.jq" --slurpfile raw raw.json --slurpfile blind blind.json --slurpfile copy isomorphic-copy.json reference.json       > isomorphic-copy.stdout 2> isomorphic-copy.stderr; then jq -n false > isomorphic-copy.rejected; else jq -n true > isomorphic-copy.rejected; fi
jq '.rows[0].passes[0].steps[3].source=1|.rows[0].passes[0].steps[3].raw[21]=1' raw.json > corrupt.json
if jq -e -f "$grade/grade.jq" --slurpfile raw corrupt.json --slurpfile blind blind.json --slurpfile copy copy.json reference.json       > corrupt.stdout 2> corrupt.stderr; then exit 1; fi
rg -F 'invalid physical pass' corrupt.stderr > corrupt.check
sha256sum "$grade"/{grade,summary}.jq *.json *.check isomorphic-copy.rejected > probe.sha256
