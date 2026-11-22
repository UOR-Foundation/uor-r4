# Repeated-job `is` retry accounting

The Wick writer uses the persistent #4164 diagnostic reader and its sealed D11 artifact. The writer runs the same integer decode on each pass, then evaluates an alternative witness before the existing selective retry decides whether to discard the first pass.

```sh
is-witness-writer ARTIFACT nothing|home baseline|authenticated|wrong INPUT
```

The strict input packet is the #4164 home writer packet. It contains form IDs, distinct row IDs, roles, physical token tapes, ordinary reply IDs and optional physical job and home value entry addresses. The writer verifies the ordinary reply against the artifact before running a controlled pass. Labels and expected answers are excluded from the packet.

For a job-role row, the recorded emitted `job` at the immediately preceding step must read the original assistant first sentence at its physical `job` address. The form-order binding, original assistant span, preceding period, repeated opener, integer entry, and the incoming and lookup cursors establish the address. Its successor is the expected witness address. The actual `is` emission must be the same address and token through the existing assistant-successor reader.

The specific event is the sole unresolved own form-1223, form-index-0, rank-0 slot-0 `pointer_stand` failure with entry `[2,0,2,0,1085]` and `no_bound_stand` at that `is` step. Its decision and original proposal must share the live form, history, tail and empty cohort. The ordinary proposal is bound to the selected rank-1 slot-1 physical read on the first pass or the rank-3 slot-3 literal in the observed empty-read cohort. The token and address of the ordinary proposal may differ from the alternative witness.

The authenticated arm supplies the expected live `is`. The wrong arm prefers the matching token from the original user fact, with an existing stock prompt read or another physical prompt occurrence as fallback. The presented witness is rejected if the source differs from the expected address, and the emitted address remains that of the assistant succession in every arm. An accepted decision changes only the selected miss resolution to `is_alternative`. The original failed pointer, raw emission, other miss resolutions and integer state are retained. The per-pass `is_witness` observation identifies the selected event by zero-based ordinal and records the expected and offered addresses, outcome and all still-unresolved ordinals. The selective retry uses those remaining misses and returns the actual retained pass.

Apply `native.patch` to a verified copy of #4164's writer source and install `is_witness.rs` under `crates/uor-r4-discrete/src/`. Copy this lab directory into the source tree. Build with `cargo build --locked --release --manifest-path docs/labs/question-causal-state/is-witness/Cargo.toml`. The reader-runtime unit checks cover corrupt sources, changed tokens and cursors, invalid spans and slots, original-user bounds, and the selective retry decision when the certified event is alone or accompanied by other misses.

Run `calibrate-wick.sh WRITER_ROOT PRIOR_RUN_ROOT` with the sealed #4164 run. It checks both states across the entire historical panel, including exact baseline output after removing only the added observation, physical and period parity, wrong-address rejection, correct retained output, and a non-job control compared directly with the prior binary.
