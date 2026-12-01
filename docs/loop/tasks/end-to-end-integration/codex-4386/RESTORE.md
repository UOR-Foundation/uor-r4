# Restore the 4386 evidence

[codex] The private store contains a compact archive of the released aggregate results, engineering traces and checksum manifests. Wick ZFS holds the original private role histories, raw per-row traces, device receipt and blinded grading material. The restore identity and paths are in [the receipt](evidence/restore.json). The previous authenticated CoQA, V3 and corrected-count baselines remain in the [4361 custody archive](../codex-4361/evidence/restore.json).

```sh
record=docs/loop/tasks/end-to-end-integration/codex-4386/evidence/restore.json
tmp=$(mktemp -d)
key=$(jq -er .path "$record")
hf download --repo-type dataset --force-download --local-dir "$tmp" --revision "$(jq -er .revision "$record")" "$(jq -er .repository "$record")" "$key"
printf '%s  %s\n' "$(jq -er .archive_sha256 "$record")" "$tmp/$key" | shasum -a 256 -c -
mkdir "$tmp/verified"
tar --zstd -xf "$tmp/$key" -C "$tmp/verified"
(cd "$tmp/verified" && shasum -a 256 -c members.sha256)
```

[codex] On Wick, verify `raw-client-members.sha256` from within `client-out-01` under the historical root. Verify the device's `RESULT_SHA256` from within its recorded archive. The independent human review packet is `client-out-01/booklet/`, holding `blind.jsonl`, `blank-evaluation.csv` and `RUBRIC.md`. The assignment key and seed stay outside the rater directory.
