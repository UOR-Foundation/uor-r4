# AR-028n: Actual native WQ/WK parameter transport fails actor binding despite correct local BPE gradient

**Scientific disposition: optimized original native Rust WQ/WK AdamW and exact signed finite parameter-direction probes executed on Wick, independently audited in two different programs; PASS for numerical integrity, FAIL for actual reciprocal source election, generated BPE and ordinary4 nondegradation. RESEARCH RETAIN ONLY. NO model promotion.**

## Preregistered original experiment

ORDER.md was committed to origin BEFORE new numerical execution. Original frozen UORBFY04 model SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, original ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN articles0/2/3, 24 same-prefix actor queries and 12 reciprocal two-actor passages per topology ring1/ring7. Strict 1/4/5 identity parity only, no strict gradients; sealed S21 TEST unopened. No new BPTT, source-label teacher, GPU or saved promoted checkpoint.

Full native 11,264D i64 WQ and 11,264D WK per-example BPE gradient vectors come from the genuine earlier optimized Rust AR028f original source receipts: 24 original correct BPE and 24 deliberately WRONG other-actor BPE gradients per topology, each frozen at the same UORBFY04 checkpoint. AR028n independently re-sums all 48 original real native vectors and confirms exact original batch-gradient parity. The native original BPE optimizer and original shift8 source competition remain unchanged; research-only score shift is reset on exit.

Actual optimized native original WQ/WK-only integer AdamW with fresh moments applies ONE update each at lr_q8=8192, wd_shift20, eps16, step_seed0 for TRUE original NTP, deliberately WRONG original BPE, counterfactual TRUE-minus-WRONG BPE gradient, and opposite counterfactual WRONG-minus-TRUE BPE gradient. The latter two are a NEW explicitly counterfactual contrast objective, NOT the standard original NTP objective, and use only original BPE labels, NEVER source addresses. Also apply two purely research diagnostic signed direct finite perturbations to all original WQ and WK shears/diagonals along the TRUE-minus-WRONG original source gradient and its exact opposite, each normalized separately to at most 16 native i16 parameter LSB per coordinate with deterministic signed integer truncation and saturation. These direct perturbations are NOT native AdamW or trained models.

Every intervention starts from the SAME original frozen checkpoint and evaluates ACTUAL native optimized forward on 24 original TRAIN actor questions, original masked true and wrong BPE loss, source Q15 positive support, physical requested actor TOP1 vs unrelated prefix/protocol, original Q18 and shifted8 source actor margin, real greedy next BPE, 12 reciprocal same-passage actor source and generated pairs, and four ordinary nonsealed last-token controls. The original nonresearch frozen shift0 ordinary4 reference is 5,223,808 ring1 and 5,226,209 ring7.

## Real original native outcomes

| Ring1 (24 original actor queries) | Frozen shift8 | Original TRUE AdamW | WRONG AdamW | Contrast AdamW | Reversed contrast AdamW | Finite descent 16LSB | Finite ascent 16LSB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Correct asked actor physical TOP1 | 0/24 | **2/24** | **2/24** | **1/24** | **0/24** | **0/24** | **0/24** |
| Reciprocal source TOP1 pairs | **0/12** | **0/12** | **0/12** | **0/12** | **0/12** | **0/12** | **0/12** |
| Correct actual greedy next BPE | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** |
| Correct next-BPE loss total (lower better) | 45,110,765 | **43,723,455** | 43,725,758 | 44,726,251 | 46,078,143 | 45,104,076 | 45,116,793 |
| Ordinary4 last BPE loss | 6,643,031 | 6,643,443 | 6,643,347 | 6,643,381 | 6,642,938 | 6,643,064 | 6,643,032 |

| Ring7 (24 original actor queries) | Frozen shift8 | Original TRUE AdamW | WRONG AdamW | Contrast AdamW | Reversed contrast AdamW | Finite descent 16LSB | Finite ascent 16LSB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Correct asked actor physical TOP1 | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** |
| Reciprocal source TOP1 pairs | **0/12** | **0/12** | **0/12** | **0/12** | **0/12** | **0/12** | **0/12** |
| Correct actual greedy next BPE | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** |
| Correct next-BPE loss total | 46,063,347 | **44,406,965** | 44,408,719 | 46,354,885 | 46,066,358 | 46,063,090 | 46,063,983 |
| Ordinary4 last BPE loss | 6,532,708 | 6,532,968 | 6,533,061 | 6,532,844 | 6,532,735 | 6,532,708 | 6,532,708 |

ALL six counterfactual/trained candidate shift8 arms fail ordinary4 nondegradation against the original frozen shift0 baseline. No true later-presented answer or complete reciprocal generated passage exists. True-only and deliberately wrong native single-step optimizer results reproduce the earlier actual original AR028f numeric and selected source behavior EXACTLY per original query.

## Exact full original 11,264D parameter transport

AR028m found CORRECT original masked BPE next-token 64D query-score straight-through gradients with positive paired actor-key contrast in all 12 original passages per ring and WRONG gradients with opposite sign in all 12. This is a LOCAL Q26 straight-through SOURCE SCORE adjoint, NOT an exact derivative through discrete top8, native optimizer or generated greedy BPE. AR028n tests whether that genuine saved local signal survives the actual trainable original WQ/WK parameterization and source election.

The original 24-example TRUE versus WRONG WQ/WK batch gradients are almost PARALLEL: ring1 WQ cosine +0.993386, WK +0.992018; ring7 WQ +0.992317, WK +0.992528. Their difference is only 12.26–13.82% of the average common-mode norm depending on projection and topology. Every original per-case i64 gradient and full batch vector was independently reconstructed from raw native AR028f.

