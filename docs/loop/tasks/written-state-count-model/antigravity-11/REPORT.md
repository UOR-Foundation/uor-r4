# REPORT: written-state-count-model, antigravity-11

Lab: `antigravity`. Item: [written-state-count-model](../../../../roadmap/items/written-state-count-model.md) (`#4063`, `M2+/P3`). Base: `b2c458e7b`.

**Outcome (`Stage B3c`, `DEV-tune`, `R`, `m2-fresh256`, `R4`): mixed — `R1` (`104/128` pairs) & `R2` (`232/256` rows) PASS both thresholds and paired controls, and `A1s`-warm-start integer EM refit recovers `2,947,074 -> 1,400,063` micro-BPB (`[−15.20M, −8.40M]` Q12 novel CI gain over `P1(A1s)`), while overall `DEV-tune` `>= 1%` bit reduction and `R4 >= 200/240` (`140/240`) remain open (`DEV-test` strictly untouched).**

## Negatives First

1. **`DEV-tune` `>= 1%` bit reduction & `0.95/0.90/0.80 × R*` missed (overall):** None of the 4 trained `P3` arms cleared `<= 99%` of `P1(A1s)` bits on `DEV-tune` (`125,750,699,315` Q12 / `1,400,045` micro-BPB; `R* DEV-tune = 1,432,318`):
   - `p3c_a1s_em_s3_brier`: `125,752,314,528` Q12 (**`1,400,063` micro-BPB**, `+18` micro-BPB / `100.00%` of `P1(A1s)`, 95% all-target CI `[−2,386,421, +5,543,097]` Q12) — down `-1,547,011` micro-BPB from Stage B3b `p3_s6_s3_brier` (`2,947,074`), monotonically lowering both `R` train mean Brier and `R` train bits every epoch and strictly beating `P1(A1s)` on held **novel** targets (`110,357,756,144` vs `110,369,395,384` Q12; `1,684,365` vs `1,684,543` micro-BPB, 95% CI `[−15,198,682, −8,398,877]` Q12).
   - `p3c_a1s_brier_s6`: `126,133,212,698` Q12 (`1,404,303` micro-BPB, `100.30%`, 95% CI `[+346,609,719, +422,277,033]` Q12). Lowered `R` mean Brier across all 3 epochs (`1,941,322,308 -> 1,923,589,614`), while `R` train bits rose slightly (`185.02B -> 185.54B` Q12), isolating why the $L^2$ Brier objective diverges slightly from bits even under warm start.
   - `p3c_a1s_brier_s2_multi`: `126,716,085,355` Q12 (`1,410,793` micro-BPB, `100.76%`, CI `[+900,065,146, +1,032,939,370]`). Lowered both `R` mean Brier (`1.947B -> 1.899B`) and `R` train bits (`173.20B -> 165.49B`) every epoch.
   - `p3c_a1s_em_s2_multi_brier`: `138,642,772,338` Q12 (`1,543,578` micro-BPB, `110.25%`, CI `[+12,233,274,545, +13,582,317,977]`). Lowered `R` train bits steeply (`173.20B -> 141.25B` Q12), exposing in-sample `R` memorization when `S2(1..=4)` lookup tables are built on `R` and fitted via EM on the same `R` stream rather than built on disjoint `C` or cross-fitted folds.
2. **`R4` held-out phrasing threshold (`>= 200/240`) missed:** Pooled active accuracy reached **`140/240`** (`40/120` both-role pairs; beating `NoMemory` `0/240` by `+140` [ceil `24`] and `ShuffledRole` `80/240` by `+60` [ceil `30`]). In-stem paraphrasing reached `100/120` and OOV-synonym rose from `20/120` (Stage B3b) to **`40/120`**, still short of `200/240` under single-hop `D87 R` `±8` co-occurrence propagation.
3. **`DEV-test` kept untouched:** All 4 sealed `DEV-test` checks (`dev-test`, `rstar-devtest`, `023784b7`, `ec048217`) were hard-locked via `dispatch.sh` exit `99` and `DevTuneData::load_checked`.

