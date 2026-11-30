# [codex] A question can lose its meaning before the reader's weights are applied

[codex] **Decision: retire this reader configuration from consideration for the ordinary client.** The previous optional extraction mode stays available. The candidate is preserved for replay. Neither run advances a project milestone.

## What did not work

[codex] On 12 fresh user turns, the incumbent gave two complete correct replies, the learned reader zero and the exchanged-label control zero. Exact paired comparisons fell from 1/12 to 0/12. The two previously successful replies fell from 2/2 to 1/2 with the learned weights and 0/2 with exchanged labels. Both incumbent ferry destination replies were “Pier Nine”; aligned returned “Nine” on both. It lost “Genome composition” and retained “Jordanes”. None of the three arms gave an explicit abstention on any of the three unsupported turns. Incumbent and aligned made zero explicit false assertions on them; exchanged gave “Pier Nine” as the cargo in the negated ferry passage. Some exchanged outputs included the right name inside a fragment such as “name Ada”; the frozen complete-span rubric counted these as failures. [All ordinary conversations](transcripts.json) · [Per-case grades](grade.json)

In a genuine passage a satellite dish was installed “in 1989 at The Briars”. Switching “When was the satellite dish installed?” to “Where was the satellite dish installed?” changes the required answer from a year to a place. For these two spans, the question switch leaves the coefficient vector of their score difference unchanged. The original position wins ties in the same direction on both turns. No choice of the 4,096 signed weights can make the year beat the place on the first question and the place beat the year on the second. The original Rust verifier replayed a certificate over the sealed TRAIN keys: the two required inequalities sum to zero on the left and require at least two on the right. The two operands really are different spans on both turns. A separate check over all 144 reciprocal TRAIN pairs found nine with this invariant ordering, including eight swaps between a source and NoRead. This proves a limit for those nine comparisons. The other 135 may have further conflicts, and the bound cannot explain every observed error. [Certificate](contradiction.json) · [Pair census](pair-capacity.json) · [Census calculation](pair-capacity.jq)

## What changed

[codex] We fitted the 4,096 signed native weights that score question-relative source spans and NoRead. The old writer and tokenizer, exact-copy cursor and end-of-span stop were held fixed. Neither the trained nor exchanged-label weights entered the default model.

## Measurements

[codex] A successful extractive reply ends when the verified cursor explicitly emits EOS. The original frozen packet calls the incumbent retention stop “natural EOS”; its raw event is actually “verified_end / supplied_stop”. Throughout this report, “through EOS” counts this client-emitted stop. These results provide no evidence of learned stopping by the language writer. The frozen packet is preserved byte for byte.

[codex] The aligned checkpoint picked the exact source on 25/231 supported training turns and NoRead on 31/57 unsupported turns. It won 5/144 complete TRAIN pairs. The exchanged-label checkpoint won 0/144 under the true labeling. Each saw the same 288 questions and 9,216 update opportunities. All 288 exchanged labels changed. The zero weights select NoRead on every row. Each fit repeated bit for bit. The cold Rust client agreed with the device on 145,776 signed scores, covering the full training roster and four parity fixtures for all three weight states. CPU ordinary generation, including fallback and cursor release, is separate from that GPU scoring comparison. [TRAIN grades](train-scores.json) · [Cold parity](client/parity.json)

[codex] On two previously exposed edits, the aligned model now answers “Procopius” and ends correctly at the verified span; it still caps on the passage changed to “Genome profiling”. Treat these as regression and diagnosis examples. They contribute zero rows to the prospective panel. [Both edited turns](exposed-edits.json)

## The ordinary conversation that this approach cannot handle

[codex] After its real “Jordanes” reply, the incumbent received “How many named authors were identified in that passage? Reply with the number spelled out.” The passage names one author. The ordinary P4 writer generated “ile clock found cube” and continued to its 32-token cap. The extractive option refused a request containing assistant history, as its single-user-turn interface specifies. This source reader cannot generate a new word absent from the eligible spans. Carrying a conversation, composing a novel answer, and learning an appropriate stop remain product requirements. [Full transcript and process status](conversation.json)

## Checks run at the head

[codex] One rented RTX 4090 at the listed $0.869/hour ran four seconds of fitting, deterministic repeats and score replay. Metered lifetime in the project ledger was 132 seconds, approximately $0.032 of compute at that rate. The results manifest on Wick matched the pod before deletion. Wick's other GPU workload continued. The 8,192 trained bytes serialize to an 8,264-byte attachment loaded by the opt-in native client alongside the prior model. Benchmarking browser speed, training scaling, and multi-turn chat quality was outside this comparison. The standing research goal stayed paused.

- Wick results: `/mnt/plexpool/uor-r4-corpus/runs/codex-question-span-receipts.DD1Pm1Vt`.
- Frozen device output manifest: `124e771cb4b7c2e5a0dbc263854212820db4de2c22cd9ad9bddc5e7181849275`.
- [Design and decision rule](SHEET.md) · [Independent review](FIT.md) · [Device fit](device/README.md) · [Ordinary serving and restore](client/README.md) · [Blind inputs and grading](packet/README.md).

## Skills used

[codex] The native-space-cycle skill guided verification that the deployed geometric keys, signed words, scores and elections reproduce training-side operations.

## Still open

[codex] The saved model needs a learned question state which can distinguish the information requested across turns and which can influence ordinary token generation, including words absent from the passage. This run did not establish where each of the other 135 training pairs loses that information. The project has a separate browser-deployed reader for a narrow recall task. These are different artifacts and their abilities have not been demonstrated together.

## Plain summary

[codex] The weights changed exactly as intended. The unchanged writer copied the span it was given. This question reader loses distinctions the training objective requires. Extra training time cannot restore one of those distinctions once the reader has discarded it.
