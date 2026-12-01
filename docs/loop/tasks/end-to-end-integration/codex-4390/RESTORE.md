# Restore and inspect the paired native fit

[codex] The verified private result packet includes the three cold integer checkpoints, the two fit step ledgers, signed finite evidence, release identities and the aggregate grade. Its raw ledgers point to the original captures, optimizer buffers and row grades on Wick ZFS. Role histories and answer text stay in restricted custody. The authenticated upstream inputs are identified in the [count-control restore record](../../written-state-count-model/codex-4389/RESTORE.md).

[codex] Use a private, empty restore directory on a machine with enough space. The following commands use Bash, the Hugging Face CLI with access to the private dataset, GNU tar with Zstandard, jq and GNU sha256sum. Start in the repository root.

```bash
set -euo pipefail
umask 077
unit=docs/loop/tasks/end-to-end-integration/codex-4390
receipt=$(realpath "$unit/evidence/restore.json")
work=$(mktemp -d)
repo=$(jq -er .repository "$receipt")
revision=$(jq -er .revision "$receipt")
key=$(jq -er .path "$receipt")
hf download "$repo" "$key" --repo-type dataset --revision "$revision" \
    --force-download --local-dir "$work/download"
printf '%s  %s\n' "$(jq -er .archive_sha256 "$receipt")" "$work/download/$key" | sha256sum --strict -c -
mkdir "$work/restored"
tar --zstd --no-same-owner --no-same-permissions -xf "$work/download/$key" -C "$work/restored"
(
    cd "$work/restored"
    printf '%s  members.sha256\n' "$(jq -er .members_sha256 "$receipt")" | sha256sum --strict -c -
    sha256sum --strict --status -c members.sha256
    for arm in frozen true exchanged; do
        expected=$(jq -er --arg arm "$arm" '.arms[$arm].checkpoint_sha256' fit/COMPLETE.json)
        printf '%s  fit/%s/model.uorbfy04\n' "$expected" "$arm" | sha256sum --strict -c -
    done
)
```

[codex] To verify original optimizer buffers and complete trajectories on Wick, use the paths in `raw-ledgers/roots.tsv`. Verify each inventory from the corresponding root. The complete arm seals include the optimizer and raw final state, so verify those seals in the full rental return. For a fresh cold comparison use the [evaluator instructions](eval/README.md), the original tokenizer and role tapes, the restored checkpoint bytes and the pinned shipping client. The private grade needs exact agreement across all ordinary and physical rows before opening the answer annotations.
