# Do trained native weights select different correct answers to the same question?

## What did not work

[codex] The true-assignment fit selected both distinct correct openings on **0/89** released QuAC TRAIN pairs. Frozen and exchanged-target weights also scored 0/89. All three artifacts produced **0/178** exact original-ID replies through natural EOS. No held material was opened. This one-seed, one-pass result closes the registered configuration.

## What changed

[codex] Both fitted checkpoints started from the same 20,395,588-byte D512/L10 UORBFY04 artifact. Each processed the same 171,995 original causal IDs, 89 paired updates and 178 supervised answer openings. The correctly paired and exchanged arms used the same original token multiset, tokenizer, native geometric operators and integer optimizer schedule. Only which history owned which target changed. No source span, new query parser or answer string was supplied to the writer. The fit changed 3,004,218 integer weights from frozen in the correctly paired arm and 3,102,928 in the exchanged arm. Comparing the two fitted artifacts directly shows 3,266,507 differing weights among 10,193,664. [Fit receipts](evidence/training.json) · [Pre-registration](SHEET.md)

## Measurements

| [codex] Metric on the original answer assignment | Frozen | Correctly paired fit | Exchanged-target fit |
|---|---:|---:|---:|
| Pairs with different first output IDs on the two histories | 4/89 | 42/89 | 23/89 |
| Pairs with different self-fed replies or stops | 61/89 | 76/89 | 86/89 |
| Individual correct first IDs | 1/178 | 2/178 | 4/178 |
| First wrong at offset 0 / offset 1 | 177 / 1 | 176 / 2 | 174 / 4 |
| Replies reaching natural EOS | 3/178 | 13/178 | 15/178 |
| Original-ID exact replies through EOS | 0/178 | 0/178 | 0/178 |

[codex] The correctly fitted weights made the opening sensitive to the earlier history on 38 more pairs than frozen weights. Correct selection across both histories stayed at zero. The standalone space (ID 223) opened 167 frozen replies, 93 true-fit replies and 21 exchanged-fit replies. ID 439, a leading space followed by capital A, opened 66 true-fit replies and 130 exchanged-fit replies. The unchanged count artifact is certified to make identical decisions on both histories for every common continuation on all 89 pairs. Passage and earlier assistant history both vary in this cohort. [Opening distributions](evidence/opening-distributions.json) · [Count certificate](../../written-state-count-model/codex-4389/REPORT.md)

[codex] Comparing the same individual replies before and after correctly paired fitting, two first errors moved from offset 0 to offset 1, one moved back from 1 to 0, and 175 stayed at offset 0. The cap of 32 proposals allowed 91/178 references, including both sides of 27/89 pairs, to fit through their original EOS. None of those 91 was exact. Of the 88 pairs without a verbatim prior assistant answer, zero pairs won both openings in any arm and the true fit was exact on 0/176 replies. [Per-arm grades](evidence/grade.json) · [Matched transitions](evidence/transitions.json) · [Length check](evidence/cap.json)

[codex] Both first-token recoveries were the token ` A` (439). On row 54 (pair 34, side B), the first error moved from space (223) against ` A` at offset zero to `ct` (969) against `c` (69) at offset one. Row 109 (pair 66, side A) made the same change but needed `es` (382) at offset one. On row 161 (pair 108, side A), the first error moved earlier when ` Sh` (3506) displaced the correct ` The` (287) opening. [All three changed offsets](evidence/first-errors.json)

[codex] The first failed writer decision in the true arm was the coarse cell on **170/178** replies and the fine token within a correctly chosen cell on **6/178**. Only two first IDs survived both decisions. On all 170 coarse failures, an eligible cell outside the pair's alternatives could defeat the target. Even if the correct coarse cell was supplied diagnostically, the target fine token led its field on only 22/178 sides. Each pair had different opening carry and shift-history hashes and different coarse score vectors in every arm. These boundaries distinguish the inputs but do not establish that the next-token decision uses the relevant facts. [Assignment and full-field diagnostics](evidence/assignment.json)

