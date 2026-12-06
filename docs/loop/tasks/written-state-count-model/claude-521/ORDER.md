# claude-521 order — a zero-layer model with context rows, at two table sizes [claude]

Parents: claude-508 REPORT (PR #4565) and claude-520 REPORT (PR #4604). Written before any code or run. Approved by the coordinator (relay 6 Dec 2026 11:59Z: "fold the size test into the zero-layer-with-rows run (same seed, 2^18 vs 2^21/22 rows per length, ~$5). No need to wait for me before spending; get the chief architect's nod on the ORDER, red-team it, and run") and asked for by the chief architect's thread (11:44Z and 12:00Z, whose decision table is section "Decision table" below). Not Casey's own words. Headline served: the project goal (language quality of the trained geometric line at laptop cost). It moves no milestone number and opens no sealed panel. Numbers are micro-BPB on DEV-tune (10,807,417 targets) from bet 3's `claude500-q0` scorer.

## Plain statement
claude-508 added table rows addressed by the last two, three and four tokens to the six-layer V4 model and ended 0.021 bits per byte behind the two-token count table. claude-520 showed that where a context has its rows to itself the model matches or beats the three-token table, and that the remaining gap sits where rows are shared or the context is rare; it could not tell "table too small" from "context seen too few times", because in that table a rare context always shares its rows. Two questions follow, and one small set of runs answers both:
1. **Do the six layers add anything past the rows?** Train the same model with no layers at all: token embedding plus the rows, straight into the same head.
2. **Does a larger table close the gap on the crowded contexts?** Train that zero-layer model again with 16 times the rows.

## Runs (seed 20261128, the claude-508 recipe, one run each, no rerun)
All three use the claude-508 trainer (bet 3's "E10" build plus the row code), the claude-508 `podrun.sh` command with `--layers 0`, the same data, stage plan and 250M-token budget as claude-508's seed-20261128 run, and the same scorer rule (k picked by `scale` on TRAIN records before any DEV-tune number).
- **Z0**: no layers, no rows. The control for what the rows add with no layers. (claude-506's `z0` was trained on an older trainer and recipe; it is quoted beside, not used.)
- **Z18**: no layers, rows as in claude-508: 2^18 rows per window length.
- **Z22**: no layers, 2^22 rows per window length (16 times). If the 2^22 table does not fit the card or the throwaway shows under 20,000 tokens/s, 2^21 is used instead and said so; no other size.
Nothing else differs between Z18 and Z22: same hash function (the row number is the top bits of the same hash, so 2^18 rows are the 2^22 rows merged sixteen to one), same row width 30, same signs, same optimiser settings.

## Code changes allowed (and nothing else)
- Trainer: the zero-layer control feature of `uor-r4-native-vector` switched on; the carry and shift device buffers allocated with at least one element (claude-506 U3's change), since a zero-layer model has none.
- Crate: a non-default build feature that sets the rows per length to 2^22 (or 2^21). The default build is unchanged bit for bit; every existing test stays green on the default build. Under the feature the state-addressed side arm is refused (its address is 18 signs).
- A zero-layer case with rows in the trainer's CPU-against-CUDA parity gate, and the negative gate on it.
Integer only; no softmax, matrix product, dense layer or float is added (the change adds no operation at all).

## Checks before any pod spend (each a stop)
1. Default build: crate suite and trainer host tests green and unchanged in count; a model file written by the default build is byte-identical to one written before the change (existing replay fixture).
2. Feature build: crate tests that do not hard-code 2^18 pass; a test shows a 2^22 row number shifted right by 4 equals the 2^18 row number for the same window and probe (the "merged sixteen to one" claim), shown red once.
3. CPU against CUDA parity, 0 diffs, on the zero-layer cases with and without rows, on Wick's GPU if free or else in the pod's first minutes; negative gate fires on the row case.
4. A 200-step throwaway of Z22 on the pod: falling loss, no kernel error, peak memory and tokens/s recorded. The post-run replay step must pass (claude-508's bug was there).
5. Fresh-context review of the diff.
6. Cost notice to the coordinator with the measured tokens/s before the three runs. Expected $5 to $10 on one 2 x RTX 5090 Vast pod (about $1.8/h, two to three hours with scoring); stop line $25. Watcher destroys the pod.

## Measurements
- Tally of Z0, Z18, Z22 against the S250 one-, two- and three-token tables, and paired against each other and against X seed 20261128 (record bootstrap bands as in claude-508).
- `claude520-split` (pooled) on the Z0, Z18 and Z22 tapes with the 2^18 row classes (same classes as claude-520, so the three tapes and X are compared on identical targets), and once more on the Z22 tape with classes computed for the 2^22 table (needs the split tool built with the feature).
- Per run: parameters, file bytes, peak GPU memory, training tokens/s, bytes read per token for the rows (360 in both; the larger table costs memory, not reads), CPU decode tokens/s, model open time.

## Decision table (fixed here)
**Layers** (Z18 against X, seed 20261128, all targets, paired band):
- L-none: Z18 minus X is at or under +1,431 micro-BPB (X's seed spread) or its band includes zero: the layers add nothing past the rows.
- L-work: Z18 minus X is +50,000 or more: the layers do most of the work beyond one-token context.
- between: partial, reported with the number; no claim.
Reported beside: Z18 minus Z0 (what the rows add with no layers) against X minus `sk16` (0.14, what they add with six).

**Size** (Z22 against Z18, paired). Let L3 be the claude-520 class of three-token windows owning under 10% of their 2^18 rows (3,499,086 targets), and R15 the three-token windows seen 1 to 15 times in training (1,590,563 targets).
- S-yes, size is the cause: Z22 is better than Z18 on all targets by 20,000 micro-BPB or more with the paired band wholly below zero, AND better in bin on L3 by 50,000 or more, AND better in bin on R15 by 25,000 or more. Earns exactly one layered run (six layers, 2^22, seed 20261128) as the next unit, with its own ORDER and cost notice.
- S-no: Z22 is better on all targets by under 5,000, or the paired band includes zero. Table size is closed as a rival; "too few updates" (budget or step size) remains.
- between, or the three S-yes conditions disagree: mixed, reported; nothing is earned without the coordinator.
Thresholds are point values from one seed; the all-target condition also needs its band. They were chosen before any zero-layer number with rows exists: 20,000 is the size of the gap X left to the two-token table, 50,000 is about half of what the rows add on mid-share windows over low-share ones.

## What this cannot show (said before the numbers)
- One seed. X's seed spread was 0.0014, small against every threshold, but a zero-layer model's spread is not measured.
- A size gain in a zero-layer model need not carry to six layers, which is why S-yes earns one layered run and not a claim.
- A larger table has 16 times the parameters and file size (about 755 MB of rows at 2^22). That cost is recorded, and it is the laptop goal's to bear if this line goes on.
- Z22 against Z18 differs in crowding only; neither run changes how many times a context is seen. If S-no, the two readings left are budget and step size, and this unit does not separate them.

## Stop and ask
A check fails; the pod passes $25; a result needs a measurement this ORDER does not name; anything touches a sealed panel.

## Amendment 1 (6 Dec 2026, about 12:18Z, before any run and before any zero-layer number with rows exists)
From the chief architect's reply (12:13Z, approved with three additions) and the fresh-context red team of this ORDER (verdict: fix, then go). Where this section and the text above differ, this section holds.

**Layers rule, restated.**
- L-none: Z18 minus X is at or under +1,431. The alternative "or its band includes zero" is struck: claude-508's paired bands are about 5,600 wide on each side, so it would have accepted four times the stated number. Consequence: the trunk plan may not count the six layers as earning their cost at this budget; any later layered run is compared against its zero-layer twin.
- L-work: +50,000 or more. Consequence: the zero-layer model stays a control only.
- Between: named "layers add some", reported with the share (Z18 minus X) / (Z0 minus X); earns no follow-up by itself.
- Z0 is also reported against `sk16` of seed 20261128 (bet 3, same recipe, six layers, no rows), so that "rows without layers" (Z0 minus Z18) is read beside "rows with layers" (`sk16` minus X).

**Size rule, restated.**
- S-yes reads "size, including the step size each row gets": the table is updated by AdamW per entry, so a row with fewer tenants also takes differently scaled steps. The two are not separated here.
- S-no: Z22 minus Z18 lies between -5,000 and 0, or its paired band includes zero.
- Z22 worse than Z18 with the band wholly above zero is neither: it is reported as a defect or under-training of the larger table and closes nothing.
- A result between S-no and S-yes is named "unresolved": one decision review with the coordinator and the chief architect, no extra run from this unit.
- If the 2^21 fallback is used, the thresholds stay as written.
- R15 is defined exactly: three-token windows seen 1 to 15 times in the slice whose class is "holds none" at 2^18 (1,590,563 targets; the 98 further targets seen 1 to 15 times that hold one row are left out).

**Checks, added.**
- Check 3 also requires, in the zero-layer parity case with rows, a non-zero table gradient on both sides and a loss that differs from the same case with the table zeroed. Check 4 also requires that the Z22 throwaway's saved table has non-zero rows and that its loss at the last step differs from a Z0 throwaway's at the same step. (Without this, a zero-layer model that silently skipped the rows would pass parity and turn Z18 and Z22 into Z0.)
- Check 2, made exact. Under either size feature these five tests are marked ignored, because each pins the 2^18 table or the state-addressed side arm, and every other crate test must pass: `butterfly_context_rows::tests::{table_shape_matches_the_order, one_window_per_length_by_hand, state_rows_read_the_signs_of_the_named_coordinates}` and in `butterfly_rotor_v4`: `files_written_by_the_claude_508_runs_are_still_read`, `state_addressed_rows_are_the_carry_signs_in_training_serving_and_the_codec`. The "merged sixteen to one" test runs in every build.

**Run command, made exact.** This unit carries its own copy of the trainer (claude-508's, with a `DIFF.txt`) and its own `podrun.sh`, which is claude-508's with `--layers 0` written in place of `--layers 6`; Z0 is run with `NOCTX=1`. Z18 uses the default build, Z22 the build with the size feature; Z0 uses the default build.
