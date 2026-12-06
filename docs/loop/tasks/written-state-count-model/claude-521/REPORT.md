# claude-521 report — a zero-layer model with context rows, at two table sizes [claude]

ORDER (with Amendment 1) and PROTOCOL were pushed before any GPU check or run. One seed (20261128), 250M training tokens per model, the claude-508 recipe with no layers. Numbers are micro-BPB on DEV-tune (10,807,417 targets, 21,928,475 bytes), k = 0 for every model, bands are 95% record-bootstrap bands (2,670 records, 1,000 resamples). No sealed panel was opened and no milestone number moves. Cost: about $1.73 on one rented pod (ORDER expected $5 to $10, stop line $25); scoring on Wick's CPU at $0.

## Negatives and limits first
0. **None of these models can answer a prompt, and the zero-layer ones cannot even read one.** Each zero-layer model gives the same continuation to all eight of claude-508's everyday prompts: Z22 a fragment of a boxed formula, Z18 a formula fragment and a scene heading, Z0 blanks. 0 of 8 sensible answers for each. That follows from the construction: with no layers the model sees at most the last four tokens, and after the reply marker those are the same for every prompt. The gain reported below is next-token prediction on DEV-tune and nothing more. (claude-508's six-layer X also answered 0 of 8.)
1. **One seed.** A zero-layer model's seed spread is not measured. The six-layer context-row model's was 1,431; every reading below is far outside it except the layers reading, which is inside it by design of the rule.
2. **The larger table is expensive to hold.** Z22 is a 771,938,372-byte file with 385,965,056 parameters, against 64,149,572 bytes for Z18 and 16,963,652 for Z0. It took 22,224 MiB of GPU memory to train and opens in 1.4 s against 0.12 s. That is a real cost against the laptop goal, and this unit does not reduce it.
3. **Z22 is still crowded.** With 2^22 rows per length, three-token targets whose window holds both of its rows are 7,611,835 of 10,807,417 (5,067,269 at 2^18) and four-token targets 5,129,690 (3,246,562 at 2^18). 945,135 three-token targets and 1,589,561 four-token targets still hold neither row. So the gain measured here is the gain from 16 times the rows, not the gain from removing crowding.
4. **Z22 is still behind the three-token count table** by 76,250 (band 71,710 to 80,782).
5. **"The layers add nothing" is a net figure, and it is not uniform.** On three-token windows that own 90% or more of their 2^18 rows the six-layer model X is 64,960 better than the zero-layer Z18 (in-bin gap to the three-token table -113,653 against -48,693). On windows that hold neither row Z18 is 9,756 better, and on windows absent from training 21,414 better. Over all targets the other classes together offset it.
6. **Size and step size are not separated.** A less crowded row also receives fewer and differently scaled AdamW steps (Amendment 1). The result is "more rows help", with that mechanism unresolved. Nor does this unit separate budget from anything: every model saw each context the same number of times.
7. **A scoring mistake, caught and redone.** The first scoring pass of Z0 read the pod's dev-tune file, not the DEV-tune file claude-508 scored. Its tape had 3.8M targets and `tally` refused it. All scoring was stopped, the input was fixed (sha256 `75c6d1ac…` equals `dev_sha256` in claude-508's X tape) and the three models were rescored from the start. No number from the first pass is used. Recorded in `evidence/build.txt`.
8. **Two promised checks were not fully met.** (a) ORDER check 4 says the post-run replay step must pass. The trainer wrote each replay fixture and exited 0, and `bench-cpu` on Wick reports 0 determinism diffs for all three models. There is no separate "replay passed" line in the train logs, and the CUDA-against-CPU replay was not re-run on Wick (no free GPU). GPU parity itself passed on the pod before the runs (below). So the replay is "fixture written, CPU determinism 0 diffs, CUDA-against-CPU replay not verified". (b) ORDER check 1 asks that a model file written by the default build be shown byte-identical to one written before the change. That comparison was not run; what stands in for it is that the default-build crate suite (including the codec and the claude-508 file-reading tests) and the 43 trainer host tests pass unchanged, and that the changed functions are the same expressions in the default build (code review, answer a).
9. **The binaries were built at commit f4a05e2ec**, before main was merged into this branch. Trainer and scorer were both built from that commit; the crate files this unit touches are identical at the branch head.
10. **The reply client refuses Z22's file** (over its 134,217,728-byte limit). The Z22 replies were decoded with a scratch build whose limit was raised to 1 GiB; the one-line patch is saved in `evidence/replies/` and is not part of this PR's code. Z0 and Z18 used the stock client.
11. Code review left one low note, not changed: the trainer compares against a literal `18` in two places where the constant `CONTEXT_ROWS_STATE_BITS` would be clearer.

