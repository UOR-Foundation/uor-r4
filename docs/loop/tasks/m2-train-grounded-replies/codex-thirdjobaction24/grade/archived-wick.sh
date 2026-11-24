#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
out=$(realpath -m "${2:?new archived witness directory}")
p="$(dirname "$r")/20261124-codex-jobvalueentry"
c="$p/capture/primary"
g="$r/grade"
mkdir "$out"
(
  cd "$p/grade"
  printf '%s  FIT.sha256\n' f23d5705ea9375460f4757dfeb826e7d38672b8f7602ad9d3ee101ac2b24234f |
    sha256sum --strict -c -
  sha256sum --strict -c FIT.sha256 dispatch-inputs.sha256
) > "$out/prior-fit.check"
(cd "$p/results" && sha256sum --strict -c raw.sha256 runtime.sha256) > "$out/prior-raw.check"
(cd "$c" && sha256sum --strict -c CAPTURE.sha256 packets.sha256 raw.sha256) > "$out/prior-capture.check"
"$p/grade/score.sh" "$c" "$p/results" "$out/prior-score" "$p/shared"
cmp "$out/prior-score/rows.json" "$p/grades/rows.json"
cmp "$out/prior-score/summary.json" "$p/grades/summary.json"
jq -e -L "$g" -L "$g/inherited" --argjson budget 48 \
  --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$p/shared/tokenizer.json") \
  --slurpfile raw "$p/results/job.json" -f "$g/witness.jq" "$c/reference.json" > "$out/witness.json"
(cd "$out" && sha256sum ./*.check witness.json prior-score/SCORES.sha256 > ARCHIVED.sha256)
