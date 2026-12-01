# Pre-Registration Sheet: Gate 1 `UORBFY04` `ReGLU`, `8`-Head PKM, Untied Dual-Head, Carry-Preserving `seq_len=512` & `D=512 L=10` vs `D=1024 L=6` (`antigravity-7`)

Lab: antigravity. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #4064 and #2030.

## 1. Whole-Project Context & Why This Exact Run Now

In `antigravity-6` (PR `#4365`, merge `9e36f3eb8`), `UORBFY03 v1` (`D=512, L=8, ffn4, sk=32, HB k=64`, `13.73 MB`) cleared Rule (d) (`LOSS_OR_HORIZON_PROGRESS_BELOW_BAR`): `1,436 tok/s` single-core Apple M1 (`43.77 MB` RSS, `0` diffs vs RTX 5090 `sm_120`), `chat-v0-p2 = 2,222,500` (Ep 2 pretrain) / `2,253,884` (Ep 3 SFT `best_model`), `DEV-tune E1_all = 2,508,623` (`-0.1080 BPB` vs `a5`), `E1_nov = 2,452,906`, `shuf_delta = +11,162` (`[+8,752, +13,490]`), `gold_eos = 3/82`, and `9/200` unwrapped `E2` natural EOS (`3x` `a5`), while falsifying `Entmax15` at this Q15 scale/schedule (`2.8435 -> 3.0139 BPB`).

Forensic X-ray of `antigravity-6`'s saved `HB k=64` `.uorbfy03` artifact (cross-checked against `codex-4360`/`4361`/`4363`) proved that the `HB k=64` rational Bayes readout is ALREADY calibrated (`mean_sum_p = 1.052` coarse / `1.026` fine, `< 0.002` bits/tok tuning headroom) and isolated five structural bottlenecks causing the `2.25 BPB` floor and open-chat looping:
1. **Trunk starvation vs 1-head PKM:** Zeroing the `4x` FFN costs `+2.1671 BPB` and zeroing `S³` carry costs `+1.8112 BPB`, yet only `539K` params sat in the 8-layer trunk while `4.19M` (`61.1%`) sat in 1-head PKM (`+0.0389 BPB` ablation, only `4` reads/layer). `UORBFY04` replaces `ReLU²` with shared-`b_in` `4x` bilinear `ReGLU` (`round_shift_q15(relu(u) * g)`, `0` squashing) and shared-`b_in` `(rotor,key,value,query)` — cutting butterflies/layer `25%` (`24 -> 18`) while giving `3x` richer multiplicative FFN mixing — and upgrades PKM to **`8`-head subspace sparse PKM** (`32` independent top-4 reads/layer, `±512` init, `no_wd` keys).
2. **Tied input/output embedding opposition & single-head coarse/fine contention:** `codex-4363` proved tied `embeddings` oppose the readout vector (`58/58` rows); `UORBFY04` unties `readout_emb` (`4096 × D`) from input `embeddings`, splits readout into dual residual `head_proj_coarse` + `head_proj_fine`, and disables WD on `coarse_centroids` (fixing tail-cell `c=32..63` shrinkage from `2,366 -> 700` RMS).
3. **Zero-carry `seq_len=256` truncation & repeated `100M` corpus:** `antigravity-6` repeated `train-100m` twice with zero carry across `256`-token chunks while `25%` of `TRAIN` targets sit at `> 2,048` tokens. `UORBFY04` streams **`200M` 100% unique `TRAIN` tokens** (`train.tokens.u16`) + **`50M` unique answer-only SFT tokens** across `192` contiguous dialogue-aligned lanes at **`seq_len = 512` with persistent live `S³` carry and `8`-tap shift history** (`reset_on_bos = true` on `<BOS> = 0`), plus `4x` EOS gradient boost (`sft_eos_shift = 2`) during SFT.

## 2. Exact Controlled Design (Equal-Budget Width vs Depth, Zero Float, Zero Div in CUDA)

