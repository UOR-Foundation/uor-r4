# Test Fitness Review: Gate 1 `UORBFY04` `ReGLU`, `8`-Head PKM, Untied Dual-Head & Carry-Preserving `seq_len=512` (`antigravity-7`)

- **Reviewer:** Fresh-context non-author `research` subagent (`pro`, conversation `ced57ecd-b03a-4c94-9ad0-e34e968a38d5`)
- **Date:** 2026-11-28
- **Round 1 Verdict:** `TEST FITNESS: NOT FIT` (flagged `B-1`: `SHEET.md:44` `antigravity-6` Ep 2 `chat-v0-p2` CI lower bound `2,202,597` vs `2,203,335`; `B-2`: negative-word comment cleanup and local `exp` -> `expected` rename; non-blocking `mask[t+1] != 0U` consistency in `bfy_v4_eval_records_kernel`).
- **Round 2 Verdict:** `TEST FITNESS: FIT` (`10/10` SHA-256 exact matches verified after fixing `B-1`, `B-2`, and `mask[t+1] != 0U`).
- **Round 3 Verdict:** **`TEST FITNESS: FIT`** (`10/10` SHA-256 exact matches verified after 2-line `--features cuda` E0499 split-borrow fix in `butterfly-v4/src/main.rs:1150-1156`).

## Audited File SHA-256 Digests (`10/10` Exact Match)

- `0890767bd951b2518e6056f475d23504b338a721fc877e1dff84d0ea8acb4db5`  `crates/uor-r4-native-vector/src/lib.rs`
- `098d210412cea53df7cdb0823550ff251a4274b51fb3623b29578497e589b256`  `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
- `17ade38774074e906cbb1cfccc379c501f83df8ca45e19ee2645db43a10c30d1`  `docs/loop/tasks/end-to-end-integration/antigravity-7/ORDER.md`
- `e93bdb69c7aeed2df231da233d78fb37d5cf4baadc5cb6ccb560fe7f553cecf6`  `docs/loop/tasks/end-to-end-integration/antigravity-7/SHEET.md`
- `1a75ac13ed9810fea46fad5138fc20a3287e726acbc19bb56e0a26710b63bde4`  `docs/loop/tasks/end-to-end-integration/antigravity-7/dispatch.sh`
- `f5df46c91ee561930ee7ba0b3e68d64d7a548d02e3773d6a51b5847b84b6fb02`  `docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/Cargo.toml`
- `2a2becea0658754d5045344172c29ef46154e7c70a15b6ea077088e0640c4488`  `docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/build.rs`
- `ed9a17640948e0d5e96aafe13a1d82650dc266a7dc9d56d5fc23c160fbcb0d69`  `docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/src/butterfly_kernels_v4.cu`
- `721f7929b85f53c177c507cf3a76f5cdb0f661e8036b1fb936fa05da5b55813e`  `docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/src/cuda_backend.rs`
- `ddd891bcaf67f827e5359e74784aa084b0ef5c462c7d0ce64d2603ae48c864a4`  `docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/src/main.rs`

## Audit Summary

- **CHARTER §3:** Zero float, zero normalized-exponential/squashing, zero dense matmul/GEMM/MMA, zero CUDA hardware `/` or `%`, `#![forbid(unsafe_code)]`, literal `0` steady-state M1 allocs, single persistent `i16` Q15 `UORBFY04 v1` state. Static ratchets `check_no_softmax.py` (`3828 <= 4451`) and `check_no_matmul.py` (`93 <= 93`) pass.
- **Mathematical & CUDA-vs-Rust Parity:** Verified flat layout, AdamW `no_wd`/`is_q12`/`is_sparse`/`is_pkm_key` cursors, `DiagOutButterfly`, bilinear `ReGLU`, stereographic `S³` quaternion fwd/bwd, `8`-head PKM fwd/bwd, dual residual `head_proj_{coarse,fine}`, `sft_eos_shift = 2`, `reset_on_bos` (both `t == 0` and `t > 0`), carry/shift carryover, and static shared memory (`~45.43 KB <= 48 KB` at `MAX_DIM = 1024`) with safe `s_red128` aliasing.
- **Experimental Integrity:** Sealed `dev-test.*` never opened (`load_proto2_dev_records` fail-closed rejects non-`dev-tune`); all 11 input SHA-256 digests pinned; disjoint Stage 1/2/3 unique `TRAIN` slices (`200M` pretrain + `50M` SFT); `SHEET.md` §4 exhaustive mutually exclusive rules `(a)–(e)` on one single saved `< 50 MB` `.uorbfy04` artifact; local Apple M1 pre-run verification `1,258 tok/s` (Arm 1 `20.40 MB`) and `1,071 tok/s` (Arm 2 `21.73 MB`), `0` diffs.

**TEST FITNESS: FIT**
