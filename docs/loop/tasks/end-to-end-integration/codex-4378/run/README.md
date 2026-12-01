# Wick scope comparison

The staging command verifies the 4376 sources through the 4377 stage, applies
the two-time patches and copies the Wick entry points into a fresh directory.
Use the case manifest SHA-256 from the sealed data receipt. Build on Wick
before the GPU review. The GPU phases use the shared Wick lease, fail closed
on the process query and require one RTX 4090 (SM 8.9).

```sh
bash stage.sh NEW_STAGE
bash STAGE/test-idle.sh
bash STAGE/build-grader.sh COORD/grade-build
bash STAGE/build-wick.sh COORD/tail-build
```

After the pre-run review and FIT, run the stages in order. The coordinator,
case directory and client executable must be the frozen Wick paths. Copy the unit's standalone
`verify-head.rs` to the fresh coordinator. On Wick, build it there with
`rustc --edition=2021 -D warnings verify-head.rs -o verify-head` using the system
compiler. It reads the fitted words without linking the production head crate.
The launcher checks both source and binary digests.

```sh
bash STAGE/run-wick.sh COORD CASES CASE_PIN train
bash STAGE/run-wick.sh COORD CASES CASE_PIN reserve
bash STAGE/run-wick.sh COORD CASES CASE_PIN serve CHAT CHAT_PIN
bash STAGE/run-wick.sh COORD CASES CASE_PIN tail
```

- `train` captures both CUDA time points on 32 fit pairs and writes 512-word
  feature tapes. The four CUDA fits use the same closed-form integer update.
  Each head is independently read back, bound to its fit tape, checked for
  4,188 bytes and hashed before completing the fit stage. Portable Rust
  scoring verifies every fit distance and action. The paired metrics use the
  original stop and continue labels for both aligned and exchanged arms.
- `reserve` verifies the completed fit and frozen heads before capturing 16
  additional pairs. The CUDA scorer sees only IDs and carry coordinates.
  Its four reserve tapes are checked against the portable scoring witness.
- `serve` gives the ordinary client the original messages, source claim and
  authorized successor. Five arms run independently in cold processes.
  No grade or expected reply is an argument to the client. The separate
  grader checks the cold prompt state, release state, scored carry, distances,
  decision and full ordinary self-fed response, including decoded bytes and
  stop cause. The score hash binds the canonical CUDA TSV record with its
  terminating newline.
- `tail` verifies all 160 trace paths and committed IDs before replaying on
  CUDA from the captured release state, then checks full tokens and stop
  cause. Each stage writes a member manifest and completion marker into a
  fresh directory.
