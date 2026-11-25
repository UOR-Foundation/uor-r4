#!/usr/bin/env bash
# Run from the registered repo, after allocating one managed Vast 4090. Stream all experiment bytes via Wick.
set -euo pipefail
run=${1:?Wick ZFS experiment root}
receipts=${2:?local receipts directory}
pod=${3:?managed Vast pod}
session=codex-4272-joint-20261125
[[ $pod =~ ^vast-[0-9]+$ && $run == /mnt/plexpool/uor-r4-corpus/runs/20261125-codex-joint-paired-margins ]]
cli=scripts/pod/uor-pod
stage="/workspace/uor-r4/$session"
logdir="$receipts/$pod"
mkdir "$logdir"
remote() { "$cli" ssh "$pod" "$1"; }
send_files() {
    # File names are fixed here. Dereference only the sealed Wick input links.
    ssh wick "cd '$run/input' && tar -chf - $1 | zstd -q -T2 --long=27 -3" |
        tee >(wc -c > "$logdir/$2-upload-bytes.txt") |
        remote "set -o pipefail; cd '$stage/input'; zstd -qd --long=27 | tar -xf -"
}
run_and_watch() {
    local tag=$1
    "$cli" run "$pod" --lab codex --session "$session" --gpu 0 -- bash "$stage/input/run-gpu.sh" "$stage/input" "$stage/$tag" "$tag" > "$logdir/$tag-launch.txt" || return 1
    local job
    job=$(sed -n 's/^Started .* Log: //p' "$logdir/$tag-launch.txt")
    [[ $job =~ ^/workspace/uor-r4/jobs/codex/[A-Za-z0-9_.-]+\.log$ ]] || return 1
    local state
    while :; do
        state=$(remote "tail -n 1 '$job'") || return 1
        if [[ $state == '# exit='* ]]; then break; fi
        sleep 3
    done
    remote "cat '$job'" > "$logdir/$tag-job.log"
    [[ $state == '# exit=0 end='* ]]
}
remote "set -eu; test \$(df -PB1 /workspace | awk 'NR==2 {print \$4}') -ge 4000000000; mkdir -p /workspace/uor-r4; mkdir -m 700 '$stage'; mkdir '$stage/input'"
send_files 'joint-device joint-readback run-gpu.sh files.sha256' finite
result=0
run_and_watch finite || result=$?
if [[ $result == 0 ]]; then
    send_files 'teacher-device window-bridge panel-builder parent.d11 prior-joint.d11 tokenizer.json route-map.json teacher.jsonl pairs.tsv rows.tsv paired-census.json train.sha256' train
    run_and_watch all || result=$?
fi
remote "set -eu; cd '$stage'; find . -path ./input -prune -o -type f ! -name results.sha256 -print0 | sort -z | xargs -0 -r sha256sum > results.sha256; test -s results.sha256; sha256sum --strict --quiet -c results.sha256"
ssh wick "mkdir '$run/supplement-$pod'"
remote "set -o pipefail; cd '$stage'; tar -cf - --exclude=./input . | zstd -q -T2 --long=27 -3" |
    tee >(wc -c > "$logdir/download-bytes.txt") |
    ssh wick "set -o pipefail; cd '$run/supplement-$pod'; zstd -qd --long=27 | tar -xf -; sha256sum --strict --quiet -c results.sha256"
remote "cd '$stage'; sha256sum results.sha256" > "$logdir/remote-seal.txt"
ssh wick "cd '$run/supplement-$pod'; sha256sum results.sha256" | cmp - "$logdir/remote-seal.txt"
"$cli" release "$pod" --lab codex --session "$session" > "$logdir/release.txt"
"$cli" down "$pod" --lab codex --session "$session" --confirm-archived > "$logdir/down.txt" 2>&1
date -u +%FT%TZ > "$logdir/returned-and-closed.utc"
exit "$result"
