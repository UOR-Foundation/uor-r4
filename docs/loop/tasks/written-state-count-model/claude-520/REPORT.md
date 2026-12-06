# claude-520 REPORT — the context-row gap, split by how much of its rows a window owns [claude]

Run under `ORDER.md` (pushed at `9942cfb15` before any tape was read) and its Amendment 1 (pushed at `2b5c397e8`, after the first read; it corrects the tool, not the rule). $0, CPU on Wick, twelve runs of about 80 s, no training, no pod, no sealed panel. Numbers are micro-BPB on DEV-tune; D2 and D3 are the model minus the S250 two- and three-token count table; "in bin" divides by the bin's own bytes. X is claude-508's context-row model (three seeds); `sk16` is bet 3's same model without rows (two seeds), used as the control. Point values only: the tool has no bootstrap, as the ORDER said.

## Negatives first
1. **The first read used a wrong tool, and I had already sent its numbers on.** The two probes of a window length address the same block of 262,144 rows, but the tool, like claude-508's `collide` it copied, counted each probe's tenants apart. The fresh-context review of the first REPORT caught it. The tool now pools both probes on a row (Amendment 1, third unit test, shown red on the old index), all six tapes were re-run, and everything below is the pooled reading; the first reading is kept in `evidence/per-probe/` and shown beside. The branch did not change. The coordinator and the chief architect were told the first numbers were provisional within minutes.
2. **Erratum to claude-508.** Its collision fractions were per probe and so too low. Pooled, the share of DEV-tune positions whose two rows are both also held by a more frequent training window is **8.9% / 41.1% / 61.9%** for windows of two / three / four tokens (claude-508 said 5.6% / 35.1% / 57.3%).
3. **The rule reads A, but the rule's contrast is a poor separator.** The no-rows control shows almost the same difference between the two classes the rule compares (L3 minus O3: 0.49 for `sk16`, 0.50 for X). That contrast is mostly what the classes are (often-seen windows against rare ones), not what the table does. Branch A was reached on its first condition, the sign of D3 on O3, which the control does not meet; the contrast that B and C use would have told nothing.
4. **The split does not show that losing rows reduces what the rows add, and it cannot show the opposite either.** For three-token windows seen 64 times or more, X is better than `sk16` by 0.17 to 0.18 where the window holds both rows, 0.24 where it holds one, 0.22 to 0.23 where it holds none. Across counts the gain rises with sightings: 0.03 to 0.05 at one, 0.05 at two or three, 0.06 to 0.07 at 4 to 15, 0.13 at 16 to 63 (holds none). But this is not an equal-count comparison: "64 and over" is open-ended, the windows that hold both rows inside it are the most frequent ones, and the model without rows has much less to gain there (`sk16` D3 +0.177 against +0.425 and +0.523 for the collided classes). The only other bin with any "holds both" windows, 16 to 63, has 1,915 targets, under the ORDER's 10,000 floor, and its gain differs twofold between seeds. So the gain table neither clears collisions nor convicts them.
5. **Rare windows cannot be told apart from crowded ones in this data.** Every three-token window seen fewer than 16 times holds neither of its rows, apart from 98 targets (1,590,563 targets in "holds none", none in "holds both"), and of those seen 16 to 63 times only 1,915 targets hold both. Windows seen under 16 times carry +0.068 of the +0.191 gap (35%); with 16 to 63 it is +0.113 (59%). For that 59% there is no usable uncrowded comparison. Only a run with a larger table separates "crowded" from "seen too few times".
6. **A larger table cannot help windows that never occur in training.** 1,100,150 targets (10%) have a three-token window absent from the slice; they carry +0.034 of the +0.191 total D3, and the rows add 0.02 there.
7. **Side arm S** (rows addressed by carry signs) is behind X in every class of windows that occur in the slice, and slightly ahead of X where the three-token window is absent (2,868,660 against 2,878,810 to 2,883,722). Its other numbers are in the JSONs and are not discussed.

## Checks (all passed, `evidence/checks.txt`)
- Total model bits equal the claude-508 and claude-505 tallies, and total table bits equal claude-506's, bit for bit, in all twelve runs.
- First runs: class counts reproduce claude-508's `collide.json` in all 18 run-and-length pairs.
- Pooled runs: "no window" and "absent" counts equal the first runs'; "holds none" is at or above (872,005 / 3,339,524 / 3,625,848 against 507,947 / 2,687,255 / 3,126,369); the pooled binary with `--per-probe` reproduces the first JSON of seed 20261128 exactly apart from the added field.
- Tape and input hashes match claude-508's, claude-505's and claude-506's lists (`evidence/inputs-sha256.txt`). Binary sha256: pooled `70295865…`, first `0da160a8…`.

