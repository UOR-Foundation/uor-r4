# NCQ-001S.31 | Observer-relative quaternion event gates: partial source-cue improvement, failed relation transfer

**Disposition: COMPLETED negative reciprocal binding result, qualified only as a partial source-cue diagnostic.** S31 uses R4's existing integer quaternion multiplication and conjugation on original frozen V4 normalized recurrent states from the published S29 56-prompt trace archive. All actors, values, context orders and source states were already exposed by S25/S29; the transfer portion is actor-disjoint only within this study, NOT a new prospective blind evaluation. Original V4 weights, KV memory, model serving, tokenizer and the original S21/S22 TEST were not changed or opened.

## Registered mathematical hypotheses

S30 had shown that simple n(t)-n(t-1) did not generalize event detection. To investigate a candidate S3 change of observer frame, S31 divides each original 64D n(t) into sixteen consecutive four-coordinate blocks. Each block is normalized to a unit-ish integer Q15 quaternion using original integer isqrt_u64 and symmetric rounding; zero magnitude maps to the identity quaternion. The original R4 native quat_mul_q15 and quat_conj_q15 then form 64D features by concatenating sixteen quaternion products:

- RIGHT, registered primary: q(t) composed on the right with conjugate(q(t-1)).
- LEFT, reversed noncommutative control: conjugate(q(t-1)) composed with q(t).
- WRONG-LAG, temporal offset control: q(t) composed with conjugate(q(t-2)).
- S29 frozen absolute-state centroid and S30 frozen one-step additive-difference centroid are used unchanged as references.
- Symbolic fixed-token causal latch, wrong capture timing, first-source query-blind, disabled auxiliary choice and ordinary frozen V4 WQ/WK score remain controls.

There is NO evidence that arbitrary four-coordinate recurrent-state blocks are already intrinsic learned geometric rotors. The S3 interpretation is a modeling hypothesis; noncommutativity of the native operator does not prove compositional semantics.

Each learned gate uses exactly S29's fixed integer centroid-difference classifier from 4 whole actor-pair TRAIN articles, with per-class integer thresholds selected on one DEV article by the predeclared TP/FP/FN objective. Only native states from current/past positions enter the learned gate, never the current token ID, actor ID, target value, source address or future state. Original per-token native-state streaming registration stores the previous source actor state with the later observed value token, then compares the captured query actor with the two stored source actors using exact original native integer KV score at the assistant boundary. It is an auxiliary two-slot diagnostic, NOT native full-memory sparse selection, generated language or EOS.

Protocol committed before native experiment in S31-ORDER.md at 59d680d52. Rust source and five tests committed before fitting at 2ee114dd4, source SHA256 21d6318809290a15ba783d50aaeb943ea6080f0ce8914e9d965d907e16cb9f63. Historical original S29 native trace SHA256 08d56080fd3827fc2dc10a6a007255f40ad264f79e918e6f12a74eaad39e8c06. Frozen S29 and S30 original lock SHA hashes were verified inside the executable.

## Primary strict reciprocal actor/value matching

Every condition requires BOTH questions to select their corresponding actual stored value for the same source order and actor/value assignment. Complete article means all four assignment/order conditions pass. TRAIN has 16 conditions, DEV has 4, and posthoc transfer has 8.

| Source-event gate | TRAIN /16 | DEV /4 | Posthoc transfer /8 | Transfer correct individual /16 | Exact complete 5-cue transfer sequences /16 |
|---|---:|---:|---:|---:|---:|
| RIGHT quaternion quotient | 4 | 1 | **0** | 4 | 4 |
| LEFT quaternion quotient | 4 | 1 | **0** | 4 | 4 |
| WRONG-LAG quaternion control | 5 | 0 | 0 | 1 | 1 |
| Frozen S29 absolute gate | 5 | 1 | **2** | 4 | 4 |
| Frozen S30 first-difference gate | 0 | 0 | 0 | 0 | 0 |
| Symbolic fixed-template causal latch | 16 | 1 | **6** | 14 | 16 |
| Wrong-timing latch | 0 | 2 | 0 | 8 | 16 |
| First-source question-blind | 0 | 0 | 0 | 8 | 16 |
| Disabled auxiliary choice | 0 | 0 | 0 | 0 | 16 |
| Original V4 final WQ/WK source score | 0 | 0 | 0 | 8 | 16 |

