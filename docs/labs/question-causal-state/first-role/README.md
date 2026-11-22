# Requested role at the opening read

This Codex Wick diagnostic changes the owned form query at emitted index zero under the [first-role ORDER](../../../loop/tasks/m2-train-grounded-replies/codex-firstrole22/ORDER.md). It starts from the sealed [source/finish writer](../source-finish/README.md) and uses its D11, exact reader, dispatch schema, declaration authentication, cursor, third-period rows, release, and selective retry. It keeps the predecessor's 48-token cap. Each pass starts with the original prompt and a fresh native history, takes one opening decision, and continues on its actual emitted tape through EOS, exhaustion, or the cap.

```sh
direct-retry-writer ARTIFACT source-finish|first-neutral|first-role|first-inverted|first-job|first-home|first-stored both INPUT
```

| Mode | Opening state consumed | Support at the real owned key |
|---|---|---|
| `source-finish` | Predecessor query | Original D11 rows and original form routing |
| `first-neutral` | Abstain | Two equal literal rows |
| `first-role` | Inferred job or home | Two equal literal rows |
| `first-inverted` | Invert the inferred role and preserve abstention | Two equal literal rows |
| `first-job` | Supplied job | Two equal literal rows |
| `first-home` | Supplied home | Two equal literal rows |
| `first-stored` | Inferred job or home | Original D11 rows and original counts |

The role input is the literal current-user fence and the frozen D11 BPE address table. A finite relation recognizer uses anchored first and second slot phrases, before and after, then and followed by, and start-with phrases. It associates each cue with an explicit job or home mention or a relative `where I/you/we live/work` phrase. A second-slot cue assigns the complementary first role. Bare mentions, conflicting role cues, interrogative sentences and explicit continuation clauses can abstain. The intake exports absolute input token spans with token IDs and byte offsets inside their endpoint tokens. It uses no expected order, reference reply or annotated instructions. The existing authenticated declaration inputs stay on their predecessor paths.

The default state order on abstention is form 1223 then form 1553. Home state reverses this order. The opening comparison uses the native owned history key `[0,0,0,1,0,0,0,1]` with no cursor and no tail token. The controlled overlay gives both literal entries two right counts and zero wrong. It records the original stored slots and the explicit overlay disposition. The original normal rows carry 1,682 right counts for form 1223 (token 2997) and 1,675 for form 1553 (token 617), each with zero wrong. In `first-stored` the original rows go directly to the selector, so a stronger original standing can beat the first listed form. The ordinary across-form compare keeps the earlier form on a tie in the equal-support arms. The selected form entry supplies the actual emitted token. The opening state and its overlay have no effect after index zero.

Each nonbaseline pass adds `.first_role` with fenced offsets, relation signals, inferred and consumed states, one-shot consumption index, and the actual opening lookup. Under `.first_role.lookup`, `placements` records physical row keys, original stored slots and control counts. `state_lookup.rows` records the actual selector attempts and `state_lookup.winner` names the chosen form, key, literal and token. `emitted_token` and `emitted_source` report the emission after the unchanged writer operators. The existing indexed steps expose the next constituents, entry, contiguous sources and periods where reached. The source/finish policy and its trace remain the original combined `source-finish` in every arm.

## Release build and historical calibration

Apply [writer.patch](writer.patch) against a verified copy of the sealed source/finish writer, and install [first_role.rs](first_role.rs) as `crates/uor-r4-discrete/src/instruction_first_role.rs`. From the copy's source root, run the release build and reader tests on Wick using the owned target roots.

```sh
CARGO_TARGET_DIR="$WRITER/target" cargo build --release --offline --locked \
  --manifest-path docs/labs/question-causal-state/direct-retry/Cargo.toml
CARGO_TARGET_DIR="$WRITER/test-target" cargo test --release --offline --locked \
  -p uor-r4-reader-runtime
"$WRITER/calibrate-wick.sh" "$WRITER" "$PREVIOUS_WRITER"
"$WRITER/seal-wick.sh" "$WRITER" "$PREVIOUS_WRITER"
```

[calibrate-wick.sh](calibrate-wick.sh) reads only the sealed historical input and fixed artifact. It compares `source-finish` output byte for byte against #4176. [verify-calibration.jq](verify-calibration.jq) checks role spans against the physical prompt, the real row keys and two qualified attempts, fixed control counts, winner and emitted token, and the downstream policy. It reports the first value receipt, later-step equality, third restore and terminal state. [seal-wick.sh](seal-wick.sh) verifies the narrowly scoped source changes, reverse patch, inherited lexical tables and source/finish implementation, and the candidate evidence. The candidate writer has no fresh held input or output in its calibration or seal.

The first build failed at module visibility checks. An initial calibration checker used a zero fingerprint where the empty prime-product history has two identity words. The first calibrated implementation also misclassified the historical phrase `a second time` as an output slot on 64 rows. The final grammar excludes iteration ordinals and finite tests cover that negative. The Wick seal retains the original rejected build, calibration, and preliminary traces with their source and executable.

The Wick writer is under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-first-role/writer`.

The 108 reader-runtime tests passed. The finite fixtures cover current-user fencing, single-use consumption, historical slot and relation forms, an absolute order that opposes mention order, a question, conflicting cues, a negated cue and unrelated repetition. All 256 historical prompts recognized job as the requested first role. Neutral, inferred, constant job and stored emitted 2997 on all 256, and every later indexed step matched the source/finish baseline. All 256 in each of those modes reached the third-period restore and terminal EOS.

Inverted and constant home selected the real home row and emitted the full `[617,2097,315]` opener on all 256 historical prompts. At index three, all 256 reported `opener_mismatch` with a null source. The writer's first cursor entry requires the job opener; the unchanged home gate waits for a copied job period. It stayed dormant on all 256. Each arm reached EOS on 152 and the token cap on 104, with zero third-period restores. The historical home arm therefore establishes control of the opening row and all opener constituents, with a first-value entry failure.

| Item | SHA-256 |
|---|---|
| Candidate manifest | `9d9467a3a54d4a0eb366cdf46697c1b2d73ba8d4babb5d3b3d3d31844fc39d4e` |
| Executable | `2ac581b3b1af7cd6fa803e833f223208be505bba84c455edeaea3a26ecd5904f` |
| Source manifest | `4ca75c62be0f08204fcac2432f06953dda207073da779f69a716a0f905ad70ee` |
| Historical calibration manifest | `d917638a7345d41ad664c04eb55c44dbca73857029a573eae028edef32e5e0f6` |
