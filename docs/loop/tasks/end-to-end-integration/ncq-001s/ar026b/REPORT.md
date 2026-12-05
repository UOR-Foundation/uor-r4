# AR-026b: Integer variance floor prevents collapse, not failure of predictive relation learning

**Disposition:** COMPLETE on-Wick original-native-state integer research, original Rust run EXIT0, independent complete integer replay PASS. Preregistered anti-collapse criterion PASS; preregistered predictive and GLM qualification FAIL. Original UORBFY04 model, serving, BPTT, frozen checkpoint and sealed S21 TEST unchanged; no checkpoint or auxiliary model promoted.

## Original evidence and chronology

- AR026b experimental protocol frozen BEFORE coding/training at ba72dce9c. Standalone Rust learner, anti-collapse module and manifest pinned BEFORE original input execution at 45f52770b. Research unit tests 4/4 PASS, original release run exit0.
- Original frozen UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377; AR021 original 192 Q64/K64 per-token native state streams, compressed SHA256 bd29cdc9260d27fd6fa6b9dfdf950f19d1e22316a1f0e1c2a372b0e4f2391ff8 and decompressed SHA256 b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198; original BPE next-token fixture receipt SHA256 dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a. Original reference versus prepared forward and physical writer lag were checked previously across 8,208 original BPE steps. This experiment reads those immutable original states only and does not re-run the original neural backbone.
- TRAIN actor articles0/1: 96 historical known streams. STRICT actor articles2/3: 96 gradient-disjoint known streams spanning six frozen linguistic panels. These identities were examined elsewhere in the R4 program; no claims of entirely new natural-language generalization.
- One original 502-record integer experimental native JSONL SHA256 4e9034d8b5e3b6c18f4e747c736da0399482d8dd5d7e154463645eaa49f34f8b: provenance1, training-only variance seal1, trainable state seals3, completed-training seal1, 15 h1/h2/h4 strict loss/variance metrics, 480 complete strict Q64 query-vector predictions, terminal summary1. All trained weights sealed BEFORE evaluating strict data; no adaptive hyperparameter selection.

## Training-only integer geometric constraint

The predictor preserves all original 64 Q coordinates, quantized by integer division512 toward zero, without the AR025 lossy S2 chart. A 128-parameter ring-local predictor computes each output coordinate from the previous cyclic input coordinate and one bias with integer multiplication/division; no dense runtime matmul, transformer, softmax, floating point optimizer or inference-time actor/source/target oracle.

For each coordinate d, across exactly 11,448 TRAIN-only original future-Q64 pairs at horizons1,2,4, compute integer source variance Vsrc=n*sum(x^2)-sum(x)^2 and target variance Vy similarly. Fix minimum allowed ring gain as clamp(ceil_sqrt(16384*Vy/max(1,Vsrc)),128,1024). After each true training residual update, project any ring gain smaller in magnitude to the fixed signed floor; weights/bias still integer clamped. This is a **projected variance-preservation constraint**, not a differentiable objective integrated into original R4 BPTT.

Five matched arms: ZERO constant output, IDENTITY untrained ring, previous UNCONSTRAINED-CORRECT trained on true future Q64, new FLOOR-CORRECT on true future Q64, and FLOOR-SHUFFLED on incorrectly shifted future Q64 (+7 within each TRAIN stream only). All trainable arms start identical ring gain256/bias0, eight complete epochs, original train/horizon order, exact same original residual sign updates. The original unconstrained weights reproduce AR026 SHA256 1c1b02ec449a0aabc55438b0d220bffb227d1a247e4397e50e6c0ac8ac552673 EXACTLY. No original backbone weight update.

Train-only floors range128..189, zero saturations at1024, signed floor SHA256 8cda1c0dfb8f89a134bcb9521e8329f41bbef831167a9a950a2e2f3c77069e7b. FLOOR-CORRECT uses 3,068,062 residual-coordinate updates and 1,274,996 integer floor projections; final 128D SHA256 81e344ebbfedf2664fd6d228ca31554793d480c1b4efbf909545e5c8bf0f29a3. FLOOR-SHUFFLED uses 3,116,725 residual updates and 1,246,824 floor projections, final SHA256 f6762fc3faeb260ccc6dadcd836216088e7a9e123e7af42ce5b81e181c3e6d6a. Equal 91,584 original train-horizon pairs per trained arm.

## Heldout original future-Q64 results