[codex] Comparing just the two human alternatives, let the per-side signed margin be the own opening's score minus its partner's at the first head that distinguishes them. The sum across the two histories favors the correct assignment on **46/89 frozen, 55/89 true, and 33/89 exchanged**. Both sides individually prefer their own opening on **1, 3, and 1** pairs. In the true arm, 52 pairs therefore had positive combined evidence without both decisions being correct. The other 3 positive pairs still failed the full-field paired test. The true fit's signed assignment margin exceeded the exchanged fit's on 71/89 pairs. This localizes a TRAIN signal that survives changing the pairing and a larger failure against the common preference and other vocabulary cells. A paired diagnostic uses both examples and their labels. The ordinary client has access to one prompt. [Score calculation](diagnostics/audit.jq) · [Aggregate](evidence/assignment.json)

[codex] Each native capture deployment used a 275-byte compact manifest and totaled 20,661,256 bytes. The original V4 manifest serialization is 304 bytes. Substituting only the new checkpoint hash in that serialization yields exactly **20,661,285 bytes per native endpoint**, the same size as the qualified 4388 count endpoint. In one ordinary-client replay per checkpoint, both manifest forms produced identical prefix and reply IDs, bytes, stop and all 33 state boundaries. The complete 178-row panel per arm used the compact serialization. [Byte-accounting and replay receipt](evidence/deployment.json)

[codex] The two fits took 807.642 and 808.306 seconds on one rented RTX 4090. The provider recorded 2,180 seconds from creation through teardown at USD 0.815 per hour, approximately USD 0.494 for the full unit. Wick verified the returned raw files before teardown. [Metering records](evidence/compute.json)

## Checks run at the head

[codex] The initial non-author review refused the training instrument because its planted optimizer used a much larger learning rate and omitted multistep causal credit. The replacement physical check ran the registered integer optimizer. On both planted histories the two earlier input tokens received nonzero gradients across 32 embedding words each, the pre-BOS and target tokens received zero, swapping the tail preserved carry and shift while changing gradients, and all four target-versus-rival margins improved. [Initial refusal](REVIEW-INITIAL.md) · [Independent review](FIT.md) · [Physical witness](evidence/finite.json)

[codex] All 534 ordinary replies matched an independent physical SM89 replay in original emitted IDs, stop, decoded bytes and every recorded carry and shift-history boundary. This verifies the registered observable state, writer and cold artifact path on the released rows. Internal route choices were not independently captured at each layer. [Capture and grading method](eval/README.md) · [Private restore verified for all 46 members](evidence/restore.json)

## Skills used

[codex] The native-space-cycle skill governed the checkpoint representation, signed update witness, byte-preserving artifact reload, and independent cold state comparison. [Native-space contract](../../../../../.agents/skills/native-space-cycle/SKILL.md)

## Still open

[codex] Requested, excluded and incidental references, factual negation, quotation and absence were not independently varied on these QuAC pairs. The D35 role panel and human 4338 supported/missing comparisons are separate sources. An exact answer on these histories would still require a disjoint transfer test before a milestone claim. [D35 role panel](../../written-state-count-model/codex-35/REPORT.md) · [Human answerability qualification](../../written-state-count-model/codex-4338/REPORT.md)

[codex] The next bounded experiment should keep the native trunk, writer and optimizer budget fixed, and compare the present per-history loss with a paired contrast during weight training. Require the target to gain against its same-pair rival on each history while maintaining a full-field margin against the strongest other cell. Use original and exchanged assignment controls and protect full-field ranks, first wrong tokens and exact EOS. Neither labels nor a second prompt are available to serving. Train-only margin movement can decide whether to pursue that mechanism; a new claim of transfer requires a separately frozen disjoint cohort. [Pre-registered failure branch](SHEET.md)

## Plain summary

[codex] Changing which answer belonged to which history changed millions of learned weights and changed what the ordinary client said. The correctly fitted checkpoint gave different first tokens to the two histories much more often. It never gave both histories their correct first token.
