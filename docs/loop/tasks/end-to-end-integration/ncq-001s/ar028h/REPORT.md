# AR-028h: Actual native physical actor VALUE versus copied output SCORE

**Disposition: both original native ring1 and ring7 frozen-model physical actor-value and copy-slot ablations completed; independent saved-only audit PASS; original semantic source-to-output propagation FAIL. RESEARCH RETAIN ONLY, no checkpoint promotion.**

## Preregistered frozen native setup

Frozen original UORBFY04 model SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, original ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN articles 0,2,3; 24 actor questions per topology, crossed fact order and value assignment. The original strict 1,4,5 pool is used ONLY for existing reference/prepared identity parity without gradients; S21 TEST stays sealed. No training, physical source-index teacher, model update, checkpoint or GPU rental.

Two fundamentally different original source-to-output mechanisms have been interrogated independently:

1. **Actual original physical 1024D VALUE read:** On a cloned causal session, zero the requested actor's actual native 1024D stored memory value at its original source entry immediately before the last query token while leaving the source physical K64 key, token, memory entry address, writer position and learned model weights unchanged. Execute actual original native model forward, projected coarse/fine output, correct and wrong next-BPE target loss and actual greedy token. This is a DIAGNOSTIC source-value ablation only, not a learned source-address oracle.
2. **Actual projected coarse/fine copied output SCORE:** Hold original native projected head hidden vectors and copy gates constant; remove only the matching actor TOKEN SLOT copy vote weight, leaving all other copy slots and gate attenuation untouched. Execute actual native integer HuiBelkinRescaledSquare pos_weight64 64-way coarse and separately target-conditioned fine loss for true vs wrong next BPE. This is strictly an OUTPUT SCORE-only copied-token vote ablation, not a fully rerouted no-copy inference model. Under advancing copy, the copied token SLOT need not uniquely identify a physical selected writer, so do not claim source writer attribution without direct correspondence.

Original physical KV output gain o_gain_q12 is NONZERO in all 1,024 dimensions (absolute gain sum 303,369). Actual frozen actor physical stored 1024D values have 1,023–1,024 nonzero coordinates in every case. Thus the source value branch is NOT globally switched off; its actor-specific influence is seldom delivered to the projected output.

## Native frozen TRAIN results (24 questions per ring)

| Actual original native measurement | Ring1 | Ring7 |
| --- | ---: | ---: |
| Nonzero KV residual output gain dimensions | 1024/1024 | 1024/1024 |
| Nonzero actor physical stored source value | 24/24 | 24/24 |
| Positive actor source TOKEN SLOT copied vote | **2/24** | **0/24** |
| Zeroing original actor physical VALUE changes projected 1024D hidden | **2/24** | **0/24** |
| Zeroing physical actor VALUE changes original true BPE loss | **2/24** | **0/24** |
| Removing actor copied output vote changes original true BPE loss | **2/24** | **0/24** |
| Original actual correct greedy next BPE | **0/24** | **0/24** |
| Actor VALUE zeroing changes actual greedy next BPE | **0/24** | **0/24** |
| Aggregate change in original true BPE loss after actor VALUE zeroing | **−66** | **0** |
| Aggregate change in true BPE loss after actor copied SLOT vote removal | **+878,016** | **0** |

The two ring1 cases with measurable original actor VALUE effect occur exclusively at original TRAIN article2, reversed fact order, queried actor side1, both swap=false and swap=true. For these:
- Source copied vote weights are Q15 4,504 and 7,786.
- Original correct-BPE loss 1,729,916 → 1,729,918 and 1,401,131 → 1,401,063 when the physical source VALUE is zeroed. Effects are tiny.
- The separate source copied TOKEN SLOT vote ablation changes correct BPE loss 1,729,916 → 2,066,012 and 1,401,131 → 1,943,051, respectively. Effects are much larger but still do not establish greedy generated correctness.

Ring7 original native source ablation changes ZERO projected hidden vectors, next-token losses or actual greedy outputs across ALL 24 original TRAIN questions. No correct queried actor copied token slot receives a positive vote in ring7. Original true BPE loss is lower than wrong BPE loss in 13/24 ring1 questions and 12/24 ring7 questions; removing actor copied votes reduces ring1 to 12/24 but leaves ring7 at 12/24. Actual native original greedy next BPE is wrong on all 24 each topology.

**Interpretation:** Original 1024D actor memory values and learned output gain exist, yet the actual frozen native source pathway rarely conveys the requested actor's VALUE into the projected coarse/fine head. When actor source memory is active, original hierarchical loss can change without producing a correct native greedy BPE. The downstream value-to-output representation remains unproven as a capable actor decoder. This original frozen source-to-output experiment does NOT establish the same behavior in the separately trained shift8 candidate from AR028g; those models were not promoted or serialized.

## Independent evidence and limitations

AR028h ORDER.md committed before numerical native execution. Original Rust focused offline check and optimized release succeeded. Two genuine native runs ring1/ring7 exited zero with 28 JSONL records each: frozen input seal, reference/prepared identity parity, original o_gain vector receipt, 24 physical source value and copied slot score ablations with true/wrong next BPE, and immutable/no-promotion completion. Source keys and weights were unchanged by the cloned session value intervention.

Saved-only Python audit.py validates immutable model/checkpoint/tokenizer, causal writer source lag, 24 TRAIN factorial examples, positive 1024D original memory values, original native 1024D projected hidden changes, actual native true/wrong original coarse/fine loss decomposition and greedy BPE, copied score slot localization, and native 1024D gain vector statistics. All 48 case records PASS and replay byte-identically. The auditor DOES NOT rerun the complete native value-ablation forward or original native optimizer; no optimizer was invoked. This AR028h receipt omits the actual target's permuted coarse/fine indices, so standalone independent 64-way original weighted-square loss reconstruction is limited to the original native losses and projection parity. It should NOT be misrepresented as a complete independent neural forward recreation.

Both original raw native JSONL/stderr SHA256 checks pass with bit-identical Plexpool mirrors. Independent full audit JSON mirrored with SHA256. The original optimized binary/source/model/tokenizer SHA256 receipt, complete case-level numeric evidence and report are preserved with the research branch. Original source labels have NEVER entered training objective or inference rules; strictly diagnostic causal intervention. No strict gradient leakage, S21 TEST or checkpoint promotion.

**Hard disposition: KILL / RETAIN RESEARCH ONLY.** No generated original correct reciprocal BPE and no basis for promotion.

## Next bounded falsifier

Perform an original native read-only source-value SWAP between the two actual physical actor memory entries at the final query, without changing physical keys, writer positions, copied token slots, or the original next-BPE objective. Ask whether native output follows swapped physical values through learned 1024D projections, both with native copy path enabled and a separate copy-score-disabled diagnostic. If the decoder cannot respond to a delivered value even when physical source participation is correct, geometry-to-output representation may also be deficient. This is a causal test, not a runtime source-address training oracle. No model promotion without reciprocal actual native greedy BPE and ordinary4 nondegradation.
