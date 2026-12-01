#!/usr/bin/env bash
set -euo pipefail
umask 077
r=/mnt/plexpool/uor-r4-corpus/runs
stage=$(realpath "$1")
scope=$(realpath "$2")
fit=$(realpath "$3")
scope_sha=$4
fit_sha=$5
[[ $(hostname -s) == wick && $(dirname "$stage") == "$r" && $(basename "$stage") == private-4420-legal.* ]]
printf '%s  %s\n' "$scope_sha" "$scope" "$fit_sha" "$fit" | sha256sum --strict --status -c -
cd "$stage"
test "$(sha256sum members.sha256 | cut -d' ' -f1)" = "$(jq -er .stage_members_sha256 "$scope")"
sha256sum --strict --status -c members.sha256
jq -e --arg s "$stage" '.stage==$s and .projection=="legal" and .lab=="codex" and .edits==960 and .fit_rows==141 and .updates==0 and .gpu_uuid=="7c813ad02151bb1d5efba3340b9a6a41"' "$scope" >/dev/null
jq -e --arg h "$scope_sha" '.verdict=="FIT" and .scope_sha256==$h and (.reviewer|type=="string" and length>0) and .reviewer!="codex-root"' "$fit" >/dev/null
exec 9>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
apps=$(nvidia-smi -i 0 --query-compute-apps=pid --format=csv,noheader,nounits)
test -z "$apps"
out=$(mktemp -d "$r/codex-4420-legal-results.XXXXXXXX")
echo "$out"
cp "$scope" "$out/scope.json"
cp "$fit" "$out/FIT.json"
cp members.sha256 "$out/stage-members.sha256"
date -u +%FT%TZ > "$out/start.utc"
CUDA_VISIBLE_DEVICES=0 /usr/bin/time -f '%e sec real, %M KiB max RSS' -o "$out/elapsed.txt" ./probe "$stage" "$out" > "$out/result.json"
date -u +%FT%TZ > "$out/end.utc"
cd "$out"
sha256sum carry.u16le settings.tsv scope.json FIT.json stage-members.sha256 start.utc end.utc elapsed.txt result.json > members.sha256
sha256sum --strict --status -c members.sha256
cat result.json elapsed.txt
sha256sum members.sha256