- **Shared Protocol (both arms identical `UORBFY04 v1`, `HB k=64`, `0` float, `0` squashing, `0` matmul, `0` CUDA hardware `/`/`%`):**
  `reglu_branches = 4`, `pkm_heads = 8`, `SHIFT_MIX_TAPS_V4 = 8`, untied `readout_emb`, dual residual `head_proj_{coarse,fine}`, `no_wd` on `{coarse_centroids, shift_mix, gate_bias, pkm.key_{a,b}}`, `freq_sorted_perm = true` (`TRAIN` slice only), `batch = 192`, `seq_len = 512`, `carry_preserving = true`, `reset_on_bos = true`, Stage 1 (`100M` unique `TRAIN`) + Stage 2 (`100M` NEW unique `TRAIN`, warmup `512 -> 8,192` over `200` steps then linear decay `8,192 -> 512`) + Stage 3 (`50M` NEW unique `TRAIN` answer-only SFT, `sft_eos_shift = 2` = `4x` EOS, `2,048 -> 256`), `wd_shift = 20`, `eps = 16`, `seed = 20261128`.
- **Arm 1 (GPU 0): `v4_d512_l10_reglu4_h8sk32`** — `D = 512`, `L = 10`, `ReGLU4`, `H = 8`, `sk = 32` (`10,193,664` params, `20,395,588 B` = `20.40 MB`, locally verified `1,258 tok/s` single-core Apple M1, `0` diffs).
- **Arm 2 (GPU 1): `v4_d1024_l6_reglu4_h8sk16`** — `D = 1024`, `L = 6`, `ReGLU4`, `H = 8`, `sk = 16` (`10,863,104` params, `21,734,468 B` = `21.73 MB`, `2x` wider `S³` carry = `256` quats/layer & `1,024`-dim embeddings, locally verified `1,071 tok/s` single-core Apple M1, `0` diffs).
- **Pinned Inputs (`dev-test.*` NEVER copied or opened):**
  - `train.tokens.u16` (`ca3d57b6...`), `train.mask.u8` (`c90aaea4...`), `dev-tune.{tokens.u16,mask.u8,novel.u8,absent.u8}`, `id-bytes.u8`, `chat-v0-p2/heldout.u16` (`512`w, `196,608` targets), `tokenizer.json`, `m2-fresh256/{inputs,labels}.json`.

## 3. Gates & Compute Budget

- **Gate 1 (AOT `sm_<CC>` Cubin Audit):** `0` PTX float/div/MMA, `0` arithmetic SASS float/MMA (`sm_120` `HFMA2 -RZ, RZ,` mov aliases logged separately), `3/3` kernels present, AND static shared memory `<= 49,152 B` (`48 KB`) on every kernel. Fail-closed.
- **Gate 2 (Finite GPU-vs-CPU Exact Parity):** `0` diffs across all `5` configs (`D=32/64/256/512/1024`, `H=4/8`, `sk=4/8/16/32`, `ReGLU 2/4`, multi-chunk carry + `8`-tap shift carryover, mid-stream AND `t == 0` `reset_on_bos`, `4x`-EOS `sft_eos_shift=2`, `UORBFY04 v1` reload, and `ButterflyV4Prepared` `0`-diff). Fail-closed.
- **Gate 3 & Serving Bench:** Parallel `2 × RTX 5090` Vast.ai pod (`<= $2.50/h`, within `<= 4` pods / `<= $8/h` cap, expected `~2.0–3.0 h`, `~$4.50–$6.50`). Archive all receipts to Wick ZFS (`receipts.sha256 OK`) and **delete pod immediately upon completion (`L-004`)**. Run Apple M1 `bench-cpu` (`ButterflyV4Prepared`, `7`-run median, `/usr/bin/time -l`, `2,048` ctx, `128` gen, fail-closed `0`-diff vs RTX 5090 `sm_120` fixture) on BOTH saved `.uorbfy04` artifacts.

