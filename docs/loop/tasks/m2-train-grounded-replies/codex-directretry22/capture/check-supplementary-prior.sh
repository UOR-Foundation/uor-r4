#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
prior=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-entry-cursor/capture
(cd "$prior" && sha256sum -c SUPPLEMENTARY.sha256) > supplementary-inputs.check
sha256sum "$prior/supplementary-prior-index.json" "$prior/manifest.json" > supplementary-inputs.sha256
jq --slurpfile latest "$prior/manifest.json" '. + $latest[0]' "$prior/supplementary-prior-index.json" > supplementary-prior-index.json
jq -e --slurpfile old supplementary-prior-index.json '
  def overlap($new;$prior): [($new|unique)[] as $value | select($prior|index($value)) | $value];
  $old[0] as $old |
  {rows:length, prior_rows:($old|length), shared_ids:overlap(map(.id);$old|map(.id)),
   shared_values:overlap([.[]|.job_value,.home_value];[$old[]|.value,.job_value,.home_value]),
   shared_turns:overlap([.[]|.turns[]];[$old[]|.turns[]?])} |
   select(.rows==256 and .prior_rows==11552 and .shared_ids==[] and .shared_values==[] and .shared_turns==[])
' manifest.json > supplementary-overlap.json
sha256sum check-supplementary-prior.sh supplementary-inputs.check supplementary-inputs.sha256 supplementary-prior-index.json supplementary-overlap.json > SUPPLEMENTARY.sha256
