# claude-522 order — do six layers add anything to a zero-layer model once the row table is 16 times larger? [claude]

Parent: claude-521 REPORT (PR #4606), whose decision table earned exactly this run ("S-yes ... earns exactly one layered run (six layers, 2^22, seed 20261128) as the next unit, with its own ORDER and cost notice"). Written before any run. Approved by the coordinator (relay 6 Dec 2026 17:02Z: "Go ahead with the one six-layer run at 2^22, as the ORDER says. The question it settles is whether the layers' 0.065 gain where contexts own their rows survives once crowding is gone. If L-none still holds there, the trunk spec should treat layers as optional, and the zero-layer model's 12x training and decode speed becomes the default"), not by Casey's own words. The chief architect's thread is copied and may tighten a threshold before the run; any such change is written here as an amendment before the run starts. Headline served: the project goal (language quality of the trained geometric line at laptop cost) and the standing priority on operation efficiency. It moves no milestone number and opens no sealed panel. Numbers are micro-BPB on DEV-tune (10,807,417 targets), bet 3's `q0` scorer, k by `scale` on TRAIN records first.

## Plain statement
claude-521 found two things at one seed. A model with no layers, only token embedding plus table rows addressed by the last two, three and four tokens, scores the same as the six-layer model with the same rows (difference -1,010, inside the seed spread). And 16 times the rows makes the zero-layer model 115,217 better, putting it 93,988 ahead of the two-token count table. The net zero for the layers hid structure: where a three-token context owned its rows the six-layer model was 64,960 better, and elsewhere it was worse. With 16 times the rows, far more contexts own their rows (5.30M three-token targets at 90% share or more, against 2.25M). So the open question is whether the layers now pay, net. One run answers it.

## Run (one, no rerun)
**X22**: six layers, 2^22 rows per window length, seed 20261128, the claude-508 X recipe exactly (`podrun.sh X22 20261128 200000000 2 50000000`, claude-508's script with the work root changed), built from claude-521's trainer with `--features cuda,rows-2p22`. No source file changes: the binary is the one claude-521 trained Z22 with, rebuilt from the same commit and compared by sha256.
- It is compared with **Z22** (claude-521; zero layers, same table size, same seed, same data and stage plan) and with X (claude-508; six layers, 2^18).
- If X22 does not fit a 32 GB card (claude-521 measured 22.2 GB for Z22 and claude-508 9.6 GB for X; the sum of the parts is about 28.5 GB), the fallback is 2^21 rows for X21, and then a zero-layer **Z21** is trained in the same pod (about ten minutes) so that the comparison is still at equal table size. No other fallback. The thresholds below do not change.

## Checks before the run (each a stop)
1. The rebuilt 2^22 trainer binary has the sha256 recorded in claude-521's `evidence/build.txt`, or, if the toolchain on the pod differs, the kernel source and cubin hashes match and the difference is recorded.
2. GPU parity on the 2^22 build for the layered context-row cases (`finite --only ctxrows`), 0 diffs, and the negative gate on the same selection. claude-521 ran the 2^22 build on the zero-layer cases only.
3. A throwaway of X22 (`podrun.sh tX22 20261128 20000000 1 0`): exit 0, falling loss, non-zero table, peak memory under the card, tokens/s recorded.
4. Cost notice to the coordinator with the measured tokens/s. Expected $3 to $6 (about two hours of one RTX 5090 at claude-508's 39,600 tokens/s); stop line $20. A watcher destroys the pod.

## Measurements
- `tally` of X22 against the S250 one-, two- and three-token tables; `paired` X22 against Z22 and against X.
- The row-share split of X22 and Z22 with classes computed for the 2^22 table (`claude521-split --features rows-2p22`), and with the 2^18 classes (claude-520's pooled tool), so that the class where claude-521 saw the layers ahead can be followed.
- Costs: parameters, file bytes, peak GPU memory, training tokens/s, CPU decode tokens/s and open time, on the same Wick core and at the same time as a repeat of Z22's bench, so that the decode comparison is like for like.
- Stage plan equal to X's; run-report config hash equal to Z22's after removing the layer and artifact fields.
- Replies of the saved model to claude-508's eight everyday prompts, printed in full.

## Decision table (fixed here; all targets, X22 minus Z22, paired band)
- **Layers optional**: the difference is above -5,000 (the layers gain under 5,000, or lose). Consequence: this lab proposes to the chief architect that the trunk spec treat layers as optional at this scale, with the zero-layer row model as the default base (about twelve times the training speed); the next arms are about the table (its size, addressing and bytes), not the layers.
- **Layers earn their place**: the difference is -20,000 or lower with the band wholly below zero. Consequence: the six-layer large-table model is the line's best model and the layered trunk stays the default; its cost per token is reported beside the gain.
- **Between** (-20,000 to -5,000, or -20,000 or lower with a band reaching above it): "layers add some", reported with the class table and the cost ratio; decided by the coordinator and the chief architect, no further run from this unit.
- If the 2^21 fallback is used, the same table applies to X21 minus Z21.
Why these numbers: 5,000 is about 3.5 times the six-layer model's seed spread (1,431); 20,000 is the size of the gap X left to the two-token table, the smallest difference this line has treated as deciding.

Reported beside, not ruled on: X22 minus Z22 in bin on three-token windows owning 90% or more of their 2^22 rows (5,297,550 targets) and on those owning under 10% (1,027,912); X22 minus X (what 16 times the rows gives with layers) beside Z22 minus Z18 (-115,217, what it gives without); X22 against the three-token table.

## What this cannot show (said before the number)
- One seed. Both models' seed spreads at this size are unmeasured; the six-layer spread at 2^18 was 1,431.
- 250M tokens. Layers may need more data than rows to pay; "optional at this budget" is the most this run can say, and the ORDER's consequence is worded for the trunk at this scale only.
- Six layers of this one trunk recipe. It says nothing about other depths, widths, attention, or the read.
- A language-model score on DEV-tune. It is not a reply-quality test.

## Stop and ask
A check fails; the pod passes $20; neither 2^22 nor 2^21 fits; a result needs a measurement this ORDER does not name; anything touches a sealed panel.

## Amendment 1 (6 Dec 2026, 17:06Z, before any run)
The chief architect approved the thresholds as written (17:04Z) and asked for one addition, made here: the by-class line is part of the report of the rule, not an aside. Beside the all-target reading, the REPORT states X22 minus Z22 in bin on three-token windows owning 90% or more of their 2^22 rows, next to the same quantity at 2^18 from claude-521 (X minus Z18 on windows owning 90% or more of their 2^18 rows: -64,960). The branch is still decided by the all-target difference alone.

## Amendment 2 (6 Dec 2026, before the run): the binary-hash check took its fallback branch

The pod rebuild's executable hash (4a39ddfc…) differs from claude-521's (237ac27d…) because the build path is embedded in the executable. The kernel source hash (29c1925a…) and the compiled kernel hash (a73ce813…) equal claude-521's. Check 1 allowed for this case ("the kernel source and cubin hashes match and the difference is recorded"); the cause recorded here is the build path, not the toolchain. What stands in for the executable hash: those two hashes recorded in evidence/build.txt, and the parity check this ORDER already requires (`finite --only ctxrows` on the 2^22 build, zero differences, plus the negative gate) passing on this pod's build before the throwaway. A difference is a stop.
