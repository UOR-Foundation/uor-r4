# Pre-registration sheet: Gate 0e, `kv-ptr-adv` (the copy pointer with the advancing copy) trained on claude-462's data (`claude-464`)

Lab: claude. Date: 2026-12-01 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: "Yes, mirror + Gate 0e" (about 2026-12-01T01:00Z).

## 1. Why this run now

- **[claude-462](../../claude-462/REPORT.md)** trained `kv-ptr` on multi-token values and varied frames. On held-out values it copied the first pieces and then stopped: M 17/64 exact, with 12 more cut part-way ("pyridinium" → "pyridin"), and W 2/64. `nokv` and `kv-ptr-ablated` scored 0 on every held-out set.
- **[claude-463](../../claude-463/REPORT.md)** built the advancing copy on CPU. After a copied token, the read steps to the next position of the same passage instead of re-querying. Training and serving give the same integer loss. On a planted span with the gate open it copies all 8 tokens.
- This run changes **one thing**, the advance flag, and asks whether a model trained with it finishes held-out values.

## 2. Design

- **Data:** claude-462's [`data.json`](../../claude-462/gate0e/data.json), byte-identical (1,650 training rows; held-out Q). Its leak checks and recorded piece overlap stand unchanged.
- **Training:**
  - Arm `kv-ptr-adv`: `kv-ptr` plus `enable_advancing_copy()`.
  - Recipe unchanged: `gate0b-train --steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256`, from `f0` (sha `8b67ccef…a90f`, pinned).
  - [`run.sh`](run.sh) requires the batch order to equal claude-462's `kv-ptr` (`44e3bb66…1386`) and the trained file to carry the flag.
- **Controls, reused:** claude-462's `kv-ptr` and `nokv` scores ([`summary.json`](../../claude-462/evidence/run1/summary.json)). The held-out sets, recipe, seed and batch order are the same, so the flag is the only difference from `kv-ptr`.
  - `kv-ptr-adv-ablated` (`gate0b-ablate --target copy`, `g` = 0) is new.
  - **Pinned to this binary before training.** [`run.sh`](run.sh) checks that the tokenizer, training data, S and M/W/P data, `score.sh` and claude-462's `summary.json` hash equal to claude-462's inputs. It then replays claude-462's `kv-ptr` and `nokv` files (sha pinned) with this build on all five sets (`--gpu`, 0 diffs) and requires each `replay_digest`, `fact_hits` and `value_copied` to equal claude-462's. Any difference stops the run before training (exit 10).
