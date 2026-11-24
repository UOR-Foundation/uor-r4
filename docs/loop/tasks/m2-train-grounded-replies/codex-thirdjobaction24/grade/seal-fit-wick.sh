#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
archive=${2:?archived audit directory name}
cal=${3:?independent writer calibration directory name}
g="$r/grade"
w="$r/writer"
c="$r/capture"
p="$(dirname "$r")/20261124-codex-jobvalueentry"
test "$(findmnt -n -o FSTYPE --target "$r")" = zfs
test ! -e "$r/results"
cd "$g"
for name in FIT.utc FIT.sha256 dispatch-inputs.sha256 portable-inputs.sha256; do test ! -e "$name"; done
sha256sum --quiet --strict -c inherited.sha256
(cd "$w" && sha256sum --quiet --strict -c CANDIDATE.sha256 executable.sha256)
(cd "$archive" && sha256sum --quiet --strict -c ARCHIVED.sha256)
(cd "$cal" && sha256sum --quiet --strict -c CALIBRATION.sha256 runtime.sha256)
(cd capture-audit && sha256sum --quiet --strict -c CAPTURE-AUDIT.sha256 inputs.sha256)
(cd writer-audit && sha256sum --quiet --strict -c WRITER-AUDIT.sha256 runtime.sha256)
for check in "$cal/archived-arms.check" "$cal/native.check" "$cal"/cap-*/grades.check; do test "$(cat "$check")" = true; done
(cd denominators-audit && sha256sum --quiet --strict -c DENOMINATORS.sha256)
test "$(cat denominators-audit/denominators.check)" = true
cmp "$r/shared/donors.json" "$p/shared/donors.json"
cmp "$r/shared/tokenizer.json" "$p/shared/tokenizer.json"
mapfile -t files < <(awk '{print $2}' "$cal/runtime.sha256" capture-audit/inputs.sha256)
mapfile -t fixed < <(awk '{print $2}' "$c/frozen-inputs.sha256")
sha256sum "${files[@]}" "${fixed[@]}" "$c/frozen-inputs.sha256" \
  "$c/DESIGN.sha256" "$p/writer/CANDIDATE.sha256" "$p/results/runtime.sha256" \
  "$w/CANDIDATE.sha256" "$w/source-tree.sha256" "$w/recipe/writer.patch" \
  "$r"/analysis/{dispatch-wick.sh,pre-run.md} "$r"/shared/{donors.json,tokenizer.json} \
  > dispatch-inputs.sha256
(
  cd "$r"
  sha256sum shared/{tokenizer,donors}.json analysis/{dispatch-wick.sh,pre-run.md} \
    capture/primary/{reference,blind,spans,first-home,pending,rival,opener-reference,successor-rival}.json
) > portable-inputs.sha256
date -u +%FT%T.%NZ > FIT.utc
fit_at=$(date -d "$(cat FIT.utc)" +%s)
for time in "$c/design-seal.utc" "$c/primary/capture-end.utc" "$w/CANDIDATE.utc"; do
  test "$(date -d "$(cat "$time")" +%s)" -le "$fit_at"
done
sha256sum FIT.md FIT.utc registration.md dispatch-inputs.sha256 portable-inputs.sha256 inherited.sha256 \
  ./*.jq ./*.sh inherited/*.jq \
  "$archive"/{ARCHIVED.sha256,witness.json} \
  "$cal"/{CALIBRATION.sha256,archived-arms.check,native.check,runtime.sha256} \
  "$cal"/cap-*/grades.check capture-audit/{CAPTURE-AUDIT.sha256,reconstructed.json} \
  writer-audit/{WRITER-AUDIT.sha256,runtime.sha256} \
  denominators-audit/{DENOMINATORS.sha256,denominators.check} > FIT.sha256
sha256sum --quiet --strict -c FIT.sha256 dispatch-inputs.sha256
(cd "$r" && sha256sum --quiet --strict -c grade/portable-inputs.sha256)
chmod a-w FIT.md FIT.utc FIT.sha256 registration.md dispatch-inputs.sha256 portable-inputs.sha256 inherited.sha256 ./*.jq ./*.sh inherited/*.jq
sha256sum FIT.sha256