## Result by the pre-registered rule
O3 = targets whose three-token window owns 90% or more of the training counts on both of its rows: 2,247,082 targets. L3 = under 10%: 3,499,086 targets. Both are over the 50,000 floor.

| D3 in bin (three-token window) | targets | X 20261128 | X 20261205 | X 20261206 | `sk16` 20261205 | `sk16` 20261206 |
|---|---|---|---|---|---|---|
| O3: share 90% and over | 2,247,082 | **−113,653** | **−116,230** | **−118,801** | +13,263 | +14,643 |
| 50 to under 90% | 1,928,481 | +33,383 | +26,861 | +32,531 | +215,220 | +212,898 |
| 10 to under 50% | 2,027,278 | +180,498 | +175,303 | +181,090 | +415,570 | +417,413 |
| L3: under 10% | 3,499,086 | +387,157 | +388,583 | +385,368 | +507,367 | +503,791 |
| absent from the slice | 1,100,150 | +299,842 | +304,754 | +300,256 | +325,265 | +321,712 |
| L3 minus O3 | | +500,810 | +504,813 | +504,169 | +494,104 | +489,148 |

**Branch A: D3 on O3 is below zero on all three seeds.** Where a three-token window owns its rows, the arm is 0.11 to 0.12 better than the three-token count table; the same model without rows is 0.013 to 0.015 worse there. (First, per-probe reading: O3 2,892,166 targets, D3 −0.079, −0.081, −0.084; `sk16` +0.058. Also branch A.)

The chief architect's form, "uncollided windows only" (the three-token window holds both rows, 5,067,269 targets, 47%):

| | X 20261128 | X 20261205 | X 20261206 | `sk16` 20261205 | `sk16` 20261206 |
|---|---|---|---|---|---|
| against the three-token table (D3) | +7,402 | +413 | +4,349 | +177,232 | +177,248 |
| against the two-token table (D2) | −143,391 | −150,379 | −146,443 | +26,438 | +26,455 |

So on windows that hold both rows X **ties** the three-token table (0.000 to +0.007, behind by a hair on every seed) and is 0.14 to 0.15 ahead of the two-token one. It is ahead of the three-token table only on the stricter 90%-share class.

Reported beside, as the ORDER listed:
- Every length holds both rows (2,901,824 targets, 27%): X D3 −0.049, −0.050, −0.053 and D2 −0.226, −0.226, −0.229; `sk16` D3 +0.141, +0.135.
- Two-token windows, share 90% and over (5,894,545 targets): D2 −0.133, −0.135, −0.131 (X); +0.014, +0.017 (`sk16`). Against the three-token table that class is still +0.074 to +0.078 behind. Under 10% (1,015,532 targets): D2 +0.335, +0.343, +0.333 (X); +0.407, +0.396 (`sk16`).
- Four-token windows, share 90% and over (1,219,659 targets): D3 −0.103, −0.104, −0.120 (X); +0.004, −0.005 (`sk16`).
- By slice count, the three-token windows seen 64 times or more that hold both rows (5,065,354 targets) are at D3 +0.007, +0.000, +0.004; those that hold one row (1,236,894) at +0.188; those that hold none (725,346) at +0.296 to +0.300.

## Where the gap to the three-token table sits (X; the total D3 is +0.191 to +0.192)
| three-token window | targets | D3 of total |
|---|---|---|
| share under 10% | 3,499,086 (32%) | +0.136 to +0.138 |
| 10 to under 50% | 2,027,278 | +0.034 to +0.035 |
| 50 to under 90% | 1,928,481 | +0.005 to +0.006 |
| 90% and over | 2,247,082 (21%) | −0.018 to −0.019 |
| absent from the slice | 1,100,150 (10%) | +0.034 to +0.035 |
| record too short | 5,340 | −0.001 |

71 to 72% of the gap is in the third of targets whose window owns under a tenth of its rows, and 18% is in windows the training slice never held.

The same gap by how often the three-token window was seen in training (X, D3 of total): once to 15 times +0.068 to +0.069; 16 to 63 times +0.045; 64 times and over +0.043 to +0.046; absent +0.034 to +0.035. Inside "64 and over", nearly all of it (+0.043) is in the windows that lost one or both rows (D3 in bin +0.188 and +0.296 to +0.300), while those that hold both rows tie the table (+0.000 to +0.003 of the total).

## What the rows add over the same model without them (X minus `sk16`, same seed, in bin)
| three-token window | 20261205 | 20261206 |
|---|---|---|
| absent | −0.021 | −0.021 |
| share under 10% | −0.119 | −0.118 |
| 10 to under 50% | −0.240 | −0.236 |
| 50 to under 90% | −0.188 | −0.180 |
| 90% and over | −0.129 | −0.133 |

