# Read back the first fourth-home value and first wrong token

This retrospective check uses the sealed three-arm measurement's existing Home replies. It joins each of the 32 prompts that requested a fourth home with the returned raw reply, then queries the frozen D11 Ladder at two saved prefixes per reply. The observer receives literal token IDs and a query ID. It calls the same `window_at`, `Ladder::next_read` and `Ladder::post_job_trace` implementations as the writer. It makes one passive lookup per prefix. All 64 raw steps used native Ladder kind 2, had an inactive cursor and null emitted source, and reproduced their actual emitted token in the frozen Ladder. The ordinary model output and the Ladder's internal winning copy address are separate fields.

| Site | Count | Observed decision |
|---|---:|---|
| First value token | 32 | After ` live in`, the exact copy proposes the same value token that began the generated second home. The order-2 row at key 772500479 proposes ` hurt` (896). Its trust is 10,038 for the copy and zero for the row, so the copy wins. The winning address is in the generated second home for every prompt. |
| Requested EOS | 28 | The pair formed by the last value token and its period also ended the generated second home. The next token there opened the third job. The Ladder copies ` Your` (2997) from that opener without an output row at this query. |
| Second token of black home | 4 | At offset 34, the copy after ` in black` proposes ` f` (271) from the generated second home. Pair key 117002801 has one count for period (16) and zero trust on either side. There is no nonzero trust judge, so the row wins. The rejected copy address is recorded as a candidate. |

Zero-based example from the “after answering” wording. The blue fourth value begins at offset 31 by copying token 924 from address 172. Its original home starts at 51. At offset 38, pair `[282,16]` recalls ` Your` from 179, one position after the second-home period, where the reference requires EOS (1). The black fourth value begins at offset 33 by copying 1588 from 174, while the original home starts at 52. One step later, the expected 271 is available at 175. The stored pair row emits 16 with no winning copy address. [Site counts and exact examples](summary.json)

## Replay on Wick

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-thirdjobaction
l="$r/late-lookup"
mkdir "$l/independent-build" "$l/independent-readback"
bash "$l/recipe/build-wick.sh" "$r" "$l/independent-build"
bash "$l/recipe/readback-wick.sh" "$r" \
  "$l/independent-build/target/release/late-ladder-observer" "$l/independent-readback"
for f in raw-prefixes.json queries.json reader.json sites.json summary.json; do
  cmp "$l/readback/$f" "$l/independent-readback/$f"
done
```

The source copy binds the released writer candidate and its source manifest before applying the one-function observer patch. The binary checks D11 SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` and the embedded question reader SHA-256 `9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b`. The replay verifies the held capture, raw streams and recount manifests. The raw inventory, compact site records and exact input hashes live under Wick `late-lookup/readback`. [Readback manifest](CHECKS.sha256)
