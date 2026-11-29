# U4 source-entry packet contract

Schema: `uor-r4.p4-source-entry-split/1`. This is source-entry inventory on already-opened TRAIN, not a model result, held test, selection result, or span-boundary solution.

Canonical transport is newline-delimited JSON. Each `*.input.jsonl` row is target-blind and contains only:

- `case_id`: SHA-256 of the original case ID; `group_id`: SHA-256 of the intact reciprocal pair; `partner_id`: hashed mate ID (null for historical controls).
- `prefix_ids`: complete original protocol-2 prefix token IDs, including the current user; `prefix_sha256`: SHA-256 over each ID encoded as little-endian u32; `user_bounds`: half-open original-position interval `[lo,hi)`.
- `candidates`: every causal token position in the current user interval. Each candidate carries `address:{position,token_id,same_id_ordinal}`, byte offsets relative to the current-user message, and separately declared `admission` (`content` or `formatting`). No passage, role, answer tag, source label, question offset, article identity, score, or chosen address is present.
- `no_source:true` declares an additional null choice. It does not assert that the row truth is NoSource.

Detached `*.truth.jsonl` binds the same hashed IDs, prefix digest and user bounds, plus `address` (or null), token-exclusive `span_end`, `alternate_addresses`, and hashed `article_group_id`. The official source had exactly one answer annotation on every positive row, so `alternate_addresses` is empty. Truth address is an original prefix position/token ID/same-ID ordinal; it does not claim selection or automatic full-span realization.

Split is deterministic and whole-article disjoint within each original tape: 236 rows / 118 reciprocal groups / 32 articles for fit; 58 rows / 29 groups / 7 articles for internal evaluation. These are all opened TRAIN. There are no held rows.

Historical controls are separate `protected-controls.*.jsonl`: four replay-only rows, never training or tuning, expected token ID 1074 at positions 19,36,36,19. Their input originated from the authenticated historical blind packet SHA-256 `17048e57248b052e0e89deaa3d8d47d930e84fe9db938383be41b6d2c737a048`; detached roster SHA-256 `724263720470d93b63c1f99d19f6d0f78d6c9bb809022ee69bff12adc9ce043d`.

GPU decoding may losslessly flatten `prefix_ids`, candidate addresses and row offsets. Only fit truth may be exposed to fitting. Internal-evaluation and protected truth remain detached for later host grading; all three input files may be captured independently. Canonical row order is file order.
