# Bounded assistant opener endpoint

The Wick writer reuses the sealed homenext writer, D11 reader, verified job opener, physical assistant “live” read and selective retry. Run `direct-retry-writer ARTIFACT MODE both BLIND.json`. The CLI accepts the predecessor's blind input schema. All source positions used by the endpoint operator come from the current prompt and integer reader state.

| Mode | First pass |
| --- | --- |
| `pending-assistant-next` | Reproduce the predecessor. |
| `pending-assistant-span` | After a verified “live”, offer the assistant’s physically adjacent “in”. |
| `pending-assistant-span-rival` | Offer the identical “in” from the current user’s “live in” through the same verifier. |
| `pending-assistant-span-stale` | Finite control presenting the authentic endpoint with the prior output offset. |

At the inherited physical “live” read, the writer carries five integer fields: original assistant start, original assistant EOS position, emitted “live” index, its source address and the one permitted successor address. At the next decision it consumes that state. It checks the prompt’s role delimiters, contiguous opener IDs, two emitted opener IDs, previous physical “live” event, lookup and incoming cursors, and unchanged native proposal. It reads the endpoint with the existing integer `Entry::Next`, compares the offered token and physical address, and records the decision under the first pass’s `assistant_span`. The inherited job evidence probe is off.

An accepted endpoint enters the existing home gate in the same way as the verified “live”. The native row and competing physical source remain visible in `proposal_raw`. The following native decision uses the ordinary post-emission cursor and the existing home-entry, handoff, copy and retry logic. `assistant_span.released` denotes the accepted terminal read of this three-token opener. Every offer consumes the cursor, including a refused or stale offer. It is distinct from a job or home copy releasing a period.

On Wick, copy the two build/verification scripts, finite script, Rust fixture generator, jq check and patch to `$writer/recipe/`, then run:

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261123-codex-openerspan/writer"
prior="$runs/20261123-codex-homenext/writer"
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
```

The finite packet selects two rows from each of the predecessor panel’s four stop/continue and retry/no-retry cells, including the shortest and longest assistant offsets in each cell. Four reached the endpoint at physical address 24 or 26. Their first replies became exact through EOS, and all four still retried and returned the same exact replies. The four unaffected rows, all retry attempts, the complete native output against the predecessor executable, and the zero-attempt abstention fixture matched. The equal-token user source and stale offset both preserved the entire native trace after removing their audit object. The additional mismatch fixture changes the original assistant endpoint token, then recomputes each ordinary reply with the predecessor's reader.

All four altered assistant identities were refused, and each perturbed row reproduced its native trace after removing the audit object. The release build passed 135 runtime tests and one native-space contract check. The two-file patch reconstructed the candidate sources against the predecessor’s 23,971-file inventory. Candidate manifest SHA-256 is `e16664104a5031acf93ab9089cc34ed4c9579349eecb9fccce0cc412558e7959`. Writer executable SHA-256 is `41592f359969cc1189f137caa34ec928a84eabe8243f58deff488225f3d77ae1`.
