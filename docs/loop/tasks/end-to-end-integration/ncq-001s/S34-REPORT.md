# NCQ-001S.34 | Multi-relation episode learning fails actor-conditioned transfer

**Disposition: completed native negative research result.** Executed on the authorized Mac against original frozen V4 recurrent inference, memory, sparsemax, copy, hierarchical token head and self-fed EOS. No model production change, transformer, softmax, dense runtime matrix multiplication, actor/source identity lookup at inference, original reserved S21 TEST exposure, or original checkpoint/tokenizer change.

## Registered hypothesis and immutable corpus

S33's 258-coordinate integer source/query episode learner trained on one relation root (carried/carry) failed on unseen relation verbs. S34 preregistered testing exactly the **same sparse integer rule/episode algorithm** with broader training: original 384 TRAIN prompts from carried/carry source and question variants, plus 192 prompts from the first six S32B actor pairs under held/hold, picked up/pick up, kept/keep, and took/take. Total: **576 authentic original native TRAIN prompts** across five relation roots/eight training cells.

S34 protocol committed **before training** at a1bc3b9b1. Full native executable/expanded panel and prospective tokenized corpus pinned **before model fit** at e521ff090. The learned model was fitted only once; exact selected weights SHA-256 **eda9d3614d053c0afadf421ccc12e23be77158e346b31da5df830bdce15890ed**, committed at 006936595 **before DEV**, with fixed original V4 Basis and gain 65536. DEV output was committed at a02bd4060 before historical actor transfer, and historical transfer at 2ef092a02 before the new-wording panel. No post-evaluation refitting or threshold adjustment.

The prospective panel was selected by a fully specified first-eligible **tokenizer-only algorithm** and committed before any native evaluation:
- Four actor pairs: Zivason/Nolason, Ravanell/Kelanell, Morilen/Tanilen, Velodar/Paxodar. Within each pair, actor names have equal BPE lengths, different full sequences and the identical last BPE token.
- Eight atomic values: bucket/hammer, bottle/towel, sweater/spoon, umbrella/radio.
- Two previously unseen relation/question wordings: (0) On Tuesday, ACTOR inspected the VALUE. / Which object did ACTOR inspect?; (1) Near the river, ACTOR displayed the VALUE. / What did ACTOR display?
- Exactly 4 pairs × 2 wordings × 2 source orders × 2 value assignments × 2 questions = **64 fixed tokenized prompts**.
- Eight distinct name stems *within the new panel*. Ziv and Nol were used in earlier S32B training pairs, so the new test is exact-actor-name/value/wording-disjoint but not fully subtoken-stem-disjoint from training.
- First-eligible frozen roster SHA-256 **ceafd8ff6772b3db3c175539fd50d7fe05511b7156f3b5066c9fe0f3bebdc14e**, committed before model fit at 181dd58f7.
- All prospective input token IDs, actor/value spans and expected values SHA-256 **5fd29020a0e0bb7b60b3d44424f7a30bd66fc4f33fdbc8dfe1d402e76a24e6b4**, committed at e521ff090. Both independent tokenizer-only executables reproduced the frozen files exactly before and after native evaluation.

Historical DEV = S32B actor pair30 (32 original questions, 16 reciprocal contexts); historical actor transfer = pair31 (32 questions, 16 contexts). Both had previously been exposed; they are NOT prospective. Neither selected a hyperparameter. New prospective evaluation had 64 questions, 32 reciprocal two-question contexts, and four actor-pair qualification gates.

## Primary genuine full-native result

Strict reciprocal rank1 means BOTH questions select the correct associated source entry over ALL visible original KV memory keys for a fixed relation wording, order and assignment. Full actor-pair qualification means all such contexts pass.

| Frozen full-native arm | Exposed DEV reciprocal /16 | Exposed actor transfer /16 | New verb reciprocal /32 | New formatted correct answer with natural EOS /64 | New correct target actor-origin stamp /64 |
|---|---:|---:|---:|---:|---:|
| Stock V4 | 0 | 0 | 0 | 0 | 0 |
| Original learned latch | 0 | 0 | 0 | 5 | 0 |
| S32 episode protection | 1 | 0 | 0 | 7 | 0 |
| **S34 learned multi-relation episode** | **0** | **0** | **0** | **12** | **0** |
| Instant no-register control | 0 | 0 | **1** | 10 | 0 |
| Oracle actor capture timing | 6 | 6 | **5** | 24 | 35 |
| Oracle capture and writer timing | 12 | 10 | **26** | **52** | 64 |

**S34 fails the primary gate.** Zero of 32 new-verb reciprocal contexts and zero of 4 new actor pairs passed; neither value writer nor the query retained the correct actor in any S34 prospective prompt. Although 12/64 generated answers had the correct word and punctuation followed by natural EOS, none qualified the actual native actor/value binding. The instant control even passed one reciprocal context where the learned S34 arm passed none. Positive target sparse source mass for S34 was **13/64** vs original learned 6/64, deterministic episode 7/64, full timing oracle 58/64. Exactly value-token followed immediately by EOS failed for all arms (0/64); correct punctuated answer with EOS is a distinct weaker result.

Even the oracle for both actor capture and source writer time passes only 26/32 new reciprocal contexts, though it has 64/64 true actor-origin stamps and 52/64 formatted answers. So timing is a major but not unique obstruction. Original native memory competition and generative language/EOS remain separate qualification gates.

