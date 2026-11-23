#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
runner=$(realpath "${2:-$root/analysis/dispatch-wick.sh}")
store=$(dirname "$root")
prior="$store/20261123-codex-uniqueoperands/writer/target/release/direct-retry-writer"
writer="$root/writer"
current="$writer/target/release/direct-retry-writer"
capture="$root/capture"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
cd "$root/grade"
test ! -e FIT.sha256
test ! -e FIT.sha256.pending
test ! -e FIT.utc
test ! -e "$root/results"
test -s candidate-source.check
(cd "$root" && head -n2 grade/candidate-source.check | sha256sum --strict -c -)
test -s packet.json
test -s packet-summary.json
test -s "$runner"
grep -F 'Original-source period corruption rejected despite unchanged emitted token.' historical.check
grep -F 'authentic-as-foil:' grade-finite.check
grep -F 'protected-fact-veto:' grade-finite.check
grep -F 'Common pre-gate path or selector changed' candidate-probe-corruption.check
grep -F 'correct or wrong supplied slot is not physically verified' packet-corruption.check
jq -e '.verified_false_held|length==4' candidate-probe.check >/dev/null
jq -e -f packet-census.jq packet.json | cmp - packet-summary.json
(
  cd "$capture"
  sha256sum --strict --quiet -c CAPTURE.sha256 RELEASE-SOURCES.sha256
)
(
  cd "$writer"
  sha256sum --strict --quiet -c CANDIDATE.sha256
  (cd finite && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
  grep -F "release_protects_native_next_into_an_addressed_fact ... ok" runtime-tests.log
  grep -Fx "$(sha256sum target/release/direct-retry-writer)" CANDIDATE.sha256
) > candidate.check
jq -es --slurpfile strict "$writer/finite/input.json" -f protected-finite.jq \
  "$writer"/finite/{baseline,pending-release-{block,address,handoff,both,wrong}}.json > protected-finite.check
sha256sum "$prior" "$current" "$d11" "$capture/home-writer-input.json" "$runner" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-inputs.check
sha256sum --strict -c inherited.sha256 dispatch-inputs.sha256 historical-inputs.sha256 \
  grade-finite-inputs.sha256 candidate-probe.inputs.sha256 > sealed-dispatch.check
date -u +%FT%T.%NZ > FIT.utc
[[ $(cat "$writer/CANDIDATE.utc") < $(cat FIT.utc) ]]
[[ $(cat "$capture/capture-end.utc") < $(cat FIT.utc) ]]
sha256sum FIT.utc FIT.md ORDER.md tuple.jq candidates.jq packet.jq addresses.jq packet-source.jq \
  packet-census.jq score.jq join.jq release.jq summary.jq packet-wick.sh seal-fit-wick.sh grade-wick.sh \
  historical-wick.sh historical.check historical-inputs.sha256 grade-finite-wick.sh release-fixture.jq \
  release-finite.jq protected-finite.jq protected-finite.check grade-finite.check grade-finite-inputs.sha256 candidate-probe-wick.sh probe-select.jq \
  candidate-probe.check candidate-probe.inputs.sha256 candidate-probe-corruption.check \
  packet.json packet-summary.json stock-ids.txt dispatch-inputs.sha256 dispatch-inputs.check \
  inherited.sha256 inherited.check sealed-dispatch.check candidate.check candidate-source.check capture.check \
  packet-corruption.check "$writer/CANDIDATE.sha256" "$capture/CAPTURE.sha256" "$capture/RELEASE-SOURCES.sha256" \
  > FIT.sha256.pending
sha256sum --strict --quiet -c FIT.sha256.pending
chmod a-w FIT.utc FIT.md FIT.sha256.pending packet.json packet-summary.json dispatch-inputs.sha256
mv -n FIT.sha256.pending FIT.sha256
test ! -e FIT.sha256.pending
sha256sum FIT.sha256
