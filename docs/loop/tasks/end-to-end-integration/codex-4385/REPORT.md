# Paired source credit on ordinary question states

## What did not work

[codex] Every arm in this fit scored zero of 371 full-field TRAIN pairs. Giving the alternate answer direct credit improved the restricted two-site comparison by five pairs under correct labels and six under exchanged labels. The earlier run established the three stock baselines. [Preceding rank diagnostic](../codex-4384/REPORT.md)

[codex] A broad laptop CPU test command was started during preparation and preempted after five synthetic opposite-role-binding test functions ran in memory. The tests used no real corpus or 4385 weights and provide no evidence for the fit. The first staged build lacked a compile-time input. The retry used a stale dependency build and failed before producing a usable adapter. A clean source extraction and fresh target directory produced the executable that passed the instruction audit and ran on the 4090.

[codex] The first grader deployment lacked the stock hash list. Supplying that file on Wick allowed grading to complete on the unchanged device return.

## What changed

[codex] The native integer margin can select the designated competing original occurrence during training. That occurrence supplies the current loss, signed gate credit and proposal loss. The complete causal field contributes to the global credit shift and stays eligible at inference. The rank scorer reopens the 12,297-byte serialized Q31 head and compares every eligible occurrence with the stock serving image and an independent rank stream. The four fit arms share the same V3 carries, original occurrences, initial reader, 123 disjoint pairs, two passes, 492 opportunities, margin 256 and step shift 8. The frozen head provides a fifth reference. [Order](ORDER.md) · [Preregistration](SHEET.md)

## Measurements

[codex] The factorial ranks 37,624 eligible original occurrences per head across 287 positive TRAIN questions, 86 passages and 18 components. The two newly ranked heads contribute 75,248 distances. The three stock heads contribute 112,872 previously verified distances after exact stock reproduction. All 1,435 cold top choices agree with the rank stream. The 371 overlapping pairs reuse questions, so pair differences are descriptive.

| Measurement | Stock aligned | Stock exchanged | Designated aligned | Designated exchanged | Frozen |
|---|---:|---:|---:|---:|---:|
| Accepted updates out of 492 | 485 | 484 | 237 | 255 | — |
| Strict both own / both partner | 14 / 16 | 12 / 17 | 19 / 12 | 18 / 10 | 19 / 17 |
| Static at first / second start | 175 / 166 | 177 / 165 | 180 / 160 | 183 / 160 | 181 / 154 |
| Pairs with one / two tied sides | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Full field both own / one own / neither own | 0 / 9 / 362 | 0 / 8 / 363 | 0 / 7 / 364 | 0 / 7 / 364 | 0 / 4 / 367 |
| Full-field winner changes / stays fixed | 181 / 190 | 175 / 196 | 186 / 185 | 186 / 185 | 181 / 190 |
| Pair-side full-field median own / partner rank | 59 / 61 | 60 / 61 | 72 / 70 | 72 / 72 | 75 / 73 |
| Unique-question median own rank | 58 | 59 | 71 | 71 | 73 |
| Unique-question correct global source out of 287 | 4 | 3 | 3 | 3 | 1 |
| Zero / one / two third-site wins on strict both-own pairs | 0 / 0 / 14 | 0 / 0 / 12 | 0 / 0 / 19 | 0 / 0 / 18 | 0 / 0 / 19 |
| Winning third sites in passage / question on those pairs | 27 / 1 | 22 / 2 | 35 / 3 | 28 / 8 | 29 / 9 |

[codex] Every third-site winner on a strict both-own pair was strictly closer than the own start. No head had a tied top distance or a full-field both-partner pair. Strict and native two-site classifications agree. Grading verified all 984 designated rival identities. The 237 and 255 accepted proposals changed 202,469 and 222,092 gate words in aggregate, counting words again when a later update changed them. Equal opportunity count leaves the observed acceptance counts free to differ. [Aggregate](evidence/ranks.json) · [Stock acceptance](../codex-4383/REPORT.md)

| Comparison on strict both-own pairs | Recovered | Retained | Lost | Net |
|---|---:|---:|---:|---:|
| Designated aligned relative to stock aligned | 15 | 4 | 10 | +5 |
| Designated exchanged relative to stock exchanged | 14 | 4 | 8 | +6 |
| Designated aligned relative to designated exchanged | 5 | 14 | 4 | +1 |
| Stock aligned relative to stock exchanged | 6 | 8 | 4 | +2 |
| Designated aligned relative to frozen | 8 | 11 | 8 | 0 |
| Designated exchanged relative to frozen | 7 | 11 | 8 | −1 |

[codex] The label-by-policy difference of differences is (19 − 14) − (18 − 12) = −1 pair (−0.27 percentage points). The comparison against stock aligned gains 1.35 points. The comparison against designated exchanged gains 0.27 points.

