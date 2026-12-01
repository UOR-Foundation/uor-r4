#!/usr/bin/env bash
set -euo pipefail
umask 077
if [[ $# != 2 ]]; then
    printf '%s\n' 'Usage: stream-inputs.sh check|export|accept RUNS_DIRECTORY' >&2
    exit 2
fi

mode=$1
root=$2
compressed=private-4418-portable-input.ljl4ZNge/p4.d11.zst
artifact=20261126-antigravity-p4-qual-r2/artifacts/p4.d11
artifact_sha=e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776
artifact_bytes=3987940843

manifest() {
    cat <<'SHA'
61289d855285f03be225d1f26d0df2417034ccb15dc77acf1f9acb031300ca83  private-4418-portable-input.ljl4ZNge/p4.d11.zst
a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377  codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json
cc880f5b1a871cb53641621c8c41f4b60c1816f6ae8b744a64901039bd41c32f  codex-4416-source-entry-train-run-9QZKjAN3/aligned-441600.uorps
ea2f3b7cceb81e03b0b36da27f7b4e2f40bf7169049c0c718485335a08a89ac7  codex-4416-source-entry-train-run-9QZKjAN3/aligned-441601.uorps
6e15614ff0039ce788d89858c7ec6c10f85c192c04606b46b136f6bdbcf060d8  codex-4417-writer-target-admission.Cznrkyir/packet/fit.input.jsonl
696c59fbb0c3f0873b0b22861988e794b72bbf0d99b55e7f4007732a8dbfd9e1  codex-4417-writer-target-admission.Cznrkyir/packet/fit.truth.jsonl
acc068daccf52efd6cd689223f869988d31635008eb4606d92a405562de526a8  codex-4417-writer-target-admission.Cznrkyir/packet/internal.input.jsonl
a5b3ec8bcec9f62da535902d5c8ee4a3b39d7914f70ec43feffac422b35245d6  codex-4418-ordinary-packet.6jxiCAfj/blind.jsonl
ba07b6357662ead6f3b08d892646e262ed7c136ed831fb4796b69790ed5b90a2  private-4418-zero-writer-bundles.dkxveX0g/bundles/aligned-441600-masked.uorpw
SHA
}

members=()
while read -r digest path; do
    members+=("$path")
done < <(manifest)

verify_inputs() {
    local file
    for file in "${members[@]}"; do
        [[ -f "$file" && ! -L "$file" ]]
    done
    manifest | sha256sum --check --strict --quiet
}

case "$mode" in
    check)
        cd "$root"
        verify_inputs
        printf 'Verified all %s sealed 4418 transfer inputs.\n' "${#members[@]}"
        ;;
    export)
        cd "$root"
        verify_inputs
        exec tar --create --file=- --no-recursion -- "${members[@]}"
        ;;
    accept)
        mkdir -m 700 -- "$root"
        cd "$root"
        tar --extract --file=- --no-same-owner --no-same-permissions --keep-old-files \
            --no-wildcards -- "${members[@]}"
        verify_inputs
        mkdir -p -- "${artifact%/*}"
        partial=$artifact.partial
        zstd -dc -- "$compressed" > "$partial"
        [[ "$(stat -c %s -- "$partial")" = "$artifact_bytes" ]]
        printf '%s  %s\n' "$artifact_sha" "$partial" | sha256sum --check --strict --quiet
        mv -- "$partial" "$artifact"
        printf '%s  %s\n' "$artifact_sha" "$artifact"
        ;;
    *)
        printf '%s\n' 'Unknown transfer mode.' >&2
        exit 2
        ;;
esac
