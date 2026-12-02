# Spent TRAIN range readback

The edited-window restriction recovered **56 strict horizon pairs**, all from one-tie pairs in the unrestricted score. The invariant-text control recovered none. The 32 inverted horizon pairs stayed inverted, and the edited restriction recovered **zero first-role pairs**. The result isolates an effect of competing windows on two horizon wording families. All comparisons used the frozen excluded-family projections and supported medoids on spent TRAIN. [Prospective recipe](RECIPE.md) · [Independent FIT](../../audit/RANGES-FIT.md)

## Coverage and comparisons

Each axis issued 256 pairs, or 512 rows. The reducer reproduced both stored class distances on all 512 opening rows and all 512 release rows. The unrestricted aggregate also matched the original fold scorer. The 32 radio pairs on each axis have no qualifying physical witness. All 64 corresponding release rows stay missing across arms. The unrestricted opening still includes those rows.

Edited windows were available on 224 opening pairs and 224 horizon pairs. The invariant arm was unavailable on 16 of the 224 opening pairs, leaving **208 opening** and **224 horizon** pairs with all three comparisons. On each row, the edited and invariant arms scored the same number of window starts. Member counts differed on 80 fully matched role pairs and all 224 fully matched horizon pairs. The 128 role pairs with equal counts also had zero strict switches in every arm.

| Axis and matched cohort | Search | Both correct | Both inverted | Common winner | Both tie | One tie |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Opening, 208 pairs | Unrestricted | 0 | 0 | 188 | 20 | 0 |
| Opening, 208 pairs | Edited interval | 0 | 0 | 208 | 0 | 0 |
| Opening, 208 pairs | Invariant control | 0 | 8 | 152 | 48 | 0 |
| Horizon, 224 pairs | Unrestricted | 8 | 32 | 112 | 0 | 72 |
| Horizon, 224 pairs | Edited interval | 64 | 32 | 96 | 0 | 32 |
| Horizon, 224 pairs | Invariant control | 0 | 0 | 168 | 24 | 32 |

Over all 256 issued pairs, opening strict counts are 0/0/0 across unrestricted, edited and invariant arms. All 224 opening pairs with edited windows chose one common class on both rows. The edited arm had 32 missing opening pairs and the invariant arm had 48. Horizon strict counts over all 256 issued pairs are 8/64/0, with 32 missing in every arm. The edited horizon arm retained all eight previously strict pairs. Boxes accounts for 24 recovered pairs and introduction for 32. Leaves accounts for all 32 persistent inversions.

## Measured score changes

- **Introduction, `train-0-0-introduction-home-job`.** In yield/copy distance order, the expected-yield row moves from `[40,40]` unrestricted to `[48,52]` edited and `[44,40]` invariant. The expected-copy row has `[40,32]` unrestricted and edited, and `[40,40]` invariant. The width-three edited windows remove the tie on the yield member, and the control scores the same number of windows on each respective member.
- **Leaves, `train-1-0-leaves-job-home`.** The expected-yield row stays inverted at `[36,28]` under the edited restriction. The expected-copy row moves from `[32,36]` to `[32,40]` and stays inverted. The invariant arm chooses yield on both rows at `[36,48]`. These are conditional distance comparisons on the witnessed job-first source. The [saved physical replay](../FINDINGS.md) verifies the early EOS in the copy row's selected trajectory.
- **Reading, `train-0-0-reading-3`.** The two unrestricted home/job vectors are both `[32,40]`. Edited distances are `[52,44]` on the home-first row and `[60,44]` on the job-first row. The minimum switches to job on both rows, producing another common winner.

## Next test

For first role, test whether keeping the geometric window order through the directive is the missing distinction. Use source-witnessed TRAIN wording folds and a fixed budget of two distinct supports per role. Compare ordered pairs of windows with an order-permuted control using the same windows, dimensions, support budget and source reader. Require strict switches on both members of opposite-role pairs and paired stability when only the horizon changes, before checking the selected physical first copy. The edited-span oracle removed windows lying wholly outside the enclosing edit span and still chose one common class on every witnessed role pair, so narrowing a free minimum again has no supporting opening result. Source ambiguity remains a separate reader outcome.

For remaining action, the recovery supports testing a serving-available geometric cue for the ending region against a matched invariant-region control. Keep leaves as the inversion slice and preserve all source-missing rows. The measured edit bounds came from both paired prompts, and each enclosing bound can include shared token islands. The 56 recovered pairs establish a sensitivity of the stored scores on spent wordings.

## Wick evidence

The immutable spent output is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-instruction-admission-phase/diagnosis-ranges-spent-v1`. The Wick RTX 4090 reduction completed in 0.15 seconds wall time under the shared GPU lock.

| File | SHA-256 |
| --- | --- |
| `SHA256SUMS` | `90b1f8d9c61811d763630f7451852f8f275642b44349b84bab17f44f4e2bcdc1` |
| `summary.json` | `60fc931e2460d219746ff8547a40207827827538f7da13f2d22ff96a10997504` |
| `reduction.tsv` | `3f0c324c9b68bd2f3a25e997164ea56e0cd1f2af95f92e95d049ff2793f8f5bc` |
| Reducer, sibling `diagnosis-ranges-build-v2/reduce` | `46136ee7a0f4b1cebe3d96dfad44b3ba7e01ef43d8a2d0ee0dffd41f119a6a1a` |
| Finite receipt, sibling `diagnosis-ranges-finite-v2/SHA256SUMS` | `a909af7a2237abae48bf92cd367c5f44e524b3372296e0ce7fa42ef531ca508e` |
