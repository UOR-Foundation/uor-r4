# NCQ-001S.33 | Learned role-conditioned episode formation: working native learner, failed generalization

**Disposition: full-native experiment COMPLETED; learned episode-state mechanism failed the preregistered native relational transfer gate.** All new S33 code ran natively on the authorized Mac in isolated research worktree `ncq/001s33-episode-conditioned-learner-20261202`. Native original V4 checkpoint, tokenizer, existing Codex-4432 binding model/basis and score hook were held fixed. No gold actor identity, original source memory index, future token or lexical event ID was supplied to S33 inference. Original S21 reserved TEST was unopened.

## The hypothesis and executable

Pre-registered S33-ORDER.md before fitting at commit **f63e9c9d6**. Native role-conditioned integer transition learner and complete full-memory research scoring source were committed before fit at **af74e5430**. Train 384 existing original Codex-4432 TRAIN question prompts, with 128-dimension sparse native `observe(kv_last.n)` and its 128D difference from the previous native state, plus two Q15 controller-self-role bits, yielding a 258-coordinate causal feature. The three trained 15-rule sparse integer axis-difference classifiers are `capture_source`, `capture_query` and `commit_source`. Rule and threshold selection uses training-only rank-by-edge/F-score voting from the existing native gate algorithm, with a new role-conditioned 258D feature and a **single shared episode state** `None, Source, Query`. Once a source actor is accepted, later attempted captures are vetoed until the learned commit condition fires and its 64-bit native geometric binding code is written to the **next actually observed value-token entry**. Once a query actor is accepted, its actor code is held through the answer read and additional captures are vetoed. Controller role depends only on its previous decisions, not true actor ID/source address.

The original trained 64-bit Basis and original gain 65,536 remain frozen. S33 directly uses the same native full-memory KV score hook before top-eight/sparsemax, copy and hierarchical token head, and self-feeds answers to natural EOS, unexpected BOS, or 8-token cap. This is an actual native model-read intervention and generation experiment, not an offline 2-source reranker. The existing nine arms stock, learned, wrong timing, exchanged, oracle capture, oracle capture+writer, instant, no-protection and S32 episode_protect remain unchanged.

**Model frozen before any DEV grading:** `s33/evidence/JOINT-TRAINED.json`, SHA-256 **0ae8f4c7dd2215729755fbb9c68b831510bdfa4636f5def6da280317757eac83**, committed at **6a7cba405**; original existing Codex learned model SHA-256 **96c3892cbf03097c2d2b47736247d3f843c75f1b968074dbfca5501f6fcb6b7c**. No DEV parameter selection, after-the-fact feature retuning or TEST tuning. DEV results were saved and committed before opening the already-published S32B fresh-wording corpus.

## Exact native results

Original Codex DEV uses four actor pairs (128 native questions for each arm; 64 reciprocal source/wording/order/assignment conditions). S32B `fresh` is an **already published 256-question panel with eight new actor names per pair and four novel relation wordings** (128 reciprocal conditions), presealed before S32B first ran but **exposed to the researcher before S33 was designed**. Therefore it is a **posthoc stress test for S33**, not an independent newly blinded test. The original S21 reserved TEST was still unopened.

Strict reciprocal rank1 requires both requested value source entries strictly first among ALL native visible memory entries under both actor questions. Complete article requires all 16 wording/order/assignment conditions.

| Full-native experimental arm | DEV reciprocal /64 | DEV formatted natural EOS /128 | S32B previously exposed reciprocal /128 | S32B formatted natural EOS /256 | S32B complete actor pairs /8 |
|---|---:|---:|---:|---:|---:|
| Original learned | 12 | 53 | 1 | 29 | 0 |
| S32 protection-disabled | 4 | 49 | 1 | 46 | 0 |
| S32 episode_protect | **16** | **58** | **3** | **52** | **0** |
| **S33 joint_episode** | **10** | **48** | **0** | **2** | **0** |
| Oracle actor mention timing | 52 | 110 | 54 | 143 | 0 |
| Oracle actor mention + source writer timing | 56 | 114 | 75 | 176 | 1 |

**Primary result: FAILED.** The learned role-conditioned episode controller does NOT transfer. It performed worse on DEV than the original fixed S32 episode protection, then collapsed on the new relation wordings already exposed in S32B. Every arm, including S33, fails exact value token immediately followed by EOS (0/256 in S32B), although correctly punctuated value followed by natural EOS is a distinct weaker criterion. No new model can be promoted.

### Causal state/origin audit

