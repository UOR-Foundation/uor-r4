# Restore the original-address inventory

[codex] The private packet contains the original role-only messages used at intake, the sealed token and byte occurrence index, row grades, aggregates, source, executable and control outcomes. The release records the immutable Hub revision, compressed archive digest, expanded member-manifest digest and Wick location. [Custody receipt](evidence/restore.json)

```bash
set -euo pipefail
receipt=/absolute/path/to/evidence/restore.json
root=$(mktemp -d)
cd "$root"
repo=$(jq -er .repository "$receipt")
key=$(jq -er .path "$receipt")
hf download --repo-type dataset --revision "$(jq -er .revision "$receipt")" --local-dir download "$repo" "$key"
printf '%s  %s\n' "$(jq -er .archive_sha256 "$receipt")" "download/$key" | sha256sum --strict -c -
mkdir extracted
zstd -dc "download/$key" | tar -xf - -C extracted
cd extracted
printf '%s  packet.sha256\n' "$(jq -er .members_sha256 "$receipt")" | sha256sum --strict -c -
sha256sum --strict --status -c packet.sha256
cmp direct-rivals.json evidence/direct-rivals.json
cmp measured/grading/summary.json evidence/source-address-summary.json
```

[codex] The published intake receipt also gives the original candidate and grading-row digests. Rebuild with the source and pinned tokenizer to reproduce those two digests independently. The private references used by the grader and the historical writer ranges are available through their respective experiment records. [Intake commands](intake/README.md) · [Original source-control custody](../codex-4372/REPORT.md) · [Ordinary role-capture custody](../../written-state-count-model/codex-4381/RESTORE.md)
