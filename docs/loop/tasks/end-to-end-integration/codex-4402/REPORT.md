# [codex] Terminal weighting on grounded questions and natural conversational continuations

## What did not work

[codex] Frozen, 4× and 1× all completed **0/64 development references and 0/64 fit references** through natural EOS. Every grounded paired count was 0/16 on each split. Changing the EOS weight altered termination substantially. Across 64 development replies, 4× stopped 40 times and 1× stopped 10 times; **all 50 stops came after an earlier lexical error**. On this panel an early EOS on an otherwise correct prefix was never the first failure. The promotion gate failed. D87 exact matching is reference agreement. Human ratings remain uncollected. [Ordinary and reference-prefix results](evidence/aggregate.json)

## What changed

[codex] A check of the proposed historical eight-pair roster found that all 16 fit histories ask the same open-ended question and the product client lacks the article. The 4402 pre-run amendment replaces those examples with published SQuAD questions about an explicitly visible passage and recorded D87 prompts with complete visible donor replies. The two domains measure different things. The SQuAD pair shares a passage and changes the question. The D87 pair groups unrelated prompts for matched batching; either donor response is a reference, and its exact wording is not a unique correct answer. Every selected donor response requires at least one later alphabetic token ID absent from its prompt. A later natural-wording qualification needs genuinely untouched data and human ratings. [Pre-registration](SHEET.md) · [Domain eligibility](donor/README.md)

[codex] Each fit sees 32 SQuAD and 32 D87 histories, 32 paired updates per pass over four passes. Each arm starts from identical original UORBFY04 weights and fresh native optimizer moments. Only the HB64 EOS loss/gradient shift differs: zero (1×) or two (4×). Sampling, masks, integer optimizer updates, original-ID vocabulary and the ordinary recurrent writer are fixed. Development includes 32 further histories per domain. The 32 SQuAD development questions are withheld from *this* fit: 31 appeared in an earlier reader fit, eight in an earlier question fit and 28 of their passages in that earlier fit. Corpus overlap with the common pretrained parent is unquantified. [Registry of training inputs](evidence/plan.json) · [Grounded split](evidence/squad-panel-v1.json) · [Donor split](evidence/donor.json)

## Measurements

| [codex] Development cohort and checkpoint | Correct opening /32 | First error at token 1 / 2 / 3 | Natural stops /32 | Correct lexical targets with reference prefix | False EOS on those lexical targets | Correct terminal EOS /32 |
|---|---:|---:|---:|---:|---:|---:|
| SQuAD frozen | 3 | 29 / 3 / 0 | 3 | 35/244 | 0 | 0 |
| SQuAD 4× | 0 | 32 / 0 / 0 | 27 | 27/244 | 3 | 4 |
| SQuAD 1× | 2 | 30 / 2 / 0 | 8 | 29/244 | 0 | 1 |
| D87 frozen | 3 | 29 / 1 / 2 | 6 | 177/769 | 4 | 4 |
| D87 4× | 1 | 31 / 1 / 0 | 13 | 173/769 | 19 | 20 |
| D87 1× | 3 | 29 / 1 / 2 | 2 | 178/769 | 10 | 10 |

[codex] Relative to 4×, 1× moved the first error later on two grounded replies and left 30 unchanged. On D87 it moved later on three, earlier on one, and stayed put on 28. Across the 307 D87 later content-token targets absent from the prompt, with the correct prior answer tokens supplied, frozen and 4× chose the correct ID 72 times and 1× did so 74 times. Counts use original BPE IDs; a correct space or punctuation ID can be one matching step. [Paired first errors](evidence/first-moves.json)

[codex] For the same authentic answer prefix, switching between the real and partner question changed the 1× top ID on 50/244 held SQuAD lexical positions. The real question uniquely recovered the target on two positions; the other question uniquely recovered it on two. For 4× the corresponding counts were 35 changes, one recovery and three losses. Neither fit favored the correct question for both reference continuations on any of the 16 grounded pairs. Thus the input affects the winner, but these observed changes supply no consistent advantage for the supported answer. [1× assignment](evidence/aligned1x-assignment.json) · [4× assignment](evidence/aligned4x-assignment.json)

