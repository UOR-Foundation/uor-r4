# [codex] Crossed supervision changes factual answers on TRAIN and fails both held tests

## What did not work

[codex] Teaching both factual assignments changed which answers the model got right on the training passages. It did not improve the number of complete training pairs or produce a single correct held reply. Crossing the facts raised complete reversed TRAIN answers from 1/12 to 6/12 and lowered original TRAIN answers from 11/12 to 3/12. Each fitted checkpoint completed one pair, on different wordings of the city-rank question. None of the three checkpoints simultaneously answered both questions correctly under both assignments for any of the 14 passage/wording groups. M2 remains open. [Ordinary results](evidence/ordinary.json)

## What changed

[codex] The banded V4 parent and ordinary writer are the same as unit 4407. Each fitted arm could update only the existing coarse centroid and fine readout rows. In the single arm each question always has its original answer. In the crossed arm each question takes both of the passage's answers, depending on the facts. No answer source, candidate shortlist, template or stop decision is supplied to the free client. Each arm used the same 108 ordered original target IDs, with 24 EOS targets, over 256 sweeps. The three checkpoints are 21,734,468 bytes each. The total exposure was 27,648 supervised IDs per fit. [Order](ORDER.md) · [Run registration](SHEET.md) · [FIT](FIT.md)

[codex] The two rank answers have different token lengths. Over a sweep the two rank questions receive 12 and 24 target IDs in the single arm versus 18 and 18 in the crossed arm. The date questions receive 36 each in both arms. Logical question presentations, summed answer-block ordinal per question and the global target-ID sequence match across arms. There is a residual two-position shift in the summed token start for each rank question in opposite directions. Comparing the complete fitted systems measures the effect of this supervision schedule. [Training assembly](panel/README.md)

[codex] Independent editors supplied new wording for two previously opened source passages and wrote two new synthetic passages using the same four familiar values. Each fixed-question pair changes only the two value mentions. Each passage-and-wording group also tests the other question, requiring four complete replies per group. The first original-ID difference between the national ranks is at index 0. The years share three IDs, including the leading space, and first differ at index 3. The 32 unrelated guard histories are intentionally reused. [Held construction](held/README.md)

## Measurements

| [codex] Checkpoint | Original TRAIN exact /12 | Reversed TRAIN exact /12 | Both TRAIN answers exact /12 pairs | Both held answers exact, known passages /8 pairs | Both held answers exact, new passages /8 pairs |
|---|---:|---:|---:|---:|---:|
| Frozen | 0 | 0 | 0 | 0 | 0 |
| Single assignment | 11 | 1 | 1 | 0 | 0 |
| Crossed assignments | 3 | 6 | 1 | 0 | 0 |

[codex] The two fitted arms both missed all 32 individual held replies. On the 16 new-wording replies for known passages, the crossed model’s first wrong original ID was at offset 0 on 13 replies, offset 2 on one, and offset 3 on two. On the 16 fresh-passage replies, 11 failed at offset 0, one at 1, one at 2, two at 3 and one at 5. In both held cohorts, 14 first errors occurred at the coarse election and two at the fine election. All arms scored zero held pairs through the first distinguishing ID. Both fits changed all 32 unrelated guard replies. Natural EOS occurred 6/32 frozen, 17/32 single and 14/32 crossed. No human prose rating was obtained. [Elections at actual first errors](evidence/elections.json) · [Free outcomes](evidence/ordinary.json)

[codex] On the shared 108 TRAIN positions with the true preceding IDs supplied, frozen won 14, single won 83 and crossed won 92. Evaluated just on the 54 reversed positions, single won 30 and crossed won 47. Original-position wins fell from 53 to 45. At the end of training, the single arm had strict two-head wins on 106/108 presentations of its own original-only training schedule; its score of 83/108 instead uses the shared panel containing both assignments. The crossed schedule and shared TRAIN panel cover the same positions. Crossed ended at 92/108 strict wins and peaked at 99/108. With reference prefixes on held questions, single and crossed won respectively 35 and 41 of 72 supported IDs on each held panel. None of these conditional counts substitutes for a free reply. [Fit](evidence/fit.json) · [Matched TRAIN readback](evidence/fit-diagnosis.json)

[codex] The crossed arm had 15 incomplete TRAIN replies. Eleven lost the very first ID in the coarse election. Four reached the first differing date digit at offset 3. All four selected the right coarse group but lost the fine election to the opposite factual digit, token 25 versus 27, by 2, 5, 33 or 164 Q15 score units. No tied scores or exact competing-label feature collisions accounted for these observed TRAIN losses. The four fine misses and the eleven opening misses call for different measurements. [Exact first-loss readback](fit/README.md)

[codex] A supplementary readback asks whether changing the facts produces the same feature change under both questions. It uses the coarse head for ranks (two different token groups) and the fine head for years (both digits are in group 2). At the first distinguishing ID, the two question-specific fact changes differed in 1,023–1,024 of 1,024 coordinates in the applicable head in all 14 groups. The two changes had opposite signs in 459–561 coordinates. This rules out exact additivity on these inputs. It establishes neither a consistently decodable semantic binding across passages nor sufficiency of the present linear score rows. [Signed comparison and assumptions](interaction/README.md) · [Measured differences](evidence/interaction.json)

## Checks run at the head

[codex] Regenerated TRAIN and held packets from their pinned sources and regraded cold from the ordinary captures. The perfect, immediate-EOS, opposite-fact and fact-invariant evaluator controls separated all 28 pairs. An independent question-blind control could get half the single-question pairs right and still failed every four-reply group. The shared grader refactor reproduced the complete prior 4407 grade and prior election summary byte for byte. The ordinary client generated 264 replies from the three full checkpoints. Independent stock CUDA replay agreed at all 6,054 state boundaries. The owned Wick RTX 4090 ran from 11:35:22 to 11:43:22 UTC, including about four seconds for both fits. No rental. Fresh ZFS extraction verified all 6,486 files in the 315,300,220-byte raw study archive. The public results summary was checksum-verified by download at its private store revision. [Replay](evidence/parity.json) · [ZFS custody](evidence/restore.json) · [Summary readback](evidence/summary-store.json)

## Skills used

[codex] Native-space-cycle guided the fixed native checkpoint, integer weight updates, training/serving state, same-prefix feature checks and independent cold comparison. Only the existing native output rows and dependent checksum could change in this trial.

## Still open

[codex] Move the next trainable component upstream of the two output elections. The final V4 layer already uses its carry-conditioned query to select learned product-key memory (PKM) rows during ordinary training and decode. This is a learned parameter table; it does not record the address of an original user token. Keep the crossed checkpoint, ordinary writer and earlier recurrent layers fixed. First demonstrate that an optimizer allowlist really changes only the final layer’s PKM keys/values, that selected rows receive nonzero effective integer updates, and that cold train/serve choices agree. Then compare this read against a frozen control and matched extra output-head training at equal exposure. Use the same crossed TRAIN pairs and a new sealed passage/wording panel. Require both requested slots under both fact assignments before claiming a binding improvement. If only reference-prefix scores move, keep the mechanism unqualified. No speed, general QA, exact retrieval or product-memory claim follows from this trial. [Native V4 product-key read at the pinned implementation](https://github.com/R4-Laboratories/uor-r4/blob/814b5012eee76def3496ff8a497fef5aa4d53c0e/crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs#L1106)

## Plain summary

[codex] Changing the facts during training taught the weights some reversed answers. It also cost them answers they previously got right. The model still failed every fresh reply. The next comparison should train how the model reads the fact-conditioned state and check it through the ordinary client.
