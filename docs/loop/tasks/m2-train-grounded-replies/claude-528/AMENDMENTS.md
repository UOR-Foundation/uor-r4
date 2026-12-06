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

## Amendment 2 (6 Dec 2026, 20:30Z, after development trainings 2 to 4, before any recorded run)

Development results, attributes 0 to 11, core-word score (`dev2.census.jsonl` sha256 6b0fd5e6…, `devG.census.jsonl` 679278cc…). Trainings ran 37 to 86 s each on Wick under shared load.

| code | settings | held-out pairs first | k = 8: C2 | k = 8: C3 | mean | k = 12: C2 | k = 12: C3 | J over overdispersion |
|---|---|---|---|---|---|---|---|---|
| K0 | | | 12.5% | 13.1% | | 9.0% | 10.2% | -0.51 |
| K2 | counted, this stream | | 60.8% | 49.4% | 55.1% | 54.0% | 41.9% | 1.59 |
| M1 | defaults | 83.4% | 43.7% | 51.5% | 47.6% | 39.9% | 45.5% | 0.94 |
| M2 | top 32 | 85.6% | 43.0% | 49.2% | 46.1% | 39.2% | 44.1% | 0.84 |
| M3 | top 32, 3 epochs | 87.8% | 54.4% | 53.5% | 54.0% | 50.4% | 46.4% | 1.17 |
| M4 | top 32, 3 epochs, window 16 | 94.0% | 58.6% | 52.6% | 55.6% | 53.7% | 48.0% | 1.16 |
| G | GloVe 6B 300d, reference | | 86.1% | 72.2% | 79.2% | 84.0% | 64.7% | 1.64 |

Readers that never see the question: 11.8 to 12.6% at k = 8 for every M and G.

Negatives on the development set: no trained code beats counting on the same stream by more than a point (M4 55.6% against K2 55.1%), and the frequent-word fix alone (M2) changed nothing. The reference from a corpus about 80 times larger (GloVe, 6B words, counting with a least-squares fit, no softmax) is 24 points above both.

Frozen for the recorded run: **M = M4** (`--top 32 --epochs 3 --window 16`, vector file `dev4.vec` sha256 4297c581…, trained before any recorded attribute was scored; the trainer does not read the tables). S: the same settings with `--loss softmax`. Planted defect: the same settings on the shuffled stream (`--shuffle-stream 99`). G: `glove.6B.300d.txt` sha256 a12599d4…. All four development trainings are used; no further training is allowed.

## Amendment 3 (committed 6 Dec 2026 20:18:55Z, 21 seconds AFTER the recorded census ended; corrected by the REPORT's review)

The recorded census (20:17:53Z to 20:18:34Z) was sent without S once the softmax training had been refused, and ran before this amendment was committed. The same commit edited ORDER.md after the census: the reference line, the protocol line, the bar line, and it deleted the prediction "S within 5 points of M". Nothing in the census, its inputs or its bars for M changed.

- **The softmax reference S is dropped and its code removed.** CHARTER 3.2 bars softmax "anywhere", losses included, and the owner's direction lock says "not even for training". The ORDER carried S as an off-path reference on the coordinator's bound; that was my error to write into an ORDER. It was never run on the stream (the session on the owner's machine declined it, correctly). Before removal it ran only inside this tool's self-test on a planted stream. The trainer now has the hinge only. The recorded census has no S row.
- **Bootstrap over attributes** is computed by a new `boot` subcommand (reads the census file's per-attribute lines; 2,000 resamples). It was added after the recorded census; the census itself ran on the binary frozen before (sha256 fb3e7079…), which this commit does not change in what it measures.
- Clock: the times in the headings of amendments 1 and 2 run a few minutes ahead; the commit times are the record.
- Planted defect, training side: the frozen settings on the shuffled stream found 162,538 pairs (against 4,069,549) and held-out pairs first 12.1% before, 10.9% after (chance 11.1%).
