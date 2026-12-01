# [codex] Does wording teach the native writer when to finish the same word?

## What did not work

[codex] The aligned fit completed **0/32 unassisted pairs on held wording**, the same result as the frozen and exchanged checkpoints. Its 17/64 exact individual replies were all short. Exchanged training achieved 18/64. With the correct opening supplied, both trained checkpoints returned EOS on all 64 held cases, including all 32 requests for a description. The same failure appeared on the fit pairs. The registered gate failed. [Complete scores](evidence/summary.json) · [Paired action flips](evidence/paired-actions.json)

## What changed

[codex] Each of 32 fit pairs asks for either one word or the complete description of the same record. Both requests start with the same original color token at the same user address. Fit and development cross source phrasing, instruction phrasing, requested person, fact order and value assignment independently. The 32 development pairs use different names and whole wording families. In each split the shorter answer has the longer prompt on exactly half the pairs. Descriptor spellings are shared across splits. [Panel construction](panel/README.md)

[codex] The aligned and exchanged assignments start from the same 4398 checkpoint at step 2595, use fresh zero integer optimizer moments and expose all ten layers to full answer targets, including EOS. The exchanged arm swaps the complete answers within each pair. The single-copy control authenticates just the common opening in the user's text. All later tokens come from the same recurrent writer. Ordinary unassisted generation takes only the messages and the model. [Pre-registration](SHEET.md) · [Training protocol](trainer/README.md) · [Client](client/README.md)

## Measurements

| [codex] Checkpoint | Fit exact, unassisted | Held correct opening | Held first wrong at token 1 / 2 | Held exact, unassisted | Held exact, supplied opening | Human guard exact |
|---|---:|---:|---:|---:|---:|---:|
| Frozen | 0/64 | 0/64 | 64 / 0 | 0/64 | 16/64 | 0/32 |
| Aligned | 18/64 | 35/64 | 29 / 18 | 17/64 | 32/64 | 0/32 |
| Exchanged | 15/64 | 37/64 | 27 / 19 | 18/64 | 32/64 | 0/32 |

[codex] Both members were exact on zero fit or held pairs in every arm. The aligned unassisted checkpoint answered the 64 held histories with exactly two sequences: red then EOS on 23, blue then EOS on 41. Both openings were right on 7/32 held pairs versus 15/32 for exchanged; neither made a single correct paired stop/continue switch. On held case 66, supplying red (677) for “red glossy” moved the decision to the first descriptor token, 893. The aligned writer emitted EOS (1) at that position. Supplying the opening for short answers worked for both colors. The frozen supplied arm instead continued on 16/32 long requests but chose the correct descriptor on zero. [First mismatched IDs, zero-based indices](evidence/first-errors.jsonl)

[codex] On the previously opened 32 SQuAD questions the first error fell at token one/two on 30/2 frozen, 31/1 aligned and 32/0 exchanged. No candidate completed an exact human answer. These determinate answers do not measure open-ended prose quality.

[codex] Both fits completed 128 native updates from step 2595 to 2723 on Wick’s RTX 4090. Each saw 22,784 causal input IDs and 960 supervised reply IDs including 256 EOS. Aligned training took 112.770 seconds and changed 2,598,165 of the 10,193,664 integer weight words. Exchanged training took 113.039 seconds and changed 2,623,250. The resulting models differ at 2,637,986 words. Their within-pass summed Q15 training losses fell from 126,160,568 to 41,974,190 and from 125,494,713 to 38,873,477, respectively, across four identical-exposure passes. This loss is logged while the weights update. All registered references, including the human guard, fit within the eight-proposal evaluation cap. Rental spending was $0. [Trained weights and exposure](evidence/fit.json) · [Loss by pass](evidence/loss.json)

## Checks run at the head

[codex] The blind panel reproduced byte-for-byte. Six planted grader controls passed. Preflight rejected a shifted raw source boundary and a wrong opening ID. Review caught an ordinary-client trace mismatch before scoring: the CLI only records a separate stock proposal when a copy is supplied. The corrected wrapper uses the first emitted ID for the unassisted proposal and checks the supplied trace independently. All 960 ordinary records equalled the physical SM89 records across the 15 tapes, including emitted IDs, stop reason, response bytes and observed carry and shift hashes. The frozen guard reproduced all 64 archived outputs on each path. A second reader recomputed the fit and held exact pairs, second-ID matches and human first errors directly from the raw tapes. The ZFS archive was extracted and verified; the private Hub summary was downloaded at its pinned revision and checked byte for byte. [Evaluation FIT](FIT-EVAL.md) · [Capture hashes](evidence/captures.sha256) · [Verified restore](evidence/restore.json)

[codex] Changing only the supervised finality label from EOS (1) to descriptor opening (283) changed 1,734,526 gradient words and 740,646 applied weight words in one physical update; the pre-update carry and shift matched bit for bit. This establishes sensitivity to the label. [Device finite receipt](evidence/finite.json) · [Independent FIT](FIT.md)

## Skills used

[codex] The native-space-cycle checks identified the original-ID language state, integer training update, cold model identity and the ordinary/stock-device replay boundary. The device comparison observes token IDs, response bytes, stop, carry and shifts. It cannot independently certify every internal route.

## Still open

[codex] Close this 128-update configuration. The decline in training loss coexists with an unconditional stop after one color. The trial does not distinguish EOS weighting, loss of the request in recurrent state, and competition from the output vocabulary as causes. Repeating these color instructions offers little evidence about a language model.

[codex] One confound is large enough to test on natural text. EOS appeared at 256 of 960 supervised positions (26.7%). The registered EOS shift of two applies a fourfold nominal multiplier to the EOS loss and head gradient. At equal unweighted per-position loss, EOS would account for 1,024 of 1,728 weighted target units (59.3%). The actual share of loss or gradient was not measured per target. On matched natural records, compare unit weighting with this multiplier under the same starting weights, data, writer and update budget. Measure premature stops and correct lexical continuations separately, including cases where EOS is genuinely due. [Pinned loss configuration](evidence/fit-plan.json)

[codex] Return the main weight-training effort to varied, natural continuations. On the same registered ordinary conversations, compare which next IDs win with the real history, a mismatched history and the untrained control, separating answers that can be copied from the input from those requiring new words. Check fit examples before spending on scaling, then test fresh texts and complete replies with untouched wording. Track correct target-cell admission and within-cell rank to distinguish a training loss improvement from a change in the native greedy decision. Compare with the already matched token-count baseline. A candidate must improve unassisted responses on the same artifact; broader chat needs blind human ratings and M2's fresh paired bar. Claude's carry-retention work can be evaluated by the same measurements when a checkpoint is available. [Native election implementation](../antigravity-7/butterfly-v4/src/butterfly_kernels_v4.cu) · [Equal-byte count baseline](../../written-state-count-model/codex-4388/REPORT.md) · [M2 acceptance](../../../../roadmap/items/m2-train-grounded-replies.md)

## Plain summary

[codex] Training taught the model to produce a color and stop. It used that same response pattern when asked for a longer description. Reversing the labels did just as well on new wording. No new model qualifies for promotion.
