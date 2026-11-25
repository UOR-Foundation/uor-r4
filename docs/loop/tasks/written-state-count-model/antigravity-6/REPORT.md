# REPORT: written-state-count-model, antigravity-6 (`UORS3T01` Stage B2a Host + WASM S3 Runtime)

Lab: antigravity. Item: [`written-state-count-model`](../../../../roadmap/items/written-state-count-model.md). Order: [`ORDER.md`](ORDER.md). Base: `de0a94ebd`.

## What did not work, first

- **Host & WASM codec/oracle qualification only — no Wick GPU `DEV-tune`/`DEV-test` P2 evaluation yet:** This Stage B2a unit implements and qualifies the pure-integer `UORS3T01` `S3` state-row runtime, Starling 7-neighbour miss read, geometric output Pick expert, and equal-byte fair control builders on host CPU (`native` + `wasm32-unknown-unknown`). Sealed Wick `DEV-tune`/`DEV-test` P2 GPU evaluation against `R*` and the equal-byte controls is **Stage B2b** and has not been dispatched yet (`$0.00` pod spend).
- **Initial `audit_zero_matmul_serving.py` run on an un-featured `libuor_r4_integer.rlib` failed missing-symbol checks (`task-18303`):** Building `-p uor-r4-integer --lib` without `--features serving-wasm,p1-count-serving` compiles only the non-serving stub surface (`15` matched ranges, `33` missing mandatory symbols). Rebuilding `--lib --bin uor-chat --features serving-wasm,p1-count-serving` resolved this (`60` symbol ranges on `.rlib` and `55` symbol ranges / `112` transitive callees on `uor-chat`, `5/5` TAP ok, `0` violations).
- **Formatting diff cleanup:** Six unrelated `uor-r4-discrete` source files picked up line-wrapping diffs from an earlier workspace `rustfmt` pass; restored via `git checkout --` so this unit touches only `s3_state.rs`, `s3_state_rows.rs`, `lib.rs`, `count_runtime.rs`, `discrete_sparse_table_parity.rs`, and `antigravity-6/`.

## What changed

- **Shared pure-integer `UORS3T01` `S3` core (`#![forbid(unsafe_code)]`) [antigravity]:**
  - [`crates/uor-r4-discrete/src/kn_ceiling/runtime/s3_state.rs`](../../../../../crates/uor-r4-discrete/src/kn_ceiling/runtime/s3_state.rs): Implements `e8_snap_240` (Conway-Sloane 240-root E8 snap), `e8_root_coords_2x`, `e8_root_dot_2x`, `e8_root_neighbours_56` (sorted 56 first-shell neighbours with dot-product `4`), `starling_k_neighbours` (`STARLING_NEIGHBOURS = 7`), `output_pick_score_q16`, `S3AddressArm` (`E8Product`, `TokenContext { k }`, `RandomTransport { seed }`, `SplitMixPrefix { seed }`), `S3HitKind` (`ExactPrimary`, `ExactBackoff`, `StarlingMiss`), `S3StateTable::from_bytes`, `S3StateTable::lookup_q48`, and `build_equal_byte_s3_table` over `MAGIC_S3 = b"UORS3T01"` (`72`-byte header, `4,096`-token E8 root map, `57,600` product keys). Zero floats, matmul, softmax, or `unsafe`.
  - [`crates/uor-r4-discrete/src/s3_state_rows.rs`](../../../../../crates/uor-r4-discrete/src/s3_state_rows.rs), [`crates/uor-r4-discrete/src/lib.rs`](../../../../../crates/uor-r4-discrete/src/lib.rs), and [`crates/uor-r4-discrete/src/count_runtime.rs`](../../../../../crates/uor-r4-discrete/src/count_runtime.rs): Exposes `uor_r4_discrete::s3_state_rows` and `uor_r4_count_runtime::s3_state` over the same `kn_ceiling/runtime/s3_state.rs` include with built-in unit tests for all 240 roots, 56-neighbour adjacency, Starling miss reads, equal-byte pruning, and fail-closed checks.
