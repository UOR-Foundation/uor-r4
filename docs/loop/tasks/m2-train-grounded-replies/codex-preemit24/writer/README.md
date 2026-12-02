# Fallback terminal selection

On Wick, the sealed writer lives at `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-preemit/writer`. Its executable SHA-256 is `74571fa28586e45ec7cf67e0ef5e3cff0ea2ec01a410d6866b756b2b2dda1734`. The candidate manifest SHA-256 is `ea28688e111827b5c572e88c791c817cc40030dfe5416a924d0beb2a3368d165`. The manifest pins the operator patch, runtime, predecessor, source inventory, build logs, and finite evidence.

## Runtime and interface

```sh
target/release/direct-retry-writer ARTIFACT MODE both BLIND_PACKET [WITNESS_PACKET]
```

| Mode | First attempt | Fallback | Witness |
| --- | --- | --- | --- |
| `mismatch-persistent` | Live inversion | Live inversion | Existing baseline |
| `preemit-clean` | Ordinary selection | Authenticated selection if a fallback reaches the decision | Original current user |
| `preemit-verified` | Live inversion | Live inversion, then authenticated selection | Original current user |
| `preemit-wrong` | Live inversion | Live inversion, then authenticated selection | Optional sidecar |

The sidecar has exactly the shape `{"rows":[{"id":"…","prompt":[…]}]}`. Its tape supplies the proposed instruction. The writer always takes the live conversation from the blind packet. Matching and opposing sidecar arms use the same executable mode.

At a fallback terminal decision, the physical home period and cursor identify the successor site or the restore site after an owed job repeat. The fallback rereads the original current user and parses the offered and live terminal clauses with the same instruction parser. Authentication compares action, role start, physical token interval and token IDs, and decoded clause byte interval. The byte coordinates are relative to the current user text. The token interval contains the trimmed actionable clause. Earlier unrelated context at the same length can differ.

A match writes the authenticated action to the row selector before lookup. Existing source, row and emission operators produce the physical outcome. The selector is independent of the injector's enable bit, saved original action, receipt, and cached instruction. A refusal exits before lookup with `terminal=preemit_abstained`. Its reply ends at the preceding period, its post-check records `unverified`, and its exhaustion witness is empty.

The fallback `preemit` receipt records the site, step, home and period sources, incoming cursor, pending candidate, selected action, both clause witnesses, and actual emitted form/token/source. On refusal the selected action and physical row fields are null. A failure to extract an offered witness is `missing_witness`. A parsed offer that fails authentication is `witness_mismatch`.

## Reconstruction and finite evidence

Copy the five recipe files into the new Wick writer's `recipe/` directory, then run these commands there with a fresh destination and the sealed preceding writer as arguments.

```sh
bash recipe/build-wick.sh "$writer" "$prior"
bash recipe/finite-wick.sh "$writer" "$prior"
bash recipe/seal-wick.sh "$writer" "$prior"
```

The predecessor is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-mismatchretry/writer`. Four source files changed across the 23,971-file inventory. Exact patch reapplication reproduced each changed file. All 138 runtime tests and the native-space contract passed. The unit test with an opposing cached plan verifies both physical destinations, accepts a matching source, and rejects an opposing source.

Eight finite cases came from the predecessor panel. Each combination of actual site and action occurred twice. The disputed row was at step 18 for successor and 27 for restore. The observed physical forms were 9 for successor stop, 1223 for restore stop, and 1553 for either home decision. All nine finite arms replayed byte-identically. Clean and persistent baselines reproduced their predecessor. The original, matching sidecar, and same-length changed prior context yielded byte-identical full traces. Opposing action, shifted same-action clause, malformed witness, and absent witness all stopped before the next emission. An unadmitted home control produced zero attempts across all modes.

Verified returns matched the predecessor's transient fallback on every emitted token and complete physical step. At restore/stop, direct selection leaves the auxiliary `source_finish.selected`, `effective`, and `operator_only` fields null. The predecessor had already populated these auxiliary source objects. All other fallback fields agreed after accounting for the injector and selector receipts. The finite check tests this specific difference.

The full finite inventory is in `finite/finite.sha256` (SHA-256 `a7deb13ff58f05065c90d5fb37c26345694891a8e04898570f81f907b11ecc4e`). The eight compact cases are in `finite/cases.json` (SHA-256 `c73fb08544724014230daae104c863454dd3b23e783e292c6f0b908865bdb4ab`). The pre-review runtime and its finite traces are retained in the sibling directory `writer-before-selector-review`.