No quaternion variant passed a complete posthoc transfer article. RIGHT and LEFT both classified the complete five-cue sequence on **8/8 DEV prompts**, as did the unchanged S29 absolute baseline. That DEV success did not carry through as reliable reciprocal retrieval.

## Cue-level posthoc transfer confusion

| Gate | Source relation (TP,FP,FN) of 32 positives | Value article (TP,FP,FN) of 32 | Query relation (TP,FP,FN) of 16 |
|---|---|---|---|
| RIGHT | **20,0,12** | 22,0,10 | **12,0,4** |
| LEFT | **20,0,12** | 28,0,4 | **12,0,4** |
| WRONG-LAG | 16,0,16 | 26,0,6 | 8,4,8 |
| Frozen S29 absolute | **16,0,16** | 28,0,4 | **16,0,0** |
| Frozen S30 delta | 4,4,28 | 24,0,8 | 12,0,4 |

The quaternion-relative gates correctly detect four more source-relation cues than S29's frozen absolute gate without introducing source false positives, but they miss four previously recognized query cues. Both RIGHT and LEFT have only 4/16 exact full event sequences and **0/8** reciprocal actor/value contexts, versus 2/8 for the locked S29 baseline. RIGHT had 10 streaming state-conflict counts and LEFT 16 on transfer. The WRONG-LAG control failed even more completely.

On TRAIN, RIGHT had 11/32 full event sequences and 16 source false positives, LEFT had 10/32 and 14, while frozen absolute had 10/32 with zero source false positives. The single DEV actor pair appears insufficient to select thresholds robustly. These are descriptive observations, not evidence of a transferable relational operator.

## Reproducible custody

- Native original feature code, test and registration were committed before fitting. Five S31 Rust tests pass; native integer quaternion group noncommutativity, unit norm bounds, zero-vector fallback, original frozen S29 gate parity and pinned original S30 delta lock were validated.
- Frozen S31 DEV-lock SHA256: **c8d4ef80b1085583c5dabd48a5d904eab9ce1243bda158e44f9a88c23af99b77**.
- Exactly one-opened, previously exposed posthoc transfer SHA256: **df62b168dd467ba3ca3f02c15fe6b33f85dfd81e1dc6bbaada3dc5a8130b7003**.
- Independent second implementation in s31/verify.py reproduces native Q15 normalization, Hamilton product/conjugation, all integer learned centroid vectors, DEV thresholds, streaming source latches and all original integer KV score decisions. It checks all TRAIN/DEV aggregates and **every** posthoc transfer row. Saved receipt: s31/evidence/INDEPENDENT-VERIFIED.json.
- Read-only confusion audit: s31/audit.py, exact s31/evidence/ERROR-AUDIT.json. No retuning on posthoc transfer data.
- Original frozen V4 checkpoint SHA256 unchanged: 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e. Tokenizer SHA256 unchanged: a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original S21 reserved TEST never opened.
- No production model promotion, full visible-memory rank, sparse support, generated answer, EOS, GPU or permissions capability is qualified.

## Next mathematical and architectural target

Do not confuse partial source-event recall gain with successful actor/value binding. The next stage should jointly learn an **actor capture episode** and protection/hold decision across subsequent relation words, rather than another fixed 64D coordinate change on the same exposed 56 traces. Codex's independent full native-model study (codex-4432) found that its learned register can capture the correct actor and then overwrite it one token later. An invariant, state-conditioned *capture-and-protect transition* deserves a registered test with fresh actor/value and wording-disjoint data, including phrase variants, reversed source order, forced wrong capture, protection-disabled, exchanged labels and an explicit oracle ceiling. Verify native full-memory competition, self-fed language generation and EOS separately. A template-specific lexical cue or analyst-timed oracle must never be presented as learned geometric cognition.
