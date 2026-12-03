# NCQ-001S.45 | Structured butterfly perturbations: genuine geometry moves, original prediction loss and positive support remain flat

**Disposition: COMPLETED single pinned original native Mac experiment, 360 receipt rows, independently audited. Original loss-gradient reachability FAIL; optimizer-support reachability FAIL; no new training method qualified or promoted.** S45 is a bounded negative experiment, not evidence that geometric language learning is impossible.

## Scientific question, baseline and experimental integrity

S44 proved that simultaneous large random perturbations of many shared WQ/WK butterfly coordinates can alter genuine native next-token prediction loss, but an eight-direction estimator failed to produce descent through original AdamW. S45 tests whether *structured low-dimensional parameter groups and native optimizer-sized steps* can cross the same prediction and positive sparsemax barriers, without injected source labels or engineered grammar.

- **Pre-registration committed before harness implementation:** `27b449954`. **Native Rust harness pinned and committed before its first checkpoint execution:** `5b6e5241a`, in isolated `ncq/001s45-reachable-geometry-20261203` worktree based on S44 branch while its PR was pending. Once S44 merged, S45 can be rebased onto canonical main **without changing or rerunning original native receipt**.
- Original checkpoint `UORBFY04` SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Both verified by native experiment and independent read-only audit. **Reserved S21 TEST untouched**. No checkpoint saved, source-address oracle injected, actor/grammar rules, transformer, softmax or dense-serving fallback. All original native Rust production forward/backward, sparse top8/positive sparsemax, integer AdamW and tokenizer paths remain unchanged.
- **139/139 native-vector library tests** and **3/3 S45 harness tests** passed before one release-mode original frozen-model experiment. Native original process exited 0 after 711.65 seconds (~11 minutes 52 seconds); it was **not rerun or tuned after inspection**. Original `s45/evidence/native-once.jsonl` **360 rows**, SHA-256 `d519fc70628ba2ac29e1b56ccae9408372184b7b43c2963f7b64663bb84eb6d5`.

## Fixed native structured parameter-space experiment

All perturbations use the **actual shared trainable WQ/WK integer butterfly weights**, not ephemeral cached key entries. Four groups: WQ input butterfly shears, WQ Q12 diagonal scales, WK input butterfly shears, WK Q12 diagonal scales. A deterministic label-blind sign direction uses native `splitmix64` from seed and ordinal, and changes **only first 64 parameter coordinates** of one group at a time. Four seeds `[45,46,47,48]`, four fixed i16 amplitudes `[1,8,64,512]`, both signs, starting from independent original frozen models: **64 registered paired full-model original NTP evaluations**. Real loss includes original causal recurrence, native sparse read and original full 64+64 next-token objective. Original S25 TRAIN uses only two exposed article0 final next-token examples; all article1 and four ordinary-text final tokens are held outside direction choice. Gold source occurrence annotations exist **only in read-only replay evaluation**.

| Perturbed native group | Real parameter-space ± pairs | Pairs with nonzero genuine original TRAIN loss differences | Pairs with nonzero loss at amplitudes ≤64 |
|---|---:|---:|---:|
| WQ input butterfly shears | 16 | **0** | 0 |
| WQ diagonal Q12 scales | 16 | **0** | 0 |
| WK input butterfly shears | 16 | **0** | 0 |
| WK diagonal Q12 scales | 16 | **0** | 0 |
| **Total** | **64** | **0/64** | **0/48** |

Every direct pair really displaced the registered first-64 integer weights in both signs (including 512 amplitude). Some held-out numeric and raw source scores differed, but *the original two-example training loss did not*. Across frozen exposed 16-query replay at seed45 amplitude512 for all four groups and both signs, native first-head full gold rank1 remained **0/16**, positive gold sparsemax mass **0/16**, and greedy correct answers **0/16**; original top8 gold membership remained **8/16**.

**Important boundary:** S45 tested only the first 64 integer coordinates in each of these four groups, not all shears/diagonals, other WQ/WK output shears, other heads, transported rotor parameters or composed multi-group updates. A zero derivative or finite loss response in these limited directions is not a proof that *all* low-dimensional or geometrically informed parameter changes are flat.

## Original full native AdamW reachability

