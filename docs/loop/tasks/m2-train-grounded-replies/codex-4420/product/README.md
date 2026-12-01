# One legal ordinal substitution per bank

Unit 4420 posthoc static arithmetic on 141 recorded FIT prefixes for articles 2 and 7, with each of the two frozen masked-trained writer banks. Each prefix independently permits a different substitution in each of the four transport banks. The native Q48 count prior stays fixed at the recorded prefix. The search does not establish a single shared table, and it does not follow the new history after an alternative token wins.

The canonical opening ID 427 stays unreachable for both supported article 7 turns and both seeds. For seed 441601, neither supported article 7 opening has any byte-compatible winner. For seed 441600, only ID 340 can win compatibly at those openings, with 3 bank edits on the original and 4 on the constructed edit. Both canonical article 7 supported tapes for seed 441600 also have an unreachable EOS at offsets 23 and 16, respectively, on their recorded canonical histories.

The constructed supported article 2 opening ID 1155 requires exactly two bank edits on both seeds. The settings indices in bank order are `[29,0,0,799]` for 441600 (carry 33162) and `[27,0,489,0]` for 441601 (carry 30344). The second canonical ID 303 independently wins unchanged on both seeds. The first canonical barriers in this turn appear at offset 9 (ID 68) on 441600 and offset 6 (ID 2016) on 441601. At offset 9 only compatible ID 1000 wins, unchanged on both seeds.

| Seed | Winner condition | 0 edits | 1 edit | 2 edits | 3 edits | 4 edits | Unreachable |
|---|---|---:|---:|---:|---:|---:|---:|
| 441600 | Canonical | 67 | 15 | 21 | 8 | 9 | 21 |
| 441600 | Any byte-compatible ID | 69 | 17 | 27 | 16 | 8 | 4 |
| 441601 | Canonical | 70 | 13 | 13 | 18 | 2 | 25 |
| 441601 | Any byte-compatible ID | 71 | 19 | 21 | 13 | 1 | 16 |

See [aggregate.json](aggregate.json) for both articles, every turn’s first and second ID minima, and its first canonical and first any-compatible barrier. Offsets are zero-based. EOS is byte-compatible only at the terminal position. A compatible winner consumes a nonempty prefix of the remaining target bytes before EOS. A compatible winner at a later canonical prefix gives no continuation evidence for an earlier alternative segmentation.

## Method and checks

A substitution can reach at most 16 distinct carry roots within a bank. The sealed projection lists the baseline and all 240 substitutions in each bank. For a given prefix, retain cost 0 for the baseline root and one legal setting of cost 1 for each other reachable root. The projection checks every single substitution leaves the other three bank roots unchanged, and the transport computes each root bank-locally. This yields an exact Cartesian domain for the simultaneous edits under the sealed projection. At a partial carry, each candidate's prior plus its chosen-bank contribution plus the sum of remaining-bank column minima and maxima bounds its exact score. Discard candidates whose upper rank falls strictly below the best lower rank, ordering ties by lower original ID. When only one candidate survives, the unchanged remaining banks give the minimum-cost completion of that subtree. Branches whose incurred cost cannot improve any compatible candidate can also be skipped.

The runner checks the authentication manifests, verifies every A/B prefix join by its SHA-256 and target, checks carry and baseline score/winner against the sealed archived tape, and checks altered banks for all 135,360 single-edit projections. It compares every compatible ID's 0–1-edit minimum against direct full-vocabulary scoring on every prefix, rescoring each of the 381 reported witnesses. A separate exhaustive scan scores the full Cartesian domain from raw writer words and BFS addresses on all eight supported seed/article/variant openings. Its minimum costs and unreachable IDs agree with the bounded search. Three unit tests passed, including an exhaustive synthetic product check. The verified static readback took 6.74 seconds. No training, model forward, corpus access, or GPU dispatch was needed.

Run with `bash run.sh` from this directory. The authenticated projection inputs and full output stay outside version control. The Wick receipt at `/mnt/plexpool/uor-r4-corpus/runs/codex-4420-legal-product.Csgo9LQT` has manifest SHA-256 `163aa2ae089d4ed310e82c5fc47f42405658dae9623f2badb084a47e181c11f6`. Its 282-row `prefixes.jsonl` contains one minimum witness per compatible original ID, with SHA-256 `2cadfc3bc29a799e38f4b3b72432a70868ed730dee11b49fa22d5d8f76993251`.