| TRAIN stratum | Pairs | Strict both-own counts in arm order above |
|---|---:|---:|
| Matched fitting schedule | 123 | 8 / 7 / 8 / 8 / 8 |
| Outside the matched schedule | 248 | 6 / 5 / 11 / 10 / 11 |
| Both questions scheduled | 270 | 13 / 10 / 16 / 14 / 14 |
| Exactly one unscheduled question | 101 | 1 / 2 / 3 / 4 / 5 |
| Both questions unscheduled | 0 | 0 / 0 / 0 / 0 / 0 |
| Same opening token ID at distinct original starts | 9 | 0 / 0 / 0 / 0 / 0 |

[codex] Full-field both-own was zero throughout. On the 246 scheduled unique questions, correct global sources totaled 4/3/3/3/1 in the table’s arm order. Every arm scored 0/41 on the unscheduled questions, which reused passages from fitting.

[codex] Pair `5e6c538f71985cb71a2eccda29587c050ed945971a382ca463b255b728ff7f77` has one unscheduled question and original starts at indices 4 and 56. Stock aligned and designated exchanged both picked index 4 on both questions in the restricted comparison. Designated aligned recovered the switch against both, and frozen also switched. The designated-aligned own starts ranked 12th and 16th in the full field, where third passage sites 19 and 67 won.

[codex] As an exploratory check, sum the two prompts’ partner-distance minus own-distance margins. A positive sum means the wording moved relative preference toward the requested source across the swap. The counts were 195 stock aligned, 184 stock exchanged, 195 designated aligned, 186 designated exchanged and 192 frozen. In designated aligned, 176 of the 195 positive-motion pairs still picked the same answer on both questions. The relative margin can move in the correct direction while remaining too small to change the preferred address. [Exploratory margin motion](evidence/margin-motion.json)

## Decision under the preregistration

[codex] Designated aligned cleared the registered restricted TRAIN threshold by beating stock aligned 19 to 14 and designated exchanged 19 to 18, with recovered pairs in both comparisons. Frozen also achieved 19. The interaction was negative because designated credit added six wins under exchanged labels and five under aligned labels. The scheduled matched subset was flat against both designated exchanged and stock aligned. The restricted result supports a diagnostic of competing-source credit that preserves properly switched pairs. The full-field bar for proceeding to held transfer was unmet. A serving change or a claim of question-conditioned source selection across the full field would exceed this result.

## Checks run at the head

[codex] The independent FIT preceded release. The leased NVIDIA RTX 4090 (sm89, driver 580.95.05) passed both planted same-ID answer directions, each with hinge loss falling from 768 to zero, a distinct closer third-site rival and preserved full-field credit scaling. The control verified 12 invalid-ordinal and six wrong-source refusals. The separate rank control passed 18 windows, 90 exact distances, 15 original-position checks and three distinct gate windows. The full fit required physical/portable agreement on each update and every saved gate byte. All nine stock replay hashes passed, including the complete step log, both pass-one and both final fitted heads, frozen head and all three cold score streams. The frozen cold streams matched across policies. [FIT](FIT.md) · [Release](GO.json)

[codex] Stock and designated two-arm fits took 5.11 and 4.98 seconds wall time. Stock frozen/aligned/exchanged cold scores took 1.53/1.56/1.52 seconds. Designated frozen/aligned/exchanged cold scores took 1.54/1.58/1.53 seconds. Independent designated rank replay took 1.87 seconds per head. These measured phases total 23.09 seconds, excluding setup, finite controls and transfer. The rental ledger recorded 120 seconds at USD 0.869/hour, equivalent to USD 0.02897 before provider adjustments.

[codex] The returned device phase exited zero. The Wick grader verified the device result, input, measured-member and stock replay hashes before joining labels. The checked-in aggregate SHA-256 is `c4b7bafc7d567eae68152915eb38eb263d0258e0c0347a996bcaf84079d7a138`. The per-pair ranks and transitions pins are `c9a3e242978b532ff0b3b89eb400785641d8fc95db087e8907287042173b288c` and `8cca4f23fd5cbc065dd79a23c863a9ac8bac4d7ca3ff6acece689e0f2d7f9df4`. [Aggregate](evidence/ranks.json)

## Skills used

[codex] The native-space-cycle contract defines original-address identity, lossless Q31 serialization and physical/portable replay. [Native-space contract](../../../../../.agents/skills/native-space-cycle/SKILL.md)

## Still open

[codex] The seven-component reserve stays sealed. A held transfer test, with false-admission controls, needs a separate release. This experiment uses positive single-turn TRAIN questions and scores source-start selection. Abstention, assistant-history behavior, extent, generated text, EOS and dialogue quality remain unmeasured here.

## Plain summary

[codex] Training against the other answer raised the two-answer switching count from 14 to 19 of 371, tying the frozen reader. The exchanged-label fit reached 18. Allowing every original occurrence eliminated every correct switch in every arm. Even when both labeled positions were ordered correctly, a different position won on each question.

[codex] All 75 files in the private result passed verification after a forced download. The stricter grader also verified the released device and executable hashes on the downloaded data. The complete grading inputs and outputs matched byte for byte. [Restore and regrade](RESTORE.md)
