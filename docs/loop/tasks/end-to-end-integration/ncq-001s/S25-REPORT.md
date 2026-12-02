# NCQ-001S.25 | Actor identity survives a shared final subtoken, but does not align with native value writing or final reading

**Disposition: COMPLETE native original V4 counterfactual diagnostic, RELATIONAL RETRIEVAL NOT QUALIFIED.** This is a separate, preregistered S25 experiment after opening S24 TRAIN results. All actor names and value words were already exposed in previous S21 TRAIN material. No fresh held-out generalization is claimed. No native model, tokenizer, original checkpoint, training/optimizer or serving path was changed. Original S21/S22 reserved TEST remained unopened.

## Counterfactual design and exact native custody

Seven fixed pairs of different actor names share the same **final BPE token ID** but have different complete BPE sequences:

- Adela / Annika, last token 67
- Aurelia / Cordelia, last token 587
- Callahan / Fintan, last token 304
- Avalon / Halcyon, last token 292
- Bastian / Cillian, last token 2015
- Celina / Evelina, last token 2410
- Delphine / Emmeline, last token 819

The two assigned value words per pair are taken from the existing original S21 TRAIN actor/value vocabulary, all BPE-atomic. For each actor pair we independently crossed (1) the two possible actor/value assignments, (2) both source-fact orders, and (3) both same-template questions: **7 × 2 × 2 × 2 = 56 original native V4 CPU forwards**, across 28 two-question reciprocal source conditions.

The complete literal roster, registration, and executable were committed BEFORE the first S25 native forward. The instrument replays the pinned tokenizer and original frozen V4 checkpoint, verifies exact source actor/value occurrence spans, reads actual unmodified normalized recurrent trunk, WQ and WK at both source actor ends, both actual pre-value key-writing steps, queried actor end, question mark and final assistant boundary, and verifies original key-lag pairing and native integer full-memory score/top-eight/sparsemax parity. No gold source index is supplied to serving; source indices only define offline measurements.

## Causal write-key invariance

For each article and source order, exchange the value assigned to the **first** statement's actor while preserving the complete prefix up to the first value. By construction, the original key-writing state occurs **immediately before the value token** and therefore cannot have observed its identity.

**14/14 article/order contexts** preserved the first original key-writing state **byte-for-byte** under assignment swap while the next source value token ID demonstrably changed. Both questions of each passage also produced identical original writer and source actor snapshots. This confirms actual causal prefix semantics, not a retroactively constructed key that already sees the answer. It does not mean the whole memory cannot associate the key with the value: the native memory pairs the preceding key with the current value/token in a separate field.

## Full measured results

Source preference is measured by comparing the same question with both original source actors or original value-writing states. Cosine is an **offline diagnostic**; original native WQ-query/WK-writer uses unchanged integer KV scores. Strict reciprocal means that each of the two questions prefers its own source, under one fixed assignment and source order. A full article must pass all four assignment/order conditions.

| Comparison | After queried actor /28 reciprocal cases | After question mark /28 | Final assistant /28 | All four conditions /7 articles, actor stage |
|---|---:|---:|---:|---:|
| Query normalized trunk vs original source actor-end normalized trunk | **24/28** | 4/28 | 1/28 | **5/7** |
| Query normalized trunk vs actual pre-value writer trunk | 4/28 | 2/28 | 1/28 | 0/7 |
| Actual native WQ query vs WK source key, integer scoring | 6/28 | **0/28** | **0/28** | 0/7 |
| WQ query vs pre-value writer WQ, offline cosine | 3/28 | 2/28 | 3/28 | 0/7 |

For the actor-end source-actor comparison, **52/56** individual questions preferred their corresponding actor. Crucially, the two actors in every condition have identical **last BPE tokens**, so a classifier using only that token would **tie in 56/56 prompts**, rather than reproduce the early actor-state performance. The remaining full actor BPE sequences differ; the successful actor-stage comparison is therefore still compatible with exact lexical-sequence representation rather than generalized semantic binding. This is a meaningful improvement over S24's confounded final-token control, not proof of learned relational geometry.

At the ordinary final assistant boundary the actual original V4 query preferred its associated value key over its counterpart in **27/56** questions, yet **0/28** reciprocal pairs were correct. Among the full visible KV history, **31/56** requested original value entries ranked within native top-eight, while **4/56** received positive sparsemax weight. None of seven articles passed all four original source-order/assignment conditions under the native reader.

## Mechanism implications

1. **Some actor-distinguishing information survives past the last identical subtoken** at the actor-end normalized recurrent observation. That statement is relative to the corresponding source actor-end state and offline cosine, not a trainable key extractor or a normal serving query.
2. **The exact native value-writing state is a different observation.** It does not provide a robust matching coordinate for the later actor-conditioned query, even when both actor mentions are individually distinguishable at the earlier actor-end stage.
3. **The original final WQ/WK interface has no reciprocal binding across any assignment/order condition.** Scoring at the actor end occasionally yields a correct pair, but continuing the actual question to its mark and assistant boundary removes those observed score successes. This is not information-theoretic evidence that actor identity is erased; other deterministic transformations may retain it in a different coordinate system.
4. **The first key cannot depend on the unseen current value token.** This is expected: the KV memory couples the previous key with the present token's value. Any learned binding mechanism must maintain a stable compatible actor-conditioned key through the pre-value writing boundary and through the later question suffix, rather than relying on answer leakage.
5. The result argues against spending additional cycles merely normalizing original WQ/WK or improving general top-eight rank. The unresolved mathematical question is how actor-conditioned relations are **transported between different recurrent boundaries**, and how to learn compatible write and read transformations without external actor IDs/source addresses at serving.

## Qualification and next falsifier

No learned actor key, generalized language representation, causal state-patching repair, self-fed answer, EOS correctness, source permission, CUDA parity or natural conversational competence was demonstrated. No native inference change was attempted. All names/values came from TRAIN vocabulary and were selected after S24 tokenizer inspection; prospective TEST remains untouched.

The next independent experiment should test **causal transport of actor-conditioned state** from the source actor end to pre-value key-writing and from queried actor end to final answer boundary. Use exact native state clones/interventions with no-op and unrelated same-position controls and crossed assignments. If a deterministic parameter-free, integer-structured transport can bridge those two boundaries on exposed TRAIN examples, test a trainable native mechanism with genuine actor/assignment-disjoint TEST and no analyst-supplied actor ID or source address at inference. Only then contemplate a serving mechanism.

## Registration, raw evidence and reproducibility

- Registered before native execution: S25-ORDER.md at commit 274e0e996.
- Source/roster and full validator assertions committed before native execution: s25/src/main.rs at d11508871.
- Executable code SHA-256: c8379d5356be2fa0d8b938d91a95aad4124125d1f6586396fc9291c8c0d85bf4.
- All 56 original native rows: s25/evidence/native56.jsonl, SHA-256 bab471e1f418bdd527956573b61d6991c08b5c3108482e417634e0d437e27af9.
- Independent offline verification and paired analysis: s25/analyze.py; saved s25/evidence/SUMMARY.jsonl.
- Exact frozen original model SHA-256: 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e.
- Pinned tokenizer SHA-256: a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377.

Native S25 unit test, source-key/causal assertions and independent raw validator passed. No model/parameter/production change or reserved S21 TEST opening.