The actual native AdamW contrast gradient-to-parameter-update cosines are ring1 WQ −0.5645 / WK −0.5200 and ring7 WQ −0.5749 / WK −0.5244: real native optimizer changes are broadly descending for the intended counterfactual contrast. Original TRUE-only AdamW grad-to-update cosines ~−0.48 WQ/~−0.43 WK, exactly matching earlier original AR028f. The direct signed original finite parameter step was independently reconstructed FROM THE ACTUAL FULL ORIGINAL FROZEN WQ/WK i16 parameter export; full parameter delta alignment to the contrast is ring1 descent WQ −0.934 / WK −0.935, ring7 WQ −0.900 / WK −0.894, with exact opposite sign for the ascent controls. Original i16 parameter clipping, signed truncation and 16-LSB maximum are all independently verified.

Despite these ACTUAL correctly signed parameter interventions, only a modest local original BPE TRAIN-loss change appears in direct descent versus ascent (ring1 −6,689 and +6,028 relative to frozen, ring7 −257 and +636), with ZERO actor physical source TOP1 wins or generated BPE in all such direct cases. Isolating and applying the target-contrast AdamW likewise fails: ring1 asked actor TOP1 only 1/24 and ring7 0/24; the ring7 contrast AdamW worsens frozen original next-BPE total loss 46,063,347 to 46,354,885. Thus the target-sensitive native score-gradient is NOT guaranteed to project into a useful global trainable parameter-space change, even if common-mode is subtracted.

This is evidence of a gradient-to-native-query/source ranking bottleneck; it does not prove which particular relation transport, quantized optimizer component, learned WQ/WK parameterization or discontinuous top8 boundary is causally responsible. There is no demonstrated end-to-end geometric actor binding, chat or frontier model.

## Actual native integrity and independently reproducible evidence

AR028n original optimized native Rust Cargo check and release build PASS; two real native experimental runs ring1/ring7 exited zero with 213 records per topology: frozen model/tok seal, original reference/prepared identity parity, original native full 11264D true-wrong contrast parity, seven x 24 actual native source/greedy/next-BPE question results, seven x four ordinary4 controls, seven full summaries, six complete signed WQ/WK native parameter-delta receipts, original no-promotion/score reset. A separate optimized original Rust native export (3 rows per topology) exposes actual unchanged UORBFY04 full 11,264D WQ/WK i16 trainable parameter arrays so no Python model serializer inference is required. The experiment and exact frozen exporter have distinct pinned binary/source/checkpoint/tokenizer SHA256 receipts, and original checkpoint bytes remain unchanged.

Saved-only audit.py independently re-sums all real AR028f original BPTT gradients (24 TRUE and 24 WRONG per topology, both WQ/WK), verifies exact contrast per coordinate, actual optimizer signed parameter deltas and signed gradient-dot-update, original native Q18 and shift8 physical Q64/K64 actor-vs-other/protocol margins, Q15 sparsemax positive support and physical first source, original BPE true/wrong loss and greedy, 12 reciprocal pairs, ordinary4 aggregate, and exact per-case prior native AR028f original TRUE/WRONG single-step output parity. Every direct native i16 parameter change is independently reconstructed coordinate-by-coordinate from the actual frozen original source weights under signed integer normalization, clipping and reverse-sign controls.

A SEPARATE independent_check.py uses NumPy full 11,264D vectorized gradient re-summation and real i16 source parameter arrays, independently recomputing true/wrong common-mode, cosine, all native signed parameter update dots and two full finite parameter directions. BOTH saved-only audits PASS on BOTH rings, and BOTH independent audit outputs reproduced BYTE-IDENTICALLY when replayed. The saved Python programs do NOT independently rerun full original neural forward/BPTT or AdamW stochastic/moment math; genuine optimized Rust performed those computations.

Original 213-row native source and stderr, original AR028f native 202-row BPTT inputs, original 3-row frozen parameter native exports, and both saved-only audit JSONs passed SHA256 and were byte-identically archived on Plexpool ZFS. GitHub evidence contains both independent audit SHA256 digests, two separate binary/source/model/tokenizer input seals, compact seven-arm numerical summary, and full 336 case-level original actor source/greedy/true/wrong loss records. All original full 11264D parameter/gradient vectors remain in the native raw logs on Wick NVMe and Plexpool. No strict-gradient/S21 leakage, source-address oracle, GPU rental or promoted model.

**Hard disposition: KILL / RETAIN RESEARCH ONLY.** Original correct-token score-space gradient alignment does not currently translate into actor-conditioned source binding or generated answer; all original ordinary4 promotion gates fail.

## Next mathematical falsifier

Do not blindly increase LR, epochs or arbitrary source-score scaling. Instead quantify the ACTUAL first-writer SOURCE RANK MARGIN BARRIER between requested actor and winning protocol/prefix entry along independently controlled native WQ-only, WK-only and joint parameter directions, using original fixed BPE true-vs-WRONG gradients and source-independent finite parameter changes. Determine whether score-margin responsiveness is blocked at geometric WQ query transport, WQ/WK joint quantization, or discrete top8/sparsemax first-source thresholds. Report exact native actor/protocol source margin and original BPE loss BEFORE/AFTER each bounded parameter-axis intervention; preserve true generated reciprocal and ordinary4 gates and the sealed S21 TEST. This is a specific new falsifier, not a claim the model is already solved.
