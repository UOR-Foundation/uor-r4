# Pending job at a verified release

The [order](../../../loop/tasks/m2-train-grounded-replies/codex-pendingaction22/ORDER.md) separates the next job action from the existing terminal instruction. The candidate inherits the [relation-veto writer](../job-relation/README.md), including D11, role intake, supplied and validated declaration addresses, second-job copy, and selective retry. Each pass inventories actual emitted sentences. A release becomes eligible only after consecutive job and home sentences in either order have contiguous value and period sources at the two validated addresses.

| Mode | Action at an eligible release |
|---|---|
| `relation-veto` | Replay the sealed predecessor policy and output schema. |
| `pending-none` | Use the carried terminal instruction immediately after the second physical period. |
| `pending-job` | For home-first replies, reread the original own job opening row using its exact D11 form, history, tail and retry lane. After that opening is emitted, read the original job relation, value and period through the addressed cursor. For job-first replies, retain the inherited post-home job path. Restore the terminal instruction only after a verified repeat of the original job reaches its physical period. |
| `pending-inferred` | Read the fenced current-user sentence preceding the terminal sentence with the inherited token-piece and object readers. The finite verb/object relation binds a job reference to copy, repeat, echo, add, skip or omit, with adjacent negation. An ambiguous or absent binding preserves the native branch. |

The two constant arms differ only in the supplied bit. The writer takes the predecessor's strict packet and reads no expected replies or treatment labels. Home-first exact reread uses the existing job-form eligibility and saved row. A missing row can exhaust or fall through the existing ladder with its miss recorded. The repeated job starts with the row's literal opening token. Its relation and connector start at the validated job value address minus two, followed by `Entry::Next` reads from the original user turn. After the initial rebase, every next read checks both cursors against the preceding physical source. The runtime adds trace state while retaining the serialized D11 artifact.

The per-pass `.role_handoff.pending_action` receipt carries the selected bit and its addressed inference spans, the release order and both period indices and sources, the exact opening lookup and consumption, the actual copy reads, the verified repeated period and the effective terminal state and its first emitted token. `.instruction_carry.consume` records the input state and consumption index of the existing terminal reader. Each retry starts with its own fresh state and reports its own receipts.

## Wick replay

Apply [writer.patch](writer.patch) to an owned copy of the verified predecessor source and install [pending_action.rs](pending_action.rs) as `crates/uor-r4-discrete/src/pending_action.rs`. Build the inherited direct-retry manifest on Wick with `--release --offline --locked` and an owned target directory.

```bash
"$WRITER/target/release/direct-retry-writer" "$D11" pending-job both "$INPUT"
./calibrate-wick.sh "$WRITER" "$PRIOR_WRITER"
./seal-wick.sh "$WRITER" "$PRIOR_WRITER"
```

[Calibration](calibrate-wick.sh) reads the historical #4179 packet referenced by the #4181 calibration seal. It compares the original and candidate `relation-veto` output byte for byte. The [readback](verify-calibration.jq) verifies actual source addresses, exact saved openings, repeated periods, single terminal consumption, equal pre-release tapes and job-first parity with the sealed writer. The full Wick reader suite ran 112 tests. The two added finite tests cover a wrong physical period, positive and omitted instructions, wrong-role and ambiguous abstention, and one terminal consumption.

On that historical packet, all 144 home-first and 176 job-first rows reached an eligible pair. The two forced bits selected terminal lookup just after period two or period three, respectively. The inferred arm selected the positive job bit in all 320 historical requests. In each repeat arm, all 72 home-first stop branches and all 176 job-first branches emitted EOS. The 72 home-first append branches reached the existing home opener after the verified repeat and exhausted before its next token. The three historical candidate arms each retained a single attempt per case. The packet contains positive repeat requests. The omitted inference check used a finite fixture, and the constant-zero historical arm exercised the swapped bit.

Wick sealed the candidate at `2026-11-23T00:46:58Z` under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-pending-action/writer`. The SHA-256 of `CANDIDATE.sha256` is `9a1cbc28c01758e50d62d349a602b08e261aa47112b38d58de4c891baca54204`. An initial reader-test fixture attempted to clone a non-cloneable step and was rebuilt with independent tapes. The initial seal used the wrong filename for the inherited first-role module. The writer retains both failure logs and the passing replacements.
