# Order: Gate 1 `UORBFY04` `ReGLU` Bilinear FFN, `8`-Head PKM, Untied Dual-Head, Carry-Preserving `seq_len=512` & `D=512 L=10` vs `D=1024 L=6` (`antigravity-7`)

Lab: antigravity. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #4064 and #2030.
- **Prior unit:** `antigravity-6` (PR `#4365`, `9e36f3eb8`) classified `LOSS_OR_HORIZON_PROGRESS_BELOW_BAR` (Rule (d)): locked `HB k=64`, falsified `Entmax15`, hit `1,436 tok/s` M1 (`13.73 MB`), `2.2225` (Ep 2) / `2.2539` (Ep 3 SFT) `chat-v0-p2`, `2.5086` `E1_all`, `shuf_delta = +11,162`. X-ray + `codex-4360`/`4363` isolated trunk starvation (`539K` trunk vs `61%` 1-head PKM), tied input/output conflict, single-head coarse/fine contention, and zero-carry `seq_len=256` on `100M` repeated tokens.
- **Charter:** `CHARTER.md` §3.1–§3.7 & D85: 100% pure integer (`i16` Q15, `0` float, `0` squashing/`exp`/`log`, `0` dense matmul/GEMM/MMA, `0` CUDA hardware `/`/`%`, `#![forbid(unsafe_code)]`, `0` steady-state M1 allocs, `0`-diff CUDA=CPU=M1=WASM32, sealed `dev-test.*` NEVER opened).

## Scope

- `crates/uor-r4-native-vector/src/{butterfly_rotor_v4.rs,lib.rs}`
- `docs/loop/tasks/end-to-end-integration/antigravity-7/**`
- `docs/roadmap/items/end-to-end-integration.md`
- `docs/research/notebook/m4-serving.md`

## Plan

1. **Pure-Integer `UORBFY04 v1` Core (`crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`):**
   - Shared-`b_in` `S³` quaternion rotor projections (`1` `b_in` + `4` `b_out`) and shared-`b_in` `4×` bilinear `ReGLU` butterfly FFN (`round_shift_q15(relu(u) * g)`, `0` squashing) cutting butterflies/layer `25%` (`24 -> 18`).
   - `8`-tap causal depthwise shift-mix (`no_wd`), `8`-head subspace sparse PKM (`32` independent top-4 reads/layer, `±512` init, `no_wd` keys), untied `readout_emb` (`4096 × D`), `no_wd` `coarse_centroids`, dual residual `head_proj_coarse` & `head_proj_fine`, `HB k=64` with optional `4×` SFT EOS gradient shift (`sft_eos_shift`), lossless `UORBFY04 v1` codec, and zero-alloc `ButterflyV4Prepared` + `ButterflyV4FastSession` (`0`-diff vs `step`).
2. **FIT-Gated Dual-Arm `2 × RTX 5090` Run (`antigravity-7/butterfly-v4/`, `dispatch.sh`, `SHEET.md`):**
   - Carry-preserving `seq_len = 512` streaming (`batch = 192`, `reset_on_bos = true`, live `S³` carry & `8`-tap shift carryover across consecutive chunks of long dialogues) on **`200M` unique Protocol-2 `TRAIN` tokens** (`train.tokens.u16`) + `50M`-token `4×`-EOS answer-only SFT.
   - Controlled equal-budget width-vs-depth comparison on `2 × RTX 5090`:
     - **Arm 1 (GPU 0): `v4_d512_l10_reglu4_h8sk32`** (`10,193,664` params, `~20.40 MB`, `~1,394 tok/s` M1).
     - **Arm 2 (GPU 1): `v4_d1024_l6_reglu4_h8sk16`** (`10,863,104` params, `~21.73 MB`, `~1,256 tok/s` M1).
   - Gate 1 (`0` PTX float/div/MMA, `0` arithmetic SASS float/MMA, `<= 48 KB` static shared mem), Gate 2 (`0` diffs across `D=32/256/512/1024`, carry carryover, `4×`-EOS SFT, and `ButterflyV4Prepared`), archive to Wick ZFS (`receipts.sha256 OK`), delete pod immediately (`L-004`), and run Apple M1 `bench-cpu` (`0`-diff vs RTX 5090 `sm_120`).

## Done-Check

- Non-author `TEST FITNESS: FIT` before GPU dispatch; Gate 1 & Gate 2 `PASS` (`0` diffs); Wick ZFS archive verified (`receipts.sha256 OK`); `0` active antigravity pods; Apple M1 `bench-cpu` `0`-diff vs `sm_120`; `REPORT.md` (negatives first) classified strictly under `SHEET.md` §4; `uor-harness loop pr-check --pr <N>` `PASS`; fresh-context `pro` exact-head review `APPROVE`; merged and verified on fresh `main`.

## Cancel Probe & Stop List

- **Cancel probe:** Stop immediately if any `UORBFY04` central FD adjoint fails, if `D=1024` exceeds `48 KB` static shared mem, if Gate 1/2 fails, or if local Apple M1 `ButterflyV4Prepared` falls `< 1,000 tok/s`.
- **Stop list:** Never open `dev-test.*`; never add float, squashing, matmul, or CUDA hardware `/`; never leave a pod idle after completion (`L-004`).
