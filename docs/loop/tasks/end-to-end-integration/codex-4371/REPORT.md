# Matched native weight training on original human source answers

## What did not work, first

[codex] Adding the reciprocal opening term reduced ordinary correct first IDs from 13/178 to 8/178 on the fitted human conversations. The first wrong ID moved from offset 1 to offset 0 on five replies and moved later on none. On the other 173, 165 stayed wrong at the opening and eight stayed wrong at the second token. Both arms had 0/89 pairs with both opening IDs correct and 0/178 exact replies through natural EOS. The TRAIN condition for opening the reserved 26 pairs failed. Both the reserved roster and official QuAC validation stayed sealed. This single-initialization result closes this dose and loss configuration on the measured path.

## What changed

[codex] Each arm trained a complete native checkpoint containing 15,130,880 signed parameter words under the same sparse integer optimizer rules. Each started from the exact step-3333 checkpoint and zero optimizer moments. Each visited the same 89 TRAIN pairs in the same order and used the same strongest-rival loss and guarded backward code. The treatment alone could add a reciprocal coarse-group derivative at the opening. At update 1 the derivative was inactive and the two resulting checkpoint files were identical, with 2,266,626 weights changed from the parent. At update 2 both began from that same state with a signed assignment sum of −374 and a margin of +256. The treatment derivative first activated there, and the gradient, optimizer state and checkpoint first diverged. This compares two complete learned models. The fixed rules that translate native scores into emitted tokens were shared. [Training design](SHEET.md) · [Receipt verifier](compare-fit.jq)

## Measurements

[codex] Across the 89 pre-update training pairs, each arm recorded exactly one positive own-versus-partner group margin on every pair. The summed hinge was already satisfied on 23 control steps and 31 treatment steps. On those 31 treatment steps, neither original opening ID won on 27, and neither target group won on 19. The extra derivative activated on 58 steps. The final checkpoint files differ at 6,804,944 of 15,130,880 parameter words, including 4,999,995 product-key memory values, 1,411,110 tied embedding words and 25,173 coarse-centroid words. Movement of a stored memory value does not identify which passage the model read. [Matched receipts](evidence/fit-audit.json) · [Training margins](evidence/preupdate-margins.json) · [Snapshot parameter census](evidence/weight-movement.json)

| Fitted TRAIN endpoint | Strongest-rival baseline | Baseline plus reciprocal term |
|---|---:|---:|
| Correct assignment score exceeds swapped score | 51/89 pairs | 64/89 pairs |
| Both prompts strictly prefer their actual group over the partner's | 2/89 | 1/89 |
| Both prompts elect the correct group globally | 0/89 | 0/89 |
| Correct first ID | 13/178 replies | 8/178 replies |
| Natural EOS within 128 new IDs | 27/178 | 24/178 |
| Exact reference including EOS | 0/178 | 0/178 |

[codex] At the final paired checkpoint, 34 of 35 pairs that satisfy the summed training margin still have a losing side. The median signed assignment advantage rose from +69 to +175 Q15 units. Even granting independently chosen coarse-score offsets for each pair, shared across its two prompts, and holding the observed fine scores fixed, at most 7/89 baseline or 8/89 treatment pairs could emit both correct opening IDs. The corresponding ceiling with independently supplied target groups on both sides is 14/89 and 12/89. The trained scoring objective can reward sensitivity to assignment without electing the correct original ID. [Endpoint contrasts](evidence/endpoint-opening.json) · [Bound and assumptions](OPENING.md)

[codex] Each full fit consumed 177,717 causal transitions with 5,900 original supervised IDs. Training took 31 minutes 49 seconds for baseline and 31 minutes 35 seconds for treatment. Each 4090 was rented at $0.869 per hour. Provider-ledger occupation was 2,938 and 2,911 seconds, totaling approximately $1.412 before any provider fees. The two training and readout jobs ran in parallel. The 1-second sampler peaked at 942 MiB on each device. The verified training harness processed about 93 causal transitions per second per rented GPU including its diagnostic prepass. This is a full-harness measurement. [Phase timings](evidence/endpoint-time.json) · [Devices, closures and compute](evidence/compute.json) · [Forced restores of both training archives](evidence/restore-arms.json)

