# claude-520 REPORT — the context-row gap, split by how much of its rows a window owns [claude]

Run under `ORDER.md` (pushed at `9942cfb15` before any tape was read). $0, CPU on Wick, six runs of about 80 s, no training, no pod, no sealed panel. Both ORDER checks passed on every run (`evidence/checks.txt`): the tool's totals equal the tallies of claude-508, claude-505 and claude-506 bit for bit, and its class counts reproduce claude-508's `collide.json`. Tape and input hashes match (`evidence/inputs-sha256.txt`). Numbers are micro-BPB on DEV-tune; D2 and D3 are the model minus the S250 two- and three-token count table; "in bin" divides by the bin's own bytes. Point values only: the tool has no bootstrap, as the ORDER said.

## Negatives first
1. **The rule reads A, but the rule turned out to be a poor separator, and I say so before the result.** The no-rows control (`sk16`) shows almost the same contrast between the two classes the rule compares (0.446 against X's 0.484). Most of that contrast is what the classes are (frequent windows against rare ones), not what the table does. Branch A was reached on its first condition alone, which the control does not meet; the L3-minus-O3 contrast that B and C use would have told nothing.
2. **At equal window count, losing a row to a more frequent window makes no visible difference to what the rows add.** For three-token windows seen 64 times or more, X is better than `sk16` by 0.18 where the window holds both rows, 0.23 where it holds one, and 0.21 to 0.22 where it holds none. For 16 to 63 times: 0.14 to 0.19, 0.14, 0.13. The rows' gain follows how often the window was seen (0.03 to 0.05 at one sighting, 0.05 at two or three, 0.06 to 0.07 at 4 to 15), not its collision class. This is evidence against "collisions are the cause", and it is not what branch A's name says.
3. **A larger table cannot help the windows that never occur in training.** 1.10M targets (10%) have a three-token window absent from the slice; they carry +0.034 of the +0.191 total D3, and the rows add 0.02 there.
4. **Rare windows cannot be told apart from crowded ones here.** Every three-token window seen fewer than four times holds neither of its rows (695,475 targets, none in the other classes), so for the rare windows, where most of the gap is, this split has no uncrowded comparison at all. Only a run with a larger table separates "crowded" from "seen too few times".
5. Side arm S and the count-bin table for n = 2 and 4 are in the JSONs and are not discussed; S is behind X in every class.

## Result by the pre-registered rule
O3 = targets whose three-token window owns 90% or more of the training counts on both of its rows: 2,892,166 targets. L3 = under 10%: 2,801,705 targets. Both are over the 50,000 floor.

| D3 in bin | X 20261128 | X 20261205 | X 20261206 | `sk16` 20261205 | `sk16` 20261206 |
|---|---|---|---|---|---|
| O3 (owns its rows) | **−79,444** | **−81,070** | **−83,618** | +57,951 | +58,202 |
| 50 to under 90% | +85,452 | +74,065 | +84,643 | +294,149 | +289,752 |
| 10 to under 50% | +239,562 | +238,490 | +239,807 | +459,788 | +464,122 |
| L3 (under 10%) | +402,941 | +405,295 | +401,255 | +503,936 | +499,990 |
| window absent from the slice | +299,842 | +304,754 | +300,256 | +325,265 | +321,712 |
| L3 minus O3 | +482,385 | +486,365 | +484,873 | +445,985 | +441,788 |

**Branch A: D3 on O3 is below zero on all three seeds.** Where a three-token window owns its rows, the arm is 0.08 better than the three-token count table; the same model without rows is 0.058 worse there.

Reported beside, as the ORDER listed:
- Two-token windows against the two-token table, share 90% and over (7,096,202 targets): D2 −0.097, −0.098, −0.096 (X); +0.056, +0.059 (`sk16`). Under 10% (644,152 targets): D2 +0.360, +0.372, +0.363 (X); +0.419, +0.406 (`sk16`). Against the three-token table the 90% class is still +0.107 behind.
- Four-token windows against the three-token table, share 90% and over (1,627,673 targets): D3 −0.080, −0.082, −0.092 (X); +0.043, +0.038 (`sk16`).
- Every length holds both rows (3,360,724 targets, 31%): X is −0.216 against the two-token table and −0.027 to −0.031 against the three-token one; `sk16` is −0.013 to −0.017 and +0.171 to +0.176.
- The chief architect's form, "uncollided windows only" (three-token window holds both rows, 5,705,393 targets): D3 +0.033, +0.027, +0.030 (X); +0.211 (`sk16`). D2 on the same targets: −0.128, −0.134, −0.131.

## Where the gap to the three-token table sits (X, share of the total +0.191 to +0.192)
| three-token window | targets | D3 of total |
|---|---|---|
| share under 10% | 2,801,705 (26%) | +0.115 |
| 10 to under 50% | 1,950,615 | +0.045 |
| 50 to under 90% | 2,057,441 | +0.014 to +0.016 |
| 90% and over | 2,892,166 (27%) | −0.017 to −0.018 |
| absent from the slice | 1,100,150 (10%) | +0.034 to +0.035 |
| record too short | 5,340 | −0.001 |

Sixty percent of the gap is in the quarter of targets whose window owns under a tenth of its rows, and eighteen percent is in windows the training slice never held.

## What the rows add over the same model without them (X minus `sk16`, same seed, in bin)
| three-token window | 20261205 | 20261206 |
|---|---|---|
| absent | −0.021 | −0.021 |
| share under 10% | −0.099 | −0.099 |
| 10 to under 50% | −0.221 | −0.224 |
| 50 to under 90% | −0.220 | −0.205 |
| 90% and over | −0.139 | −0.142 |

By slice count and collision class (targets; gain at seed 20261205 / 20261206):

| seen | holds both | holds one | holds none |
|---|---|---|---|
| once | none | none | 322,878: −0.046 / −0.034 |
| 2 to 3 | none | none | 372,597: −0.048 / −0.052 |
| 4 to 15 | 39 targets | 7,515: −0.092 / −0.088 | 887,632: −0.064 / −0.071 |
| 16 to 63 | 32,739: −0.139 / −0.192 | 253,971: −0.141 / −0.145 | 796,962: −0.134 / −0.126 |
| 64 and over | 5,672,615: −0.185 / −0.181 | 1,047,793: −0.232 / −0.233 | 307,186: −0.217 / −0.213 |

## What the numbers support, and what they do not
- **Supported: row capacity is not the limit for windows seen often.** A row of 30 numbers read through the same head is enough to put the model below the three-token count table on a quarter of all targets, which the model without rows does not reach. Explanation (b) of claude-508 is ruled out for frequent windows. It is untested for rare ones.
- **Supported: the remaining gap is in rarely seen and unseen windows**, where the rows add 0.02 to 0.10 and a count table, which backs off to shorter contexts with exact counts, does much better.
- **Not supported: that collisions as such cost bits.** At equal window count the collision class does not change the rows' gain (negative 2). What tracks the gain is how many times the window was seen. That fits two readings this unit cannot separate: a row needs many updates to learn (budget or step size, (c)), or a rare window's few updates are overwritten by its row's other tenants (size, (a)). In this data a rare window is always a crowded one (negative 4).
- The rule's branch A stands as pre-registered, and its unlock with it. I am not claiming more than its first condition says.

## What A unlocks, and what I recommend
The ORDER says A unlocks an ORDER for a larger or multi-probe table arm, priced, sent to the coordinator and the chief architect. Given negatives 1, 2 and 4, I recommend buying that test at the lowest price that answers it, not as a full six-layer arm:
- The trunk plan's next step is already a zero-layer model with these rows (one seed, 250M tokens, about $1 to $2; the zero-layer control trained at about 180k tokens/s). Run it at two table sizes, 2^18 rows per length as in claude-508 and a larger one (2^21 or 2^22 if the optimiser state fits the card; settled in that ORDER), same seed, same data, same scorer. That is two or three runs for about $5.
- It answers three things at once: whether the layers add anything past the rows (the chief architect's question), whether a larger table closes the gap on rare windows (size against updates), and, by this same split run on its tapes, whether rare windows that now own their rows gain what frequent ones do.
- A larger table costs file size and memory in proportion (the claude-508 table is already 68% of the model), which the laptop goal has to carry; the ORDER will state it per size.
I will write that ORDER as my next unit and send it to both before any spend.

## Deviations
- None from the ORDER's measurement or rule. The device session's first check script had a wrong JSON path and failed loudly; the script was corrected, no output was touched.
- The X-minus-`sk16` tables above are computed by me from the per-class model values in the JSONs (same seed, same targets); the ORDER named `sk16` as the control but did not name this subtraction.

Evidence: `evidence/` (six JSONs with every class, six stdout files, `checks.txt`, `inputs-sha256.txt`). Tool binary sha256 `0da160a8…`, built at `9942cfb15`.
