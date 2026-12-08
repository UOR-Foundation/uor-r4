# AR-028k: Actual native geometric key-source competition and protocol dominance

**Disposition: ORIGINAL frozen UORBFY04 native Rust experiments completed on Wick for ring1/ring7. Independent full integer Q64/K64 source ranking, Q15 sparsemax and hierarchical next-BPE loss audit PASS. Every candidate FAILS reciprocal actor selection, generated BPE and ordinary-text nondegradation. Research retain only; NO checkpoint or runtime promotion.**

## Frozen design and controls

Preregistered ORDER.md was committed and pushed BEFORE native source edits and runs. Original UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Only original TRAIN articles0/2/3, 24 actor queries and 12 reciprocal two-actor passages per ring1/ring7, across fact order and value assignment. Original strict article1/4/5 used only for reference/prepared identity parity, NO gradient/test, sealed S21 TEST never accessed. No parameter training, WQ/WK optimizer, source-address supervision, candidate checkpoint or GPU spend.

Original feature-gated, thread-local native key competition compared four modes on the SAME frozen learned Q64/K64 and unchanged native deterministic top8, integer Q15 sparsemax, copied-token output and original projected 64-way hierarchical coarse/fine next-BPE loss:
- Mode0: original Q18 score, unmodified baseline;
- Mode1: original Q18 score followed by signed shift8, broadened sparsemax support;
- Mode2: per-key length-balanced angular Q18 score (score times 32768 divided by floor integer sqrt sum(K64 squared), signed integer truncation and shift8);
- Mode3: causal neighbor-key displacement Q18 dot(Q64, current K64 minus immediately preceding physical K64 from same head), followed by shift8; the first visible key uses zero predecessor.

Mode2/3 are frozen *source-independent* geometric ablations, NOT newly learned models. No query actor identity, gold writer position or target BPE enters the source scorer. Source actor/protocol writer steps are used ONLY after inference to grade the ACTUAL physical first selected writer and Q15 source weight. Both original correct and deliberately WRONG other-actor BPE targets are evaluated from identical unchanged native prompts, not wrong-target training.

## Original native results (24 TRAIN actor queries per topology)

| Native source measurement | Ring1 original | Ring1 shift8 | Ring1 key-norm | Ring1 causal displacement | Ring7 original | Ring7 shift8 | Ring7 key-norm | Ring7 causal displacement |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Asked actor in positive Q15 source support | 2/24 | 17/24 | 16/24 | **19/24** | 0/24 | 14/24 | 13/24 | **19/24** |
| Requested actor wins physical TOP1 | **0/24** | 0/24 | 0/24 | **1/24** | **0/24** | 0/24 | 0/24 | 0/24 |
| Original protocol physical key wins TOP1 | **24/24** | 24/24 | 24/24 | 15/24 | **24/24** | 24/24 | 24/24 | 13/24 |
| Reciprocal requested actor TOP1 pairs | **0/12** | 0/12 | 0/12 | 0/12 | **0/12** | 0/12 | 0/12 | 0/12 |
| Actual correct generated greedy BPE | **0/24** | 0/24 | 0/24 | 0/24 | **0/24** | 0/24 | 0/24 | 0/24 |
| Sum original correct next-BPE loss | 49,551,202 | 45,110,765 | 45,400,395 | **44,468,279** | 50,434,738 | 46,063,347 | 46,326,707 | **44,496,066** |
| Ordinary4 last-BPE loss (lower better) | **5,223,808** | 6,643,031 | 6,684,186 | 6,406,391 | **5,226,209** | 6,532,708 | 6,559,644 | 6,527,951 |

The original protocol key at physical writer step3 wins every original source ranking across BOTH rings. Its Q15 head0 mass is 770,650/786,433 (97.99%) ring1 and 786,432/786,432 (100%) ring7. Original source and next-token results exactly reproduce frozen prior AR028j and original UORBFY04 experiments. The protocol source dominates more than a typical actor-key norm difference.

