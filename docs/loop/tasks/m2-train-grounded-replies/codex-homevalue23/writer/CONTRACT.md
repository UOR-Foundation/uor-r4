# Authenticate the final home value entry

The Wick integer writer starts from the sealed #4204 source and D11 artifact. Use `both` for the inherited selective retry policy, with independently initialized state in each pass.

| Policy | Final home value entry |
|---|---|
| `pending-home-live-auth` | Existing #4204 selection and copy |
| `pending-home-value-auth` | Authenticate the original current-user home address and admit one typed entry to the existing home span when it needs entry |
| `pending-home-value-wrong` | Propose the original job address when it carries the same first value token, and verify it under the same home-address predicate |

The gate requires an applied #4204 assistant ` live` read and the following native ` in` on that physical trace. The ` in` lookup must carry the actual assistant source. The next lookup must carry the actual source from the ` in` step. The gate runs once per pass. It reads the original prompt and the existing declaration coordinates from the strict dispatch object.

Both arms use the existing role and span verifier, followed by the typed `Entry::Next` read. The verifier binds the expected home address to the current user and a bounded declaration ending at its original period. The wrong arm first verifies the job declaration and same token identity. The home verifier then declines the different address. The available span receives an authenticated entry at the current decision. An already-ready home span, a competing cursor or native EOS keeps precedence. The original advance, period release and EOS methods govern every following decision.

The per-pass receipt is `role_handoff.pending_action.home_value`. It records zero-based physical step indices, the live and in sources, both declaration operands, the proposed source and token, the old generic active cursor, the carried and lookup cursors, the native stock read, and the final typed read. `downstream_cursor` records the next actual incoming cursor when a next lookup occurs. The status `native_ready` records successful address authentication with the existing already-armed span retaining entry. `applied` records a newly armed span's physical emission through the existing entry method. Such a step has `action=home_value_entry` and raw kind 10. Its subsequent physical sources and cursors are recorded in the unchanged raw-step format and the existing fourth-home span receipt.

The finite replay uses 18 sealed predecessor probes and 120 archived #4204 cases, including the complete 72-case residual, both orders of previously exact home continuations and all 24 historical retry cases. It checks the rebuilt baseline against predecessor bytes, the wrong arm against baseline execution after removing the receipt, the authentic pre-entry prefixes and native controls, and original addresses through the existing cursor. Unknown dispatch fields and an added sidecar are rejected. The reader and artifact digests remain enforced by the writer.

Run `build-wick.sh`, `finite-wick.sh` and `seal-wick.sh` in that order with a new Wick writer root and the sealed #4204 writer root as arguments. The seal checks unchanged source bytes, source symlinks, exact application and reversal of the published patch, the historical finite evidence and the compiled writer. The local recipe contains no prompt capture or binary.
