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
printf '%s\n' "$stage"
./packet-wick.sh "$root" "$stage"
(
  cd "$writer"
  sha256sum --quiet --strict -c CANDIDATE.sha256
  cd finite
  sha256sum --quiet --strict -c finite.sha256 inputs.sha256
)
./source-wick.sh "$root" "$stage"
./calibrate-wick.sh "$root" "$stage"
./finite-wick.sh "$root" "$stage"
grep -Fq 'test result: ok.' "$writer/runtime-tests.log"
prior="$store/20261123-codex-homevalue/writer/target/release/direct-retry-writer"
candidate="$writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
strict="$capture/home-writer-input.json"
blind="$capture/blind-writer-input.json"
runner="$root/analysis/dispatch-wick.sh"
bash -n "$runner"
sha256sum "$prior" "$candidate" "$d11" "$strict" "$blind" "$runner" > "$stage/dispatch-inputs.sha256"
grep -Fq "$(sha256sum "$candidate" | cut -d ' ' -f1)  target/release/direct-retry-writer" "$writer/CANDIDATE.sha256"
grep -Fq "$(sha256sum "$strict" | cut -d ' ' -f1)  home-writer-input.json" "$capture/INPUT.sha256"
grep -Fq "$(sha256sum "$blind" | cut -d ' ' -f1)  blind-writer-input.json" "$capture/INPUT.sha256"
sha256sum "$writer/CANDIDATE.sha256" "$writer/finite/finite.sha256" "$writer/finite/inputs.sha256" \
  "$capture/SEAL-ROOTS.sha256" > "$stage/capture-and-candidate.sha256"
date -u +%FT%T.%NZ > "$stage/FIT.utc"
{
  blind_at=$(cat "$capture/blind-seal.utc")
  start=$(cat "$capture/capture-start.utc")
  last=$(cat "$capture/capture-end.utc")
  candidate_at=$(cat "$writer/CANDIDATE.utc")
  fit_at=$(cat "$stage/FIT.utc")
  [[ $last < $fit_at && $candidate_at < $fit_at ]]
  printf 'blind seal %s\nstock capture start %s\nstock capture end %s\ncandidate seal %s\nFIT cutoff %s\n' \
    "$blind_at" "$start" "$last" "$candidate_at" "$fit_at"
} > "$stage/preflight-chronology.check"
receipts=(packet.json packet-summary.json value-source-summary.json packet-corruption.check stock-ids.txt capture.check
          inherited.sha256 inherited.check dispatch-inputs.sha256 capture-and-candidate.sha256
          source-audit.check source-audit.sha256 calibration.check calibration-ids.json finite-provenance.json preflight-chronology.check FIT.utc)
for file in "${receipts[@]}"; do
  test ! -e "$file"
  cp "$stage/$file" "$file"
done
mounts=(FIT.md packet.jq score.jq summary.jq finite.jq packet-wick.sh finite-wick.sh grade-wick.sh
        seal-fit-wick.sh calibrate-wick.sh source-wick.sh)
sha256sum "${mounts[@]}" "${receipts[@]}" > "$stage/FIT.sha256"
sha256sum --quiet --strict -c "$stage/FIT.sha256" capture-and-candidate.sha256 dispatch-inputs.sha256 inherited.sha256 source-audit.sha256
chmod a-w "${mounts[@]}" "${receipts[@]}" "$stage/FIT.sha256"
ln "$stage/FIT.sha256" FIT.sha256
sha256sum FIT.sha256
