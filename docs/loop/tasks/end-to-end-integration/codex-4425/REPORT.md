# [codex] S21b native optimizer delivery

## What did not work

[codex] All four S21b arms achieved 0/1 strict reciprocal articles. Correct and exchanged labels both changed ranks. The original experiment compared the optimizers on synthetic gradients before the article run and omitted its registered real-gradient comparison. The repair was performed retrospectively, after that run.

## What changed

[codex] The research optimizer updates only the native WQ and WK projections. The S20 replay now returns its already computed gradient alongside the same published diagnostic record. A finite, opt-in host test compares the canonical full optimizer and the scoped optimizer using that actual gradient. The initial experiment and repair orders retain their separate dates.

## Measurements

[codex] The original one-article experiment had 3/4, 2/4 and 0/4 correct-source rank-one results under correct, exchanged and disabled training. The repair regenerated the complete first S20 TRAIN row. Its loss was 32,619 and its WQ/WK gradient L1 magnitudes were 2,063,570 and 2,236,700. At model step 10,423, both trained weight projections and all twelve first/second-moment arrays agreed bit for bit. After restoring WQ, WK and the step counter, the complete scoped state serialized byte-identically to the original. [Original results](../ncq-001s/S21B-REPORT.md) · [Frozen-gradient receipt](../ncq-001s/s21b/evidence/frozen-s20-parity.json)

## Checks run at the head

[codex] The D84 Apple M1 test loads the pinned original tokenizer and checkpoint, compares the entire S20 receipt, calls the actual canonical and scoped optimizers directly, and checks all intervened weights and moments. Reproduce with `S21B_FROZEN_INPUTS=/path/to/pinned-inputs cargo test --release --locked --offline --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s20/Cargo.toml s21b_real_frozen_s20_gradient_matches_full_optimizer -- --ignored --nocapture`. The native-space contract passed. The original S21/S21b grading receipts and original inputs were preserved. The exact-head review found that missing KV or mismatched native gradient/moment buffers could panic after a partial update. The corrected API validates WQ and WK before mutation, returns a recoverable error, and the finite invalid-input regression confirms byte-identical model state and untouched query moments on failure. The real frozen-gradient receipt remained identical after the fix.

## Skills used

[codex] The native-space cycle checks cover checkpoint bytes, shared native operators, original input identity, and full state restoration. The reviewer independently rechecks the frozen case and prior evidence.

## Still open

[codex] S21b is a one-article diagnostic. The retrospective comparison cannot establish that the prospective order was followed on the original run, GPU parity, source-binding transfer, or ordinary generated-language quality. Both S21 and S22 reserved TEST sets stay sealed for this check.

## Plain summary

[codex] Real frozen source-address gradients update the intended integer arrays exactly as the canonical optimizer does on this recorded example. The tested article still selects the wrong fact on one of its questions. References #4064.
