# Non-Author Test Fitness Review (`FIT.md`) — Phase P5 PR 2 (`antigravity-19`)

- **Verdict:** `TEST FITNESS: FIT`
- **Lab:** `antigravity`
- **Item / Issue / Phase:** `written-state-count-model` (`#4063`), Phase `P5` PR 2 of 2 (`antigravity-19`)
- **Reviewed Branch / Commit:** `antigravity/p5-qual` at `8ace40cc815e79669b8ee574db424a005ab4be42`
- **Reviewer Role:** Independent fresh-context non-author adversarial FIT reviewer (Round 2, `CHARTER.md` §4.5; subagent `997efcab-89c1-4589-b383-f426d408e014`)
- **Prior Round 1 Subagent:** `feae0449-c0cb-4855-9aa7-c6695d0d30dd` (3 blocking findings at `126a6dbc2`, all 3 verified resolved at `8ace40cc8`)

---

## Audit Record (Verbatim Summary)

1. **Round 1 Remediation Verified (`0` regressions):**
   - **R1-1 (`p5.d11` re-bind/pack):** Resolved by `rebind_and_pack_p5_deployment` (`p5-train/src/train_eval.rs:1432-1512`), which rewrites `seed1.d11` via `rewrite_uorlut01_s1`, updates `fit_json["prepared"]["trunk_sha256"]`, re-binds `FrozenPickMixture` (`UORS5W02`) header digest (`orig_a1s.weights()` and `S0`/`S2`/`S3`/`S4`/`S6` payloads unchanged), passes `write_p4_deployment` (`P4::validate_slices`), and cold-reloads via `load_client_artifact` + `identity_pick_codes()` + `DiscreteCountModel::bind_embedded`; backed by the 19-table end-to-end test in `p5-train/src/main.rs:384-531` and reflected in `SHEET.md:84`.
   - **R1-2 (`> 2,048` sliding-window parity in Gate 2):** Resolved in `p5-train/src/finite.rs:864-1134`. Check 4b (`slide_batch_check`, `L864-952`) feeds 2,056-token Record 12 across `1..=2048` then `2049..=2055` (`7` post-slide rows), verifying Kernels 1–4 (`materialize_batch`, `eval_roots_on_batch`, `score_rowsk_on_batch` at `K=16`) against live `P4Session::step`, `batch_brier_q32`, and `p5_score_block_cpu`. Check 5 (`L954-1134`) runs `eval_records_multi_arm` (Kernel 5) exhaustively across all `6` records (including 2,056-token Record 12) × `5` arms plus `2` extra launches (`spot_stride = 205, 2055`), asserting `records_exhaustively_checked == 6`, `0` record/spot/tail diffs, and `slide_positions_checked >= 10` (`pos = 2,050, 2,055` × 5 arms) against `P4Session::step`. `dispatch.sh:194-198` and `SHEET.md:51` enforce these fields.
   - **R1-3 (Wick byte pins in `SHEET.md`):** Resolved in `SHEET.md:32-34`: `dev-tune.tokens.u16 = 21,620,238`, `dev-test.json = 2,118`, `dev-test.tokens.u16 = 42,709,858`, consistent with all 10 Wick pins and constants in `train_eval.rs:33-64, 1067`.

2. **Charter §3 & D29 Compliance:**
   - Static scan across `p5-train/{Cargo.toml,Cargo.lock,build.rs,src/*.rs,src/p5_kernels.cu}` found zero float types/ops, zero softmax/squashing ops, zero dense matmul/MMA, zero variable runtime `/` or `%` in `p5_kernels.cu` (`kn_score_division::divide` throughout), `#![forbid(unsafe_code)]` on all non-CUDA modules (`cuda.rs` `unsafe` gated inside `#[cfg(feature = "cuda")] mod gpu`), D29 AOT `sm_89` cubin + `CUDA_DISABLE_PTX_JIT=1`, and clean `check_no_softmax.py` (`3828 <= 4451`), `check_no_matmul.py` (`93 <= 93`), and `bash -n dispatch.sh`.

3. **Experimental Validity, Parity & Scope:**
   - `train_eval.rs` enforces equal `K = 64` (`960` trials/batch) across `s1_p5_from_seed1`, `ctrl_reseed_canonical` (`4390`), and `ctrl_reseed_random` (`4391`/`4392`), `DEV-tune`-only early stopping (`min_epochs = 3`, `max_epochs = 6`), non-extrapolating `DECISION.md:342` `DEV-test` gate (`>= 1%/GPU-day` without upward extrapolation, 1,000-draw paired bootstrap 95% CIs `< 0`, BPB non-increasing), `>= 512` (`640`) CPU `P4Session` spot checks (`0` diffs), `64`-record 5-arm determinism repeat (`0` diffs), `L-002` + `flock -n` + `receipts.sha256` sealing in `dispatch.sh`, and zero edits outside `antigravity-19/` (`git diff --name-only 9631cc2fd..HEAD`).

```
TEST FITNESS: FIT
```
