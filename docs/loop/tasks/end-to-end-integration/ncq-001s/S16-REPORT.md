# NCQ-001S.16 | Where does paired source alignment change during native query construction?

**Disposition: negative for reliable relational binding, with a localized trajectory observation.** Completed native Mac CPU replay and bounded retrospective analysis of the same S.14/S.15 previously exposed 30-article synthetic two-question roster. **Not a fresh TEST**. No training, model/optimizer change, production patch, GPU qualification, PR, or promotion. Registered before this run as `S16-ORDER.md` (commit `6f2cebf30`). Frozen KV checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

## Native methodology

Run the unmodified integer `ButterflyV4Prepared::step_greedy` on **both full, actual literal-roles-v2 prompts** per article. Derive the passage end by matching original tokenizer IDs, and locate exactly one actor-name span in the question suffix and one literal question-mark ID. Verify that all six milestones are strictly ordered in **both** question variants. Save the actual native 64-coordinate `kv_last.q_out` after the following input token milestones (not artificial snapshots):

1. `passage_end`: last actual passage token;
2. `question_open`: first question token;
3. `before_actor`: token immediately preceding the actor's first question-token;
4. `actor_end`: final token of the actor-name span;
5. `question_mark`: original question-mark token;
6. `assistant_end`: final token of the ordinary assistant-prefix marker.

Each snapshot recomputes *all* currently visible original memory-key integer scores and asserts exact agreement with native top-eight indices, score ordering and `kv_sparsemax` weights. Original source-key population is asserted bit-identical across paired question variants. At every milestone, compute `Δq=q_A-q_B`, `Δk=k_goldA-k_goldB`, exact `i128` `Δq·Δk`, offline cosine direction, native scores of the original two answer-source occurrences, their integer positive margins, their full passage-source ranks and their top-eight status. The score formula remains **native integer `kv_score`**, not cosine serving. The answer addresses are used exclusively for retrospective evaluation and never enter native replay.

Mathematical controls: exchanging which question is A/B reverses the sign; applying identical question A to both would give a zero difference; unrelated *next-article* source-key difference supplies a non-matched negative control (not a randomization/permutation test). Final assistant-stage `Δq·Δk`, cosine, original source scores, ranks and reciprocal status were cross-validated **30/30** against the immutable S.15 measurements. Full source and independent receipt validator `s16/src/main.rs`, `s16/analyze.py`, per-article `s16/evidence/timeline.jsonl`, cohort summaries `s16/evidence/SUMMARY.jsonl`. No exclusion or stage-selection after observing outcomes.

## Complete results on this already-exposed synthetic panel

| Native query milestone | Directionally positive \(\Delta q\cdot\Delta k>0\) /30 | Strict reciprocal correct facts /30 | Both gold in source top-eight /30 | Median directional cosine |
|---|---:|---:|---:|---:|
| Passage end | **0** (all 30 are exactly zero) | 0 | 22 | 0.0000 |
| First question token | 18 | **6** | 21 | +0.0177 |
| Before actor name | 18 | 4 | 4 | +0.0547 |
| After actor name | 16 | **5** | 2 | +0.0210 |
| Question mark | 16 | **0** | 16 | +0.0164 |
| Assistant marker end | **11** | **1** | 18 | **−0.0479** |

The **five** apparently reciprocal-correct cases at `actor_end` occur **entirely within the 18 TRAIN articles** (TRAIN 5/18, DEV 0/6, exposed TEST 0/6). All five cease to be reciprocal-correct by `question_mark`. The first-token-stage six reciprocal cases comprise four TRAIN and two already-exposed TEST articles, but that stage occurs *before the actor appears* and is therefore especially vulnerable to question-template/position shortcuts.

Positive-to-negative changes in *paired directional contrast*:

- `actor_end → question_mark`: **10/30** positive-to-negative; **10/30** negative-to-positive; 10 unchanged. Therefore there is no one-direction monotonic degradation during this interval even though reciprocal successes fall from five to zero.
- `question_mark → assistant_end`: **8/30** positive-to-negative; **3/30** negative-to-positive; 19 unchanged.
- `actor_end → assistant_end`: **12/30** positive-to-negative, **7/30** negative-to-positive, 11 unchanged.

For the six **previously exposed TEST** cases, directional alignment counts were **6/6 at first question token**, **4/6 at actor end**, **2/6 at question mark** and **1/6 at assistant marker**. That is a trajectory observation, *not* a prospective generalization claim. Their median directional cosine changed from **+0.0396 at actor end** to **−0.1213 at assistant end**. No exposed TEST article was reciprocal-correct at the actor or final stage. All six same-source passage-ending queries were exact between question pairs.

## Interpretation / limitations

These results establish that **question-dependent query direction is not constant across the native recurrent timeline**; early matched question milestones can temporarily satisfy some source comparisons that fail at the final serving boundary. The late query does not reliably preserve source-relevant paired preference on this already-exposed synthetic roster. This makes the question-suffix and assistant-boundary dynamics a legitimate focus of future mechanism investigations.

**Do not infer that semantic relational binding existed and was erased.** Some early success occurs before the actor-name token, because S.14 deliberately alternates `What did ...` and `Which object did ...` templates with article/side parity. Consequently first-token, before-actor, and even actor-end differences may encode template identity, lengths, and absolute positions rather than actor-to-value relations. The five actor-end reciprocal successes were all TRAIN-only; DEV/previously exposed TEST provide no corroboration. The stage top-eight counts are highly nonmonotonic, so a generic assertion that more suffix tokens always reduce retrieval would be false. The positive/negative paired dot sign alone is weaker than both question-specific positive score margins and does not demonstrate self-fed answer generation.

The **next falsifiable step, S.17**, should balance/hold identical question templates across both questions of the same passage, vary actor order independently of source order, and pre-register a fresh actor/value-disjoint TRAIN/DEV/one-time TEST roster **with source bytes committed before any execution**. Examine the stage trajectory under these controls before training anything. If a positive actor-stage advantage generalizes and is lost at the marker, test a causally valid native read-timing intervention under retained fact, EOS, source-address, partner-prose and CUDA/CPU parity gates. Do not tune or republish S.14/S.15/S.16 already-exposed TEST results as new evaluation.

## Reproduction

```sh
cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s16/Cargo.toml
# Retrospective replay only, not a new qualification:
cargo run -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s16/Cargo.toml -- ~/uor-r4-ncq-inputs/tokenizer.json ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s16-timeline.jsonl
# Recompute summaries against archived immutable S.15 without running the model:
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s16/analyze.py
```

Per-case source-key dot values are serialized as decimal text to preserve 128-bit integer precision in JSON. Original checkpoint, tokenizer, main checkout, dirty external worktrees and runtime serving remain untouched.
