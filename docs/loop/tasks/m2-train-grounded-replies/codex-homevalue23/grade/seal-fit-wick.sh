#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run root}")
store=$(dirname "$root")
capture="$root/capture"
writer="$root/writer"
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
./packet-wick.sh "$root" "$stage"
(
  cd "$writer"
  sha256sum --quiet --strict -c CANDIDATE.sha256
  cd finite
  sha256sum --quiet --strict -c finite.sha256 inputs.sha256
)
./finite-wick.sh "$root" "$stage"
grep -Fq 'test result: ok.' "$writer/runtime-tests.log"
prior="$store/20261123-codex-homelive/writer/target/release/direct-retry-writer"
candidate="$writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
packet="$capture/home-writer-input.json"
runner="$root/analysis/dispatch-wick.sh"
bash -n "$runner"
sha256sum "$prior" "$candidate" "$d11" "$packet" "$runner" > "$stage/dispatch-inputs.sha256"
grep -Fq "$(sha256sum "$candidate" | cut -d ' ' -f1)  target/release/direct-retry-writer" "$writer/CANDIDATE.sha256"
grep -Fq "$(sha256sum "$packet" | cut -d ' ' -f1)  home-writer-input.json" "$capture/INPUT.sha256"
sha256sum "$writer/CANDIDATE.sha256" "$writer/finite/finite.sha256" "$capture/SEAL-ROOTS.sha256" \
  > "$stage/capture-and-candidate.sha256"
receipts=(packet.json packet-summary.json value-source-summary.json packet-corruption.check stock-ids.txt capture.check
          inherited.sha256 inherited.check dispatch-inputs.sha256 capture-and-candidate.sha256
          finite-provenance.json finite-corruption.check)
for file in "${receipts[@]}"; do
  test ! -e "$file"
  cp "$stage/$file" "$file"
done
date -u +%FT%T.%NZ > FIT.utc
[[ $(cat "$writer/CANDIDATE.utc") < $(cat FIT.utc) ]]
[[ $(cat "$capture/capture-end.utc") < $(cat FIT.utc) ]]
mounts=(FIT.md FIT.utc packet.jq score.jq summary.jq packet-wick.sh finite-wick.sh grade-wick.sh seal-fit-wick.sh)
sha256sum "${mounts[@]}" "${receipts[@]}" > "$stage/FIT.sha256"
sha256sum --quiet --strict -c "$stage/FIT.sha256" capture-and-candidate.sha256 dispatch-inputs.sha256 inherited.sha256
chmod a-w "${mounts[@]}" "${receipts[@]}" "$stage/FIT.sha256"
ln "$stage/FIT.sha256" FIT.sha256
sha256sum FIT.sha256
