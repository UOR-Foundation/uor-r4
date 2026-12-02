# NCQ-001S.32B | Frozen episode protection on new actor names, values and relation wordings

**Disposition: NEW presealed input test executed natively on Mac, learned-language qualification FAILED.** This is a separate follow-up from retrospective S32. It evaluates exactly the same original V4 checkpoint, tokenizer, selected Codex-4432 learned capture/protect/emission/binding model, score overlay, nine native evaluation arms and S32 episode policy, **without additional fitting, threshold selection, gain adjustment or performance-based fixture selection**. No original reserved S21 TEST was opened, and no production native inference changed.

## Strict pre-registration and prospective input custody

- Full BPE-only fixture selection algorithm, all candidate strings and four source/question wordings were committed *before any fresh data generation or native inference* in S32B-ORDER.md, commit **9bee8f067**.
- The first eight admissible actor pairs and first sixteen admissible unique atomic value tokens were selected only by the pinned BPE tokenizer, no model forward or scorer. Frozen exact candidate evidence s32b/evidence/PROSPECTIVE-ROSTER.json, committed **083ff1c4b**, SHA-256 **beca8dd12685b1f45f23e67aea6071aaa640e6ee2897e3d757093593b548903b**.
- Extended source and question renderer and exact per-token span/BPE checks were committed **before native inference** in **9dcca42d6**, together with all 256 original tokenized prompts, s32b/evidence/PROSPECTIVE-INPUTS.jsonl, SHA-256 **538cf138e717fac76cdcae87749cad4b444279d7e76547b3a62cd6b3e11ed416**. A BPE-only rerun regenerates the roster and all fresh tokenized inputs exactly.
- Eight full-name-disjoint actor pairs are Zivavelle/Nolavelle, Zivothan/Nolothan, Zivilis/Nolilis, Zivolan/Nololan, Zivamir/Nolamir, Zivodis/Nolodis, Zivamer/Nolamer, Zivorit/Nolorit. All two names per pair have equal BPE lengths, distinct full BPE sequences and identical final BPE token, adversarial to last-token matching.
- Sixteen fresh values, all single BPE tokens, are pencil, marble, blanket, ladder, helmet, candle, mirror, guitar, pillow, wallet, ticket, bicycle, jacket, clock, puzzle and whistle. No complete actor or value string overlaps the original 24-pair Codex training/DEV/old-holdout roster.
- Four completely new matched source/question wording cells: (0) Earlier, ACTOR held the VALUE / Which object did ACTOR hold?; (1) At noon, ACTOR picked up the VALUE / What did ACTOR pick up?; (2) In the courtyard, ACTOR kept the VALUE / What item did ACTOR keep?; (3) Before sunset, ACTOR took the VALUE / Which thing did ACTOR take?
- Cross 8 pairs × 4 wordings × 2 source orders × 2 value assignments × 2 actor questions = **256 prompts**. Original nine arms each replay all 256 through real native full-memory scoring, sparse selection, copy and token head, then self-feed generated answers to EOS, unexpected BOS or the eight-token cap. Exactly **2,304 full-native executions**. Raw native run was performed **once**.

**Explicit limitation:** all eight synthetic actor pairs reuse the prefixes Ziv and Nol and vary their final suffixes, because the preregistered deterministic tokenizer-only selector chose the first eligible prefixes. The actors are disjoint as complete names, but **not subtoken-stem-disjoint**. The author inspected tokenizer eligibility before running the model; this is a prospectively frozen new test relative to the existing trained policy, not a blinded external challenge corpus.

## Exact native full-memory and natural generation results

Strict reciprocal full-memory rank1 requires BOTH corresponding native value-token source keys to be strictly highest among all visible original KV memory entries for both questions within each matched source wording/order/assignment condition. Eight actor pairs contribute 128 independent source-pair conditions. Complete actor-pair qualification requires all sixteen conditions for that pair.

| Frozen native execution arm | Strict reciprocal all-memory rank1 /128 | Target sparse positive /256 | Correct first token /256 | Correct punctuated answer and natural EOS /256 | Target source actor origin correct /256 | Exactly value+EOS /256 |
|---|---:|---:|---:|---:|---:|---:|
| Original V4 stock | 0 | 0 | 0 | 0 | 0 | 0 |
| Original frozen learned latch | **1** | 43 | 32 | 29 | **4** | 0 |
| Original protection disabled | 1 | 65 | 54 | 46 | 49 | 0 |
| **S32 episode protected** | **3** | **69** | **60** | **52** | **53** | **0** |
| Original timing oracle for actor mentions | 54 | 182 | 162 | 143 | 223 | 0 |
| Oracle actor mention + source writer timing | 75 | 209 | 198 | 176 | 256 | 0 |

