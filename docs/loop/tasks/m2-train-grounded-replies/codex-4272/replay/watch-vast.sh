#!/usr/bin/env bash
# Start after allocation through uor-pod. Watch each job until exit and return sealed evidence.
# shellcheck disable=SC2029
set -euo pipefail
run=${1:?Wick experiment root}
bundle=${2:?Wick replay bundle}
receipts=${3:?local receipt path}
pod=${4:?managed Vast pod}
session=codex-4272-replay-20261125
[[ $pod =~ ^vast-[0-9]+$ && $bundle == "$run"/replay-* ]]
cli=scripts/pod/uor-pod
stage="/workspace/uor-r4/$session"
mkdir "$receipts"
remote() { "$cli" ssh "$pod" "$1"; }
run_and_watch() {
    local mode=$1 job state
    "$cli" run "$pod" --lab codex --session "$session" --gpu 0 -- bash "$stage/input/run.sh" "$stage/input" "$stage/$mode" 580.95.05 "$mode" > "$receipts/$mode-launch.txt" || return 1
    job=$(sed -n 's/^Started .* Log: //p' "$receipts/$mode-launch.txt")
    [[ $job =~ ^/workspace/uor-r4/jobs/codex/[A-Za-z0-9_.-]+\.log$ ]] || return 1
    until [[ ${state:-} == '# exit='* ]]; do
        state=$(remote "tail -n 1 '$job'") || state=
        [[ $state == '# exit='* ]] || sleep 2
    done
    remote "cp '$job' '$stage/$mode-job.log'" || return 1
    [[ $state == '# exit=0 end='* ]]
}
result=0
if remote "set -eu; test \$(df -PB1 /workspace | awk 'NR==2 {print \$4}') -ge 1000000000; mkdir -p /workspace/uor-r4; mkdir -m 700 '$stage'; mkdir '$stage/input'" &&
    ssh wick "cd '$bundle' && tar -cf - run.sh window-device-int" |
    remote "set -o pipefail; cd '$stage/input'; tar -xf -" &&
    run_and_watch finite; then
    if ssh wick "cd '$bundle' && cat upload.tar.zst" |
        tee >(wc -c > "$receipts/upload-bytes.txt") |
        remote "set -o pipefail; cd '$stage/input'; zstd -qd | tar -xf -"; then
        run_and_watch full || result=1
    else
        result=1
    fi
else
    result=1
fi
# Preserve failed finite and failed full outcomes in separate retry directories.
returned=
for attempt in 1 2 3; do
    archive="$run/replay-$pod-return-$attempt"
    if ssh wick "mkdir -m 700 '$archive'" &&
       remote "set -euo pipefail; cd /workspace/uor-r4; if ! test -d '$stage'; then mkdir '$stage'; fi; cd '$stage'; find . -path ./input -prune -o -type f ! -name results.sha256 -print0 | sort -z | xargs -0 -r sha256sum > results.sha256; tar -cf - --exclude=./input . | zstd -q -T2 -3" |
       tee >(wc -c > "$receipts/download-$attempt-bytes.txt") |
       ssh wick "set -euo pipefail; cd '$archive'; zstd -qd | tar -xf -; if test -s results.sha256; then sha256sum --strict --quiet -c results.sha256; fi"; then
        if remote "cd '$stage'; sha256sum results.sha256" > "$receipts/remote-seal.txt" &&
           ssh wick "cd '$archive'; sha256sum results.sha256" | cmp - "$receipts/remote-seal.txt"; then
            returned=$archive
            break
        fi
    fi
    [[ $attempt == 3 ]] || sleep 3
done
test -n "$returned" || { printf '%s\n' "Return failed, preserve lease and recover $pod" >&2; exit 2; }
printf '%s\n' "$returned" > "$receipts/returned-path.txt"
"$cli" release "$pod" --lab codex --session "$session" > "$receipts/release.txt"
"$cli" down "$pod" --lab codex --session "$session" --confirm-archived > "$receipts/down.txt" 2>&1
date -u +%FT%TZ > "$receipts/returned-and-closed.utc"
exit "$result"
