# Pending-action reader candidate

The candidate recognizes a bounded instruction in the existing fenced pending clause of the current user turn. It reads D11 prompt token pieces with the predecessor's clause locator and cue-span mapper, and passes one optional integer boolean into the existing branch at the verified second source period. The artifact and writer outside this reader are inherited from #4185. The mode uses the slot-binding opener, original address checks and retry policy, and existing saved-job, native-job, terminal and fallback branches.

The historical calibration exercised only the initial lane. Total zero and two extra copies are outside the branch's capacity. Plain inclusion without a quantity or extra-copy qualifier is ambiguous. The reader abstains on those inputs, on home or unresolved objects, and on quoted, conditional, compound or conflicting commands inside the selected clause. It cannot resolve scope outside that clause. Two setup faults were retained on Wick. The first build lacked a mode import, and the first historical calibration completed raw replay before a jq summary parameter failed. The successful replay used the same candidate executable and a corrected summary checker.

## CLI and trace

Run the new arm through the existing diagnostic entry point.

```bash
"$WRITER/target/release/direct-retry-writer" "$D11" pending-reader both "$INPUT" > pending-reader.json
```

Each `baseline.passes[].role_handoff.pending_action` retains `mode: "inferred"` and the predecessor's `bit` and `inference`. The candidate adds `reader_inference` only under `pending-reader`. Its exact fields are below. Each span is nullable.

| Field | Definition |
|---|---|
| `bit` | Boolean or null. True requests one additional job copy. False requests zero additional copies. Null selects the inherited native fallback at a verified pair. |
| `status` | Reader disposition from the list below. |
| `clause` | Existing locator receipt with nullable `current_user_start`, `current_user_end`, `byte_start` and `byte_end`, the integer array `token_offsets`, and string `status`. |
| `verb`, `object` | Action anchor and bounded job/work referent spans. Any count words before the referent and contained in its noun phrase are included in `object`. |
| `negator`, `count`, `scope` | Local negator, trailing quantity phrase and optional after-pair scheduling phrase, respectively. |
| `consumption` | Null until the physical pair is verified. At that point, `{index, consumed_bit}` records the first slot after the second physically sourced period and the optional boolean used there. |

Spans contain integer `byte_start`, `byte_end`, `token_start`, `token_end`, `byte_first_in_token`, `byte_end_in_last_token`, plus `token_ids` copied from the exact prompt token interval. Token positions are absolute prompt positions. Byte positions are relative to the fenced current user content, while byte offsets within tokens are relative to their respective pieces. Ends are exclusive. Both physical source periods and the selected branch remain in the surrounding `opportunity` receipt.

The reader emits `job_action_bound` for a supported interpretation. Abstentions use `clause_unavailable`, `unsupported_scope`, `action_unrecognized`, `ambiguous_action_or_object`, `job_referent_unbound`, `source_evidence_unavailable`, or `unsupported_scope_or_count`. It requires one fenced command with supported local polarity, one job/work referent, and a supported count when the verb does not itself specify a repeat or omission. Total one maps to false and total two maps to true for counted statements. Extra zero maps to false and extra one maps to true. A qualifying direct omit or skip suppresses the additional copy, while local negation can reverse a supported omission or repetition. Bare repetition with a numeric count has ambiguous scope and abstains.

## Historical developer calibration

The locked offline Wick build passed 118 finite reader-runtime tests. New cases cover current-user and pending-clause fencing, job/work and non-job objects, competing cues, negation, total and relative counts, exact source spans, and rejection of a counterfeit source period before consumption.

Full JSON from candidate `slot-bind`, `pending-force-true` and `pending-force-false` was byte-identical to the stored #4185 outputs for all 512 historical rows. All four arms agreed on lane, opener, physical period receipts, complete step records, and emitted IDs through the verified gate on all 512 rows. The candidate matched the complete corresponding forced pass on every row after dropping the respective reader and forced-control receipts. The read matched 512 of 512 historical intent labels, compared with 128 of 512 for legacy inference, which abstained on the other 384. Candidate branches were 128 `saved_job`, 128 `native_job`, and 256 `terminal`. This was development calibration on #4185, with no fresh transfer or ordinary-client result.

The [patch](writer.patch) reproduces seven changed files from the predecessor, including the new parser and its tests. Wick receipts came from the [build](build-wick.sh), [calibration](calibrate-wick.sh), [calibration checks](verify-calibration.jq), and [seal](seal-wick.sh). The seal was written and independently read back at `2026-11-23T02:57:30Z` under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-pending-reader/writer`.

| Wick file | SHA-256 |
|---|---|
| `CANDIDATE.sha256` | `7008dad2c66f5258f9a792f5f7e7cb87f193c5a0fac2c76b59bfdab35d0337f5` |
| `source-tree.sha256` | `b28f0c33b75576e40a3fbc6dbbcf95be6a78bee981723fd92a2246e99cc5d8fb` |
| `calibration/calibration.sha256` | `d6fcf8167b2f4fc47c0e92914d3175c9f3b7e140c48f4d3b459a11dda8a177ca` |
| `target/release/direct-retry-writer` | `fb3c6316ded5f22ebbae4e3826dfbbfd10619b964a183cc80e901bf302ff8816` |
