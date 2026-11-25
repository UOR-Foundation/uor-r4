# REPORT: written-state-count-model, antigravity-6 (`UORS3T01` Stage B2a Host + WASM S3 Runtime)

Lab: antigravity. Item: [`written-state-count-model`](../../../../roadmap/items/written-state-count-model.md). Order: [`ORDER.md`](ORDER.md). Base: `de0a94ebd`.

## What did not work, first

- **Host & WASM codec/oracle qualification only — no Wick GPU `DEV-tune`/`DEV-test` P2 evaluation yet:** This Stage B2a unit implements and qualifies the pure-integer `UORS3T01` `S3` state-row runtime, Starling 7-neighbour miss read, linear E8 output Pick expert, and equal-byte fair control builders on host CPU (`native` + `wasm32-unknown-unknown`). Sealed Wick `DEV-tune`/`DEV-test` P2 GPU evaluation is **Stage B2b** and has not been dispatched yet (`$0.00` pod spend).
- **Round 1 adversarial review (`6d60e552`) returned `REQUEST_CHANGES` (`1` CRITICAL, `4` MAJOR) before PR creation; all resolved at this head:**
  1. *(CRITICAL)* `encoded_s3_bytes` and `from_bytes` used unchecked 32-bit `usize` arithmetic (`wasm32`) allowing multiplication wrap around the length check before `Vec::with_capacity`, and `encode_bytes` used `as u32` without overflow checks: fixed via checked `encoded_s3_bytes`, checked LE offset reads, `u32::try_from` / `checked_add`, and pre-allocation bounds enforcement.
  2. *(MAJOR #1)* Primary keys `(product_key << 16) | last_token` lacked `last_token < 4096` validation: added strict `< S3_VOCABULARY` checks across `encode_bytes`, `from_bytes`, `context_keys`, `lookup_q48`, `build_equal_byte_s3_table`, and `random_transport_blocks`.
  3. *(MAJOR #2 & #3)* `RandomTransport` permuted `e8_snap_240` (preserving the E8 Voronoi partition on shared trunk blocks), `SplitMixPrefix` leaked absolute `prefix.len()`, `TokenContext` `k = 1..2` collided mod `57,600` or duplicated backoff, and non-E8 controls paid a `4,096 B` `token_e8_roots` table tax: replaced `root_permutation` with pure-integer path-dependent `random_transport_blocks` ($B_8$ signed permutation + `(3 * v) >> 2` decay), removed `prefix.len()` leakage in `SplitMixPrefix`, made `TokenContext` `k=1` and `k=2` collision-free, replaced header `reserved` with `flags` (`S3_FLAG_HAS_TOKEN_ROOTS = 1`) + `Option<[u8; S3_VOCABULARY]>` so `TokenContext`/`SplitMixPrefix` pay `0 B` for token roots, and changed `output_pick_score_q16` to pure affine-linear weights (`{16384, 28672, 40960, 53248, 65536}`).
  4. *(MAJOR #4)* `uor-r4-integer` does not yet link `s3_state` outside integration tests (`uor_r4_integer.wasm`, `libuor_r4_integer.rlib`, and `uor-chat` audits certify only existing P1/D11 non-regression), and ARM64 release codegen of `.sum()` (`encode_bytes`) and `[i64; 8]::saturating_add` (`lookup_q48`, `predicted_root_and_pick`) emitted NEON `fmov` lane moves (`5` then `12` hits): replaced with scalar `checked_add` loops + `accumulate_weighted_root` (reaching `0` `fmov` / Class III violations across all `68` `s3_state` symbols in `libuor_r4_count_runtime-*.rlib`) and added direct WASM + native ARM64 audits on `libuor_r4_count_runtime-*.rlib`.
- **Unrelated formatting diff cleanup:** Six unrelated `uor-r4-discrete` files modified by an earlier workspace `rustfmt` pass were restored via `git checkout --` so this branch touches only `s3_state.rs`, `s3_state_rows.rs`, `lib.rs`, `count_runtime.rs`, `discrete_sparse_table_parity.rs`, and `antigravity-6/`.

## What changed

- **Shared pure-integer `UORS3T01` `S3` core (`#![forbid(unsafe_code)]`) [antigravity]:**
  - [`crates/uor-r4-discrete/src/kn_ceiling/runtime/s3_state.rs`](../../../../../crates/uor-r4-discrete/src/kn_ceiling/runtime/s3_state.rs): Implements compile-time precomputed `E8_ROOT_COORDS_2X` and `E8_NEIGHBOURS_56`, `e8_snap_240`, `e8_root_coords_2x`, `e8_root_dot_2x`, `e8_root_neighbours_56`, `starling_k_neighbours` (`STARLING_NEIGHBOURS = 7`), affine-linear `output_pick_score_q16`, pure-integer path-dependent `random_transport_blocks`, `S3AddressArm::context_keys` (`E8Product`, `TokenContext { k }`, `RandomTransport { seed }`, `SplitMixPrefix { seed }`), `S3HitKind` (`ExactPrimary`, `ExactBackoff`, `StarlingMiss`, `UniformFallback`), `S3_FLAG_HAS_TOKEN_ROOTS`, checked `encoded_s3_bytes`, scalar `accumulate_weighted_root` + `snap_i64_accum`, `S3StateTable::{encode_bytes,from_bytes,lookup_q48}`, and `build_equal_byte_s3_table` (`MAGIC_S3 = b"UORS3T01"`). Zero floats, matmul, softmax, or `unsafe`.
  - [`crates/uor-r4-discrete/src/s3_state_rows.rs`](../../../../../crates/uor-r4-discrete/src/s3_state_rows.rs), [`crates/uor-r4-discrete/src/lib.rs`](../../../../../crates/uor-r4-discrete/src/lib.rs), and [`crates/uor-r4-discrete/src/count_runtime.rs`](../../../../../crates/uor-r4-discrete/src/count_runtime.rs): Exposes `uor_r4_discrete::s3_state_rows` and `uor_r4_count_runtime::s3_state` over the same `kn_ceiling/runtime/s3_state.rs` include with unit tests covering all 240 roots, 56-neighbour adjacency, linear Pick values, Starling miss, `TokenContext k=1/k=2`, `SplitMixPrefix` position invariance, `wasm32` overflow refusal, and `< 4096` token bounds.
- **Cross-crate integer & parity qualification [antigravity]:**
  - [`crates/uor-r4-integer/tests/discrete_sparse_table_parity.rs`](../../../../../crates/uor-r4-integer/tests/discrete_sparse_table_parity.rs#L1408-L1664): `uors3t01_e8_parity_starling_miss_equal_byte_arms_and_refusals` (`#[cfg(feature = "p1-count-serving")]`) checks exact bit-identity between `e8_snap_240` and `uor_r4_integer::fbs_address::e8_cell` across all 12 `ADDRESS_SHARED_BLOCKS`, `i32::MIN`/`i32::MAX` boundaries, and `10,000` pseudo-random 8-blocks, all 5 linear Pick shells, `random_transport_blocks` divergence from `E8Product`, `TokenContext`/`SplitMixPrefix` fairness, `StarlingMiss`/`UniformFallback`/`raw_count == 0`, overflow safety, and fail-closed header/body corruption refusals.

## Native-space cycle verification (D85)

1. **Single persistent state schema:** 12-bit `UORT` tokens (`S3_VOCABULARY = 4096`), 8-bit E8 240-root codes (`0..240`), `57,600` `product_key` indices (`240 × 240`), `(product_key << 16) | last_token` primary keys, `product_key` backoff keys, Q48 masses (`S3_Q48_ONE = 1 << 48`), and Q16 linear Pick scores (`16384..=65536`).
2. **Shared typed operators:** `uor_r4_discrete::s3_state_rows` and `uor_r4_count_runtime::s3_state` share [`crates/uor-r4-discrete/src/kn_ceiling/runtime/s3_state.rs`](../../../../../crates/uor-r4-discrete/src/kn_ceiling/runtime/s3_state.rs) under `#![forbid(unsafe_code)]`, compiled for native ARM64 and `wasm32-unknown-unknown`.
3. **Bit-identical transition replay:** `e8_snap_240` matches `uor_r4_integer::fbs_address::e8_cell` bit-for-bit across all 12 `ADDRESS_SHARED_BLOCKS`, `i32::MIN`/`i32::MAX` boundaries, and `10,000` pseudo-random 8-blocks; all 240 roots decode to unique norm² = `8` vectors with `56` dot-4 neighbours.
4. **Pure-integer updates:** Deterministic ascending pruning inside `build_equal_byte_s3_table` enforces equal encoded byte budgets across `E8Product` and all three control arms (`TokenContext`, `RandomTransport`, `SplitMixPrefix`).
5. **Lossless serialization:** Self-describing `UORS3T01` wire codec with checked size arithmetic, optional `token_e8_roots` flag, and fail-closed structural + SHA-256 verification.

## Measurements

Host & WASM parity/geometry checks only (`$0.00` rented pod spend; Wick GPU `DEV-tune`/`DEV-test` evaluation is Stage B2b):

- **Conway-Sloane E8 240-root snap & geometry:** `e8_snap_240 == uor_r4_integer::fbs_address::e8_cell` on `12` `ADDRESS_SHARED_BLOCKS`, extreme `i32::MIN`/`i32::MAX` vectors, and `10,000` pseudo-random 8-blocks (`0` mismatches); `240` unique roots (`56` neighbours each, `dot_2x == 4`); linear `output_pick_score_q16` exact on `{16384, 28672, 40960, 53248, 65536}`.
- **Direct WASM audit of `s3_state` (`libuor_r4_count_runtime-8cedc23d8de5f66c.rlib`):** `703,272 B` (`sha256: fb6dc99087698316ed576073fc62bc315b9b56988a4169a3ad3cb5f92b5fb434`) decoded across all `7` WASM code object members (`2` data-only objects) using `audit_zero_matmul_wasm.py`: **`265` defined functions decoded, `float=0`, `unclassified=0`, `errs=0`**.
- **Direct native ARM64 audit of `s3_state` (`libuor_r4_count_runtime-08c25bda1ac08409.rlib`):** `694,400 B` (`sha256: 5554f5ac70633ad08fd61dcaded6938295d1720189c419c66b386b675240be65`) disassembled with `otool -tV` and classified via `audit_zero_matmul_serving.py::classify_instructions`: **`68` `s3_state` symbols checked, `c3_violations=0`, `fmov_hits=0`**.
- **Non-regression P1/D11 serving audits (note: `s3_state` is not yet wired into `uor-r4-integer` runtime / `uor-chat`):**
  - `uor_r4_integer.wasm` (`1,348,554 B`, `sha256: 505ff30930af2b07ae82b6dbfc5cd6a9d2b6e836a642e610f5d1054f1b28a1e9`) — `7/7` symbols clean (`float=0`, `unclassified=0`).
  - `libuor_r4_integer.rlib` (`sha256: 83530ec7bc9ed9d10671d3eada7b809674d64ea118a0263fe851692e1c55b4f7`) — `60` matched symbol ranges, `5/5` TAP ok (`0` violations).
  - `uor-chat` (`sha256: 47eacb4c6234b3973b2deb6d47130b8344dc0b0c3b9a5c51acd9307043a94e1b`) — `55` matched symbol ranges, `112` transitive call-graph functions, `5/5` TAP ok (`0` violations).

## Checks run at the head

All checks below ran cleanly after the final `s3_state.rs` edit:

- `rustfmt --edition 2021 --check` (on `s3_state.rs`, `s3_state_rows.rs`, `count_runtime.rs`, `discrete_sparse_table_parity.rs`) — **PASS**.
- `cargo test --locked -p uor-r4-discrete --lib s3_state_rows` — **3 passed, 0 failed** (`442` filtered out).
- `cargo test --locked -p uor-r4-count-runtime` — **2 passed, 0 failed**.
- `cargo test --locked -p uor-r4-integer --lib --features serving-wasm,p1-count-serving` — **736 passed, 0 failed, 1 ignored**.
- `cargo test --locked -p uor-r4-integer --features serving-wasm,p1-count-serving --test discrete_sparse_table_parity` — **7 passed, 0 failed, 3 ignored benchmarks**.
- Direct `libuor_r4_count_runtime` WASM (`265` functions, `float=0`, `unclassified=0`) and native ARM64 (`68` `s3_state` symbols, `c3_violations=0`, `fmov_hits=0`) audits — **PASS**.
- Non-regression `uor_r4_integer.wasm` (`7/7`), `libuor_r4_integer.rlib` (`5/5` TAP), and `uor-chat` (`5/5` TAP) serving audits — **PASS**.
- `uor-harness` checks (`check --staged`, `native_space_contract`, `ratchet d23|d25|d32`, `claim-wording`, `loop report --check`, `loop pr-check --local`) — **PASS**.

## Skills used

- `native-space-cycle`

## Still open

- **Stage B2b (`P2` Wick GPU evaluation):** Pre-register and evaluate `UORS3T01` (`E8Product` + Starling 7-neighbour miss + linear Pick) vs the three fair equal-byte controls on `DEV-tune` and sealed `DEV-test`.

## Plain summary

Resolved all Round 1 adversarial findings (`encoded_s3_bytes` 32-bit `wasm32` overflow safety, `last_token < 4096` bounds validation, `random_transport_blocks` without E8 geometry leakage, `SplitMixPrefix` position invariance, collision-free `TokenContext k=1/k=2` with zero `token_e8_roots` byte tax, precomputed 240×56 E8 tables, affine-linear `output_pick_score_q16`, and scalar `accumulate_weighted_root` eliminating all ARM64 `fmov`s) and directly audited `libuor_r4_count_runtime` across `265` WASM functions (`float=0`) and `68` native ARM64 `s3_state` symbols (`c3_violations=0`, `fmov_hits=0`) alongside `736 + 7 + 3 + 2` passing tests ahead of Stage B2b.