| True native source/query origin count | DEV original learned /128 | DEV S33 joint /128 | S32B original learned /256 | S32B S33 joint /256 |
|---|---:|---:|---:|---:|
| First value writer correct | 24 | **56** | 0 | **0** |
| Second value writer correct | 56 | **52** | 8 | **0** |
| Both value writers correct | 24 | **40** | 0 | **0** |
| Final query actor origin correct | 70 | **69** | 20 | **0** |
| Both writers AND query correct | 12 | **22** | 0 | **0** |

S33 native DEV had **201 learned source captures, 69 learned query captures, 160 learned source commits and 92 rejected repeated capture attempts** across its 128 questions. On S32B transfer it produced **only 8 source captures, 52 query captures and 4 source commits**, with **zero** correct source-writer actor origins or final query actor origins. Its two correctly formatted answers are accidental native generation successes rather than evidence of correct relation binding.

Posthoc per-wording failure analysis: of the 256 S32B question runs, the joint controller produced (source captures, query captures, commits, formatted answers) by wording:
- Cell 0 (held/hold): **0, 4, 0, 0**.
- Cell 1 (picked up/pick up): **8, 40, 4, 2**.
- Cell 2 (kept/keep): **0, 0, 0, 0**.
- Cell 3 (took/take): **0, 8, 0, 0**.

The role-conditioned classifier overwhelmingly learned the original relation/wording boundary patterns and failed to fire on other verbs. The original native state retains useful information under timing oracles; no S33 theorem establishes whether that information has been erased.

## Independent verification and preservation

- Exactly **1,280** native DEV rows, SHA256 **cec1d8dd9f57e8f9ed13232be3904f76001f63ed4cfd718eb52a2874d3c39627**, committed before transfer at **264150fa1**.
- Exactly **2,560** native S32B previously exposed transfer rows, SHA256 **16822377fa68341efe1a7fda2adfdabe53007329c1ea2cdc69b6697ca8422770**.
- Independent Python verifier `s33/verify.py` validates every original S32 and S32B arm **field-for-field** (all nine prior arms unchanged), recomputes strict full-memory score rank, target positive sparse mass, actual generated first token, punctuated value with natural EOS, exactly value+EOS, original source actor stamps, final query actor stamp, the S33 three-action learned model's fixed shape, and all ten native arm totals. Exact saved receipt `s33/evidence/VERIFIED.json`, SHA256 **1b81b4903dbfc7f468f037c3c6509459913f5d48aac5aba4c905a43f320c9949**. The verifier does **not** independently rerun the full gate-fitting optimizer; it checks model shape/hash and native output receipts. The verifier's fixed model hash used for the prior basis is the original published **96c3892cbf03097c2d2b47736247d3f843c75f1b968074dbfca5501f6fcb6b7c**.
- Posthoc read-only audit `s33/audit.py` independently enumerates role capture, commit and native actor-origin failures; saved `s33/evidence/AUDIT.json`, SHA256 **9c07dba441dadf52e18da28ce4b07782c8204496c4f98e7bde9fa89737d7cc12**. No thresholds changed after results.
- Native Rust tests passed and original nine control arms match exactly all **1,152 S32 DEV receipts and 2,304 S32B receipts** after ignoring the four new S33-only counters, which are zero in the older arms.
- Frozen original V4 model SHA256 unchanged: **672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e**. Original tokenizer SHA256 unchanged: **a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377**. No production model or Codex worktree changed; original S21 prospective TEST unopened.

## Scientific interpretation and next discriminating mechanism

A jointly learned role-conditioned episode policy improves some familiar training-era origin retention relative to the original learned latch, but **it did not learn a transferable relational event mechanism**. Source capture all but disappeared on the new relation verbs; query capture sometimes fired, but at the wrong causal step. A 258-dimensional current-and-difference feature with self-role indicators and 15 thresholded sparse axis rules is still largely a fixed-template detector.

A next experiment must stop fitting individual cue positions on one narrow lexical grammar. Evaluate structured entity-role state transitions with explicit **relation episode boundaries and compositional role identity** trained across multiple distinct relation verbs and question forms. It should include independent source and query hold/release, contrastive label-swapped actor/value controls, word-order inversions and genuinely prospective BPE-stem-diverse unseen actors/values. This could be an equivariant geometric latent role register, a discrete reversible binding operator, or a learned context-conditioned permutation/rotation. The native serving read, full memory, self-fed answer and EOS remain the qualifying gates. S33 has not solved those.
