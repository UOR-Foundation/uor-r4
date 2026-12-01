#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $(hostname -s) == wick && $# == 6 ]] ||
    { echo 'usage: run-wick.sh TIMER SOURCE_SHA256SUMS COMPARISON GO GO_SHA FRESH_OUT' >&2; exit 64; }
timer=$(realpath -e "$1")
source_receipt=$(realpath -e "$2")
comparison=$(realpath -e "$3")
go=$(realpath -e "$4")
go_pin=$5
out=$(realpath -m "$6")
runner=$(realpath "$0")
source_root=$(realpath "$(dirname "$runner")/../../../../../..")
runs=/mnt/plexpool/uor-r4-corpus/runs
run="$runs/20261128-codex-4381.S8wPvQz0"
[[ $out == "$run/"* && $comparison == "$run/"* && $out != "$comparison/"* && $out != "$run/full-fit/"* ]]
digest() { sha256sum "$1" | cut -d' ' -f1; }
[[ $go_pin =~ ^[a-f0-9]{64}$ && $(digest "$go") == "$go_pin" ]]
jq -e --arg timer "$(digest "$timer")" --arg source "$(digest "$source_receipt")" --arg runner "$(digest "$runner")" '
    .schema == "uor-r4.4381-timing-release/1" and .decision == "time-first-six-train-pairs"
    and .timer_sha256 == $timer and .runner_sha256 == $runner and .source_manifest_sha256 == $source
    and (.comparison_members_sha256 | test("^[0-9a-f]{64}$"))
' "$go" >/dev/null
[[ -f $comparison/COMPLETE && $(digest "$comparison/members.sha256") == "$(jq -er .comparison_members_sha256 "$go")" ]]
(cd "$source_root" && sha256sum --strict --status -c "$source_receipt")
weights="$runs/20261128-codex-matched-human-weights"
tape=$(realpath -e "$weights/zero/intake/train.jsonl")
zero="$weights/zero/received/verified/matched-human-weights/train/steps/0089/model.uorbfy03"
paired="$weights/paired/received/verified/matched-human-weights/train/steps/0089/model.uorbfy03"
release="$run/full-fit/fit"
printf '%s  %s\n' bce7adf977d9f22081a370d205ec27c04f238a5b5767ad003526098471127de9 "$release/manifest.json" \
    a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$release/tokenizer.json" |
    sha256sum --strict --status -c -
mkdir "$out"
cp "$go" "$out/GO.json"
cp "$source_receipt" "$out/source.sha256"
lscpu > "$out/cpu.txt"
taskset -pc $$ > "$out/affinity.txt"
stat --printf='%s\t%n\n' "$zero" "$paired" "$release/"{table.bin,manifest.json,tokenizer.json} > "$out/asset-bytes.tsv"
printf '30535687\tregistered_v3_bundle_each\n' >> "$out/asset-bytes.tsv"
snapshot() {
    cat /proc/loadavg
    ps -eo pid,psr,stat,pcpu,comm --sort=-pcpu | sed -n '1,21p'
}
snapshot > "$out/concurrency.before.txt"
date -u +%FT%TZ > "$out/started"
TZ=UTC /usr/bin/time -v -o "$out/process.time" "$timer" "$out/GO.json" "$go_pin" \
    "$tape" "$comparison" "$zero" "$paired" "$release/table.bin" "$out/timing.json"
snapshot > "$out/concurrency.after.txt"
sha256sum "$out/"{GO.json,source.sha256,cpu.txt,affinity.txt,asset-bytes.tsv,concurrency.before.txt,concurrency.after.txt,started,process.time,timing.json} > "$out/members.sha256"
sha256sum --strict --status -c "$out/members.sha256"
date -u +%FT%TZ > "$out/COMPLETE"
