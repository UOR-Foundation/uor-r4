#!/usr/bin/env bash
# Independent reviewer runs once after examining the exact candidate and capture.
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
g="$r/grade"
w="$r/writer"
c="$r/capture"
p="$c/primary"
prior="$(dirname "$r")/20261124-codex-posthomerelease"
cal="$g/final-calibration"
dispatch="$r/analysis/dispatch-wick.sh"
test "$(findmnt -n -o FSTYPE --target "$r")" = zfs
test ! -e "$r/results"
cd "$g"
for file in FIT.utc FIT.sha256 dispatch-inputs.sha256 portable-inputs.sha256; do
  test ! -e "$file"
done
printf '%s  %s\n' 6797f1e2b0fbb097a49e090a73257e20f5dc19f347fd534439387bd01b108cfe "$dispatch" |
  sha256sum --quiet --strict -c -
(cd "$w" && sha256sum --quiet --strict -c CANDIDATE.sha256 executable.sha256)
(cd "$w/finite" && sha256sum --quiet --strict -c finite.sha256 inputs.sha256)
(cd "$cal" && sha256sum --quiet --strict -c CALIBRATION.sha256 runtime.sha256)
(cd capture-audit && sha256sum --quiet --strict -c CAPTURE-AUDIT.sha256)
(cd writer-audit && sha256sum --quiet --strict -c WRITER-AUDIT.sha256 runtime.sha256)
for check in prior-replay actual-controls no-trigger cap-one-past-period; do
  test "$(cat "$cal/$check.check")" = true
done
test "$(wc -l < "$cal/mutations/rejected.txt")" -eq 8
rg -Fq 'early, crossed, or wrong-direction release receipt' "$cal/cap-forged-receipts.err"
jq -e 'length==2 and all(.[]; .terminal=="cap" and .lookup==null and .missing.actual==null)' "$cal/cap.json" >/dev/null
jq -e '.rows==64 and .reached==64 and .pairs==32 and .distinct_facts==8 and (.request_families|length)==4'   capture-audit/references.json >/dev/null
cmp "$r/shared/donors.json" "$prior/verification/donors.json"
cmp "$r/shared/tokenizer.json" "$prior/verification/tokenizer.json"
# Expand the immutable capture paths here to bind the actual input contents.
readarray -t fixed < <(awk '{print $2}' "$c/frozen-inputs.sha256")
readarray -t runtime < <(awk '{print $2}' "$cal/runtime.sha256")
sha256sum "$dispatch" "${fixed[@]}" "${runtime[@]}" "$c/frozen-inputs.sha256"   "$prior/writer/CANDIDATE.sha256" "$prior/results/runtime.sha256"   "$w/CANDIDATE.sha256" "$w/source-tree.sha256" "$w/recipe/writer.patch"   "$w/finite/finite.sha256" "$w/finite/inputs.sha256" "$w/finite/matrix.json"   "$c/DESIGN.sha256" "$c/primary/CAPTURE.sha256" "$c/replay-stock/stock-replay.check"   "$c/calibration/calibration.sha256" "$c/calibration/calibration-rival.sha256"   > dispatch-inputs.sha256
(
  cd "$r"
  sha256sum shared/{tokenizer,donors}.json capture/primary/{reference,blind,spans,first-home,pending,rival,opener-reference}.json
) > portable-inputs.sha256
date -u +%FT%T.%9NZ > FIT.utc
fit_at=$(date -d "$(cat FIT.utc)" +%s)
for timestamp in "$c/design-seal.utc" "$p/capture-end.utc" "$w/CANDIDATE.utc"; do
  test "$(date -d "$(cat "$timestamp")" +%s)" -le "$fit_at"
done
sha256sum FIT.md FIT.utc registration.md dispatch-inputs.sha256 portable-inputs.sha256   ./*.jq ./*.sh ../analysis/dispatch-wick.sh ../writer/{CANDIDATE.sha256,target/release/statement-release}   capture-audit/{CAPTURE-AUDIT.sha256,references.json}   writer-audit/{WRITER-AUDIT.sha256,runtime.sha256}   final-calibration/{CALIBRATION.sha256,runtime.sha256,cap.json,crossed/observed.json,mutations/rejected.txt}   > FIT.sha256
sha256sum --quiet --strict -c FIT.sha256 dispatch-inputs.sha256
(cd "$r" && sha256sum --quiet --strict -c grade/portable-inputs.sha256)
chmod a-w FIT.md FIT.utc FIT.sha256 registration.md dispatch-inputs.sha256 portable-inputs.sha256 ./*.jq ./*.sh
sha256sum FIT.sha256
