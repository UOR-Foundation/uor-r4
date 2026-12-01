# ORDER: m2-train-grounded-replies, codex-4412 (verify continuous replay for grounded replies)

Lab: codex. Item: [m2-train-grounded-replies](../../../../roadmap/items/m2-train-grounded-replies.md) (#73). References #26.
Base: `ca5ee88eb5ab7c4b15d97a5a4e4d5d24f128e05b`.

## Goal

[codex] Verify the measurement needed before training the recurrent writes to follow a requested fact. The 4411 native joint checkpoint scored 2/96 ordinary TRAIN replies, compared with 48/96 for equal-byte aligned suffix counts. Both missed all 24 changed-fact pairs. The next causal training contrast needs to know whether a saved answer depends on real carried state. A continuous replay can check each consumed ID once. This unit tests that instrument on a synthetic fixture. Its outcome decides whether that replay can enter a later source-credit registration. Training, holding a useful conversation and the M2 bars are outside this finite result.

## Cancel probe (run first)

[codex] Main includes 4411's exact native/count comparison and its ordinary served checkpoints. The old stock CUDA evaluator resets its carry and shift at the start of a record. Repeating cold calls for every prefix does extra work. The separate sequential observer has a compiled SM89 kernel and host controls; the pinned synthetic qualification has no physical receipt at the time of registration. No other open PR claims this work. The base, five completed #73 dependencies and stock CUDA behavior were checked before this ORDER.

## Native-space contract

[codex] The fixed V4 model has 4,096 original-ID slots, D=1,024, six layers, four feedforward branches, eight PKM heads and 16 subkeys per bank. Configuration, seed, loss kind, carry-band code and model step are header state. The token permutation and inverse are u16. The i16 parameters include embeddings, coarse and fine readout, final norm and hierarchical lifting projections; each layer's norms, shift taps, gates, shared input transform, recurrent rotor and K/V/Q transforms, feedforward lifting transforms and subprojections, and all PKM subkeys and values. Diagonals and norms use Q12; shears, embedding, shift and PKM parameters use Q15. Native serialization uses the stock little-endian UORBFY04 model codec and checksum. This fixture initializes deterministic parameters and leaves them fixed. There are zero target updates, gradients, moment updates, model exports or training resumes in this unit.

[codex] Session state consists of a token counter, six layers of 1,024 signed i32 carry words and seven lagged i32 shift vectors per layer. The original ID and slot permutation determine the token address. Observe the input and winning original IDs, carry and shift, the per-head A/B candidate scores, four selected product slots, raw selected scores, four weights and four logical value offsets; compare every layer's read vector and gate words, seven final-layer/readout vectors, and the 131-word head trace. Raw-word counts per consumed input are 6,144 carry, 43,008 shift, 2,304 route, 6,144 read, 1,536 gate, 7,168 tail and 131 head. The CUDA observer and prepared native Rust are compared synchronously. Ordered fixture input and exact transition counts bind logical time. This covers logical model addresses and selected vectors; it makes no claim about host/GPU physical pointer equality, every hidden intermediate or WASM execution.

[codex] Shared stock definitions are the V4 integer operators in `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` and the AOT `bfy_v4_eval_records_kernel` in the pinned stock CUDA source. The observer adapts its state input and observation outputs. The prepared Rust callbacks collect actual native operator results. The staged `src/lib.rs` and `src/gpu.rs` specify field order, exact comparisons and integer layout. Stock CUDA is an independent outcome/endpoint oracle. The intermediate word oracle is prepared Rust versus instrumented CUDA. The prospective trainer uses signed i64 flat gradients and i32/u64 Adam moments, separate from its served UORBFY04. This finite program has no optimizer. Shared browser code and the prospective trainer are outside the execution boundary.

## Files in scope

[codex] Source-only reproduction, registration, finite evidence and report under `docs/loop/tasks/m2-train-grounded-replies/codex-4412/**` and one result in the M2 research notebook. Preserve existing checkouts, other labs' jobs, private training data, earlier receipts and held seals.

## Done when

[codex] Pin exact host, device, fixture, both cubins, driver and stage members. Obtain independent FIT and record D67 pre-run review. On an available Wick GPU under its shared lock, run the fixed nine-ID warmup and ten-ID continuation, stock on warmup and full record (28 transitions total), and sequential replay (19 transitions). Require equality on every observed word, identical stock winner IDs, nonzero stock warm carry and shift, exact warm-state reinjection and exact stock final carry/shift. Four independently corrupted captured words must each fail at the correct position. Archive the actual start, exit, identity, measured time and receipts. Retain and diagnose any failed attempt. A passing arm qualifies this bounded comparison only. An instrument failure blocks its use for real arms until repaired and retested.

## Stop and ask if

[codex] Any expansion into training, opening a held set or changing owner constraints requires its own authority. Busy hardware defers dispatch to a verified available device under this sheet. A rental requires a separately reviewed device release. A failed synthetic check is an instrument finding.

[codex] Pre-run field clarification. The 131-word head contains three choices and 64 coarse and 64 within-cell scores. All choices, coarse scores and eligible fine scores must match exactly. When BOS is in the winning cell, the prepared Rust marks its excluded fine score with i32::MIN; the CUDA observer records a present score. For that one ineligible slot the comparator checks the declared mask convention. Only the other slots support a claim of bit-identical scores. The fixed original-ID winner must agree on every transition. The recoverable host/device source and upstream Git identity are now under [source](source/README.md).
