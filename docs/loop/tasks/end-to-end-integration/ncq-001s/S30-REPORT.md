# NCQ-001S.30 | Relative native recurrent-state differences fail event-transfer qualification

**Disposition: COMPLETED NEGATIVE RESULT.** S30 is a registered integer research experiment run on the authorized Mac, replaying previously exposed original frozen V4 native 64D normalized recurrent observations captured in S29. No original V4 model, checkpoint, tokenizer, serving, original KV memory, native optimizer or held-out original S21/S22 TEST data changed. All actor pairs/values and per-token states had already been exposed in previous stages; S30 transfer is actor-disjoint within study, NOT prospectively blinded generalization.

## Hypothesis

S29's absolute-state centroid classifier recognized source-relation events on only 16/32 transfer occurrences despite learning query events on 16/16. Does the observation-frame difference delta_t = n_t - n_(t-1) remove actor/context offsets and improve transferable event recognition?

Two predeclared new hypotheses were tested with identical supervised integer centroid training:
- delta: current 64D native recurrent state minus immediately preceding state.
- lag2: deliberately misaligned negative control current state minus state two positions earlier.

Additional unchanged comparisons: S29 absolute-state classifier (exact previously locked 64D centroid weights/thresholds, NO retraining), lexical fixed-template online actor-latch positive control, wrong-timing, first-source blind, disabled auxiliary read, and original V4 WQ/WK score baseline. At inference, learned gates get ONLY these causally available 64D observations, never actor ID, actual cue token ID, original source address or gold answer. Offline labels are used solely for training and grading.

Training is signed integer positive minus negative per-coordinate centroids on 32 original TRAIN prompts (four whole actor pairs). Thresholds are chosen independently for the three event classes on eight DEV prompts (one actor pair), using the exact frozen S29 ranking of TP, FP, FN and deterministic ties. The final 16 prompts (two actor pairs, eight strict reciprocal source/assignment conditions) are opened **once**, after a create-new DEV lock, with no refit or retuning. A source condition requires both questions to select their matching observed source value; a complete article needs all four source-order/value-swap conditions.

## Final strict reciprocal source association outcomes

| Causal auxiliary event detector | TRAIN /16 | DEV /4 | Previously exposed transfer /8 | Transfer individual answers /16 | Exact 5-cue transfer prompts |
|---|---:|---:|---:|---:|---:|
| One-step delta | **0** | **0** | **0** | **0** | **0/16** |
| Two-step lag2 negative control | 0 | 1 | **0** | 0 | 0/16 |
| Frozen previous S29 absolute-state learned gate | 5 | 1 | 2 | 4 | 4/16 |
| Symbolic fixed-template timing, online causal actor latch | 16 | 1 | **6** | **14** | **16/16** |
| Wrong cue timing | 0 | 2 | 0 | 8 | 16/16 |
| First-source question-blind | 0 | 0 | 0 | 8 | 16/16 |
| Disabled auxiliary choice | 0 | 0 | 0 | 0 | 16/16 |
| Original V4 native WQ/WK pair score | 0 | 0 | 0 | 8 | 16/16 |

No family passed a complete transfer article except the already known fixed lexical-template positive control (1/2). Neither relative-state family produced a valid full cue sequence on transfer, so their 0/8 reciprocal outcomes primarily indicate **event failure before retrieval**, not a changed ability of the original 64D actor-state comparison.

## Cue-level controls and errors

DEV true positives / total positives (FP=0 for all classes on DEV):
- Delta: source relation 12/16, definite article 16/16, question relation **4/8**.
- Lag2: source relation 12/16, definite article 16/16, question relation 8/8.
- Frozen absolute: source relation **16/16**, definite article 16/16, question relation **8/8**.

Posthoc transfer confusion (TP, FP, FN):
- Delta source relation **(4,4,28)**; article **(24,0,8)**; query **(12,0,4)**.
- Lag2 source relation **(10,10,22)**; article **(16,0,16)**; query **(16,22,0)**.
- Frozen absolute source relation **(16,0,16)**; article **(28,0,4)**; query **(16,0,0)**.

Even TRAIN shows strong invalid cues under the relative-state hypothesis: delta accumulated 16 source false positives and 14 query false positives, while lag2 accumulated 21 source and 42 query false positives. They happened to be rejected by thresholds selected from one DEV actor pair, but reappeared on transfer. On transfer the delta gate accumulated 30 invalid state/cue conflicts and had no complete two-source/query memory; lag2 accumulated 57 and had a complete two-source/query memory for only 2/16 prompts. The previously locked absolute gate produced 24 conflicts and completed 4/16 prompts. The symbolic template cue control has zero conflicts but is NOT learned grammar.

## Scientific interpretation

**Falsified:** simple unnormalized first- and second-order native recurrent-state differences, used with this fixed integer centroid learner, are not sufficient for source-role event detection or portable actor/value association on this historically exposed cohort. First-differencing destroys the already functioning query event detection and amplifies false positives in source/query decisions. This says nothing conclusive about information-theoretic absence of relational information or the impossibility of a learned equivariant local transport operator.

The next stage should test a learned state-conditioned relation-frame operator on genuinely fresh, multi-template actor/value observations, using exact chronological native states and a prospectively frozen actor/wording-disjoint set. The current trace corpus remains a mechanistic negative-control fixture only. Preserve S29 symbolic timing as a ceiling, never as a serving-time shortcut. Qualify original full-memory competition, sparse support, token generation, EOS and permission behavior separately.

## Registration and exact evidence

- Registered before code/training: S30-ORDER.md at commit 5bc9c4ce2.
- Rust training/test program and four native tests pinned before fit at d205cda3e; verified S29 original absolute gate TRAIN and DEV parity and exact causal past-only delta/lag2 construction.
- S29 original trace SHA256 **08d56080fd3827fc2dc10a6a007255f40ad264f79e918e6f12a74eaad39e8c06**, pinned and reused without new model forward.
- Original S29 absolute gate lock SHA256 **020519769e9a8e24220e54917d45aa3c0995586affd12ea7c6198d60ada4e1ed**.
- S30 DEV lock SHA256 **803baf43e4bec1eb86d6f40da61320005d99d0f7b2464d242471fa18bbe1206a**.
- S30 one-open posthoc transfer SHA256 **20a633fbddccc7f018fd72fe8c2623fcb8402a54e0f052066bd7df5c800f74d2**.
- Independent Python reproduction s30/verify.py retrains both sets of integer centroids and DEV threshold choices, evaluates every streaming cue, native KV score, all transfer decisions and exact saved grades; output s30/evidence/INDEPENDENT-VERIFIED.json.
- Posthoc read-only error audit s30/audit.py and s30/evidence/ERROR-AUDIT.json, no threshold/weight changes.
- Original V4 checkpoint unchanged SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, tokenizer unchanged SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original S21 TEST never opened.

The causal auxiliary register uses two original known-source candidates and outputs only a token ID, not a native generated answer. No production model promotion, CUDA parity or source-permission gate was established.