| Fixed auxiliary arm | Strict h1 L1 | Strict h2 L1 | Strict h4 L1 | Dimensions retaining >=25% native variance, h1/h2/h4 |
| --- | ---: | ---: | ---: | --- |
| ZERO constant | 11,100,815 | 10,821,551 | 10,105,295 | 0 / 0 / 0 |
| IDENTITY initial ring | 16,184,845 | 15,816,018 | 14,798,644 | 64 / 64 / 64 |
| Original UNCONSTRAINED-CORRECT | **9,844,023** | **9,541,836** | **8,855,122** | **0 / 0 / 0** |
| New FLOOR-CORRECT | 11,321,903 | 10,986,418 | 10,147,902 | **41 / 40 / 39** |
| Matched FLOOR-SHUFFLED | **11,307,853** | **10,981,479** | 10,163,472 | **41 / 40 / 41** |

Horizon pair counts h1=4,072, h2=3,976, h4=3,784 per arm. The constraint genuinely prevents the previous learned variance collapse: at least39/64 dimensions retain >=25% strict original variance at all horizons, versus 0/64 for unconstrained. The registered anti-collapse gate >=32/64 across all horizons PASSES. But the incorrect shifted-target control STILL performs better than FLOOR-CORRECT at h1/h2; h4 CORRECT wins by only0.15%, far below the preregistered 5% predictive advantage. Thus full latent predictive feasibility FAILS. Preserving spread alone did not teach causal future relations.

## Original actor physical source and actual generated language

Using 48 strict paired actor questions from original AR021 and immutable original AR019j BPE receipt, independent audit determines the two unique physical object writer K64 entries only for **offline grading** and holds them identical across paired actor queries. The standalone auxiliary learner predicts final Q64 solely from penultimate original Q64, with no BPE gold/source index input. Reconstruct exact original integer kv_score(Q64,K64) separately from original full64 Q64 and auxiliary predicted Q64.

| Original state / auxiliary predicted Q64 | Reciprocal source-key preferences /48 | Complete ORIGINAL native generated correct BPE pairs /48 |
| --- | ---: | ---: |
| Original native physical Q64 | 0 | **0** |
| ZERO auxiliary | 0 | 0 |
| IDENTITY ring | 0 | 0 |
| UNCONSTRAINED-CORRECT | 0 | 0 |
| FLOOR-CORRECT | **1** | **0** |
| FLOOR-SHUFFLED negative control | **1** | **0** |

The isolated physical-proxy successes for both constrained arms occurred in the same variable-clause panel, so cannot be evidence of learned actor-source semantics. These **offline** score comparisons are not actual R4 generated next BPE tokens; the original frozen generator remains **0/96** strict correct BPE and **0/48** fully reciprocal generated episodes. Original ordinary prose NTP cannot change because original native model weights and serving were never modified; this is vacuous nondegradation, not a demonstrated prose improvement.

## Independent full integer audit and limitations

Independently authored Python audit rehashes original frozen model, tokenizer, original AR021 native Q64/K64 receipt and AR019j BPE input, all 192 original Q64 streams and 8,208 original BPE steps; reproduces exact signed Q quantization, all train-only 64D source/target variances and gain floors, all THREE complete eight-epoch integer training and projection trajectories, all final signed 128-param weights/SHAs, all fifteen strict L1/variance panels, 480 strict auxiliary Q64 predictions, all 5x48 frozen physical-source pairing decisions, original native GREEDY output identity, and all preregistered gates. Independent audit PASS with receipt SHA256 **83618f6e940720836d6d9dd4ddf40ebc0a68a3347ea4f3c16b528153ab605caf**.

The independent auditor does NOT implement a second ButterflyV4 native forward/BPTT/AdamW, which this detached auxiliary experiment never ran. State inputs are authenticated original frozen native captures. This is not integrated end-to-end integer JEPA or full language-model capability.

**Scientific decision:** Anti-collapse can be accomplished with a train-only geometric gain constraint without prohibited arithmetic. However the correct-future predictor still fails to distinguish true temporal pairing from shuffled targets, and its source-elections resemble the wrong-target control. Do NOT promote. The next meaningful hypothesis test should add an explicit future-vs-shuffled predictive information objective under the same variance constraint, with source identity/generalization and original real native BPE as promotion gates. Ultimately a lawful native geometric relation transport must learn under original next-BPE objectives, not just an auxiliary state regressor.
