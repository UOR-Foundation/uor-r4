#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run root}")
out=$(realpath -m "${2:?new observation directory}")
observer_sha=${3:?detached observer manifest digest}
fit=${4:?detached primary FIT digest}
(cd "$r/grade" && echo "$fit  FIT.sha256" | sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c FIT.sha256 dispatch-inputs.sha256)
(cd "$r/results" && sha256sum --strict --quiet -c raw.sha256)
c="$r/capture/primary"
observer="$r/writer/observer"
(cd "$observer" && echo "$observer_sha  OBSERVER.sha256" | sha256sum --strict --quiet -c -)
mkdir "$out"
bash "$r/writer/recipe/replay-observer-wick.sh" "$observer" "$c" "$r/results" "$out"
for a in authenticated wrong-address; do
  jq -ce --slurpfile ref "$c/reference.json" -f "$r/analysis/observed.jq" "$out/$a.json" > "$out/$a.summary.json"
done
(cd "$out" && sha256sum *.summary.json > summary.sha256 && sha256sum --strict --quiet -c observations.sha256 summary.sha256)
echo 'Removing only the successor observation reproduced both primary result streams.'