## Result
| model | layers | rows per length | all | band | minus two-token table | minus three-token table |
|---|---|---|---|---|---|---|
| Z0 | 0 | none | 3,028,415 | 2,996,769 .. 3,058,170 | +636,169 | +806,407 |
| `sk16` (bet 3) | 6 | none | 2,557,539 | | +165,294 | +335,532 |
| Z18 | 0 | 2^18 | 2,413,474 | 2,375,265 .. 2,448,826 | +21,229 (16,970 .. 24,833) | +191,467 (184,896 .. 198,221) |
| X (claude-508) | 6 | 2^18 | 2,414,484 | | +22,238 | +192,476 |
| Z22 | 0 | 2^22 | 2,298,257 | 2,261,240 .. 2,333,453 | **-93,987 (-98,464 .. -89,773)** | +76,250 (71,710 .. 80,782) |
| two-token table (S250) | | | 2,392,245 | | | |
| three-token table (S250) | | | 2,222,007 | | | |

Novel targets (7,566,174): Z0 3,116,224, Z18 2,661,026, Z22 2,548,616; Z22 minus the two-token table -60,656 .. -54,534, minus the three-token table +79,033 .. +87,891.

Against the one-token table (2,997,865): Z0 +25,564 .. +35,259; Z18 -597,133 .. -572,669; Z22 -713,825 .. -686,370. Z0 minus Z22: +730,157.

Differences are computed on raw bits and truncated toward zero, as the tools print them.

Paired differences (all targets; novel in brackets):
- Z18 minus X: **-1,009**, band -3,632 .. +1,714 (novel -5,627 .. +527).
- Z22 minus Z18: **-115,216**, band -117,939 .. -112,460 (novel -114,714 .. -110,060).
- Z0 minus Z18: +614,940, band 601,782 .. 629,105. Z0 minus `sk16`: +470,875, band 460,738 .. 481,628.
- Z22 minus X: -116,226, band -120,332 .. -112,243. Z22 minus `sk16`: -259,282, band -266,622 .. -252,014.

## Reading against the decision table (ORDER, Amendment 1)
**Layers: L-none.** Z18 minus X is -1,009, at or under +1,431. At this table size and budget the six layers add nothing, net, past what the rows give. Beside it, as the ORDER asked: rows without layers are worth 614,940 (Z0 minus Z18); rows with layers 143,055 (`sk16` minus X); layers without rows 470,875 (Z0 minus `sk16`); layers with rows -1,009. The gains of the layers and of the rows do not add at this size and budget, and the zero-layer model trains in about one twelfth of the time. Limit 5 above is the qualification.

**Size: S-yes**, all three conditions.
- All targets: -115,216 with the band wholly below zero (needed 20,000).
- L3, three-token windows owning under 10% of their 2^18 rows (3,499,086 targets): Z22 is 181,731 better in bin (gap to the three-token table 378,867 to 197,136; needed 50,000).
- R15, three-token windows seen 1 to 15 times that hold neither 2^18 row (1,590,563 targets): 147,576 better in bin (399,075 to 251,499; needed 25,000).

Under the ORDER this earns exactly one six-layer run at the larger size (seed 20261128), as the next unit with its own ORDER. The coordinator has approved it (relay 6 Dec 17:02Z) and named what it settles: whether the layers' gain where a context owns its rows survives once more contexts own their rows.