- **Cross-crate integer & parity qualification [antigravity]:**
  - [`crates/uor-r4-integer/tests/discrete_sparse_table_parity.rs`](../../../../../crates/uor-r4-integer/tests/discrete_sparse_table_parity.rs#L1408-L1530): Added `uors3t01_e8_parity_starling_miss_equal_byte_arms_and_refusals` (`#[cfg(feature = "p1-count-serving")]`) checking exact bit-identity between `e8_snap_240` and `uor_r4_integer::fbs_address::e8_cell` across all 12 `ADDRESS_SHARED_BLOCKS` plus `10,000` pseudo-random 8-blocks, `UORS3T01` encode/decode round-trip at matched byte budget (`72 + 4096 + 128`) across all 4 arms, `StarlingMiss` recovery, `output_pick_score_q16`, and 6 planted refusal cases.

## Native-space cycle verification (D85)

1. **Single persistent state schema:** 12-bit `UORT` tokens (`S3_VOCABULARY = 4096`), 8-bit E8 240-root codes (`0..240`), `57,600` `product_key` indices (`240 × 240`), `(product_key, last_token)` primary rows, `product_key` backoff rows, Q48 masses (`S3_Q48_ONE = 1 << 48`), and Q16 Pick scores (`S3_Q16_ONE = 1 << 16`).
2. **Shared typed operators:** Both `uor_r4_discrete::s3_state_rows` and `uor_r4_count_runtime::s3_state` include [`crates/uor-r4-discrete/src/kn_ceiling/runtime/s3_state.rs`](../../../../../crates/uor-r4-discrete/src/kn_ceiling/runtime/s3_state.rs) directly under `#![forbid(unsafe_code)]`, compiled for host and `wasm32-unknown-unknown`.
3. **Bit-identical transition replay:** `e8_snap_240` matches `uor_r4_integer::fbs_address::e8_cell` bit-for-bit across all 12 `ADDRESS_SHARED_BLOCKS` and `10,000` pseudo-random 8-blocks; all 240 roots decode to unique norm² = `8` vectors with `56` adjacent dot-4 neighbours.
4. **Pure-integer updates:** Deterministic ascending pruning inside `build_equal_byte_s3_table` enforces equal encoded byte budgets across `E8Product` and all three control arms (`TokenContext`, `RandomTransport`, `SplitMixPrefix`).
5. **Lossless serialization:** Self-describing `UORS3T01` wire codec verified fail-closed against digest mismatch, provenance SHA mismatch, corrupted magic, trailing bytes, out-of-range E8 root (`240`), and truncation.

## Measurements

Host & WASM parity/geometry checks only (`$0.00` rented pod spend; Wick GPU `DEV-tune`/`DEV-test` evaluation is Stage B2b):

- **Conway-Sloane E8 240-root snap parity:** `e8_snap_240 == uor_r4_integer::fbs_address::e8_cell` across all `12` `ADDRESS_SHARED_BLOCKS` plus `10,000` pseudo-random 8-blocks (`0` mismatches).
- **Root-set & 56-neighbour geometry:** All `240` roots decode via `e8_root_coords_2x` to unique norm² = `8` vectors; `e8_snap_240` recovers every scaled root (`cell 0..240`); every root has `56` sorted `e8_root_neighbours_56` entries with `e8_root_dot_2x == 4`.
- **WASM artifact audit (`uor_r4_integer.wasm`):** `1,348,554 B` (`sha256: 505ff30930af2b07ae82b6dbfc5cd6a9d2b6e836a642e610f5d1054f1b28a1e9`), `7/7` symbols clean (`float=0`, `unclassified=0`).
- **Native serving audits (`--features serving-wasm,p1-count-serving --tap`):**
  - `libuor_r4_integer.rlib` (`sha256: 05f6fea2cc87a2c81061ce8c77d560190873a8bd7d6fce3a3dca720a4741c36b`) — `60` matched symbol ranges checked, `5/5` TAP ok (`0` violations).
  - `uor-chat` (`sha256: b80b40da07572c63609b676990e18e99658487a068ce37d8bb4b30372a187cef`) — `55` matched symbol ranges, `112` transitive call-graph functions checked, `5/5` TAP ok (`0` violations).

## Checks run at the head

All Rust & artifact checks ran cleanly after restoring the 6 unrelated formatting diffs:

- `rustfmt --edition 2021 --check` (on `s3_state.rs`, `s3_state_rows.rs`, `count_runtime.rs`, `discrete_sparse_table_parity.rs`) — **PASS**.
- `cargo test --locked -p uor-r4-discrete --lib s3_state_rows` — **2 passed, 0 failed** (`442` filtered out).
- `cargo test --locked -p uor-r4-count-runtime` — **2 passed, 0 failed**.
- `cargo test --locked -p uor-r4-integer --lib --features serving-wasm,p1-count-serving` — **736 passed, 0 failed, 1 ignored**.
- `cargo test --locked -p uor-r4-integer --features serving-wasm,p1-count-serving --test discrete_sparse_table_parity` — **7 passed, 0 failed, 3 ignored benchmarks**.
- `RUSTFLAGS="-C target-feature=-bulk-memory" cargo build --release --locked -p uor-r4-integer --features serving-wasm,p1-count-serving --lib --target wasm32-unknown-unknown` + `python3 scripts/audit_zero_matmul_wasm.py --serving` — **7/7 clean (`float=0`, `unclassified=0`)**.
- `cargo build --release --locked -p uor-r4-integer --lib --bin uor-chat --features serving-wasm,p1-count-serving` + `python3 scripts/audit_zero_matmul_serving.py` (`libuor_r4_integer.rlib` and `uor-chat`, `--tap`) — **5/5 TAP ok on both (`60` symbol ranges; `55` symbol ranges / `112` call-graph callees; `0` violations)**.
- `uor-harness` checks (`check --staged`, `native_space_contract`, `ratchet d23|d25|d32`, `claim-wording`, `loop report --check`, `loop pr-check --local`) — **PASS**.

## Skills used

- `native-space-cycle`

## Still open

- **Stage B2b (`P2` Wick GPU evaluation):** Pre-register and evaluate `UORS3T01` (`E8Product` + Starling 7-neighbour miss + output Pick) vs the three equal-byte controls on `DEV-tune` and sealed `DEV-test`.
- **Stage B1b PR delivery (`antigravity-5`, `07609e82d`):** Open PR # and merge once GitHub `Pull Requests` outage recovers; then open & merge Stage B2a PR.

## Plain summary

Implemented and qualified the host + WASM pure-integer `UORS3T01` `S3` geometric state-row runtime (`e8_snap_240`, 240 roots with 56 neighbours each, Starling 7-neighbour miss recovery, geometric output Pick alignment, fail-closed binary wire codec, and equal-byte fair controls `TokenContext`, `RandomTransport`, and `SplitMixPrefix`) with bit-identical `fbs_address::e8_cell` parity, zero WASM/native floats (`7/7` WASM audit, `5/5` TAP on `.rlib` and `uor-chat`), and `736` + `7` + `2` + `2` passing tests ahead of Stage B2b Wick GPU evaluation.
