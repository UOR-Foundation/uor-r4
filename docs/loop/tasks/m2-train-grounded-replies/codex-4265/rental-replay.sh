#!/usr/bin/env bash
# Relay sealed ordinary output from Wick. The checked AOT device always executes on the leased GPU.
set -euo pipefail
wick=${1:?Wick SSH alias}
run=${2:?absolute Wick run path}
pod=${3:?leased uor-pod ID}
remote=${4:?rental run directory}
session=${5:?registered pod session}
tool=${6:?path to scripts/pod/uor-pod}
[[ $run =~ ^/[a-zA-Z0-9_./-]+$ && $remote =~ ^/[a-zA-Z0-9_./-]+$ ]]
[[ $wick =~ ^[a-zA-Z0-9._-]+$ && $pod =~ ^vast-[0-9]+$ && $session =~ ^[a-zA-Z0-9_-]+$ ]]
for cohort in held role-order regress stops prior; do
    ssh "$wick" bash -s -- "$run" "$cohort" <<'WAIT'
set -euo pipefail
cd "$1"
while ! test -s "grades/token/$2/grade.sha256" || ! test -s "grades/joint/$2/grade.sha256"; do
    kill -0 "$(cat dispatch/ordinary.pid)"
    sleep 4
done
for arm in token joint; do
    (cd "raw/$arm/$2" && sha256sum --strict --quiet -c raw.sha256)
done
mkdir -p "device-input/$2"
ln "raw/token/$2/rows.jsonl" "device-input/$2/token.jsonl"
ln "raw/joint/$2/rows.jsonl" "device-input/$2/joint.jsonl"
(cd "device-input/$2" && sha256sum token.jsonl joint.jsonl > captures.sha256)
WAIT
    ssh "$wick" "cd $run/device-input && tar czf - $cohort" |
        "$tool" ssh "$pod" "set -e; cd $remote; mkdir -p device-input device-replay; tar xzf - -C device-input; cd device-input/$cohort; sha256sum --strict --quiet -c captures.sha256"
    job="cd $remote && export LD_LIBRARY_PATH=\$PWD/runtime && ./bin/learner verify trained/token.d11 trained/joint.d11 tokenizer.json device-input/$cohort/token.jsonl device-input/$cohort/joint.jsonl ./bin/device device-replay/$cohort"
    receipt=$("$tool" run "$pod" --lab codex --session "$session" --gpu 0 -- "$job")
    log=$(printf '%s\n' "$receipt" | sed -n 's/.* Log: \(\/workspace\/uor-r4\/jobs\/codex\/[A-Za-z0-9_.-]*\.log\)$/\1/p')
    test -n "$log"
    "$tool" ssh "$pod" "while ! rg -q '^# exit=' '$log' 2>/dev/null && ! grep -q '^# exit=' '$log' 2>/dev/null; do sleep 2; done; grep '^# exit=0 ' '$log' >/dev/null || { tail -8 '$log' >&2; exit 1; }; cd '$remote/device-replay/$cohort' && cp '$log' gpu-job.log && sha256sum comparable.jsonl replay.request replay.project.words replay.words replay.json gpu-job.log > outcome.sha256"
    "$tool" ssh "$pod" "cd $remote && tar czf - device-replay/$cohort" |
        ssh "$wick" "set -e; cd $run; test ! -e device-replay/$cohort; tar xzf -; cd device-replay/$cohort; sha256sum --strict --quiet -c outcome.sha256"
    printf '%s\n' "$cohort GPU trajectory matched"
done
ssh "$wick" "cd $run/device-replay && sha256sum */outcome.sha256 > replay.sha256 && date -u +%FT%T.%NZ > completed.utc"