Shift8 and key normalization dilute protocol Q15 mass to ~12.6–13.6% across 24 prompts but NEVER dislodge its physical TOP1 position. Extra mass predominantly goes to unrelated prefix entries, not queried actor selection. Higher positive Q15 source support cannot be mistaken for semantic source election.

Causal prior-key displacement *does* reduce actual protocol TOP1 dominance to 15/24 ring1 and 13/24 ring7, with asked actor present in positive support 19/24 both. But the requested actor is TOP1 only once in ring1 and never ring7, and no same-passage reciprocal source election or generated correct BPE appears. It decreases TRAIN loss while degrading ordinary4 last-token loss by +1,182,583 ring1 and +1,301,742 ring7. The other two broadened competition alternatives also degrade the ordinary sentinel relative to original shift0.

## Native source-category mass: original versus causal displacement

| Posthoc actual head0 Q15 source weight sum | Ring1 original | Ring1 causal displacement | Ring7 original | Ring7 causal displacement |
| --- | ---: | ---: | ---: | ---: |
| Requested actor physical source | 12,290 | **77,804** | 0 | **77,476** |
| Other actor physical source | 2,064 | 65,823 | 0 | 69,322 |
| Protocol physical source | **770,650** | 101,924 | **786,432** | 101,776 |
| Other unrelated prefix | 1,429 | **540,955** | 0 | **537,948** |

This is why source mass redistribution is NOT actor retrieval. Protocol mass declines, but unrelated prefix mass expands dramatically; the actual question-conditioned distinction is missing.

## Reproducibility, independent audit and limitations

Offline focused native Rust Cargo check and optimized build PASS on Wick. Two final full native 119-row JSONL runs completed for ring1/ring7: frozen source seal and original prepared parity, four modes x 24 actor original native next-BPE cases, four modes x ordinary4 nonsealed BPE probes, 4 summaries, frozen completion. Two original 119-row preliminary score-only runs are also preserved with original SHA256 receipts.

Independent saved-only Python auditor reconstructs each actual Q64 x physical K64 integer Q18 dot; exact native key-length norm, i128 division, causal difference; every candidate source score; deterministic top8 tie ordering; actual integer sparsemax support and Q15 source weights, protocol/requested/other actor physical source posthoc categories; all 12 reciprocal pair aggregates; original ordinary4; original 64-way HuiBelkin positive-weight64 coarse/fine correct and WRONG target next-BPE losses from real original full score arrays and actual permuted target coarse/fine slots. It checks exact original mode0 per-case greedy and next-BPE loss against frozen AR028j and original shift8 totals against AR028b. **Independent audit PASS and byte-identical rerun.** The independent saved-only auditor does not reexecute the entire learned original neural forward, and new scoring modes were not trained or tested on sealed strict data.

Both native final raw JSONL/stderr and preliminary source-only raw results, plus original AR028j reference receipts, passed SHA256. Complete records and full independent audit JSON were copied byte-identically from Wick NVMe to Plexpool ZFS, with exact source/binary/checkpoint/tokenizer SHA256 receipt. GitHub evidence contains compact-original-geometric-source-audit.json and original-native-192-actor-source-weights.csv. Full 64D actual query, all physical candidate keys and native selected weights remain in the original raw receipts, never replaced by hypothetical outcomes.

**Scientific disposition: KILL / RETAIN RESEARCH ONLY.** No model promotion; no trained semantic retrieval, reciprocal BPE generation, source-index oracle or S21 access.

## Next falsifier

Further arbitrary score scaling or source support widening is unjustified. Use the saved complete native reciprocal paired Q64 and physical actor K64 vectors to test whether *changing the actor mentioned in a question* produces a discriminative native query difference aligned with the true two-actor key contrast. Recompute signed angular and score-space key separation per reciprocal original TRAIN passage, explicitly test the original correct-versus-wrong next-BPE directional learning signal, and report whether the discriminative component exists before any new scorer or WQ/WK update. If absent, source normalization cannot create the missing query semantics. Preserve all original generated-answer, ordinary4 and sealed TEST promotion gates.