**Primary result: FAILED.** No learned or deterministic-protected arm qualified any of the eight actor pairs across all wordings/order/assignment conditions. The episode controller gained **two net reciprocal contexts (3 vs 1)** and **23 net formatted answers (52 vs 29)** over the fixed learned baseline, but its absolute performance remained extremely weak. Across the same 256 question pairs, formatted answers improved on 24 prompts and regressed on 1; strict reciprocal contexts improved on two and regressed on none. This evidence does not establish robust geometric language understanding.

The episode's new-wording full-memory success by wording cell was **0,2,0,1 out of 32**; correctly formatted answers were **6,24,17,5 out of 64**. Thus the intervention is especially sensitive to new relation verbs and question phrasings. Even with all oracle capture+writer timing, only 75/128 reciprocal contexts passed: actor/event timing is important, but downstream geometry, sparse selection and generation remain separate unsolved problems.

### Causal writer/query state audit

| Correct observed actor origin at native boundary | Frozen learned latch | S32 protected latch | Oracle mention timing |
|---|---:|---:|---:|
| First value writer retained correct actor | **0/256** | **60/256** | 220/256 |
| Second value writer retained correct actor | 8/256 | 46/256 | 226/256 |
| BOTH value writers correct | **0/256** | **28/256** | 200/256 |
| Final query register captured correct actor | **20/256** | **13/256** | **256/256** |
| All three actor origins correct | **0/256** | **2/256** | 200/256 |

Episode vetoes: **101** attempted recaptures; actual accepted captures **272**; learned emission releases **198** across the 256 new prompts. The new wordings very rarely activate the correct learned source-capture/emission policy. The nonlearned veto cannot retain an actor the frozen learned capture gate never recognized, and the same episode logic did not correct final query origin.

## Independent verification, preserved evidence and reproducibility

- Original pinned native model SHA-256: **672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e**; tokenizer SHA-256 **a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377**; published frozen trained latch artifact SHA-256 **96c3892cbf03097c2d2b47736247d3f843c75f1b968074dbfca5501f6fcb6b7c**. None was updated.
- The entire original S32 native readout and learned model remain untouched. Only the prospective renderer, deterministic BPE preflight binaries and fresh evidence were added on an isolated research branch.
- Exactly one native run s32b/evidence/FRESH-NATIVE-ONCE.jsonl, 2,304 JSON rows, SHA-256 **69f95682b0512ebf8b5d721c2885377ff11aec8e55b5abb5a635e9f58bed9171**.
- Independent s32b/verify.py independently verifies the complete exact tokenizer-only source prompt IDs, names, values, source and query steps, all nine native arms per prompt, original full-memory score ranking, native target sparse mass, actor provenance, first generated token, natural EOS, strict value+EOS and episode captures, vetoes and releases. Archived exact independent receipt s32b/evidence/INDEPENDENT-VERIFIED.json, SHA-256 **bcc5c002ae57fc7b49858afc25e233442f3e41bb2100cf23fe1adc2cccf6c838**.
- Episode source Rust tests and new tokenizer-only tools compiled and passed before the fresh native run; the frozen source and original S21 TEST remain untouched.

Reproduce from the original S32 pinned full-native research crate, with its S32B extended panel: run BPE-only s32b_roster and s32b_preflight against the pinned tokenizer, compare the saved hashes, then run the compiled original ncq001s32-protected-episode binary with grade TOKENIZER ORIGINAL_MODEL FROZEN_MODEL_JSON FROZEN_MODEL_SHA fresh NEW_FILE. Finally run python3 s32b/verify.py FRESH_JSONL, comparing exact saved receipt. The required score overlay and original model are the already registered Codex-4432 frozen native source; no production V4 serving patch was made.

## Scientific next action

Do not claim S32's protected-writer improvement as general actor binding. On fresh wordings it retains only 53/256 target actor origins and gets the final query actor right in just 13/256 prompts, with 3/128 strict reciprocal contexts. This justifies a **truly learned role/episode state machine** trained on diverse native transition sequences, including independent protection and release targets, using a larger, properly subtoken-diverse prospective actor/wording test. The next experiment should separately establish source-episode protection, query capture, full original KV competition and self-fed generation/EOS, without a gold locator or lexical timing oracle at inference.

**No part of the original protected S21 research TEST was read or modified.**
