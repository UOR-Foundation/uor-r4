# NCQ-001S.37 | Eight native steps isolate copy credit, but reveal first-fact shortcut rather than reciprocal geometric binding

**Disposition: COMPLETED native S37 ablation and eight-step optimizer study with one positive *source election* result and one decisive negative *semantic binding* result.** The pre-registered experiment ran once on the authorized Mac from pinned executable commit `902130430`, after protocol-only commit `98c28e7fc`. Its fixed native receipt includes 881 rows. The independent audit passed after correcting an incorrect **post-run audit assumption** (per-row eight selected top-k entries, not sixteen); no experiment source or native model was modified or rerun. The original checkpoint, tokenizer and S21 TEST remain untouched.

## Original scientific question

S36 showed answer-sensitive WQ/WK geometric gradients with a training-only all-visible-source competition surrogate, but one optimizer update still yielded 0/16 full native source rank1 and 0/16 next-answer correctness. S37 isolates (A) actual downstream residual read-value adjoint, (B) actual hierarchical NTP copy-vote adjoint, (C) both combined, versus (D) original native BPTT. The trained model must select genuine original sparse support in normal native serving; no dense serving, gold source address, actor boundary or value labels are injected into geometry. The all-visible competition remains an explicitly **straight-through surrogate**, not an exact derivative of top8/sparsemax.

## Fixed protocol and successful native execution

TRAIN remains two exposed S25 original article0 questions, Adela/Annika and arrow/balloon, native final-next-token target only, with correct or deliberately exchanged next answer tokens. EVAL replays the entire original 16-exposed-prompt 2-article × 2-order × 2-assignment × 2-question grid after every one of **eight** native full AdamW steps. Active arms `read_only`, `copy_only`, `combined`, `original_native`, `combined_exchanged`, plus an eight-step zero-gradient AdamW control, all from byte-identical original checkpoint and fresh persistent per-arm AdamW moments. Per-step hyperparameters: lr_q8=512, wd_shift=20, eps=16, sparse_skip=true, learn_pkm_keys=true, seed37, no tuning. All original model weights train by the same native full optimizer; the ablation changes only the *additional* surrogate backward route. No trained state is persisted as serving checkpoint.

