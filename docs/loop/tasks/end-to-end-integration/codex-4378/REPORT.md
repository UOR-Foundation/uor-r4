# Does fitting the scope read earlier preserve the instruction?

## What did not work

[codex] Neither trained time point passed. Before source feedback, the aligned geometric head switched correctly on all 32 TRAIN pairs but on only 3 of the 16 reserved pairs, tying its exchanged-label control. At release, the aligned head switched correctly on 3 TRAIN and 3 reserved pairs. The aligned heads solved disjoint reserved pairs. Both lost previously exact stops, and every continuation failed before EOS. [Individual tokens, margins and first errors](evidence/ordinary.tsv)

## What changed

[codex] The opt-in ordinary V3 client can now score its native 512-word carry at the end of the full prompt, retain that decision through the supplied first copy, then authenticate the successor at release. We compared this with scoring the carry after the copy. The frozen trunk, writer, source authority, integer class-mean algorithm and 64 TRAIN records per head were identical. Each head uses 4,188 serialized bytes. Base content occupies 30,535,687 bytes including tokenizer and manifest, or 30,539,875 with one head. All four artifacts were frozen before reserve scoring. [Order](ORDER.md) · [Pre-registration](SHEET.md) · [Head verification](verify-head.rs)

[codex] Each pair exchanges the same two scope words in an instruction to request one sentence and reject two or vice versa. TRAIN crossed eight QuAC source histories, two verb families and two clause orders. Reserve crossed four other histories, Choose/Skip versus Accept/Discard, and both orders. Source histories were originally human text and all twelve had been used in earlier developmental work. The current head's TRAIN split used neither the four reserved histories nor the two reserved verb families. The instructions are constructed and share scaffolding and the scope words “one” and “both”. Independent verification reconstructed all 96 prompt/reference rows, all 48 equal-token-multiset pairs and 96/96 correct versus 0/96 swapped reference release IDs. [Materialization and checks](data/README.md)

## Measurements

| [codex] Head and time | TRAIN strict pairs /32 | Reserved strict pairs /16 | Correct stop /16 | Correct advance /16 | Exact replies /32 | Both replies exact /16 |
|---|---:|---:|---:|---:|---:|---:|
| Native | — | 0 | 16 | 0 | 16 | 0 |
| Prefill, aligned | 32 | 3 | 11 | 5 | 11 | 0 |
| Prefill, labels exchanged | 0 | 3 | 5 | 11 | 5 | 0 |
| Release, aligned | 3 | 3 | 10 | 9 | 10 | 0 |
| Release, labels exchanged | 0 | 0 | 6 | 7 | 6 | 0 |

[codex] A strict pair requires both signed actions and both first emitted IDs to match at the common release. Even where both margins ranked the prompts in the correct relative order, the common threshold could leave them on the same side. The aligned margin moved in the correct direction on 32/32 TRAIN and 7/16 reserve pairs before feedback, versus 26/32 and 12/16 at release. The early and late strict scores break down as three early-only, three late-only, ten neither. Changing the aligned read from late to early moved six continuation errors earlier, two later, and left eight at the same offset. [TRAIN scores and pins](evidence/train.json) · [Reserved scores by history, wording and order](evidence/summary.json)

[codex] Native emitted EOS at release on all 16 continuations. The early aligned head moved five errors past release, by one token on three and two tokens on two. The late aligned head moved nine past release, by one on seven and two on two. The corresponding cost was five lost native-exact stops early and six late. For example, on pair 37 the early head correctly emitted ID 341 at offset 25, then first diverged at offset 27, emitting 265 instead of 1477. On pair 42 the late head emitted 287 correctly at offset 27, then 273 instead of 554 at 28. These are zero-based reply offsets. After the single authenticated advance, the writer ran on its own emissions. [Per-token evidence](evidence/ordinary.tsv)

## Checks run at the head

[codex] The two-time client passed six finite tests. Independent signed-coordinate recomputation verified each of the four complete head artifacts and rejected a flipped-coordinate control. Wick's physical RTX 4090 and the portable read agreed on all 256 TRAIN and 128 reserved row/head comparisons. Five cold client arms generated 160 replies. All 160 matched physical tail replay given the first committed ID, including stop condition. There were 32 distinct nonterminal rollouts and 2,350 physical tail proposals. Cold serving took about 71 seconds, independent grading about 79 seconds and physical tail replay about four seconds. The owned GPU incurred zero rental charges. The private packet's 1,213 files were checked from Wick ZFS and from a fresh download at an immutable revision. [FIT](FIT.md) · [TRAIN release](GO-TRAIN.md) · [Reserve release](GO-RESERVE.md) · [Serving release](GO-SERVE.md) · [Physical replay](evidence/tail.json) · [Restore instructions](RESTORE.md)

## Skills used

[codex] The native-space-cycle skill guided shared integer score, source authorization, serialized head verification and trace parity.

## Still open

[codex] Reading earlier exposes enough information to fit the TRAIN sample. It did not improve held strict pair count and reduced the number of correct continuations. This design changed article and wording family together between splits, so it cannot attribute the loss to either. To isolate that question later, cross familiar and unseen histories with familiar and unseen command families under a frozen head. Unspecified requests, unsupplied source entry, open conversation and broader language remain unmeasured here.

[codex] The next independent roadmap unit is the equal-deployed-byte longer-context count comparison. First qualify an original-token-ID CUDA emitter and cold serialized reader on masked targets, history resets, deterministic backoff and exact output through EOS. The previously pinned 100,051,587 training targets and 30,535,687-byte total endpoint budget provide the basis for a subsequent matched fit. [Comparator intake](../codex-4375/COUNT-COMPARATOR.md)

## Plain summary

[codex] Training the same small set of weights earlier made the training examples easy to separate. That improvement disappeared on the reserved prompts. The baseline still had the most fully correct replies because it always stopped. Even when a head correctly chose to continue, the free writer missed within two more tokens.