## Where the size gain sits (2^18 classes, same targets for every model)
Three-token windows by the smaller share of their two 2^18 rows; in-bin gap to the three-token table, and Z22 minus Z18 in bin and as a share of the total:

| class | targets | X | Z18 | Z22 | Z22 minus Z18 in bin | of total |
|---|---|---|---|---|---|---|
| under 10% | 3,499,086 | +387,157 | +378,867 | +197,136 | -181,731 | -64,356 |
| 10 to under 50% | 2,027,278 | +180,498 | +163,467 | +38,802 | -124,664 | -24,072 |
| 50 to under 90% | 1,928,481 | +33,383 | +16,019 | -42,085 | -58,104 | -10,172 |
| 90% and over | 2,247,082 | -113,653 | -48,693 | -75,062 | -26,369 | -4,286 |
| absent from training | 1,100,150 | | +278,427 | +171,638 | -106,788 | -12,270 |

The gain falls as row ownership rises, which is what "table size" predicts. Two things it does not predict: windows that already own their rows still gain 26,369 (their two- and four-token rows are less crowded too), and windows absent from training gain 106,788 in bin (this is consistent with, not shown by, the two-token block doing the work: it went from 8.53M to 10.33M targets holding both rows, and all three blocks changed at once).

By sightings, three-token windows holding neither 2^18 row (gap to the three-token table, Z18 then Z22): seen once 353,918 / 239,006; 2 to 3 times 388,096 / 259,224; 4 to 15 times 420,407 / 252,856; 16 to 63 times 407,827 / 187,387; 64 and over 290,494 / 91,830. Rare contexts gain from more rows as well, which is the part claude-520 could not see: a context seen once still does about 115,000 better with the larger table.

Z0 on the same classes (in-bin gap to the three-token table, no rows at all): under 10% +721,136; 10 to under 50% +909,549; 50 to under 90% +966,478; 90% and over +1,054,253. Without rows the model is furthest behind exactly where a count table is strongest; that ordering is the classes' own effect, which the rows reverse.

With classes computed for the 2^22 table on the Z22 tape (`split/Z22-classes22.json`): three-token windows owning 90% or more of their rows are now 5,297,550 targets, and there Z22 is 38,490 better than the three-token table; under 10% share 1,027,912 targets at +253,595.

## Costs
| | Z0 | Z18 | Z22 |
|---|---|---|---|
| parameters | 8,477,696 | 32,070,656 | 385,965,056 |
| model file bytes | 16,963,652 | 64,149,572 | 771,938,372 |
| peak GPU memory, MiB | 2,064 | 3,312 | 22,224 |
| training tokens/s, one RTX 5090, by stage | 502,094 / 503,202 / 506,505 | 481,413 / 484,156 / 486,847 | 472,863 / 475,106 / 475,496 |
| run wall time, s | 507 | 532 | 580 |
| CPU decode tokens/s, one Wick core, two runs | 46,460 / 46,276 | 36,560 / 36,178 | 36,240 / 35,944 |
| cold open, ms | 30 / 28 | 116 / 111 | 1,411 / 1,415 |
| row bytes read per token | 0 | 360 | 360 |

For scale, claude-508's six-layer X trained at about 39,600 tokens/s on the same card and decoded at about 1,080 tokens/s on a loaded Wick core. The zero-layer models are about 12 times faster to train. The decode figures are not like for like (claude-508 measured on a loaded core, this unit on a free core while the Z22 scorer held four others), so no decode ratio is claimed here; claude-522 measures both on the same core back to back.

Pod `vast-64399076`, 2 x RTX 5090, $1.775/h, 12:30:03Z to 13:28:29Z, about $1.73, destroyed and confirmed gone.