The two historically exposed S32B transfer actor pairs show no strict source-binding gain versus S33 single-relation training: original S33 joint policy 0/16 reciprocal on pair30 and pair31; new S34 0/16 on both. Correctly formatted answers moved from 0/32 to 2/32 and 4/32 respectively. This is a weak output change, not genuine source-binding generalization.

## Causal error localization, conducted only after the sealed transfer

Read-only audit in s34/audit.py and CAPTURE-AUDIT.json independently reads accepted source/query actor origins, writer commitments and errors from the full native evidence. On the **64 new prompts**, S34 made **31 accepted source captures, 30 source commits, and zero query captures**. All **31 accepted source captures were at the wrong timestep**, despite some firing near a true actor:
- offset from nearest correct actor end: minus 2 at one event, plus 1 at fourteen events, plus 2 at sixteen events;
- inspected/inspect: 17 source captures, 16 commits, no query capture, 5 formatted answers;
- displayed/display: 14 captures, 14 commits, no query capture, 7 formatted answers.
Neither writer origin nor final query origin was correct on any new prompt. The learned transition often fires **one or two tokens after the actor**, capturing the wrong previous-state observation. Multi-verb training did not teach the operator to transport or preserve the actor's earlier identity to the actual write or question boundary.

For historical DEV, 6 source captures, 6 source commits and 4 query captures, with 0 correct final query origins. For historical actor transfer, 16 captures/16 commits and no query captures. All weights and threshold rules remained frozen throughout this diagnostic.

## Exact custody and verification

- S34 executable, tokenized roster and Rust tests passed offline; the learner/readout/run implementations were **byte-identical** to S33, confirming no fresh operator family was slipped into the comparison.
- Native DEV: **320** original execution receipts, SHA-256 **95013996c5e5c630f1267b8793fe9c5b868f06b9cd2de3b2d7d354751637634a**.
- Native historical transfer: **320** original receipts, SHA-256 **b36b4af07d4b2282848aca025ec4f936ad558b09d17d2139907117bd2076fe03**.
- Native prospective transfer: **640** original receipts, one once-opened run, SHA-256 **789976a60d7c2f9b193dfd2f23258bd7fb8cede39fefc61a12a0036d4c3c1ecc**.
- Independent read-only s34/verify.py reproduced each original S32B frozen nine-arm DEV/posthoc receipt field-for-field (aside from split labels), checked every new native run against presealed BPE prompt IDs, recomputed strict full-KV ranks, true native target sparse mass, correct first generated token, correctly punctuated value with natural EOS, exact value+EOS, actor/write/query origin and full-article gates. Receipt SHA-256 **7c2116e378be89ad04828919327ba535135b61bf5962881942c3cec79a395141**. The verifier does not independently rerun the complete rule-fitting optimizer; it checks exact frozen model identity, structure and all original output receipts.
- Independent descriptive posthoc s34/audit.py report SHA-256 **acb272b9f6ac295ff15cd63df76a9a4fb601d2d0d113b82fe0f3488220553693**; did not modify the model.
- Original pinned source model SHA-256 **672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e**, tokenizer SHA-256 **a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377**, original frozen geometric Basis SHA-256 **96c3892cbf03097c2d2b47736247d3f843c75f1b968074dbfca5501f6fcb6b7c**; all unchanged. Original reserved S21 TEST unopened, and other Codex worktrees left alone.

The replay is reproducible from the S34 native research crate with the original S32 pinned native readout overlay. Run the two tokenizer-only generators against the pinned tokenizer and compare frozen roster and input hashes, then use the S34 fit-joint command on a separate pristine output path only to reproduce the TRAIN fit (never overwrite this frozen artifact). Replay the registered full-native grade split with frozen original checkpoint/Basis and frozen S34 gate model, using new output filenames. Read-only independent s34/verify.py and s34/audit.py reproduce native outcome metrics and error offsets without invoking the original model.

## Next discriminating experiment

Do not simply enlarge the same sparse cue-classifier training. S34 shows that five relation families still leave an incorrect temporal reference frame: source detection is late by one or two tokens and query capture does not fire at all on the two new verbs. A stronger mechanism should explicitly preserve the actor's geometric identity across intervening relation words, using an **entity-role transport or persistent referent register** trained contrastively across paraphrases and actor/value swaps. Crucially, it should not require the source actor's end position at read time. Keep the original full native memory, sparse source support, true self-fed language and EOS as non-negotiable gates, and use source-time/identity oracles only as diagnostics. No trained model promotion from S34 is scientifically justified.

### Self-contained independent control reference

For standalone verification without the separate unmerged S32B worktree, this research branch also includes the original published S32B native rows for the exact historical DEV and posthoc pairs30-31, filtered **only by the pair number** from the previously validated full 2,304-row original source. The source full SHA-256 was verified as 69f95682b0512ebf8b5d721c2885377ff11aec8e55b5abb5a635e9f58bed9171 before extraction. The resulting exact 576-row byte-preserving reference s34/evidence/PUBLISHED-S32B-CONTROL-PAIRS30-31.jsonl has SHA-256 **eaccbf3d2d85514ff91288c9da1bf8532c51b67bb821056f58e0a17c1c99ad12**. The independent S34 verifier defaults to this included reference and still reproduces every result. The extracted rows were not used in fitting, threshold choice, or posthoc modification of the native experiment.
