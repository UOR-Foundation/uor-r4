# Restore the matched V4 count deployment

[codex] The immutable private packet contains the three deployed files, fit evidence, both historical releases and aggregate grades. Wick ZFS holds the raw candidate-count tapes, CUDA traces, original role histories and per-row comparisons. The [receipt](evidence/restore.json) records the immutable revision, packet SHA-256, member-manifest SHA-256 and custody roots. Use an empty private directory on Wick for the download.

```bash
set -euo pipefail
umask 077
receipt=$(realpath docs/loop/tasks/written-state-count-model/codex-4388/evidence/restore.json)
stage=$(mktemp -d)
cd "$stage"
key=$(jq -er .path "$receipt")
hf download --repo-type dataset --force-download --local-dir download \
  --revision "$(jq -er .revision "$receipt")" "$(jq -er .repository "$receipt")" "$key"
printf '%s  %s\n' "$(jq -er .archive_sha256 "$receipt")" "download/$key" | sha256sum --strict -c -
mkdir restored
tar --zstd -xf "download/$key" -C restored
cd restored
printf '%s  members.sha256\n' "$(jq -er .members_sha256 "$receipt")" | sha256sum --strict -c -
sha256sum --strict --status -c members.sha256
test "$(wc -l < members.sha256)" -eq "$(jq -er .members "$receipt")"
printf '%s  fit/members.sha256\n' "$(cat fit/SEALED)" | sha256sum --strict -c -
test "$(wc -c deployed/{table.bin,tokenizer.json,manifest.json} | awk 'END{print $1}')" = 20661285
```

[codex] Load the restored `deployed` directory through the pinned count client's `--exact-suffix` entry point. Use the same five ordinary role messages and 32-token cap to replay a historical row. The [evaluation instructions](eval/README.md) give the authenticated original corpus, Linux binaries, released V4 controls and physical/numeric/ordinary comparisons. The [fit instructions](fit/README.md) describe an independently reproducible full fit from the [original TRAIN reconstruction](../codex-4387/RESTORE.md).
