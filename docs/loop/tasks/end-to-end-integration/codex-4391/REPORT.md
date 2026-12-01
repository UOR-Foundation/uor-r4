# [codex] Correctly paired updates recover two more first tokens and zero paired openings

## What did not work

[codex] The registered weight update missed its TRAIN gate. The correctly paired checkpoint selected both required openings on **0/89** same-question QuAC pairs and generated **0/178** exact replies through natural EOS. Frozen, exchanged, and both previous fits also scored zero on these criteria. On the 88 pairs without a verbatim earlier assistant answer, the correctly paired fit scored **0/88** strict pairs and **0/176** exact replies. This ends this loss configuration. Protected evaluation remains sealed. [Registered decision](SHEET.md) · [Cold grade](evidence/grade.json)

## What changed

[codex] We trained two complete D512/L10 integer checkpoints from the same frozen weights. At the first output head that distinguishes the two answer IDs, the weaker history splits its available update between its partner and the strongest eligible third alternative. The other history retains the third-alternative update. One fit uses the original answer assignments and one exchanges them. Both received 89 optimizer updates, 178 supervised openings and 171,995 original prefix IDs. The writer, ordinary client, tokenizer, checkpoint representation and stopping rule were fixed. The correctly paired and exchanged fits changed 3,014,267 and 2,979,458 of 10,193,664 integer weights from the parent. The fitted checkpoints differ at 3,199,968 weights. [Training measurements](evidence/training.json) · [Physical finite and release](GO.md)

## Measurements

| [codex] Original assignment | Frozen | Previous correct fit | New correct fit | Previous exchanged fit | New exchanged fit |
|---|---:|---:|---:|---:|---:|
| Strict pairs with both openings correct, out of 89 | 0 | 0 | 0 | 0 | 0 |
| Correct first tokens, out of 178 | 1 | 2 | 4 | 4 | 2 |
| First error at offset 0 / offset 1 | 177 / 1 | 176 / 2 | 174 / 4 | 174 / 4 | 176 / 2 |
| Replies that reached natural EOS | 3 | 13 | 9 | 15 | 5 |
| Exact original-ID replies through natural EOS | 0 | 0 | 0 | 0 | 0 |

[codex] Relative to the previous correctly paired fit, two first errors moved from offset 0 to offset 1 and none moved earlier. Both recoveries replace standalone space (223) with the required opening ` A` (439). On row 96 the next token was 560 against required 68. On row 104 it was 969 against required 70. The other 176 error offsets stayed put, including 65 where the wrong token ID changed. Relative to frozen, four errors moved later and one earlier. All four recovered first tokens were 439. The exchanged fit lost two former first-token successes relative to the previous exchanged fit. [Matched original IDs](evidence/comparisons.json) · [Same-offset changes](evidence/cross-fit.json)

[codex] The correct fit's first failed decision was the coarse vocabulary cell on 168/178 replies and the fine token within the selected cell on 6/178. A third eligible cell could defeat the target in all 168 coarse misses. Even with the desired coarse cell supplied for diagnosis, the target fine token ranked first on only 14/178. Restricted to the two human alternatives, the signed margin summed over the two histories favors the original pairing on 58/89 pairs, versus 46 frozen, 55 in the previous correctly paired fit and 31 in the new exchanged fit. Both sides prefer their own alternative on just four pairs in the new correct fit. None wins against the full field on both histories. The opening carry and shift hashes differ on all 89 pairs in all three current arms. The earlier passage and earlier assistant turns both differ, and prefix lengths differ on every pair. The causal text supporting the answer remains unidentified. [Writer diagnostics](evidence/assignment.json) · [Previous fit diagnostics](../codex-4390/evidence/assignment.json)

[codex] Only 91/178 references, including both sides of 27/89 pairs, fit within the 32 proposals with EOS. None of the 91 was exact. The complete native ordinary/SM89 comparison agreed on 534/534 releases over 17,264 recorded boundaries. Both sides agreed on prefix identity, output IDs, decoded bytes, termination and carry/shift hashes. Individual internal route/read addresses were unobserved. Each checkpoint occupies 20,395,588 bytes. [Cold grades](evidence/grade.json) · [Fit-to-fit length and error accounting](evidence/cross-fit.json)

[codex] Using the canonical deployment manifest, each new native endpoint and the existing count endpoint occupy exactly **20,661,285 bytes**. All 178 replies per native arm used the compact manifest, 29 bytes smaller. On a separate canonical-manifest replay of original row 1 per arm, all 32 IDs, bytes, cap stop and 33 recorded boundaries matched the compact deployment. The first verification attempt conflicted with a shell variable and a later comparison depended on JSON field order. The corrected checker compared named fields and the original retained traces; frozen, true and exchanged each ran once. This establishes the packaging comparison on those three replays. [Deployment and trace receipts](evidence/deployment.json) · [Count certificate for the same 89 conversations](../../written-state-count-model/codex-4389/REPORT.md)

[codex] The new fits took 998.363 and 994.287 seconds. The additional forward scoring consumed 183.205 and 182.504 seconds and 171,995 extra scored positions per arm. The previous fits took 807.642 and 808.306 seconds. The authorized fifth 4090 ran at USD 0.543704/hour. Its provider recorded 2,616 seconds of uptime, approximately USD 0.395 for compute. The controller released it after checksum verification of the Wick return. [Metering](evidence/compute.json)

## Checks run at the head

[codex] An independent reviewer checked the staged trainer before the measured physical release. The finite test exercised both weaker-side assignments, ties, third-site margins, source masking, warm-state isolation and three consecutive signed integer updates. Both complete training ledgers authenticated target histograms, original-ID schedules, startup score parity and checkpoint identities. A separate grader recomputed first wrong IDs from the self-fed output; a row-level audit reconciled 534 ordinary/device captures by original ID. The full three-checkpoint package and raw ledgers were read back on Wick ZFS. The private Hub object contains 1,286 bytes of aggregates and custody references and was force-downloaded at a pinned revision. [FIT](FIT.md) · [Finite receipt](evidence/finite.json) · [Restore instructions](RESTORE.md)

## Skills used

[codex] Native-space-cycle bound the integer carry, score, optimizer and cold replay to the same model representation. The complete stored weights were the inputs to the unchanged ordinary writer. The result applies to the recorded state boundaries and this one training exposure.

## Still open

[codex] The next registered question is whether the frozen state carries usable evidence from the passage, an earlier assistant turn, or both. Keep the transcript, role markers, final question, writer and weights fixed. Independently suppress carry and shift writes over the passage body and over earlier assistant content, then test both interventions and an identity control. Compare source-aligned windows with equal-length neutral windows in the same turn and measure recency effects. Require changes in the signed correct-answer margins against the partner and the strongest third rival, and report full-field openings and ordinary first errors alongside those margins. The passage-bearing first turn ends 62–291 IDs before the answer, while the most recent assistant content ends 16–27 IDs before it. Earlier assistant content contains the gold first ID on 39/178 histories, so a raw comparison of whole-turn removals cannot isolate useful content. This diagnostic has not run. [Authenticated input census](evidence/role-census.json)

## Plain summary

[codex] The new weights recovered the same short opening on two more conversations than the previous fit. Every reply still failed by the second token, and the stock writer usually lost at its first vocabulary decision. Test whether the earlier context influences that decision in the correct direction before spending another GPU run on a different opening loss.
