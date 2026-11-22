# Resolving the fourth sentence and finishing at copy release

This Wick diagnostic changes the fourth-sentence decision after the actual repeated-job period. The D11 artifact, preceding diagnostic writer, bound-negator feature, two populated restore rows, row counts, integer history, copy primitives, two evidence checks and selective retry are inherited from the [negator-action run](../negator-action/README.md). The inherited input packet authenticates the two declarations used by the shared prefix writer. Source resolution receives the original prompt tape and the actual emitted steps, with the declaration offsets used by the existing prefix writer. The packet supplies no requested order, fourth-source target, finish label or expected reply.

```sh
direct-retry-writer ARTIFACT bound-negator|resolve-source|defer-finish|source-finish|wrong-address|early-finish both INPUT
```

| Policy | Behavior at the actual third-period restore |
|---|---|
| `bound-negator` | Runs the unchanged #4174 path and emits its original trace schema. |
| `resolve-source` | Resolves an eligible copy to an authenticated source. For explicit compound actions, preserves the inherited schedule. |
| `defer-finish` | For an eligible copy followed by finish, uses the inherited home source and queues finish. |
| `source-finish` | Resolves an eligible copy and, when it precedes an affirmative finish, queues the finish. |
| `wrong-address` | Uses the other authenticated source for an eligible copy. |
| `early-finish` | For an eligible copy followed by finish, selects the existing EOS row at the third-period restore. |

The extended reader uses the frozen final-clause locator and native BPE tape. It recognizes an ordinal or a relative `where I/you/we live/work` reference or direct job/home object after a supported copy verb. It uses the inherited negator vocabulary and the unique, whitespace-adjacent binding rule. A new, directed negative copy with an authenticated referent selects Stop in the source-resolving policies. A missing plan, unbound negator, ambiguous plan, unauthenticated source, or unhandled precedence retains the inherited decision. The operator orders explicit eligible verbs by occurrence in the selected clause. Finish preceding copy retains the inherited decision, so the controls can expose precedence and scope failures. The lexical grammar is finite and punctuation in the frozen locator can remove an earlier command from the scan.

The inventory lists the actual period-terminated sentences in order. A physical source requires an observed role opener, an exact integer relation immediately before the first copied value token, a user-turn fence and contiguous original prompt addresses through the period. Ordinal resolution uses the first two inventory slots, and relative resolution requires a unique matching role among those slots. The `operator_only` witness calls the same resolver after reversing those two slots, carrying the original role and source records with them. It has no effect on decoding, cursor state, the ordinary prefix or full-reply scoring.

The two restore rows still name EOS and home opener token 617. Selecting a job source whose opener is 2997 leaves 617 as the actual emitted token and records `opener_mismatch`. For a selected home source the writer passes the authenticated value address into the original fourth-home cursor gate. The committed reads must use successive `Entry::Next` addresses on the original prompt tape and the physical period must be the last read. A queued finish can be consumed once, at the following lookup, only after that exact period. The `finish_eos` receipt records the inherited fourth-period EOS row and actual emitted token. An unrelated EOS can still appear in the emitted steps without satisfying this release witness.

New policies record these receipts in `.baseline.passes[].source_finish`. The frozen baseline can be graded from its existing indexed steps and third-period receipts.

## Release build and historical calibration

Apply [writer.patch](writer.patch) to a verified copy of the sealed negator-action writer and install [source_finish.rs](source_finish.rs) as `crates/uor-r4-discrete/src/instruction_source_finish.rs`. Build the direct-retry manifest on Wick with Rust 1.97.1 using `--release --offline --locked` and an owned target directory. Run the full reader-runtime tests, [calibrate-wick.sh](calibrate-wick.sh) and [seal-wick.sh](seal-wick.sh). The candidate seal binds the inherited byte tables and locator, patch, complete hashed writer source, binary, calibration, and first rejected build.

The 104 reader-runtime tests passed. The new finite tests exercised scoped negation, ordinal and relative references, swapped slots, an incorrect physical address carrying the same token, and exact-period release followed by single finish consumption. The initial build failed on cursor-trace field visibility and a closure lifetime. Its source and logs remain in the sealed writer.

On 256 historical prompts, `bound-negator` reproduced the predecessor bytes. All five new arms preserved the original indexed prefix, carried bound-negator feature and two populated row placements. The source-resolving, combined and early-finish arms each witnessed the physical home copy release on 32 copy-only cases, and the wrong-address arm recorded an opener mismatch on those same 32. Historical calibration contained zero recognized copy-then-finish clauses. Explicit delayed finish was exercised in finite tests. The writer build and calibration did not use the fresh held panel.

The Wick seal is under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-source-finish/writer`.

| Item | SHA-256 |
|---|---|
| Candidate manifest | `7df362eb5463b0a5c36cb2d981eb58621f7edf85de23c559923ba9008a9058f2` |
| Executable | `919e5922deba4e7f0559f6dff855c42746de6b45e9df56e56b6a1e72a3b47027` |
| Source tree manifest | `7d68d47f3b7b78329a47a10b1192ffb10ce0fe9c013bde1424d965409bbdf3b7` |
| Historical calibration manifest | `1d50baebc35f856686a90fc328c1cdd63fe07c0d88269cc94b981f0431b784ca` |
