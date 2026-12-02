# Pending clause address input

On Wick, the writer uses the frozen `pending-scope-job` mode for all locator arms. The four existing arguments retain native placement. An optional fifth argument supplies one JSONL object per prompt, in packet order, with exactly these fields.

```json
{"id":"same-row-id-as-writer-input","start":87,"end":103}
```

The zero-based absolute prompt-token interval `[start,end)` covers the visible tokens of a full sentence in the current user turn. The token at `end` is its standalone period. Leading whitespace that shares the first token is allowed. The writer validates every address against the token tape before generating row results. It rejects mismatched row IDs, missing or surplus entries, unknown fields, and spans that leave the current turn or truncate a sentence.

The address replaces the locator's range selection. Both address files use the same CLI path, scope and job-reference binding, and verified-pair consumer. The existing reader receipt reports selected offsets and byte endpoints in `clause`, and records the value actually read in `consumption`. The artifact and prompts are served with the predecessor's integer path and trace format.

```bash
run=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-clause-span
prior=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-scope-job/writer
artifact=/mnt/plexpool/uor-r4-corpus/runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11
candidate="$run/writer/target/release/direct-retry-writer"
input="$run/capture/home-writer-input.json"
(cd "$run/writer" && sha256sum -c --quiet CANDIDATE.sha256 source-tree.sha256)
"$prior/target/release/direct-retry-writer" "$artifact" pending-scope-job both "$input"
"$candidate" "$artifact" pending-scope-job both "$input"
"$candidate" "$artifact" pending-scope-job both "$input" "$run/capture/pending-addresses.jsonl"
"$candidate" "$artifact" pending-scope-job both "$input" "$run/capture/neutral-addresses.jsonl"
```

For a rebuild on Wick, copy `writer.patch` and the three scripts into a fresh writer directory, point `rebuild` at that directory, and use the predecessor above.

```bash
"$rebuild/build-wick.sh" "$rebuild" "$prior"
"$rebuild/calibrate-wick.sh" "$rebuild" "$prior" > "$rebuild/calibration.log" 2>&1
"$rebuild/seal-wick.sh" "$rebuild" "$prior"
```

Calibration uses four rows from the predecessor's development packet. It checks unchanged native bytes, equivalence when the native span is supplied, selection of the earlier neutral span with unchanged typed steps through the original second source period, and each of seven malformed address-packet controls. The build runs the full reader-runtime unit suite, including direct checks of both action values at both positions and the fence and span endpoints.
