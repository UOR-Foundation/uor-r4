# [codex] Whole-answer training teaches a common opening and a stop, with zero exact pairs

## What did not work

[codex] Both fits miss the registered TRAIN gate. All three checkpoints scored **0/8 exact pairs and 0/16 exact replies through natural EOS** on the original assignment. The exchanged assignment also had zero complete replies in every arm. Normalization recovered none. Both fitted checkpoints emitted the same two initial original IDs, 287 then 772 (the text “ The C”), across **all 32 fitted-arm replies**. Every reference fit the 32-proposal budget. [Cold grade](evidence/grade.json) · [Matched first errors](evidence/paired-errors.json)

## What changed

[codex] Wick's RTX 4090 passed the planted physical finite check. From identical initial conditions, changing an interior target while withholding it from the next input changed 12 gradient words and four actual weight words, with identical carry and shift. Each fitted D512/L10 checkpoint then received 128 two-history updates, 6,448 answer targets including 256 EOS, and 259,152 causal inputs. The two arms used the same parent, native integer optimizer, target multiplicities and budget. The correctly paired fit changed 6,373,193 of 10,193,664 weights, the exchanged fit changed 6,372,320, and they differ from each other in 5,520,463. Their measured fit times were 1,270.173 and 1,435.982 seconds, **45.1 minutes combined**, at zero rental cost. The unchanged ordinary client and independent physical replay agreed on all 48 cold releases for prefix, emitted IDs, decoded bytes, stop and recorded state boundaries. No held or protected test ran. [Fit](FIT.md) · [Physical GO](GO.md) · [Full training receipt](evidence/training.json) · [Registered experiment](SHEET.md)

## Measurements

| [codex] Original references | Frozen | Correct full answers | Exchanged full answers |
|---|---:|---:|---:|
| First wrong at position 0 / 1 | 16 / 0 | 14 / 2 | 14 / 2 |
| Natural EOS / hit the cap | 0 / 16 | 7 / 9 | 6 / 10 |
| Correct teacher-forced predictions out of 403 | 54 | 81 | 78 |
| Correct teacher-forced interior predictions out of 371 | 50 | 72 | 69 |
| Correct teacher-forced EOS out of 16 | 4 | 7 | 7 |
| Entire reference correct under teacher forcing, out of 16 | 0 | 0 | 0 |

[codex] The first error moved one token later only on rows 8 and 80, in both fitted arms. Both got the expected “ The” and then chose “ C”. Row 8 required “ in” (315) and row 80 required “ com” (845). The other 14 still failed at entry. On the partner references, teacher forcing produced 56/403 frozen, 79/403 correctly paired and 80/403 exchanged. Cold and teacher predictions agreed through the first divergent token under identical preceding original IDs. Supplying each correct answer prefix therefore still leaves most next tokens wrong. [Teacher grade](evidence/teacher.json)

[codex] The checkpoints did eventually diverge between histories. The frozen checkpoint produced four identical full generated pairs. The correctly paired fit produced zero identical full pairs, and the exchanged fit produced two. Because those later differences did not recover a complete target, this establishes prompt sensitivity at the output without establishing that the model used the intended article evidence.

## Reading the replies

[codex] The 16 selected source dialogues all end with “Are there any other interesting aspects about this article?” Different grounded answers could satisfy that request. Before inspecting fitted outputs, we reserved pairs 6 and 60. An independent Codex reviewer read the full dialogues and all 12 generated responses with per-dialogue randomized checkpoint identities hidden. It found **0/12 intelligible new details supported by the supplied article**, 0/12 answers that repeated an earlier assistant answer, and 0/12 plausible alternate answers. This was a four-conversation qualitative sample rated by one agent. Row 7's correctly paired answer, “ The Convert programmes.”, stopped naturally but identified no such programme in the supplied article about Owens. Other responses included fragments of unrelated mathematics or code. The private blind packet and assignment key are in the verified Wick archive. [Question census](evidence/question-diversity.json) · [Sampling decision](READY.md)

## Checks run at the head

[codex] The raw cold inventories passed their seals, both backend rows matched on every conversation, and an independent reader recomputed the first wrong IDs from the streams. The teacher checker verified predictions while the preceding history agreed. The archive was uncompressed and its member inventories checked. The FIT source inventory pinned the previous finite module. We recovered both exact versions and confirmed that the deployed version adds the stricter label-only control. The historical pre-run provenance discrepancy and its retrospective review are documented in the [source reconciliation](FIT-RECONCILIATION.md). The FIT identifies the preregistered ORDER text in commit 7c7bbe7f7. The subsequent addition of lab and item front matter preserves that text.

## Skills used

[codex] The native-space-cycle skill guided the shared-operator and cold-replay checks. Both checkpoint inventories and all 48 capture rows were verified on Wick. The private Hub object was force-downloaded by revision and matched its original SHA-256. [Opening ID frequencies](evidence/openings.json) · [Restore both records](RESTORE.md)

## Still open

[codex] Close this objective, update budget and parent combination at its negative gate. Training every target changed output, increased natural stopping, and improved prediction when the reply prefix was supplied. The identical two-token opening in both learned assignments and zero complete answers give no basis to advance to a transfer run or increase scale. The frozen equal-byte count table also cannot distinguish the two openings on any of these eight pairs, as certified for the whole 89-pair roster. No new count fit or actual client count score was measured in this unit. [Equal-byte count certificate](../../written-state-count-model/codex-4389/REPORT.md)

[codex] The next causal question is whether changing prior evidence moves the **answer-specific scores in the correct direction** in these frozen weights. Use determinate questions; vary supporting passage and earlier assistant evidence independently, preserve the final question and matched nuisance text, and read both the full-field output and correct-vs-rival scores at the first content decision. If the upstream state carries the relevant fact while the writer keeps choosing the common opening, the repair belongs at the state-to-token read. If the relevant distinction is already lost in recurrent state, test evidence retention or verified geometric memory first. New punctuation rules would not distinguish these cases.

## Plain summary

[codex] The weights learned to begin with the same two tokens and to end more replies. They still could not complete either side of a question pair from its history. The next experiment must establish whether changing the evidence changes the score of the answer it supports.
