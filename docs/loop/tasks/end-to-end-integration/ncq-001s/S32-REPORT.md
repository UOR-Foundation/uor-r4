# NCQ-001S.32 | Causal episode protection substantially improves actor retention, but fails reciprocal full-memory qualification

**Disposition: completed native experimental result on the authorized Mac. Partial mechanism success, primary architecture gate FAILED.** This study uses the previously published, **historically exposed** Codex-4432 24-pair/four-wording dataset. Frozen original V4 model and tokenizer, original integer learned capture/protect/emit gates, 64-bit binding codebook and native score hook remain unchanged. Only a research-only episode-state controller was added. Its holdout population had already been opened in the predecessor study: **this is a retrospective controlled comparison, not new prospective generalization.**

## Exact registered intervention

Protocol was committed **before any S32 grading** in `S32-ORDER.md`, commit `3e0ada657`. Native implementation and independent verifier were committed before grading at `e06197f5b`. The added `episode_protect` arm accepts the **first original learned capture** when no episode is active, stores the previous native recurrent observation, then vetoes any further attempted learned capture until the original learned **emission** gate commits the pending actor's binding code to the following actual token entry. The episode is released immediately upon that emission and can capture the next actor. There is no actor ID, gold address, known mention time, answer token, future observation or oracle in the new arm's inference path.

This controller is deterministic architectural scaffolding around **already learned** original gates. It is **not itself a newly trained protection gate**. The original eight Codex arms remain unchanged: stock, learned, wrong timing, exchanged labels, oracle capture timing, oracle capture+writer timing, instant current observation, and protection disabled. The full original native memory is scored before top-eight sparsemax, copy/readout, hierarchical token heads and actual self-fed EOS. No transformer, softmax or dense runtime matrix multiplication added.

All four source/question wording cells cross both statement orders, both actor/value assignments and both questions. Native training-origin actor vocabulary remains actor-disjoint across original published splits (TRAIN 12 pairs, DEV 4 pairs, originally held-out 8 pairs), but **the entire holdout was previously exposed**. There was no S32 retraining, threshold selection or tuning. The originally reserved S21 TEST remains unopened.

## Critical baseline parity

Before interpreting the new arm, we compared every field of **all 1,024 DEV and all 2,048 retrospective holdout original-eight-arm receipts** with their exact published Codex-4432 original JSONL rows. Each old arm matched exactly after stripping the two newly added episode diagnostic fields (both zero for the original arms). The published prior original files were independently verified by their SHA-256:

- Codex DEV: `5836f23fad6941df8e6c10c964566bb336aeab6e4fcfa399f0c8510282a39bc6`.
- Codex holdout: `edf8bf2da04fdb0d57643219aec86d0aa483b54a74d12b602a3e6eb83d35b37b`.

The frozen learned model JSON SHA-256 remains `96c3892cbf03097c2d2b47736247d3f843c75f1b968074dbfca5501f6fcb6b7c`, with published gain 65,536; original model and tokenizer have their prior pinned exact hashes. This is a genuine controlled A/B on the same native execution harness, not a comparison of differently implemented scoring systems.

## Main results: full native memory, original self-fed generation

Strict reciprocal rank-1 is counted only when both corresponding value-token source entries are strictly first among **every visible native memory entry** for the two actor questions in a fixed wording/order/assignment context. There are 64 DEV contexts (128 questions) and 128 previously exposed holdout contexts (256 questions). The complete per-pair/wording gate requires all 16 contexts of one actor pair to pass.

| Holdout execution | Strict reciprocal full-memory rank1 /128 | Target sparse positive /256 | First answer-token correct /256 | Correct punctuated answer with natural EOS /256 | Correct source actor origin /256 | Exactly value+EOS /256 |
|---|---:|---:|---:|---:|---:|---:|
| Stock original V4 | 0 | 8 | 0 | 0 | 0 | 0 |
| Original learned latch | **9** | 101 | 82 | 79 | **58** | 0 |
| Protection disabled | 18 | 114 | 98 | 94 | 90 | 0 |
| **S32 episode_protect** | **22** | **118** | **110** | **107** | **176** | 0 |
| Oracle actor mention timing | 108 | 237 | 226 | 219 | 252 | 0 |
| Oracle mention+writer timing | 112 | 241 | 230 | 222 | 256 | 0 |

On DEV, the new arm achieved **16/64** strict full-memory reciprocal contexts and 58/128 correctly formatted answers, compared with **12/64** and 53/128 under the original learned latch. The original eight DEV/holdout result streams were byte-content equivalent to prior published evidence as described above.

The primary qualification **FAILED**: none of eight retrospectively exposed holdout actor pairs passed all four wordings, both orders and all assignments, and exact value+EOS remained 0/256 across all arms. Correct formatted answer is a separate, weaker criterion allowing punctuation before EOS. The improvement is real for this fixed published cohort but not robust language-level binding.

