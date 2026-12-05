# AR-026c: Integer contrastive Q64 learns some temporal rankings, fails registered predictive and relational gates

**Disposition:** COMPLETE original frozen-native-state integer contrastive predictor experiment executed on Wick, exit0, and independent deterministic Python reimplementation PASS. Research-only auxiliary predictor has NO original ButterflyV4 BPTT, original model parameter, or serving modification. Full preregistered latent qualification FAIL, original native language qualification FAIL, no model promoted, S21 TEST sealed.

## Frozen chronology and source custody

- Protocol ORDER.md committed **before any new source/optimizer run**, commit 7bc78dded; exact original-native-state Rust experimental harness, integer variance floor and contrastive learner/Cargo lock committed BEFORE running original-state input, commit 1bd4b06e7. Targeted native Rust tests **5/5 PASS**, release run exit0.
- Frozen UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; frozen ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377; original AR021 native Q64/K64 causal stream archive raw SHA256 b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198 and compressed SHA256 bd29cdc9260d27fd6fa6b9dfdf950f19d1e22316a1f0e1c2a372b0e4f2391ff8, original AR019j BPE inputs SHA256 dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a. Immutable 192 original independently reset native 64D Q streams, 8,208 original causal token steps with source recorder reference/prepared writer-key lag parity verified previously. No original native inference rerun or production model training.
- TRAIN article0/1 actor fixtures, 96 native Q streams. STRICT historical article2/3 actor fixtures, 96 native Q streams with original fixed six grammar panels; gradient-disjoint only, not programme-wide new actors. No source-address oracle or future Q64 source in predictor inputs. All Q64 coordinates divided512 signed-toward-zero and constrained [-4096,4096], 64D original state retained, not AR025 lossy 3D chart.

## Mechanism and controls

The standalone 128-parameter integer ring learner retains exact AR026b training-only variance floor, derived from 11,448 original TRAIN future-Q pairs and projected onto the gain parameter after every residual/contrastive update. Five historical control arms: constant ZERO, initial ring IDENTITY, unconstrained-CORRECT original AR026, variance-floor-CORRECT original AR026b, variance-floor-SHUFFLED original AR026b. NEW arm CONTRAST-CORRECT treats true future Q64(t+h) as positive, fixed wrong future Q64(t+h+7 mod same TRAIN stream) as negative. NEW CONTRAST-SHUFFLED reverses positive/negative labels, identical architecture/initial 128 params, 8 training epochs, original stream/horizon/t order, integer sign-step update and fixed per-coordinate train-only variance projection. Horizons {1,2,4}; original margin256 across 64 dimensions.

Contrast update is triggered when L1(pred,positive)+256 exceeds L1(pred,negative); each coord update is sign(true-pred)-sign(wrong-pred) multiplied by source-coordinate sign for gain and directly for bias, with fixed clamping. NO extra standard regression step in contrast arms and no float optimizer, transformer, softmax, dense runtime matrix multiply or source-index supervision. This is a **standalone auxiliary predictive-information contrastive loss**, NOT integrated JEPA training through original R4 backbone. Original AR026 and AR026b historical unconstrained/floor final 128D weight digests reproduced byte-identically.

## Genuine original integer training evidence

One immutable complete ORIGINAL integer predictor run: **723 JSONL records**, SHA256 **e4c075c2b4daa98bd69736786da6982c97e6ff5c5d47a3b353a82ccd332b2921**. Provenance1, training-only floor1, baseline train seals3, new contrast train seals2, complete trained-weight seal1, seven arms x three original STRICT L1/variance metrics21, seven arms x three original STRICT contrastive-rank metrics21, 672 true source-Q64 based STRICT predictions, summary1.

- CONTRAST-CORRECT updates **460,206** integer coordinates across 91,584 matched original TRAIN horizon pairs, with margin activated in63,355 pairs, floor projections8,602. Final 128D weight SHA256 **d9b03f39aa21d968776f5bebe3e0b8f005b6a8e44e823d34c35d996b91e6a2f1**.
- CONTRAST-SHUFFLED updates **384,100** integer coordinates, margin activated61,239 pairs, floor projections5,451. Final 128D SHA256 **5623da025c8d0770e0fb4088855257ea6af6a0b300ef5c7bfe047d7bd81baeff**.
- Both preserve original immutable AR026b variance constraint; original CORRECT floor64 retains41/40/39 dims at25% threshold, contrast CORRECT **58/58/58** and contrast SHUFFLED **59/59/58**. The registered >=32/64 anti-collapse criterion PASSES.

## Preregistered strict predictive-information results