[codex] Each arm received the same 41,460 causal input IDs and 4,380 supervised answer positions, including 256 terminal EOS labels. The fourfold weighting makes those 256 labels 19.9% of nominal target units at equal unweighted per-position loss; the actual contribution varies with predictions. The 4× fit changed 6,160,496 of 10,193,664 weights in 228.208 seconds; 1× changed 6,115,738 in 228.938 seconds. The checkpoints differ at 4,660,931 words. Each objective's own summed training loss fell across all four passes. Absolute losses across the two objectives have different weights. Both fits ran on the owned Wick 4090 at zero rental cost. [Physical fit](evidence/fit.json) · [In-run loss](evidence/loss.json)

## Checks run at the head

[codex] Host tests covered natural termination after the full answer, swapped targets, false EOS, caps, and teacher agreement while the self-fed prefix remained correct. The source binder rejected wrong prefixes, partner assignments and terminal targets. All 384 ordinary/device records matched, including stop, response bytes and 10,571 observed carry/shift boundaries. Each checkpoint had 256 teacher probes and 4,344 positions across both assignments and splits. Both deployment paths exactly matched the teacher proposal for every still-matching free prefix. The 782 capture members verified; the Wick ZFS archive was extracted and checked and the private aggregate was read back at its pinned revision. [Scoring FIT](FIT-EVAL.md) · [Capture verification](evidence/parity.json) · [Restore](evidence/restore.json)

[codex] The first physical finite refused admission. On replay it showed that both EOS scales make the same immediate rounded weight update from zero moments. The repaired instrument retained the original predicate, tested the lexical-only null, and compared mixed updates at fixed seeds against the native portable implementation. EOS-only summed loss scaled exactly from 3,829,952 to 15,319,808; 718 gradient words and 715 words in each moment changed. Lexical-only loss and all gradient, moment and updated weight words agreed. After three mixed updates, 219 applied weight words differed. The original setup failure and reviewed retry are preserved in separate directories. [Original FIT](FIT.md) · [Finite retry FIT](FIT-FINITE-2.md) · [Observed physical transition](evidence/finite.json)

## Skills used

[codex] Native-space-cycle guided original-ID state, fixed-point updates, lossless checkpoint reload and ordinary/device replay. The cold replay observes emitted IDs, bytes, stop, carry and shift fingerprints. Its stock cubin exposes no independent per-position route or memory-read trace. The teacher captures the top proposal at each authentic answer prefix. It does not expose full-vocabulary ranks.

## Still open

[codex] Close EOS weighting as a standalone fix on this checkpoint and budget. Keep the current default pending better full-reply evidence. The next candidate should change the trained relation between the question, the support in the passage, and the content token proposed by the ordinary writer. Test the project’s existing persistent-state or learned read path against the frozen writer and the same-path control with question/evidence exchanged. First require a directionally correct gain on both sides of real question pairs during fit and transfer. Then require exact grounded completions and assess open-ended donor replies blind. Use the same evaluation to compare the existing carry-retention training branch once an artifact is available. A new deployment or larger run still needs its own evidence. [M2 acceptance](../../../../roadmap/items/m2-train-grounded-replies.md) · [Retention study](https://github.com/R4-Laboratories/uor-r4/pull/198)

[codex] A private rating packet contains 32 held donor prompts with all 96 ordinary replies, separately randomized per prompt. Raters can score fulfillment, factual support, coherence and completion without seeing the model identity or a preferred reference. The key and original byte hashes are kept separately. No human rating is inferred from the deterministic measures.

## Plain summary

[codex] The 4× model ended many more replies. The 1× model continued longer and chose a few more correct content IDs when given the right answer prefix. Both typically chose the wrong first token without that help. Changing how strongly the model learns to stop did not produce one complete grounded answer.
