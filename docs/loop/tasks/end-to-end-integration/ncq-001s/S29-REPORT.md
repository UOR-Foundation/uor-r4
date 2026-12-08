# NCQ-001S.29 | Causal actor-state latch succeeds with template cues; learned event gate fails transfer

**Disposition: completed native online causal-register positive control and negative learned-gate result. No learned geometric language-model capability qualified.** Original V4 CPU inference was run on the Mac without altering the model or production serving. This study used the 56 already-exposed S25 TRAIN-vocabulary factorial prompts: seven actor pairs whose names share the last BPE subtoken, both fact orders, crossed actor-to-value assignments, both questions. The original S21/S22 reserved TEST data was not opened. The first four article pairs trained the event gates, fifth selected thresholds on DEV, final two provided a posthoc within-archive transfer check, not prospective generalization.

## Exact causal mechanism

The committed collector replays every ordinary token through original V4 ButterflyV4Prepared native inference and archives the true 64D normalized recurrent state n_t. Each value source remains associated with its real native value token and original KV source-key lag; the collector verified ordinary native score, top-eight and sparsemax parity. The separate research-only auxiliary register then consumes the authentic sequence token-by-token:

1. At a source relation cue, capture n_(t-1), the actor state immediately preceding the cue.
2. At the article cue, arm a one-token-delayed source value write. On observing the actual next value token, append (captured actor state, actual token ID) into a two-entry auxiliary memory.
3. At the question relation cue, capture the previous query-actor state.
4. At the ordinary final assistant boundary, compare the captured query actor with both stored source actor states using original integer kv_score, then select the corresponding actually observed value-token ID.

Neither an actor ID, gold source location nor answer token is supplied to this auxiliary memory at prediction time. Source and query timing are controlled by the observed events. This is not the normal full-KV reader and does not generate natural language or EOS.

### Registered controls

- Symbolic positive control: lexical cue token IDs for carried=2591, the=265, carry=2028. This **hardcoded fixed-template timing** is expressly a diagnostic shortcut and is not a learned language solution.
- Learned cue gate: three independently trained 64D signed integer classifiers using only the current genuine recurrent state n_t at prediction time. Their labels during training are the three cue token occurrences, but IDs are never gate inputs at inference. Deterministic centroid weights from TRAIN only; integer thresholds selected on DEV only and sealed before transfer.
- Wrong-timing negative control: latch n_t at the cue rather than the preceding actor n_(t-1).
- Query-blind control: always select the first stored source.
- Disabled auxiliary read: retain diagnostic source registration but return no value (not a physically absent register).
- Unmodified original V4 WQ/WK source-pair score.

All source assignment/order permutations and source values are from historically exposed fixtures. Every prompt was processed without substituting analyst source-address or actor-ID lookup at prediction.

## Primary results: two-question strict reciprocal choices

Each of 7 actor-pair articles has four assignment/source-order conditions. Every condition requires BOTH questions to select their own corresponding observed value token; complete article requires all four conditions.

| Method | TRAIN /16 | DEV /4 | Posthoc transfer /8 | Complete transfer articles /2 |
|---|---:|---:|---:|---:|
| Symbolic template timing with online actor-state latch | **16** | 1 | **6** | **1** |
| Learned recurrent-state 3-event gate, same latch | 5 | 1 | **2** | **0** |
| Wrong timing | 0 | 2 | **0** | 0 |
| Question-blind first source | 0 | 0 | **0** | 0 |
| Disabled auxiliary read | 0 | 0 | **0** | 0 |
| Original V4 WQ/WK source comparison | 0 | 0 | **0** | 0 |

On transfer individual token choices: symbolic 14/16, learned 4/16, wrong-timing 8/16, query-blind 8/16, disabled 0/16, ordinary original V4 pairwise 8/16. The symbolic 6/8 reciprocal success **reconstructs the previous S28 frozen double actor-end latch upper bound** using an actual online causal register that encounters value tokens before recording them. The result supports the plumbing's causal timing, not learning a generalizable gate or original native full-memory language retrieval.

### Why the learned gate failed

The DEV-selected learned cue gate perfectly identified all events on the eight DEV prompts:
- carried: 16 true positives, zero false positives and zero false negatives.
- the: 16 TP, zero FP, zero FN.
- carry: 8 TP, zero FP, zero FN.