## Positives & Gates Passed

1. **`R1` & `R2` (`m2-fresh256`, `256` rows / `128` pairs) BOTH PASS:**
   - Balancing `TRAIN_MWORLD` across all `24` episodes (`3×8` literals, `4×6` queries, mirrored carrier frames, zero `4:1` pre-stuffing), scanning all `15,951,644` tokens (`15,947,584` non-BOS) of `D87 R`, and running active `s4_hinge_step` (`total_hinge_updates = 2,813`: `2,237 + 288 + 288`, `margin = 16 * P3_Q16_ONE`, `step = 8`) raised **`R1` from `64/128` -> `104/128` (`81.3%`, `>= 52/128` PASS)** and **`R2` from `192/256` -> `232/256` (`90.6%`, `>= 200/256` PASS)** against `NoMemory` (`0/256`, `+232` vs ceil `32`) and `ShuffledRole` (`24/256`, `+208` vs ceil `32`), with `0` GPU-vs-CPU vote divergences across `s4_train.uors4p01` (`1,318,602` B, `50,289` contexts).
2. **All 5 execution gates & CUDA integrity checks passed (`vast-62629180`, RTX 4090 `sm_89`, `$0.736/h`, torn down after Wick verification):**
   - **Pre-run FIT:** Non-author `pro` FIT reviewer (R4) issued [`TEST FITNESS: FIT`](FIT.md) across all 12 package files (`4cae4af9...` `dispatch.sh`, `5ece5f06...` `cuda.rs`, `6fe56c66...` `brier_eval.rs`, `0f22cff6...` `reply_eval.rs`, `fd0e33dd...` `p3_brier_kernels.cu`).
   - **Gate 1 (PTX + SASS):** `compute_89` (`cubin_sha256 = d34d2f5d04e8e15754301235ab494330fe047f6d5a933fbf44b512b1afaad307`) emitted `ptx_float_opcode_hits=0`, `float_opcode_hits=0`, `sm120_const_mov_aliases=0` ([`sass-check.txt`](evidence/sass-check.txt)).
   - **Gate 2 (`p3c-eval finite`):** `rows_checked = 525`, `brier_checked = 256` (`div = 0`), `em_checked = 256` (`div = 0`), `s3_checked = 5` (`div = 0`), `s2_checked = 4` (`div = 0`), `s4_checked = 4` (`div = 0`), `divergent = 0` ([`finite.json`](evidence/finite.json)).
   - **Gate 3 (`p3c-eval brier`):** Verified `10,807,417` `DEV-tune` targets, `P1(A1s)` baseline `125,750,699,315` Q12 (`1,400,045` micro-BPB), bounded `S2(1..=4)` `77,750,708` B (`3,501,302` / `24,249,421` / `24,999,989` / `24,999,996` B <= `25,000,000` B/order and <= `100,000,000` B total), `shifted_batch_parity = true` (`65,536 == 65,521` for both Brier & EM), `13,153` spot-check probes with `0` divergences across S6/EM/S3/S2, and [`brier_report.json`](evidence/brier_report.json).
   - **Gate 4 (`p3c-eval reply`):** `s4_gpu_vs_cpu_divergences = 0`, `m2-fresh256` `256` rows / `128` pairs, `R4` `240` rows / `120` pairs, [`reply_report.json`](evidence/reply_report.json).
   - **Gate 5 (`GO.json` + Wick Archive):** All `GO.json` (`GO_SHA = 150acdd07848f7c976760474e7ec4f63761d6c2d1e90cceead13aa1d25b9429a`) checks (`13` doc/source + `2` binary + `22` input + `GO.json` itself = `38/38 OK`) passed, archived to Wick `/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p3c-eval/` with `sha256sum --strict -c receipts.sha256` **`16/16 OK`** ([`receipts.sha256`](evidence/receipts.sha256)), workspace deleted cleanly, and `vast-62629180` released and destroyed (`0` pods owned by `antigravity`).