### Where the improvement occurs

Read-only causal origin audit on the 256 retrospectively exposed holdout questions:

| Exact actor observation at the required boundary | Original learned | Protection disabled | S32 episode | Oracle mention |
|---|---:|---:|---:|---:|
| First AND second value writes both retain their actors | **32/256** | 80/256 | **136/256** | 248/256 |
| Final query register retains queried actor | **71/256** | 71/256 | **72/256** | 256/256 |
| Both writers AND final query all correct | 5/256 | 25/256 | **42/256** | 248/256 |
| Target source writer has correct actor origin | 58/256 | 90/256 | **176/256** | 252/256 |

The episode controller vetoed **341** attempted recaptures over 256 holdout questions, accepted **615** captures, and recorded **436** emission releases. It protected source-side stamps substantially more often, **but it did not solve query-side actor capture**. The release rule remains dependent on the frozen learned emission gate, so late, early or spurious releases can still corrupt the stored state or block the next actor.

For strict reciprocal full-memory rank1, episode protection **improved 17 contexts and regressed 4**, leaving 5 correct in both arms (net +13 over the old learned latch). For formatted answers, 47 previously wrong prompts became correct and 19 previously correct prompts regressed (net +28). That explicitly records regressions rather than hiding them in totals.

Four wording-cell breakdowns for the episode arm on holdout: strict reciprocal full rank1 **4,4,5,9 out of 32**, and formatted correct answers **22,23,29,33 out of 64**. Wording-order sensitivity has not been eliminated.

## Evidence and independent verification

- Original frozen Codex research source prepared from the pinned native tree `0a5f10fda40e84163b06dcb188bd6db7fc9afb3d` with the original read-only score overlay in `s32/overlay.patch` and `s32/prepare-native.sh`. No changes to production native source.
- Full-native S32 executable and two episode logic unit tests in `s32/src`, committed before S32 DEV/holdout grading. Original `learn.rs`, `main.rs`, `panel.rs` and `readout.rs` remain identical to the published Codex source; only `run.rs` adds the episode arm and receipt counters.
- New original native DEV evidence: `s32/evidence/raw/dev.jsonl`, 1,152 rows, SHA-256 **5769c00496bd449a3b38dd58b470c5e95fc800ae2c1f406d60e38759c8c81ee9**.
- New original native retrospective holdout evidence: `s32/evidence/raw/holdout.jsonl`, 2,304 rows, SHA-256 **9467c3b3d6a4d8e96301dcffdc6416a0e68722f03c357f232eafa18cc0b667e4**.
- Independent receipt evaluator `s32/verify.py` checks all 3,072 original eight-arm receipts **exactly**, recomputes original full native-memory strict ranks, pairwise source choices, sparse weight, correct first token, formatted answer, natural EOS, exact value+EOS and episode capture/veto/release invariants for the new arm. Exact saved `s32/evidence/VERIFIED.json`, SHA-256 **8926ff7ac058336e6bb33ebf465b35cc2c7cb60891cbc6d0ad3f6b49ae324eb4**.
- Separate posthoc read-only `s32/diagnose.py` reconstructs both source-writer origins, queried actor origin, paired improvements/regressions and wording breakdown. Exact saved `s32/evidence/RETENTION-DIAGNOSIS.json`; this was performed only after the registered evaluation, with no model fit or code edits to the native execution.
- Original V4 input checkpoint SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, frozen learned latch model SHA above; all unchanged.

Reproduction: run `sh docs/loop/tasks/end-to-end-integration/ncq-001s/s32/prepare-native.sh`, `cargo test --offline --locked --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s32/Cargo.toml`, then use its binary `ncq001s32-protected-episode grade TOKENIZER MODEL LEARNED_MODEL_SHA_PATH LEARNED_MODEL_SHA dev|holdout NEW_JSONL` with a fresh destination. Verify both new raw files with `python3 s32/verify.py DEV_JSONL HOLDOUT_JSONL`, optionally set `S32_PUBLISHED_EVIDENCE_ROOT` to the original Codex raw evidence directory.

## Next falsifiable stage

The next architectural obstruction is **query actor capture and episode boundary stability**, not simply increased writer memory capacity. The new retention controller shows a causal *write-side* improvement but has no general actor/wording robust *read-side* policy; query origin remained 72/256 vs 71/256. A truly learnable episode policy must distinguish an actor capture from intervening adjectives/relation tokens, hold across source-value and question-answer boundaries, detect episode release independently of the same current token feature, and generalize to genuinely **fresh** actor/value/wording-disjoint prospective populations.

Keep timing oracles and fixed lexical templates as diagnostics only. A valid next model promotion must pass full original native memory rank, source sparse mass, self-fed actual answer and EOS, and adversarial assignment/source-order controls with a prospective sealed test. **S32 did not qualify those.**