- **Held-out sets:** S (claude-459 Pool B), M, W, P (claude-461) and Q (claude-462), all unchanged.
- **Operator and checks:** as in claude-462.
  - Every sequence is replayed on the GPU (`--gpu`); any token, read or gate diff stops the run.
  - The client (`uor-chat --butterfly-v4`, claude-462's `score.sh`, unchanged) must equal the replay on every row.
  - Each set must be 64 turns, and the ablated gate must be 0.
- **Before training (mirror):** `butterfly-v4 finite` on Wick: 0 diffs on every case, including the two new advance cases. Each advance case must show a chunk-0 CPU loss that differs between flag on and flag off (the cursor fired).
- **M1:** `gate0b-replay` built without CUDA on the laptop, on the copied `kv-ptr-adv`. Its splits M and Q `replay_digest` must equal Wick's.

## 3. Budget

- Wick only, $0, no pod (D94).
- **Training:** one arm. claude-462 took 4,228 s per arm; another lab's job now shares the GPU, so 70–150 minutes.
- **Scoring:** 10 set-file combinations, under 60 minutes.
- A completion watcher is armed on the run.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure | `kv-ptr-adv` prediction | claude-462 `kv-ptr` |
|---|---|---|
| M exact | 25–55/64 | 17 |
| W exact | 10–45/64 | 2 |
| S exact | 35–60/64 | 41 |
| P copied | 3–30/64 | 4 |
| Q copied | 3–35/64 | 1 |
| ablated, M exact and Q copied | ≤ 5 | — |

**Decision rules:**

1. **Instrument first.** The run is read only if all of these hold; anything else is an instrument failure, never a model result (L-007):
   - the finite parity has 0 diffs and both advance cases show liveness;
   - the batch order equals claude-462's;
   - the file has the flag;
   - there are 0 GPU replay diffs;
   - the client equals the replay on every row;
   - every set is 64 turns;
   - the ablated gate is 0;
   - both M1 digests equal Wick's.
2. **M:** exact ≥ 32/64 and ≥ claude-462 `kv-ptr` + 10.
3. **W:** exact ≥ 20/64 and ≥ claude-462 `kv-ptr` + 10.
4. **S:** exact ≥ 36/64 (no large regression from 41).
5. **Through the pointer:** `kv-ptr-adv-ablated` ≤ `nokv` + 5 on M (exact) and Q (copied).
6. **P and Q** are reported, not graded. The advancing copy does not target frame dependence (claude-462 R3).
7. **Verdict:** PASS only if rules 1–5 all hold. Every number is reported whatever the verdict.

## 5. Rival explanations and falsifiers

- **R1: the gate closes after the first piece.** The cursor is there, but the head wins on the next piece.
  - Supported if M stays near 17 with the same cut replies.
  - Falsified by rule 2.
- **R2: the gate never closes.** The cursor runs past the value into the passage's next words.
  - Supported if many M replies contain the whole value plus extra passage text: M `value_copied` minus M exact is 8 or more (claude-462 `kv-ptr`: 3). `run.sh` writes this margin into `verdict.json`.
- **R3: the flag costs the single-token copy.** Supported if rule 4 misses.
- **Instrument rival:** a mirror error shows as parity or replay diffs and stops the run (rule 1).
- **Abandon condition:** whatever the outcome, this unit stops after the report and proposes at most one next step. No variant, no second recipe, no extra steps.

## 6. What each outcome unlocks

- **PASS:** held-out multi-token values are finished through the pointer. The next step is the M2 panel's answer format and the client's consecutive-user-turn refusal (claude-461), proposed to the owner.
- **R1:** the gate needs a signal to stay open across a value. A design unit would be proposed, not a run.
- **R2:** the gate needs a stop. A design unit would be proposed, not a run.
- **R3:** reported; the mix is a configuration, not a closed mechanism (§4.1).

## 7. FIT

- **Mirror review (fresh context, non-author): FIT.** No blocking finding on the CUDA mirror diff.
- **Sheet review, round 1 (fresh context, non-author): NOT FIT.** Findings and what was done:
  1. *Blocking:* the reused claude-462 controls were not tied to this binary. Fixed: `run.sh` replays claude-462's `kv-ptr` and `nokv` with this build on all five sets and requires their digests and counts to equal claude-462's before training (§2).
  2. A missing metric would turn `null + 10` into a silent rule result. Fixed: the verdict stops with an error if any input is not a number (dry-tested on a relabelled claude-462 summary and on a null case).
  3. Whether `gate0b-ablate` keeps the advance flag. Checked: it re-serializes with `to_bytes()`, which keeps header bit 3, and refuses a length change; `run.sh` also requires `.copy_pointer.advance == true` on every scored file.
  4. Finite parity and M1 sit outside `run.sh`. The REPORT shows the finite output first (0 diffs, liveness on all eight advance chunks) and the M1 digests before any verdict.
  5. R2 had no number. Fixed: margin ≥ 8 (§5).
  6. Input hashes were not compared to claude-462's. Fixed (§2).
- **Remaining risk from finding 1:** the controls are pinned on replay, not retrained; a training-path change that this build makes and claude-462's did not would not show in the pin. The finite parity (training kernels, flag off, 0 diffs) covers that path.
- **Sheet review, round 2 (fresh context, non-author): FIT.** Fixes 1, 2, 5 and 6 confirmed in `run.sh` and fail closed; the verdict matches rules 2–5 and R2; no path lets an instrument failure produce a verdict. Five non-blocking notes: the `want != "null"` guard is dead (rows are hash-pinned and all present); the control check omits `gates_checked` (digest equality pins the tokens); `--unit` might enter the digest (checked: `replay_digest` hashes only prompts, emitted tokens, stops, greedy picks and reads, `gate0b.rs`); M `value_copied` is type-checked at scoring; `wick_verdict` excludes finite parity and M1, which the REPORT shows first.

TEST FITNESS: FIT (round 2, fresh-context non-author review at a1518050c)
