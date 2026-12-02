# NCQ-001S.24 | Native actor observation does not recover the value-writing relationship

**Disposition: COMPLETE, retrospectively exposed TRAIN-only geometric diagnosis; learned binding NOT QUALIFIED.** Original native V4 and pinned tokenizer were used on the Mac without training or modifying any checkpoint/serving code. There were 18 S21 TRAIN articles, both original passage orders, both actor questions per order, 72 authentic native CPU replays. Reserved S21/S22 TEST was not opened. The main S24 native experiment was registered and committed BEFORE running any of its 72 model forwards. S24L was a distinctly registered, explicitly **posthoc** lexical control after the first results were seen.

## Native mechanism, state capture and evaluation

In the original V4 associative read, the entry for the value token at step t stores the learned WK projection of the normalized recurrent state from **step t-1**, associated with the value token's identity. The S24 instrument captured original 64-dimensional native normalized trunk states n, WQ outputs and WK outputs at (a) each source actor's last BPE token, (b) the immediately preceding step before each source value, (c) the queried actor's last BPE token, (d) the question mark, and (e) the final assistant marker. All 72 full-prompt original native score/top-eight/sparsemax checks passed; each source key matched the actual previous-step WK output; both questions in the same passage had exactly matching source-state snapshots.

Original actor and answer BPE spans were used **only offline** to identify diagnostic coordinates, never to modify native inference or construct a serving key. For each question we compared its state to the two original source-actor or value-writing states, choosing via cosine in corresponding coordinates, or via unchanged integer native KV score for original WQ-question versus WK-writer. Pairwise preference counts below require both questions to prefer the corresponding source; full-article success requires both source orders.

| Frozen query stage and source representation | Actor-end /36 reciprocal source-order pairs | Question-mark /36 | Final assistant /36 |
|---|---:|---:|---:|
| Native normalized trunk n versus the source ACTOR-LAST-token n | **36** | 1 | 2 |
| Native normalized trunk n versus the PRE-VALUE KEY-WRITER n | 4 | 7 | 4 |
| Actual WQ query versus ORIGINAL WK writer using integer KV score | 9 | **0** | **0** |
| WQ query versus source writer WQ, cosine | 6 | 2 | 0 |
| WK question versus source writer WK, cosine | 5 | 4 | 0 |

For the source-actor-state comparison at the actor-end, all 18 articles passed both orders. The actual WQ/WK scored relationship passed only 2/18 articles at that early stage, and 0/18 at the final boundary. On the final ordinary assistant boundary, **35/72** individual gold answers won the two-original-source preference comparison, **0/36** pairs were reciprocal, **34/72** gold source entries were within top eight across the full native visible memory, and only **4/72** had positive native sparsemax mass. Passage-only source rank and full-memory rank are different populations.

## S24L posthoc lexical control: perfect source-actor matching requires no geometric computation

The striking 36/36 native actor-stage similarity was explicitly challenged after seeing S24 data. We separately registered S24L, committed its tokenizer-only implementation and then generated 72 **no-model** BPE-tokenization records.

- 72/72 source actor and question actor mentions had **identical full BPE token sequences**.
- 72/72 had identical **last BPE token IDs** at the source actor mention and its question mention.
- In **0/72** cases did the competing source actor share that final BPE token.
- Therefore a trivial exact last-subtoken equality rule identifies the correct source actor in **72/72** queries, **36/36** source-order pairs and **18/18** both-order articles, without executing the model.

This destroys any inference that the early 36/36 geometric actor-stage result itself demonstrates learned relational binding. It does **not** prove the geometry uses only that final token; rather, it supplies a complete alternative nonsemantic explanation on this exposed roster. An adequate future experiment must deliberately include **matched final-subtoken actor pairs**, permutations of actor-value assignments, varied actor names and held-out values. Native actor-stage equality cannot serve as a proxy for source-value binding.

## Scientific interpretation

- The raw normalized actor-stage state permits a similarity match to the earlier same-actor source-mention state, but a literal last-subtoken match is an equally perfect baseline.
- The actual **pre-value key-writing context** lacks comparable direct similarity to the later actor-conditioned question state. Native WQ/WK key addressing also does not yield reciprocal pairing after the question suffix or final assistant marker.
- This only measures a specific untrained projection and a particular geometric similarity metric. It does **not prove actor identity has been erased information-theoretically**; it could be present in a form not recovered by the tested native projections or plain cosine.
- S23's known-key signed-permutation binder is an algebraically valid **positive control** at two facts, not an automatically learned mechanism. S24 clarifies the missing bridge: an actor-conditioned transform compatible at **the actual source value-key write** and **the actual answer query** boundaries, without analyst-supplied IDs or source addresses.

**Next decisive test:** use actor pairs whose final BPE token is deliberately **the same**, independently cross actor/value assignments and statement order, and compare writer and query states. Derive/train a lawful integer geometric key extractor from the actual native recurrent observations with independent correct/swapped controls. Reject any approach that requires analyst-supplied token IDs or gold source locations at inference. Do not repeat another actor-name echo test as a binding breakthrough.

## Evidence and reproduction

- Registered original native protocol: S24-ORDER.md at commit d108eb482.
- Original native source and tests pinned BEFORE replay: s24/src/main.rs at b422aa1e9; source SHA-256 6b603891b8f589b13565b958013f8825fad1322ad78b296a98cac7be2593e97a.
- S21 immutable actor/answer roster: s21b/src/roster.rs, SHA-256 5077b7ff2ae387bf8b726cfe8fb078326ae838c3d789a1ce33b3f436e72d93ff.
- Original 72 native evidence records: s24/evidence/native72.jsonl, SHA-256 dbd681c3631d3f678a44232470264926d9e4270ddd694f110207ea5f400f57e0.
- Exact independent native analysis: s24/analyze.py; saved s24/evidence/SUMMARY.jsonl.
- Posthoc lexical control protocol explicitly separated: S24-LEX-ORDER.md at 300c0e90a.
- Posthoc tokenizer-only program pinned BEFORE lexical run: s24/src/bin/lexical_control.rs at 2ee4df42e.
- Original 72 lexical records: s24/evidence/lexical-control.jsonl, SHA-256 c342164a01e308b6e94bb2ad95a5442f16df8645d2dfe9e3dc43eca8c8ca4028.
- Exact independent lexical validator: s24/analyze_lexical.py; saved s24/evidence/LEXICAL-SUMMARY.jsonl.

Both Rust test targets passed and both Python validators reproduce their committed summaries. Frozen original V4 model SHA-256: 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e; tokenizer SHA-256: a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. No checkpoint, language model, native serving code or prospective TEST panel changed.
