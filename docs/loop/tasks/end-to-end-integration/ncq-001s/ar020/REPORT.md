# AR-020: learned sparse-integer query/relation pointer clears bounded source-selection gate

**Disposition:** COMPLETE original on-Wick standalone Rust learning experiment, frozen protocol, two original unit tests PASS, independent saved-only full training reconstruction PASS. Primary **BASIC RESEARCH GATE PASS**, strong pronoun/compositional generalization gate **FAIL**. No R4 checkpoint, original native forward/optimizer, or production serving change promoted.

## Chronology and immutable sources

- Protocol committed **before executable or native experiment** as 1f6562603.
- Research-only Rust executable and Cargo manifest pinned **before execution** as a8a84e924.
- Original source: genuine frozen R4 native AR019j 192 next-BPE contexts, original receipt SHA256 dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a; original model UORBFY04 SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. All source SHA256 independently verified. S21 TEST unopened.
- TRAIN: fixed historical AR019j actor tuples articles 0,1, all 6 panel types x fact order x value swap x actor query = 96 next-BPE examples, 48 two-sided episodes. STRICT heldout for THIS training: historical actor tuples articles 2,3, same 96 source structures. These strict actor identities have been seen earlier in the larger programme; no claim of pristine population generalization.
- All original frozen native input/target labels come from real native transcript and were generated with original DialogueProtocol, byte-level BPE and frozen original checkpoint. **The new learning runtime does not re-run the entire original native butterfly forward or train its original weights.** It learns a distinct target-blind auxiliary integer source selector over those frozen input tokens.

## What was actually learned

The standalone model considers every word-initial BPE token occurring before the last question. Each candidate has sparse *researcher-specified* integer features for sentence boundaries, local neighboring tokens, sentence-relative offset, and generic exact 1-, 2-, or 3-token query-to-source-sentence overlaps and relative positions. It does NOT parse actor identities, verbs, genders or container facts, receive gold source-memory locations, use a trained transformer, use a dense runtime matmul, or select candidates from ground-truth addresses at inference.

All features are deterministically FNV-1a hashed into 32,768 integer coordinates and scored by sparse additions of coordinate weights. Only TRAIN target BPE identities decide which candidate TOKEN is correct; this does indirectly identify candidate locations when labels are unique, a form of weak BPE-source supervision, **not source-location labels**. The auxiliary objective is a multiclass max-margin **next-BPE ranking hinge**, not the original R4 coarse+fine next-token loss or original AdamW backprop. Precisely 12 fixed ordered epochs, integer LR1, margin64, weight clips +/-512, no validation-driven hyperparameter changes. Negative controls are all-zero weights and identical training on *opposite actor's* BPE label. The learned weight table had 272 nonzero coordinates, SHA256 d4f52368de113c72291de5f8c84c6cf9081f7098405101a2c2311d58c6b668cc. Wrong-target control weights SHA256 4fa9bbf00d672d38e612cc689e80d4cbe2b7726714c5cf37cae76be063720ac8.

## Actual fixed results

| Panel | TRAIN learned true next BPE | STRICT heldout learned true next BPE | STRICT reciprocal episode |
| --- | ---: | ---: | ---: |
| Canonical control | 16/16 | 16/16 | 8/8 |
| Variable-length clauses | 16/16 | 16/16 | 8/8 |
| Passive voice | 16/16 | 16/16 | 8/8 |
| Pronoun reference | 8/16 | **8/16** | **0/8** |
| Two-hop containers | 16/16 | 16/16 | 8/8 |
| Repeated actors/different predicates | 16/16 | 16/16 | 8/8 |
| **Total** | **88/96** | **88/96** | **40/48** |

Full strict accuracy by arm: ZERO **0/96**, wrong-target-label **8/96**, true next-BPE TRAINING **88/96**. Strict learned max-margin total 1,150 integer units, zero 6,144, wrong-target 15,128. Every STRICT nonpronoun relation has correct first/second selection and full two-sided reciprocal output. Pronoun references yield only one correct actor per passage; no full reciprocal answers and no claim of pronoun resolution.

Original unrelated ordinary16 last-BPE controls are separately inherited from the immutable AR019h original-native receipt and excluded from all training. Without a question mark the new selector abstains and *falls back to the original native greedy token* on 16/16, giving unchanged **0/16** accuracy for all arms. Thus the preregistered *narrow* nondegradation gate passes, but this is a **trivial no-operation fallback** and proves neither language fluency nor improved ordinary-text next-token loss. No original model-generated prose was newly evaluated.

## Independent adversarial evidence audit

One original standalone release execution exit0, immutable JSONL SHA256 f21b4c3e3f9adb456aead08ccc6a3c17c7c84098b2bc6d4ba38263a3865cef40 (original seal1, training seal1, 576 decisions, 36 summaries, final1). Research Rust unit tests 2/2 PASS.

The separate Python saved-only auditor **reconstructed every sparse feature independently** from all 192 original BPE inputs, used an independently coded FNV mapping and candidate election, re-derived all 32,768 integer weights in BOTH genuine and wrong-target training arms, independently matched both full 12-epoch margin-loss/update histories and their exact weight hashes, and verified all 576 original decision records and all 36 train/strict panel summaries. It additionally separately verified original model/tokenizer/input SHA, source split, original correct BPE target identity, and all 16 independent unrelated ordinary fallback cases. This audit DOES NOT independently reproduce original R4 neural forward/backward because this new selector is external to that network.

**Exploratory feature ablation AFTER primary results, not used to select the model:** with frozen learned weights, removing only query-to-source token-overlap features drops strict accuracy **88/96 -> 48/96** and reciprocal episodes **40 -> 0**. Keeping only position features yields **40/96**, reciprocal0. Removing candidate-local vocabulary features yields **80/96** and reciprocal40 (pronoun drops to zero). Removing position features alone keeps **88/96** and reciprocal40. These are read-only after-result diagnostics and are not independent preregistered success criteria. They support query/source-overlap dependence more strongly than a position-only explanation, but overlap geometry is hand-constructed.

## Qualification and next requirement

Preregistered BASIC bounded source-election transfer gate PASS (correct second-presented answers in each four difficult nonpronoun panels, reciprocal across two identity-disjoint articles, strict trained > zero/wrong labels and ordinary fallback). STRONG transfer gate FAIL because pronoun reciprocal is 0/8. **Full geometric language model qualification FAIL. No model promoted or serving changed.**

This is a significant research-only feasibility result: a small *learned integer feature-scoring mechanism* can solve surface-variable relations, passive wording, two-hop links and repeated actor/different predicates on fixed short research fixtures using correct next-BPE labels rather than a gold source index. It does NOT establish that R4's internal geometric representations learn variable-span relations on their own, nor robust generalization to genuinely new grammar/actors or full ordinary prose. The next experiment must move the query/source relational features into the native geometric memory representation, replace fixed handcrafted overlap features with trainable geometric binding/transport, optimize against the original model's true hierarchical next-token objective, then test a newly preregistered and untouched compositional actor/prose panel with a substantive ordinary-language nondegradation gate.
