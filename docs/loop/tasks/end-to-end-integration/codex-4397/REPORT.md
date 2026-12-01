# [codex] The fixed hidden-state reader follows the most recent color, then chooses blue

## What did not work

[codex] At the ordinary answer boundary, the trained distance reader selected blue on all 64 challenge conversations. It scored 0/32 paired changes against a last-fact control that scored 16/32. The ordinary frozen model produced 0/64 correct first tokens, 0/64 exact replies through EOS and 0/64 natural stops within eight proposals. Its first error was at offset zero in every case. It opened with a space (223) in 40 cases and “ The” (287) in 24. Expected IDs were 677 for red and 924 for blue. Neither the reader nor the model qualifies for promotion. [Native replies](evidence/native-replies.json) · [Final-boundary grading](evidence/full.grade.json)

## What changed

[codex] We used the correctly paired 4395 checkpoint without changing its weights. Calibration used Maya and Oscar. The blind challenge used Nina and Victor with different fact, correction and question wording. Both splits crossed requested person, order of the two current facts, distance to the answer, requested and rival colors, and an earlier assistant claim. The current user named the requested person before either fact. On Wick's RTX 4090 we fitted two integer prototypes independently at each of three positions, using per-coordinate lower medians of 32 calibration rows per color. Held predictions used strict L1 distance and abstained on ties. The shipping writer ran separately on the complete histories. [Sheet](SHEET.md) · [Panel](panel/README.md) · [Physical reader](reader/README.md)

## Measurements

| [codex] Challenge state boundary | Distinct prefixes in 64 cells | Correct color | Both sides correct | Both correct when requested fact first / last | Agreed with last stated color |
|---|---:|---:|---:|---:|---:|
| Just consumed requested color | 24 | 64/64 | 32/32 | 16/16 and 16/16 | 64/64 |
| Period ending the second fact | 32 | 48/64 | 16/32 | 0/16 and 16/16 | 64/64 |
| Ordinary start of reply | 64 | 32/64 | 0/32 | 0/16 and 0/16 | 32/64 |

[codex] The first measurement uses the annotated requested position. The target color is the token just consumed. At the second boundary the reader recovered both sides exactly when the requested person was last. When the two people had different colors the reader was correct on 16/32 individual histories, compared with 32/32 when they matched. A rival-only change moved the prediction on 16/32 edges; an earlier-assistant-only change moved it on 0/32. Both subjects had identical counts. At the full boundary zero current, rival or prior changes flipped the reader's choice. Near/far yielded 16/16 and 16/16 paired wins at the requested cut, 8/16 and 8/16 after both facts, and zero in both at the full cut. The early near/far counts reuse identical prefixes. [Requested-token results](evidence/requested.grade.json) · [After both facts](evidence/both.grade.json) · [Final results](evidence/full.grade.json)

[codex] Swapping the prototype labels gave 0, 16 and 32 correct individual answers out of 64 across those three cuts. Equal prototypes abstained on 64/64 at each cut. The supplied-address scoring control read the right original token on 64/64 at each cut. This is a ceiling for scoring; only the ordinary full-history runs measure replies through EOS. No additional count fit or rental was used.

## Checks run at the head

[codex] The fixture verified all 384 role-file digests and all requested, rival and prior one-token changes. All six 64-row physical comparisons agreed on original proposals, stop and recorded carry/shift boundaries. Full-history serving and canonical replay additionally agreed on response bytes on both 64-row splits. The stock winner, first state and both stock candidate masses authenticated the observer; rounded masses do not independently prove all raw score bits. Locked host reader tests passed, including strict ties and extreme signed words. On Wick the planted GPU result matched the independent integer oracle. The three measured prediction tapes were sealed before challenge grading. Post-seal grading verified every median, distance and choice. The ZFS extraction passed the capture, panel and output inventories; the compact aggregate was read back from the private Hub at its pinned revision. [FIT](FIT.md) · [Prediction seal](evidence/blind-outputs.sha256) · [Archive receipt](evidence/restore.json)

## Skills used

[codex] The native-space-cycle skill guided the choice of actual native hidden words and the existing stock train/serve replay. The diagnostic used separate fixed-point prototypes and fed no selection back into the shipping writer.

## Still open

[codex] These results locate where one cross-wording decoder ceases to recover the requested color. They cannot establish that all information about the earlier person was erased or that a different decoder would fail. Subject and wording changed together between the two splits. The existing 4396 equal-byte count comparison remains scoped to its own roster.

[codex] Prioritize a change to trained native weights that rewards keeping the requested person associated with its value across an intervening person's fact. Use two ordinary questions about the same record, swap which person is requested, and change their values independently. Compare correct and exchanged training assignments with matched token exposures; keep a last-stated control, ordinary self-fed first token and EOS, and evaluate on new names and wording. Include legitimate omitted, excluded and nonasserted sources in the later retrieval gate before releasing a general copy mechanism. The current result gives no reason to fit another punctuation rule. The concurrent retention-band comparison remains a separate test on different weights.

## Plain summary

[codex] The color was easy to read at its own word. After both facts, the reader repeated the most recent color even when it belonged to the wrong person. When it was time to answer, the reader chose blue every time and the ordinary model began with a space or “ The”. The next useful change must improve person–value binding and produce a correct answer through the ordinary client.