The second registered grid applied **a single actual original native full-model AdamW step** from identical frozen weights and new moments. Only the same first-64 group coordinates received synthetic signed gradients, purely label-blind and selected before running (magnitudes `[4,64,256]` × four seeds × both signs × four groups = **96 full native optimizer trials**). Original optimizer `lr_q8=512, wd_shift20, eps16, seed45`; all untested gradients were identically zero. A true zero-gradient full native AdamW arm was stepped separately to control for ordinary native weight decay and rounding. **The gradient values here are mechanical probes, not source or semantic supervised targets and not an NTP-trained candidate.**

| Native gradient magnitude per selected coordinate | Trials | Trials with real WQ/WK group parameter movement beyond matched zero-gradient control | Trials with original TRAIN NTP loss or positive source-support change |
|---|---:|---:|---:|
| `|g|=4` | 32 | **0** | **0** |
| `|g|=64` | 32 | **32** | **0** |
| `|g|=256` | 32 | **32** | **0** |
| **Total** | **96** | **64** | **0** |

Each of the four groups had 16/24 optimizer arms with real movement, including native integer changes on up to 64 tested coordinates in the shear groups and up to ~12–15 in the Q12 diagonal groups. Yet **0/96** stepped models altered original two-prompt next-token loss versus the matched zero-gradient optimizer, and **0/96** altered the original first-head source support for the TRAIN examples. The original zero-gradient optimizer alone produced TRAIN loss **4,443,714**, compared with frozen original **4,443,709**; all signed synthetic gradient arms matched the optimizer-only control exactly.

This distinguishes three mechanisms that earlier experiments tended to conflate:

1. **Numeric parameter movement:** possible at an optimizer-reachable magnitude (64/96 arms).
2. **Native sparse memory participation:** unchanged for the registered original TRAIN prompts, even when geometric weights moved.
3. **True original next-token loss:** unchanged relative to decay/rounding control across the entire registered optimizer grid.

The strict mechanistic gate required (a) at least one full native one-step optimizer arm to change TRAIN NTP loss or true source support, and (b) at least two direct perturbation pairs at amplitude≤64 to change genuine original loss. Both requirements failed: **0 optimizer loss/support changes; 0 small direct nonflat comparisons**.

## Actual original prediction gradient and S36 surrogate distinction

The unmodified native NTP backward, from the same two ordinary final next-token targets, had **zero gradient across all four tested WQ/WK groups**, reproducing S35/S41 under the original checkpoint. S36 research-only read-credit surrogate produced nonzero gradients across all four groups (full WQ/WK input shear grad 5,120 nonzero; each Q12 diagonal 1,024). But since none of the structured direct comparisons changed the actual TRAIN NTP objective, **no observed S36 parameter-space sign concordance could be qualified** for the registered amplitude512 directions.

The candidate neither introduces a new optimizer nor supplies semantic source labels. **The learning gate remained unperformed by preregistration.** There was no zero-to-positive support acquisition, strict reciprocal actor/source learning, or usable next-token gradient estimate in these parameter groups.

## Independent reproducibility, limitations and next gate

Original native receipt counts, independently validated by `s45/analyze.py`: input seal1, native and S36 group gradient baselines4, direct paired group interventions64, fixed TRAIN source-support receipts64, original full-16 exposed replay receipts128, zero-gradient full-model optimizer receipt1, synthetic full native AdamW trials96, mechanistic gate1, explicit no-new-learning gate1, total **360 records**. Auditor verified frozen input hashes, complete registered group/seed/amplitude/direction grids, exact integer original loss differences, moved parameter L1/L2 and count bounds, matched optimizer zero control, source-provenance and original sparse replay coverage, exact gates and no S21 TEST. Audited summary `s45/evidence/INDEPENDENT-SUMMARY.json` SHA-256 `9e71080454c2d301655db5351ca6711c7147383ec1e4e770869533b69dd69949`. The audit does **not** independently rederive full native backward or every i16 weight delta from raw source.

**Recommended S46 (not performed in S45):** study *coordination and reachability across the original sparse memory support*, while preserving original NTP and no-oracle training. Pre-register structured **block-coherent** directions spanning **WQ and WK jointly** and including output butterfly shears and transported recurrent geometry, rather than the first64 single-group coordinates. Quantify the minimal native score/positive-support displacement reachable under a bounded parameter update budget, using original NTP loss and *no* gold source addresses to select direction. Compare against matched randomized controls and original native AdamW, require true native loss descent, ordinary-text held-out nondegradation and strict reciprocal evaluation before promoting anything. A broad nonflat S44 perturbation alongside S45's total subspace plateau suggests a **coordination/conditioning issue** worth testing, not a solved representation or mathematical impossibility result.