But its complete cue sequence was correct on only **10/32 TRAIN** prompts and **4/16 posthoc transfer** prompts. During posthoc transfer, it accumulated 24 invalid-state/conflict counts; two source value registrations and a usable query existed on only 4/16 prompts. Thus its 2/8 reciprocal result is largely a gate-detection failure. Threshold selection on a single DEV actor pair overfits this fixed-template recurrent geometry. Wrong-timing's 2/4 DEV and 0/8 posthoc performance is recorded rather than promoted as an improvement.

The positive control requires literal cue identities, and learned cue classification is trained on the same fixed wording. Neither establishes compositional semantic role recognition under paraphrases or natural chat.

## Custody and independent verification

- Registered protocol before implementation: S29-ORDER.md, commit 03da5d652.
- Fixed event-centroid method and DEV selection registered before implementation: S29-METHOD-LOCK.md, commit aa439390c.
- Collector/tokenizer roster committed before any native model replay: commit 4942fc5b2.
- Original 56 native rows: s29/evidence/native56.jsonl, SHA-256 **08d56080fd3827fc2dc10a6a007255f40ad264f79e918e6f12a74eaad39e8c06**.
- Complete learned event gate, integer online latch and locked test code committed before fitting: 5dc6c6c08.
- Create-new sealed DEV thresholds and weights: s29/evidence/DEV-LOCK.json, SHA-256 **020519769e9a8e24220e54917d45aa3c0995586affd12ea7c6198d60ada4e1ed**.
- One-open posthoc actor-disjoint-within-study transfer: s29/evidence/TRANSFER-ONCE.jsonl, SHA-256 **23a135e7a4306c6ae3d017b65601c69dc9eda29fd269237a3f1c1b983084401d**.
- Independent Python implementation s29/verify.py reproduces all three integer event centroid vectors, DEV thresholds, all six modes of streaming state-machine controls, native integer score and every saved TRAIN/DEV and per-prompt transfer result. Archived receipt s29/evidence/INDEPENDENT-VERIFIED.json, SHA-256 **e6201ce16a3797837ab94913736ac389220a64b8c95a774c936f2d90a57764b6**.
- Native Rust collector and gate unit tests passed.

Original V4 model SHA-256 remains 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e. Original pinned tokenizer SHA-256 remains a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. No production code, trained V4 model, checkpoint or original S21 TEST was modified or opened.

## Scientific next step

Separate learnable role/event detection from learnable actor/value binding and use **multiple diverse relation templates** and genuinely actor/value/wording-disjoint prospective data. A new shared native integer event representation must recognize the capture transition under changed actor identity and paraphrase, maintain actor state from source mention to value-token registration, and recover it at the query without a manually supplied source locator or a hardcoded grammar cue. Only then evaluate the auxiliary association integrated with full original native KV memory and self-fed language generation/EOS. A 6/8 template-specific positive control is a useful engineering milestone, not a solved geometric language model.

## Posthoc source-event error localization (no retuning)

After S29's DEV lock and one-open posthoc transfer were sealed, a separate **read-only** integer confusion audit inspected the exact event predictions and source order. All counts are reconstructed by s29/audit_failures.py and preserved in s29/evidence/GATE-FAILURE-AUDIT.json. Neither the event weights nor the DEV-selected thresholds were changed.

| Event gate | TRAIN TP / positives | DEV TP / positives | Posthoc TP / positives | Posthoc FP |
|---|---:|---:|---:|---:|
| source relation cue | **36/64** | 16/16 | **16/32** | 0 |
| definite article cue | 58/64 | 16/16 | **28/32** | 0 |
| query relation cue | **32/32** | 8/8 | **16/16** | 0 |

Thus **the query-actor capture gate already transfers correctly on all recorded prompts under this single wording**, while the source actor cue is the main failure. In posthoc transfer, the source relation cue succeeds only **4/16 times in forward source order** but **12/16 in reversed source order**. The missing four definite-article detections also occur in reversed order. This is evidence for context-dependent source-transition geometry or classifier threshold instability, not proof of a specific root-cause representation or a transferable semantic gate. A future experiment should explicitly balance source order and decouple recognition of the source-role boundary from the actor's particular recurrent coordinates. Avoid retraining on this already-exposed transfer set.