The rows add least where the window is absent, and less on O3 than in the middle classes: part of O3's lead over the table is that the model without rows is already close to the table there.

By slice count and collision class (targets: gain at seed 20261205 / 20261206):

| seen | holds both | holds one | holds none |
|---|---|---|---|
| once | none | none | 322,878: −0.046 / −0.034 |
| 2 to 3 | none | none | 372,597: −0.048 / −0.052 |
| 4 to 15 | none | 98 targets | 895,088: −0.065 / −0.071 |
| 16 to 63 | 1,915: −0.122 / −0.252 | 58,142: −0.166 / −0.166 | 1,023,615: −0.134 / −0.131 |
| 64 and over | 5,065,354: −0.177 / −0.173 | 1,236,894: −0.236 / −0.239 | 725,346: −0.226 / −0.222 |

## What the numbers support, and what they do not
- **Supported: on windows that own their rows, a row is enough.** On the 21% of targets in O3 the arm is below the three-token count table, and on the 47% whose window holds both rows it ties it; the model without rows does neither. Explanation (b) of claude-508, row capacity, is not what limits the arm on those windows. It is untested for rare windows, and "holds both" windows are still a hair behind the table.
- **Supported: the remaining gap is in windows that own little of their rows.** That is not the same as rare: 35% of the gap is in windows seen under 16 times, 24% in windows seen 16 to 63 times, 18% in unseen windows, and 22% in windows seen 64 times or more that lost a row to a still more frequent window. That last piece is the one place where a window is often seen and still behind, and it is the best single hint here that crowding costs bits; the control shows a like pattern without rows (negative 4), so it is a hint and not a finding.
- **Not settled: whether collisions as such cost bits.** Two readings fit and this unit cannot separate them (negatives 4 and 5): a row needs many updates to learn (budget or step size, (c)), or a rare window's few updates are overwritten by its row's other tenants (size, (a)). A rare window here is always a crowded one (negative 5).
- The rule's branch A stands as pre-registered, and its unlock with it. I claim no more than its first condition says.

## What A unlocks, and what is next
The ORDER says A unlocks an ORDER for a larger or multi-probe table arm, priced, sent to the coordinator and the chief architect. Given negatives 3, 4 and 5, I proposed buying that test at the lowest price that answers it, and both approved it (coordinator 11:59Z, chief architect 12:00Z, on the first reading; the pooled reading does not change the case): the trunk plan's zero-layer model with these rows, at two table sizes at the same seed (2^18 rows per length and 2^21 or 2^22), about $5 in all, with this split run on both tapes. The chief architect's decision table goes into that ORDER: zero-layer at 2^18 against X at 2^18 answers whether the layers add anything past the rows; zero-layer at 2^18 against the larger size answers size, with the gain on low-share windows that counts as "size is the cause" stated beforehand; a size gain earns exactly one layered run at the larger size; no gain closes size and leaves budget. The memory and bytes per token of the larger table are recorded there, since the laptop goal has to carry them. Nothing is spent before that ORDER is written and red-teamed.

## Deviations
- Amendment 1, after the first read (negative 1). The rule, classes, floor and branches are unchanged.
- ORDER check (2) was replaced by the Amendment's version for the pooled runs, since `collide.json` has the same defect.
- The X-minus-`sk16` tables are computed by me from the per-class model values in the JSONs (same seed, same targets); the ORDER named `sk16` as the control but did not name this subtraction.
- The device session's first check script had a wrong JSON path and failed loudly; the script was corrected, no output was touched.
- The planted-defect runs for the three unit tests were done in the cloud container and are described in the ORDER and Amendment; their output is not in `evidence/`.

## Review
Round 2 (fresh context, on this REPORT): FIX on wording only, applied: negative 4 no longer claims an equal-count comparison, negative 5 gives the shares (35% and 59%, not "most"), the gap is also given by sightings, with the 22% that sits in often-seen windows that lost a row, and "about 72%" is 71 to 72%. It re-derived branch A, checked the pooling code and about 70 numbers; all matched. Two rounds is the limit; there is no third.

Round 1 (fresh context, on the first REPORT): FIX. It found the tool defect, one false sentence (S against X on absent windows), two overclaims (capacity "ruled out", and "no visible difference" where collided windows gain more) and one missing negative (the "holds both" class was behind the table). All are corrected above. It verified the branch, the tool's alignment and about 60 numbers of the first reading.

Evidence: `evidence/` (pooled: six JSONs with every class, six stdout files, `checks.txt`, `inputs-sha256.txt`; first reading in `evidence/per-probe/`).