## Measured Tables

### Part A: `A1s`-Warm-Started `S6` + EM/Brier + Multi-Order `S2(1..=4)` (`DEV-tune`, `10,807,417` targets)

| Arm | Experts | Optimizer / Tables | All `bits_q12` | All micro-BPB | Novel micro-BPB | Response micro-BPB | 95% CI vs `P1(A1s)` All (`Q12`) | `<= 99% P1` |
|---|---|---|---|---|---|---|---|---|
| `P1(A1s)` baseline | 14 | Frozen Stage B1a | `125,750,699,315` | `1,400,045` | `1,684,543` | `1,506,724` | — | baseline |
| `p3c_a1s_brier_s6` | 15 | Tangent Brier (`lr_shift=7`) | `126,133,212,698` | `1,404,303` | `1,690,470` | `1,511,545` | `[+346,609,719, +422,277,033]` | `false` |
| `p3c_a1s_em_s3_brier` | 15 | Integer EM (`prior=64`) + GPU `S3` (`lr_shift=9`) | `125,752,314,528` | `1,400,063` | **`1,684,365`** | **`1,506,692`** | `[−2,386,421, +5,543,097]` (Novel `[−15.20M, −8.40M]`) | `false` |
| `p3c_a1s_em_s2_multi_brier` | 19 | Integer EM (`prior=64`) + `S3` + `S2(1..=4)` on `R` | `138,642,772,338` | `1,543,578` | `1,868,824` | `1,659,161` | `[+12,233,274,545, +13,582,317,977]` | `false` |
| `p3c_a1s_brier_s2_multi` | 19 | Tangent Brier (`lr_shift=7`) + `S3` + `S2(1..=4)` on `R` | `126,716,085,355` | `1,410,793` | `1,698,653` | `1,518,266` | `[+900,065,146, +1,032,939,370]` | `false` |

### Part B: Balanced `S4` + `D87 R` `15.9M`-Token Co-occurrence + Reply Panels (`0` GPU/CPU divergences)

| Panel / Mode | Rows (`OK`) | Distinct Pairs | Net vs `NoMemory` (Ceil) | Net vs `ShuffledRole` (Ceil) | Gate |
|---|---|---|---|---|---|
| `m2-fresh256` Active | **`232 / 256` (`90.6%`)** | **`104 / 128` (`81.3%`)** | **`+232` (`32`) PASS** | **`+208` (`32`) PASS** | **`R1` PASS, `R2` PASS** |
| `m2-fresh256` Controls (`NoMemory` / `ShuffledRole`) | `0 / 256` / `24 / 256` | `0 / 128` / `0 / 128` | — | — | controls separated |
| `R4` Held-Out Phrasing Active | `140 / 240` (`100/120` stem, `40/120` OOV-synonym) | `40 / 120` | `+140` (`24`) PASS | `+60` (`30`) PASS | `R4 >= 200` `false` |
| `R4` Controls (`NoMemory` / `ShuffledRole`) | `0 / 240` / `80 / 240` | — | — | — | controls separated |

## Next Step

1. Build bounded `S2(1..=4)` tables from **disjoint `C`** (or cross-fitted `R` folds) rather than the same `R` stream fitted by `S6` EM, so `p3c_a1s_em_s2_multi_brier` gains n-gram capacity without in-sample `R` self-memorization; retain `S3` + integer EM (`1,684,365` novel micro-BPB).
2. Expand pure-integer `D87 R` multi-hop/second-order co-occurrence propagation (pairing OOV synonyms via intermediate high-PMI `R` bridges in addition to direct `±8` anchor neighbors) to close `R4` OOV-synonym paraphrasing from `40/120` toward `>= 100/120` without touching eval-panel strings, preserving `R1` (`104/128`) and `R2` (`232/256`).