## Checks (ORDER and PROTOCOL)
1. Default build, Wick CPU: crate 215 passed; with the zero-layer feature 216; trainer host tests 43, equal to claude-508's.
2. Size feature, Wick CPU: 211 passed, 0 failed, the five named tests ignored. The merge test was shown red once (low bits in place of top bits).
3. GPU parity on the pod: default build 28 cases, 0 diffs; negative gate passed. 2^22 build, zero-layer cases, 0 diffs; negative gate passed. Liveness with zero layers: the loss differs with the table against a zero table on all sixteen lines and 5,760 table entries take gradient. The kernel source is byte-identical to claude-508's.
4. Throwaways (post-run replay: fixture written, not verified; see limit 8): tZ0 and tZ22 both exit 0, loss falling (tZ22 1,208,908 to 267,823 over 227 steps), tZ22's table non-zero, its last-step loss differs from tZ0's, 479,274 tokens/s, 22,224 MiB. 2^22 fits; no 2^21 fallback.
5. Fresh-context review of the diff: PASS, one low note (limit 11). Red team of the ORDER: seven fixes, all in Amendment 1 before any run. Fresh-context review of this REPORT (round 1): readings confirmed (L-none, S-yes); fixed from it: differences recomputed on raw bits (twenty-two values moved by 1), the two unmet checks stated (limit 8), replies added once produced (negative 0), five sentences that read a mechanism into the numbers reworded, and the one-token tally, the Z0 split and Z0 minus Z22 added.
6. Cost notices to the coordinator before the pod and before the runs.
- Stage plan of all three runs equals X's: 70,333 / 71,328 / 35,008 dialogues; tokens seen 99,660,800 / 99,660,800 / 49,699,840.
- Config hash equal for X, Z0, Z18, Z22 (`96c1ea80…`) after removing seed, layers, parameter count, the row fields and the artifact fields.
- The split's total model bits equal the tally's for each tape; the 2^22-class split gives the same total as the 2^18-class one on the Z22 tape.
- Final model sha256: Z0 `c464a4ba…`, Z18 `acd61c43…`, Z22 `a68bfd5e…` (full values in `evidence/model-sha256.txt`), equal on the pod and on Wick. Tape hashes in `evidence/tape-sha256.txt`.

## Replies
`evidence/replies/{Z0,Z18,Z22}.txt`: claude-508's eight prompts, same client command, 48-token cap, k = 0. In each model the reply is identical for all eight prompts (negative 0). In full:

Z22, every prompt:
~~~~text
 \[
\boxed{\text{ is the midpoint of \(\mathbf b\cdot \frac{\pi}{3}\r
~~~~
Z18, every prompt:
~~~~text
 \[
\boxed{\text{ is a subtle changes.

**SCENE 2 — Classification",
   
~~~~
Z0, every prompt: spaces only.

Sensible answers: Z22 0 of 8, Z18 0 of 8, Z0 0 of 8.

## What this changes
- The rival "table too small" left open by claude-508 and claude-520 is supported by a direct test (S-yes, read as size including the step size each row gets): 16 times the rows moves the model from 21,229 behind the two-token table to 93,987 ahead of it, with the same data, tokens and recipe.
- At 2^18 rows the six layers did not add to the rows. Whether they add at 2^22 is the one run this unit earns.
- A zero-layer row model is a fast, strong next-token predictor over four tokens of context and is not a model that can hold a conversation (negative 0). Whatever carries a prompt further than four tokens has to come from somewhere else: layers, a longer or different address, or a read.
- Not claimed: that layers are useless (limit 5, and one seed), that a still larger table would keep paying (not run), or that a 772 MB table is acceptable for a laptop (limit 2).

## Evidence
`evidence/`: `checks-wick.txt`, `pod.txt`, `build.txt`, `finite-*.json` and stdout, `throwaway.txt`, `runs/`, `run-fields.jsonl`, `model-sha256.txt`, `tape-sha256.txt`, `scoring/` (scale, tally, full), `paired/`, `split/` (three tapes at 2^18 classes, Z22 at 2^22 classes), `nonzero-rows.txt`, `costs.txt`, `bench/`, `config-hash.txt`, `replies/`. Models and tapes are on Wick under `/mnt/plexpool/uor-r4-archive/c521/`, none in git.
