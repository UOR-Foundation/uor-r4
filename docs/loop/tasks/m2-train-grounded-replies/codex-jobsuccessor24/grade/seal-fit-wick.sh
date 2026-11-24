#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
g="$r/grade"
w="$r/writer"
c="$r/capture"
p="$c/primary"
prior="$(dirname "$r")/20261124-codex-jobopener"
cal="$g/calibration-final"
dispatch="$r/analysis/dispatch-wick.sh"
test "$(findmnt -n -o FSTYPE --target "$r")" = zfs
test ! -e "$r/results"
cd "$g"
for f in FIT.utc FIT.sha256 dispatch-inputs.sha256 portable-inputs.sha256; do test ! -e "$f"; done
(cd "$w" && sha256sum --quiet --strict -c CANDIDATE.sha256 executable.sha256)
(cd "$w/finite" && sha256sum --quiet --strict -c finite.sha256 inputs.sha256)
(cd "$cal" && sha256sum --quiet --strict -c CALIBRATION.sha256 runtime.sha256)
(cd capture-final-audit && sha256sum --quiet --strict -c CAPTURE-AUDIT.sha256)
(cd writer-final-audit && sha256sum --quiet --strict -c WRITER-AUDIT.sha256 runtime.sha256)
for check in archived-baseline actual-controls mutations/cap-forged-rejected; do test "$(cat "$cal/$check.check")" = true; done
test "$(wc -l < "$cal/mutations/rejected.txt")" -eq 10
jq -s -e 'length==4 and all(.[];(.rows|length)==2)' "$cal/caps/check.json" >/dev/null
jq -e '.synthetic and .false_eos_receipt_rejected and (.cases|length)==4' "$cal/anti-vacuity.json" >/dev/null
jq -e '.rows==64 and .pairs==32 and .facts==8 and (.families|length)==4' capture-final-audit/references.json >/dev/null
cmp "$r/shared/donors.json" "$prior/shared/donors.json"
cmp "$r/shared/tokenizer.json" "$prior/shared/tokenizer.json"
readarray -t fixed < <(awk '{print $2}' "$c/frozen-inputs.sha256")
readarray -t runtime < <(awk '{print $2}' "$cal/runtime.sha256")
sha256sum "$dispatch" "${fixed[@]}" "${runtime[@]}" "$c/frozen-inputs.sha256" \
  "$prior/writer/CANDIDATE.sha256" "$prior/results/runtime.sha256" "$w/CANDIDATE.sha256" \
  "$w/source-tree.sha256" "$w/recipe/writer.patch" "$w/finite/finite.sha256" "$w/finite/inputs.sha256" \
  "$c/DESIGN.sha256" "$p"/{CAPTURE.sha256,packets.sha256,raw.sha256,blind.json,spans.json,first-home.json,pending.json,rival.json,successor-rival.json} \
  "$c/replay-stock/stock-replay.check" "$c/calibration/calibration.sha256" > dispatch-inputs.sha256
(
  cd "$r"
  sha256sum shared/{tokenizer,donors}.json capture/primary/{reference,blind,spans,first-home,pending,rival,opener-reference,successor-rival,successor-reference}.json
) > portable-inputs.sha256
date -u +%FT%T.%NZ > FIT.utc
fit_at=$(date -d "$(cat FIT.utc)" +%s)
for t in "$c/design-seal.utc" "$p/capture-end.utc" "$w/CANDIDATE.utc"; do
  test "$(date -d "$(cat "$t")" +%s)" -le "$fit_at"
done
sha256sum FIT.md FIT.utc registration.md dispatch-inputs.sha256 portable-inputs.sha256 \
  ./*.jq ./*.sh ../analysis/dispatch-wick.sh ../writer/{CANDIDATE.sha256,target/release/statement-release} \
  capture-final-audit/{CAPTURE-AUDIT.sha256,references.json} \
  writer-final-audit/{WRITER-AUDIT.sha256,runtime.sha256} \
  calibration-final/{CALIBRATION.sha256,runtime.sha256,anti-vacuity.json,caps/check.json,mutations/rejected.txt} > FIT.sha256
sha256sum --quiet --strict -c FIT.sha256 dispatch-inputs.sha256
(cd "$r" && sha256sum --quiet --strict -c grade/portable-inputs.sha256)
chmod a-w FIT.md FIT.utc FIT.sha256 registration.md dispatch-inputs.sha256 portable-inputs.sha256 ./*.jq ./*.sh
sha256sum FIT.sha256