| Original strict horizon | CONTRAST-CORRECT future ranks / samples | CONTRAST-SHUFFLED future ranks / samples | Original floor-CORRECT rank / samples | CONTRAST-CORRECT absolute future-Q64 L1 |
| --- | ---: | ---: | ---: | ---: |
| h1 | **2,288/4,072 (56.19%)** | 1,545/4,072 (37.94%) | 2,079/4,072 (51.06%) | 33,390,745 |
| h2 | **2,330/3,976 (58.60%)** | 1,494/3,976 (37.58%) | 2,109/3,976 (53.04%) | 32,490,694 |
| h4 | **2,359/3,784 (62.34%)** | 1,648/3,784 (43.55%) | 2,189/3,784 (57.85%) | 30,741,680 |

This DOES learn a reproducible temporally matched future-ranking signal relative to deliberately reversed training labels. However registered rank >=60% at **each** horizon FAILS at h1/h2; >10 percentage point ranking improvement relative to original floor-CORRECT also FAILS (improvements h1 ~5.13pp, h2 ~5.56pp, h4 ~4.49pp), even though advantage versus CONTRAST-SHUFFLED exceeds10pp at each horizon. Absolute future-state L1 is much WORSE than matched original AR026b FLOOR-CORRECT (11,321,903 /10,986,418 /10,147,902). The contrast-CORRECT L1 is lower than contrast-SHUFFLED (39,613,598 /38,775,783 /36,780,312) by >5% on all horizons, so its L1 comparison vs its paired contrastive WRONG control PASSES, but that does NOT satisfy absolute future-Q64 predictive competence or all ranking gates.

**Registered composite:** variance gate PASS (58/64), relative contrastive future-L1 gate PASS, **ranking gate FAIL**, full latent predictive qualification FAIL. This is bounded information discrimination, not a qualified JEPA latent world model.

## Frozen actual original geometric source and generation checks

48 strictly gradient-heldout paired actor questions across original six composition panels; all original physically committed object K64 entries compared under the SAME two source keys for paired actor queries using original integer kv_score. The auxiliary learner predicts the next final Q64 from the penultimate original causal Q64, with no gold source/target index. Object BPE IDs identify source locations ONLY in offline grading, never in train/serving.

| Frozen ORIGINAL or auxiliary predicted Q64 | Offline physically correct reciprocal actor-object source preferences /48 | Actual original native completely generated reciprocal BPEs /48 |
| --- | ---: | ---: |
| Original UORBFY04 frozen full64 | 0 | **0** |
| Untrained identity ring | 0 | 0 |
| AR026b floor-CORRECT | 1 | 0 |
| AR026b floor-SHUFFLED | 1 | 0 |
| New CONTRAST-CORRECT | **2** | **0** |
| New CONTRAST-SHUFFLED | **4** | **0** |

Notably the deliberately WRONG contrastive labels produce more apparent offline reciprocal physical source preferences than true temporal labels. Such a proxy is NOT improved native inference, and the original model remains **0/96** actual strict next-BPE and **0/48** genuine reciprocal generated actor answers. Original ordinary BPE loss is unchanged solely because the model's weights/serving are unchanged; that cannot establish improved prose skill. No model promotion.

## Independent audit and scientific disposition

A separate Python implementation independently rehashed original checkpoint, tokenizer, AR021 Q64 states and AR019j BPE input, independently replayed the TWO new 8-epoch integer contrastive trajectories, reproduced all THREE original AR026b unconstrained/floor/shifted controls and original final 128D model hashes, verified all seven arms x3 horizons strict L1/variance metrics, independently reconstructed all 21 strict true-vs-wrong future ranking rows, all672 predicted strict Q64 vectors, all seven arms x48 paired fixed physical original K64 source score elections, and unchanged original next-BPE outputs. Independent audit PASS, SHA256 **7011e06c711d99b3362e79d1b5607f8f8ca5203ce3acb3d045d9f7bb769b993d**. It does NOT reimplement original native whole-Butterfly forward/BPTT/AdamW because only the auxiliary predictor trained; source states are immutable real R4 native receipts.

**Scientific finding:** Integer variance protection and a contrastive predictive information loss together yield *some* correct-future relative ranking improvement over wrong-target training, but do NOT satisfy our prespecified full ranking bar, worsen absolute future-state errors severely, and produce no robust actor-conditioned relation binding or native generated answers. This falsifies this 128-parameter local-ring contrastive packet, not the general possibility of JEPA/latent geometry learning. More knob-twiddling on the detached head is not a substitute for an integrated **native original next-BPE supervised geometric relation transport** whose causal state is actually consumed by serving. Preserve the negative controls. Pursue AR027 learned relation transport as a separate preregistered scientific unit, and only reconsider a training-only predictive latent auxiliary if its information selectivity improves real heldout source election under strict no-leakage controls.