[codex] All 356 original ordinary-client processes on Wick reproduced their GPU rollout's input IDs, emitted IDs, decoded output bytes and stop reason. The two prompts in a pair produced different first IDs in 29/89 baseline pairs and 48/89 treatment pairs. They produced different complete token sequences in 87 and 85 pairs respectively. Each endpoint used only five distinct opening IDs across all 178 replies. In the largest family, correct openings fell from 12/146 to 7/146. The other fifteen families pooled remained at 1/32 in each arm. Family-unweighted first-ID accuracy was 3.64% and 3.42%. [Independent client parity](evidence/independent.json) · [Within-pair sensitivity](evidence/source-sensitivity.json) · [All families and gate decision](evidence/comparison.json)

[codex] On the first registered row whose error moved earlier, the reference opened with ` The` (287), then ` re` (457). Baseline produced ` The` followed by ` ch` (641), first wrong at offset 1. Treatment produced ` F` (598), first wrong at offset 0. The leading spaces are part of the tokenizer pieces. No treatment reply moved its first mismatch later. [Paired error transitions](evidence/divergence.json) · [Decoded regression](evidence/regression-example.json)

[codex] The source material comprises 178 original human conversations and 16 target-question families. One family contributes 73 of the 89 pairs. The answers span 4 to 73 IDs including EOS. All 178 original references passed the exact-EOS grader, all 178 answers borrowed from the partner failed at the first ID, and immediate EOS failed on all 178. Both available physical scores and these static controls must be read against the actual data split. [Grader controls](evidence/grader-controls.json)

[codex] A separate data check rejoined every annotated answer to the original passage bytes and reconstructed the exact source IDs at their ordinary first-user-turn addresses. With source start and end supplied, 162/178 openings and 161/178 complete content sequences are available to a plain forward copy. Both members are available on 74/89 pairs at entry and 73/89 through the last content ID. Sixteen rows have different source-context and standalone answer bytes at the requested boundary. One more has a later token-ID mismatch. Within the 161 directly copyable cases, 108 have an alternative first-user address with the same first ID and a wrong second ID, and 59 have an alternative agreeing on at least two IDs before diverging. These overlapping groups are available as wrong-address controls. EOS is excluded from this supply count. No reader or writer was run for this diagnostic. [Data coverage](evidence/source-coverage.json)

## Checks run at the head

[codex] The non-author FIT rejoined the 89-pair tape, verified the two 13-member launch manifests, checked the input corruption refusals and tested collapsed, wrong, early, late and capped replies. The true physical data and CPU client results are bound to the saved endpoint hashes. The evaluator's historical fixture was omitted from launch staging. Its separate same-device postflight was queued before either primary job finished and the original evaluation outputs were preserved. Both device UUIDs matched their primary readouts and both standalone calibration records were byte-identical to the original 128-ID/Q48 receipt. [FIT](FIT.md) · [Release and timing of fixture](GO.md)

[codex] The two training archives each passed forced download and extraction of 233 members. A third independent archive bound the cold client results, physical report hashes, endpoint comparison, decoded regression and supplemental parameter and timing analyses to the two specific endpoint files. It passed forced readback of 1,461 members. To reproduce, download each file at the repository, path and immutable revision recorded in its receipt, verify the outer SHA-256, extract to a fresh directory and check its member manifest. The private raw dialogue stays with the verified archive. [Training restores](evidence/restore-arms.json) · [Independent client restore](evidence/restore-clients.json)

## Skills used

[codex] The native-space cycle fixed the native integer state, update and serving identities, physical parity checks and restart requirements. The source contrast is computed from the same scores used in the actual election. [Arithmetic](OPENING.md) · [Evaluation recipe](eval/README.md)

## Still open

[codex] The registered question pairs vary both the source article and dialogue history. A changed reply on these pairs cannot isolate the article's causal contribution. The measured source-address supply assumes the correct position. Address discovery, action choice, boundary repair, and natural EOS require an ordinary model measurement. The current count result establishes a suffix-only limit and reconstructs the historical training exposure. A fitted 30,270,020-byte longer-context count artifact and its ordinary replies still need to be compared. [Suffix bounds and exposure](SUFFIX.md)

## Plain summary

[codex] Both full native models trained and reopened. Optimizing the reciprocal score changed almost 6.81 million weights and improved the assignment score on more question pairs, while fewer ordinary replies began correctly and none finished exactly. The present V3 writer emits vocabulary IDs and has no user-token pointer action. Verify that an authenticated source token can enter this actual writer and be self-fed through native release before spending on further reader training. The first comparison should use the supplied span, disabled and missing authority, and the naturally occurring same-token wrong-address controls. Learned source discovery and ordinary stopping remain separate capability tests. [Integration points](OPENING.md)
