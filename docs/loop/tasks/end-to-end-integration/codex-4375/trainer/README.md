# V3 release supervision finite replay

The ordinary base kernel uses the mask bit at the target token's index, after consuming the preceding token. The tape is the literal-role prompt followed by the complete authenticated copy and one authored target ID. A stop target is EOS. A continuation target is the first ID of the authored continuation. The one-bit mask is the release index. The replay checks two cases from the sealed historical #4374 family with synthetic native model weights. It runs two finite AdamW transitions to check restart semantics. It produces no trained endpoint or capability score.

The host check reconstructs the release index from the pinned case, validates the corresponding original prompt slice, and checks the hash of the full fed prefix. Independent authentication and exact assistant-reference reconstruction were performed in #4374 before the fixture was sealed. A shifted mask and an empty mask both fail validation. A deliberately empty mask sent directly to the device yields zero loss, zero labels, and all-zero gradients. Each valid tape yields one device label, including the stop EOS. The full gradients match the independent native reference. The gold coarse row and at least one fine row in the gold cell receive nonzero derivatives. The fine witness requires a row whose token is absent from the consumed prefix, so input-embedding gradients cannot explain it.

The first device AdamW result matches weights and both moments from the integer reference. The weight serialization is decoded and re-encoded byte for byte. A new device engine consumes the decoded model and exact captured moments, then its second transition matches uninterrupted execution on all weights and moments. Moments are preserved in memory in this finite fixture. Its final decoded model calls the ordinary writer's native `ButterflyV3Model::step` path. Both release elections agree with the physical CUDA reader on the greedy ID and gold-target integer mass. The fixture checks integer operator behavior and restart, while #4374 separately checks full carry, history, count and elected-ID parity through the command-line source-copy client.

## Reproduce

Use the #4374 custody restoration instructions to obtain the verified `cases` directory. From the repo on Wick, run the following with a fresh local output path.

```sh
bash docs/loop/tasks/end-to-end-integration/codex-4375/trainer/run-wick.sh VERIFIED_CASES NEW_OUTPUT
```

The script builds the original CUDA source ahead of time with CUDA 13.1 and requires the resulting cubin to match the SHA from #4361. Rust compiles against the unmodified #4361-era base host driver. The entry points are `bfy_v3_batch_fwd_bwd_kernel`, `bfy_v3_adamw_update_kernel` and `bfy_v3_eval_records_kernel`. The #4369 `legacy.sm89.cubin` file uses the later opening-margin ABI with extra arguments. Its distinct hash fails this build's pin. Its original use through the base driver failed with `CUDA_ERROR_INVALID_VALUE` before backward execution.

## Long tapes and tiling

The historical base backward ABI has no starting carry or shift-history arguments. Each launch zeros the carry. The first three forward positions derive history from zero when the required lag falls before the current tile. The workspace called `shift_ws` holds reverse adjoints. A streamed forward pass followed by the unchanged backward launch at the final tile would lose the prior state at the boundary. A truncated-gradient implementation would require a reviewed ABI accepting both native carry and all three norm-history taps with explicit boundary detachment.

The base kernel accepts a dynamic whole-record capacity. Its activation workspace alone is `4 * batch * (3 * layers + 2) * max_seq_len * dim` bytes. That is 160 MiB for one 4,096-transition D512/L6 row. The finite release fixture only tests the short pinned pair. A long-record measurement needs separate full-prefix capacity and parity evidence before interpreting any weight update.

Run the synthetic maximum-capacity check after loading the same cubin, with the Wick lock and CUDA environment from `run-wick.sh`.

```sh
release-mask-finite --capacity VERIFIED_CASES/cases.jsonl bfbab45ae0ff7a5a758115318434dfa20da46e39d038d71aec8b3232e0d34cf1
```

This check repeats historical authenticated prefix tokens to bring both synthetic rows to 4,096 causal transitions. It compares physical CUDA and the ordinary native reader at release on the elected ID and target mass, then runs the base backward kernel and checks its two supervised release labels. Its optimizer update count is zero. Repeated synthetic inputs establish a resource and execution bound. The real natural tapes have different role histories and require their own post-fit ordinary-client tracking.

## Registered matched update

The trainer accepts the sealed six-row TRAIN tape and the exact zero-arm step-89 model and moments from #4371. Inspect the tape on the host before device dispatch.

```sh
fit_pin=57b9cd92403fe1387a46b42bde5309c9447d5d69a4cdaa857aaf62c5a2747415
release-mask-finite --check-fit-input FIT_JSONL "$fit_pin"
```

For an authorized GPU dispatch, use a Wick lease and the same CUDA environment as the finite script. Launch aligned and exchanged as separate processes into distinct fresh output directories. Each process checks the same original step, model SHA and two native moment SHAs.

```sh
release-mask-finite --paired-fit aligned FIT_JSONL "$fit_pin" ZERO_STEP89_DIR ALIGNED_FRESH_OUTPUT
release-mask-finite --paired-fit exchanged FIT_JSONL "$fit_pin" ZERO_STEP89_DIR EXCHANGED_FRESH_OUTPUT
```

Each original pair is one whole-record batch and one optimizer update. Every row consumes the complete original release prefix and supervises one token. The arm changes only which of the same pair's two target IDs is assigned to each prefix. The parent, tape order, exact optimizer settings, causal transition counts and target counts match. Each endpoint directory includes the complete cold UORBFY03 model and both flat little-endian optimizer arrays. The receipt binds all three hashes, the input tape pin, compiled executable, SM89 cubin, and settings. The endpoint is published only after reading back the written files over the checksums and syncing. Each completed step leaves a separate receipt. If interrupted, retain the original partial directory and run from the pinned parent into a fresh path to repeat the three updates.