## 4. Pre-Registered Decision Rules (Exhaustive, Mutually Exclusive, Zero Goalpost Shifting)

Every rule below is evaluated on a **single saved `< 50 MB` `.uorbfy04` artifact** (`best_model`, selected strictly by lowest `DEV-tune E1_all` across Stages 1–3; `unwrapped_eval_sft_cold` is additionally logged as diagnostic telemetry when `best_stage != 3` and NEVER mixed across artifacts):

- **(a) `INSTRUMENT_FAILURE`:** Gate 1 fails (including static smem `> 48 KB`), Gate 2 has `> 0` diffs, any live Bar A CPU spot-check diff `!= 0`, or any Apple M1 `bench-cpu` CUDA=M1 replay diff `!= 0`. Stop and repair instrument before any claim.
- **(b) `GATE1_FULL_PASS`:** Instrument passes AND one single `< 50 MB` saved `.uorbfy04` `best_model` clears ALL FIVE full Gate 1 bars:
  1. `chat-v0-p2 <= 1,600,000` (`<= 1.60 BPB`),
  2. `DEV-tune E1_nov < 1,717,007` (strictly beating `3.99 GB p4.d11`) with `shuf_delta CI_lo > 0`,
  3. Unwrapped `E2` `gate_e2_pass == true` on that same `best_model`,
  4. Unwrapped `E3` (`m2-fresh256` active) `>= 52/128` pairs on that same `best_model`, AND
  5. Single-core Apple M1 `>= 1,000 tok/s` (`0` diffs) on that same `best_model`.
  *Unlocks:* Gate 2 (`737.5M` `TRAIN` full-scale run + sealed `DEV-test` qualification).
- **(c) `GATE1_MAJOR_BREAKTHROUGH`:** Rule (b) not met, instrument passes, AND one single `< 50 MB` saved `.uorbfy04` `best_model` clears single-core Apple M1 `>= 1,000 tok/s` (`0` diffs), `shuf_delta CI_lo > 0`, `chat-v0-p2 <= 1,900,000` (`<= 1.90 BPB`), AND `DEV-tune E1_all <= 2,150,000`.
  *Unlocks:* Scaling the winning `UORBFY04` width/depth arm directly to full `737.5M` `TRAIN` in `antigravity-8` (sealed `DEV-test` stays untouched).
- **(d) `V4_PROGRESS_BELOW_BAR`:** Rules (b)–(c) not met, instrument passes, AND one single `< 50 MB` saved `.uorbfy04` `best_model` clears single-core Apple M1 `>= 1,000 tok/s` (`0` diffs), `shuf_delta CI_lo > 0`, AND at least one of:
  1. `chat-v0-p2 < 2,202,597` (strictly below `antigravity-6`'s best Ep 2 pretrain 95% CI lower bound `2,202,597`) AND `DEV-tune E1_all <= 2,458,623` (`>= 50,000` micro-BPB / `>= 0.050 BPB` strictly below `antigravity-6` `best_model`'s `2,508,623`), OR
  2. Non-degenerate E2 breakthrough on that same `best_model`: `natural_eos_permille >= 150‰`, `premature_eos == 0`, `distinct_first_nonspace_tokens >= 15`, `fourgram_loop_permille < 400‰`, `chat-v0-p2 <= 2,253,884`, AND `DEV-tune E1_all <= 2,508,623`.
  *Unlocks:* Winning width/depth arm locked in; forensic X-ray + full `737.5M` `TRAIN` scaling or targeted refinement in `antigravity-8` (sealed `DEV-test` stays untouched).
- **(e) `V4_PLATEAU`:** Instrument passes, but Rules (b)–(d) are not met on any single saved artifact (no statistically clear improvement past Rule (d) over `antigravity-6`, OR single-core Apple M1 `< 1,000 tok/s`).
  *Unlocks:* Pivot note (`CHARTER §4.4`) & forensic X-ray comparing `D=512 L=10` vs `D=1024 L=6` before any further GPU spend.
