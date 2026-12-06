# claude-528 amendments [claude]

## Amendment 1 (6 Dec 2026, 20:20Z, after development training 1, before any recorded run)

Leak check (`leak.json` sha256 0519b96d…): no ask wording and statement frame of the same recorded attribute within 512 words (paired_rec 0; paired_dev 1, attribute 1). Statement frames found alone: 36 of 755 recorded (141 occurrences), ask wordings 3 of 3,204 (11 occurrences). The stream is not contaminated by the rule in the ORDER.

Development training 1 (defaults, 17.95 s on Wick, 5,086,682 pairs, vocabulary 91,419). Held-out pointer pairs, positive first among 8 negatives: 51.6% before, 83.4% after. Census on attributes 0 to 11, core-word score:

| code | k = 8: C2 | k = 8: C3 | k = 12: C2 | k = 12: C3 | J over overdispersion |
|---|---|---|---|---|---|
| K0 | 12.5% | 13.1% | 9.0% | 10.2% | -0.51 |
| K2 | 60.8% | 49.4% | 54.0% | 41.9% | 1.59 |
| K2w | 62.7% | 49.8% | 53.9% | 42.1% | 1.37 |
| M (dev1) | 43.7% | 51.5% | 39.9% | 45.5% | 0.94 |

M is below counting on C2 and level on C3.

Defect found: 69 of the 397 census words are among the 256 most frequent words of the stream ("dog" is rank 248), so they got no vector and kept K0's code (73 fallbacks in all). Counted codes have no such gap: K2 leaves the frequent words out as neighbours only. This handicaps M and is a design error of mine in the ORDER.

Change, within the cap of 4 trainings: the three remaining development trainings all leave out only the 32 most frequent words (`--top 32`) and are fixed here before they run:
- dev2: `--top 32`.
- dev3: `--top 32 --epochs 3`.
- dev4: `--top 32 --epochs 3 --window 16`.
The margin 0.2 variant is dropped. Choice among dev1 to dev4 by the mean of C2 and C3 at k = 8 on attributes 0 to 11, as ordered. The census itself (`--top 256` for counted codes) is unchanged.

The train record prints `min_gap` 16; the gap in force is 17 (never less than twice the window plus one).
