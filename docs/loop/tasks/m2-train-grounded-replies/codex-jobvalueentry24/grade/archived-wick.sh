#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?new run root}")
out=$(realpath -m "${2:?new grade fixture directory}")
g="$r/grade"
p="$(dirname "$r")/20261124-codex-jobsuccessor"
c="$p/capture/primary"
mkdir "$out"
(cd "$p/grade" &&
  printf 'f5d5e40893e89e6fc210193a9782a73208542faa014b56a986ca6d055223ae4d  FIT.sha256\n' |
    sha256sum --strict -c - &&
  sha256sum --strict -c FIT.sha256) > "$out/prior-fit.check"
(cd "$p/results" && sha256sum --strict -c raw.sha256 runtime.sha256) > "$out/prior-raw.check"
(cd "$c" && sha256sum --strict -c CAPTURE.sha256 packets.sha256 raw.sha256) > "$out/prior-capture.check"
jq -e --argjson budget 48 -L "$g" -L "$g/inherited" \
  --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$r/shared/tokenizer.json") \
  --slurpfile donor "$r/shared/donors.json" \
  --slurpfile blind "$c/blind.json" --slurpfile spans "$c/spans.json" --slurpfile first "$c/first-home.json" \
  --slurpfile pending "$c/pending.json" --slurpfile rival "$c/rival.json" --slurpfile opener "$c/opener-reference.json" \
  --slurpfile next "$c/successor-rival.json" --slurpfile meta "$c/successor-reference.json" \
  --slurpfile raw "$p/results/authenticated.json" -f "$g/archived.jq" "$c/reference.json" > "$out/archived.json"
jq -e '.=={archived_rows:64,verified_stop:32,real_source_less_collision:32}' "$out/archived.json" > "$out/archived.check"

mkdir "$out/input"
for name in reference blind spans first-home pending rival opener-reference successor-rival successor-reference; do
  jq -e --slurpfile ref "$c/reference.json" '
    first($ref[0].rows[] | select(.pending=="job" and
      (.sources.job.ids|length)>(.sources.home.ids|length))) as $job |
    [$ref[0].rows[] | select(.pair==$job.pair)|.id] as $ids |
    (.rows|INDEX(.id)) as $source |
    {rows:[$ids[]|$source[.]]} | select((.rows|length)==2 and all(.rows[];.!=null))
  ' "$c/$name.json" > "$out/input/$name.json"
done
jq -e --slurpfile ref "$out/input/reference.json" '
  (.rows|INDEX(.id)) as $saved | {rows:[$ref[0].rows[].id|$saved[.]]}
' "$p/results/authenticated.json" > "$out/predecessor.json"
(cd "$out" && sha256sum ./*.check archived.json input/*.json predecessor.json > ARCHIVED.sha256)