The original frozen model SHA-256 is `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. The original sparse top-eight Q15 forward, copy mix, integer optimizer and default native backward API are preserved. All proof is bounded to the already exposed historical S25 language articles, not sealed prospective TEST.

## Measured results at eight steps

| Native first-head and answer results (16 exposed prompts) | Frozen | Read-only | Copy-only | Combined | Original native | Combined exchanged-answer | Zero-grad AdamW |
|---|---:|---:|---:|---:|---:|---:|---:|
| Full visible-memory true source rank1 | 0 | **0** | **8** | **8** | 0 | **8** | 0 |
| Native original top8 true source | 8 | 0 | **16** | **16** | 9 | **16** | 8 |
| True source positive sparsemax mass | 0 | 0 | **11** | **11** | 2 | 10 | 0 |
| Native greedy correct next answer token | 0 | 0 | **8** | **8** | 0 | **8** | 0 |
| Article1 unseen-in-TRAIN actor pair correct source rank1 | 0/8 | 0/8 | **4/8** | **4/8** | 0/8 | 4/8 | 0/8 |
| Strict reciprocal rank1 episodes (both actor questions) | 0/8 | **0/8** | **0/8** | **0/8** | 0/8 | **0/8** | 0/8 |
| Gold score minus strongest wrong visible source, summed | -1,096,961 | -6,376,623 | **+56,477** | **+58,606** | -873,319 | -126,709 | -1,096,775 |
| Gold score minus *other fact* score, summed | +43,002 | +109,825 | +103,330 | +104,456 | +48,336 | -48,869 | +43,179 |

**Crucial qualification:** the 8/16 retrieval and 8/16 answer gains do *not* mean R4 understood the queried actor. Every actor pair within the eight exposed source episodes has **exactly one correct question and one wrong question**, so strict reciprocal episodes are 0/8. In each episode the model selects the value attached to the **first presented fact**, independent of which actor the question asks about. Reversing statement order changes which value it outputs. This shortcut operates on both articles and both value assignments. The deliberately exchanged-target training arm still attains **8/16**, reinforcing that the aggregate figure is not reliable evidence of target-driven actor-conditioned selection.

For example, at original source order TRAIN, `copy_only` correctly selects/outputs the first fact's arrow for the first actor, but falsely outputs the same arrow when asked about the second actor's balloon. A truly relational model must reverse its choice on the two questions without changing its passage. The same one-sided selection occurs for all article1 episodes. This is a meaningful observation: the surrogate succeeds at recovering native **source support**, but the learned dominant geometric query is insensitive to the actor identity under this training setting.

**Read-only** is worse than frozen: after eight steps, 0/16 true sources enter original top8, with the wrong-source margin sum strongly negative. Its WQ/WK gradient still had 20,352 nonzero coordinates, underscoring why gradient magnitude alone does not establish useful learning.

## Native learning curves and optimizer-only control

| At native step | Copy-only rank1 | Combined rank1 | Exchanged rank1 | Original rank1 |
|---|---:|---:|---:|---:|
| 1 | 0/16 | 0/16 | 0/16 | 0/16 |
| 2 | 0/16 | 0/16 | 0/16 | 0/16 |
| 4 | **4/16** | **4/16** | 0/16 | 0/16 |
| 8 | **8/16** | **8/16** | **8/16** | 0/16 |

The real final target-only NTP loss (native integer units, current-model teacher forced) for `copy_only` decreased from 4,443,709 at step1 to 2,021,622 at step8; `combined` 4,443,709 to 2,032,496. Yet loss decreases do not guarantee relational selection: `original_native` decreased to 2,168,768 while retaining 0/16 rank1 and 0/16 correct greedy next answer.

Original answer-only BPTT WQ/WK gradients were exactly zero at every step despite other parameter updates and falling NTP loss; its **eight successive post-update WQ/WK SHA-256 hashes were byte-identical to the all-zero-gradient AdamW control**. The zero-gradient optimizer changes WQ/WK weights due to decay/rounding, not source credit. The surrogate active arms had ~20,352 nonzero WQ/WK gradients (copy-only step8 20,351) and geometries different from decay-only, but even nonzero, distinct movements may learn shortcut geometry.

At first and final steps the fixed off-support surrogate visited exactly 63 causal candidates across two training prompts, with **47 outside the 8-entry selected head0 support**. Read-only has nonzero read credits, zero copy credits. Copy-only has zero read credits, nonzero copy credits. Combined has both. All used the same next-token loss derivative at the copy-vote head, without an address or actor oracle.

## Validation and constraints

- Original pre-registered task: `S37-ORDER.md` at `98c28e7fc`; original fixed executable at `902130430` **before any S37 native model execution**. Exactly one original release-mode native run, exit code0.
- Native receipt `s37/evidence/native-once.jsonl`: **881 rows**, SHA-256 `eda36449e9033178fcc25c67b6f12cd179b7e54ed6f738f3fbe775e5309b0cd3`; stage tally 1 input, 48 gradients, 48 optimizer receipts, 784 replay receipts.
- `s37/analyze.py` independently verifies frozen input hashes, 6 arms × 8 optimizer steps and original 16-grid replay per arm/step, native source key-lag provenance, target masks and 2/step supervision, unchanged original model forward, no source oracle, persistent stepwise native WQ/WK hashes, zero-gradient optimizer equivalence, strongest distractor margins, actor/article splits and reciprocal conditions. It cannot independently rederive the native butterfly derivatives/AdamW.
- Rust native-vector library **136/136 tests**, S37 harness **2/2 tests** passed before first model execution. No production checkpoint update or sealed S21 TEST access. No additional optimizer trials, learning-rate selection or adaptive stopping.
- A *post-run validator assertion* initially presumed each training example had 16 top8 selected candidates; two single-head training prompts actually have 8 selected slots each, so the independent validator was corrected to assert per-example `visible - off_support ≤ 8`, before the independent audit passed. Original native experiment receipt and code were unchanged and were not rerun.

## Scientific conclusion and next gate

**Copy-vote loss credit is the effective source-electing channel of S36's surrogate in this experiment.** It transitions original native sparse election from no true source selected to one per episode. Residual read-value credit alone not only fails but drifts source selection away. However, its 50% accuracy is the model selecting the first stated fact, not learning reciprocal actor-to-fact correspondence. Both correct and exchanged supervision produce the same 8/16 first-fact shortcut. This is *not* an achieved geometric language model or evidence of generalization.

**S38 (not undertaken here)** should pre-register a **causal query-invariance test** and counterfactual pair gradient decomposition: for the same source passage, compare the original V4 query coordinates and all-visible source score vectors when asking actor0 versus actor1, then investigate whether the actual next-token copy-vote gradients have different directional component in WQ and WK, *after subtracting the presentation/order bias*. The diagnostic must rely on actual NTP labels, never feed actor-boundary/source-address oracles into the optimizer. If both actor queries remain geometrically indistinguishable under a held-source-passage intervention, more training steps or higher gradient scale will only entrench first-fact shortcut. No S21 TEST or changes to sparse serving semantics.
