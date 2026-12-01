# 4402 ordinary replies and reference-prefix diagnostics

Build the cold driver with the canonical 4386 SM89 cubin linked for the stock teacher batch. The ordinary client is the byte-preserving 4400 `uor-chat` from `writer-byte-boundary/bin`.

```sh
BFY_V4_INT_CUBIN=/absolute/path/ordinary.sm89.cubin \
cargo build --locked --offline --release --features physical --manifest-path cold/Cargo.toml
```

Use a private directory and `umask 077` on Wick. The cold release schema is `uor-r4.4402-cold-release/1`. Its `driver`, `chat`, `tokenizer`, `cubin`, `projection`, `fit`, `fit_complete` and `run_go` fields are pins with `path` and `sha256`. Use absolute input paths. `checkpoints` maps `frozen`, `aligned4x` and `aligned1x` to pins. The `gpu_uuid` is the Wick RTX 4090 UUID. `projection` is the released blind panel of literal role messages and original prefix IDs. The driver verifies the product tokenizer, byte-preserving product binary, stock cubin, frozen parent and exact retokenization.

The teacher release schema is `uor-r4.4402-teacher-release/1`. It contains `cold_release_sha256` and the `truth` pin. Hold the truth file and its release out of the free-running phase.

```text
v4-natural-weight-cold preflight COLD_GO COLD_SHA
v4-natural-weight-cold teacher-preflight COLD_GO COLD_SHA TEACHER_GO TEACHER_SHA
v4-natural-weight-cold ordinary COLD_GO COLD_SHA NEW_ORDINARY
v4-natural-weight-cold physical COLD_GO COLD_SHA NEW_PHYSICAL ORDINARY
v4-natural-weight-cold teacher COLD_GO COLD_SHA TEACHER_GO TEACHER_SHA NEW_TEACHER PHYSICAL
```

The first two commands check identities and prepare arrays without running the model. The ordinary, physical and teacher commands run only after the independent FIT and top-session pre-run review. Run physical and teacher under the same exclusive Wick lock as the fit, with its released GPU as the sole visible device, `CUDA_DISABLE_JIT=1` and `CUDA_DISABLE_PTX_JIT=1`. Clear both CUDA force-JIT overrides. GPU identity is verified through the driver.

Each ordinary process takes the frozen or fitted artifact, original role messages and a 32-proposal cap. Each physical replay must reproduce original emitted IDs, exact response bytes, EOS or cap, and the SHA-256 of each carry and shift boundary. The capture schema is `uor-r4.4390-reply-captures/1` with one `ARM/capture.json` under each backend output. Routing and read states are outside the canonical tap.

Each teacher checkpoint calls the unmodified CUDA record evaluator once over both the original and partner answer assignments for every prompt. A one-token causal offset predicts each answer ID from the history and preceding authentic reference IDs, up through EOS. The evaluation mask begins at the first lexical answer position. The record includes the target to name the prediction boundary, and its own token is processed only after that boundary. The diagnostic checks the stock greedy ID against each free-running proposal wherever their inputs still agree. The teacher record includes a flag marking original lexical IDs present anywhere in the unmodified prompt. EOS has no lexical presence flag. Teacher output contains the stock top ID and supplies no pre-truncation rank or per-cell score.

`capture.sh DRIVER DRIVER_SHA COLD_GO COLD_SHA TEACHER_GO TEACHER_SHA NEW_OUTPUT` performs the reviewed dispatch under the shared lock and rereads all captured members before sealing the output. Pass the pinned releases and executable by their absolute paths. Invoke the wrapper outside an already-held Wick GPU lock.

The `fit` pin identifies the training FIT review, `run_go` identifies the actual training GO, and `fit_complete` identifies the sealed trainer `fit/COMPLETE.json`. Preflight rereads the top ledger and all members of both arm ledgers, verifies each arm's own receipt, and binds the release checkpoint path and digest to that arm. Byte-identical 1× and 4× artifacts remain two separate recorded arms.

`prepare-release.sh DRIVER DRIVER_SHA TRAINING_FIT TRAINING_COMPLETE COMPLETE_SHA PAIRED_PANEL PROJECTION_SHA TRUTH_SHA NEW_OUTPUT` pins a completed fit and the panel, emits both releases, and executes the host preflights. Review these receipts before timed dispatch.
