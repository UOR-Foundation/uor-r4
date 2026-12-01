# Native finality cold replay

Build with `cargo build --locked --release --features physical` from this directory. The runner invokes the existing raw-byte-corrected 4400 `uor-chat` on Wick and uses the canonical 4386 physical evaluator with the stock SM89 cubin. The shipped ordinary product path is unchanged.

The JSON release schema is `uor-r4.4401-client/1`. Each pin has `path` and `sha256`. Pin `client`, `chat`, `tokenizer`, `cubin`, `checkpoints` (pins keyed as `frozen`, `true` and `exchanged`), `fit` and `dev` (each with `blind` and `truth` pins), `guard_projection`, `guard_ordinary` and `guard_physical`. Name the Wick GPU UUID with `gpu_uuid` and the archived 4398 role-file directory with `guard_messages_dir`. The release pins the phase outputs after training. Use the 4400 blind projection as the guard projection and the archived 4398 true captures as guard oracles.

```sh
v4-finality-client preflight RELEASE RELEASE_SHA256 PREFLIGHT_JSON
v4-finality-client ordinary RELEASE RELEASE_SHA256 ORDINARY_OUTPUT
v4-finality-client physical RELEASE RELEASE_SHA256 PHYSICAL_OUTPUT ORDINARY_OUTPUT
```

Run preflight after sealing checkpoints. Run the two capture modes only under the reviewed release. Run physical capture on the leased Wick device with the release UUID as the sole visible GPU and `CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1`. Give each command a fresh output path.

Both modes retain one `CHECKPOINT-COHORT-ACTION.jsonl` per combination. Cohorts are `fit`, `dev` and `guard`. Actions are `unassisted` and `supplied`. Guard runs unassisted across all 64 archived 4398 rows so the frozen arm can reproduce both complete archived 4398 true tapes. The human subset is 32 rows, identified by the 4398 truth tape's domain. Ordinary also retains exact role bytes, the optional source address and the raw product trace for each row.

Every unassisted call starts a new process and gets its checkpoint, tokenizer, role file and cap. The supplied call additionally gets one original token address, bound to the exact role-file bytes and the original V2 prefix. The preflight verifies the new slate's raw final-user text and exact BPE span. The ordinary CLI authenticates the same span at use. Its supplied token replaces only the first proposal and is committed normally. The tail self-feeds up to seven proposals, and occurrence of EOS consumes one proposal under the cap of eight.

The canonical path observes the stock opening and pre-opening carry and shift hashes, then independently replays the prefix plus that single original token before self-feeding the rest. Every common boundary must agree with the ordinary client. This instrument observes original IDs, response bytes, stop, carry and shifts. Internal per-step routes and reads have no separate trace in the canonical cubin.

Each row records `id`, `pair_id`, `prefix_u16le_sha256`, `emitted`, `stop`, `response_bytes`, `state_boundaries`, `vocabulary_proposal`, `first_self_fed_next_token`, `copy_source` and `source_action`. The first self-fed next token is the second emitted ID if present, including EOS. In unassisted traces, the first emitted ID is the stock vocabulary proposal. In supplied traces, the CLI exposes the stock proposal through its copy trace field before committing the supplied ID.
