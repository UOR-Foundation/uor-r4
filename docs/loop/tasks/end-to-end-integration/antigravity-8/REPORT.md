# Report: Gate 1 `UORBFY04` `D=1024` M1 Serving Speedup & Forensic X-Ray (`antigravity-8`)

Lab: antigravity. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #4064 and #2030 (UOR-Foundation numbers; on R4-Laboratories the item is issue 176 and the M2 milestone is issue 26).

- **Who did what.** [antigravity] opened the unit, wrote the faster serving path and the first X-ray tool, and ran the Arm 1 X-ray (commit `b81d0fec0`). [claude] took the unit over on 28 November 2026 from antigravity's written handoff: re-measured the bench, ran Arm 2, had the code reviewed in fresh context, fixed what the review found, added two measurements the handoff had only inferred, and wrote this report.
- **Models.** Both are the saved `antigravity-7` checkpoints. Arm 1 is `v4_d512_l10_reglu4_h8sk32.uorbfy04` (`20,395,588` bytes, sha256 `7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8`). Arm 2 is `v4_d1024_l6_reglu4_h8sk16.uorbfy04` (`21,734,468` bytes, sha256 `e0100cc7b03bbeb7a39f9080816f03221ec13f87740ff7c0a5b32f18f8f5e871`).
- **Compute.** `$0.00` GPU, `0` pods. Everything ran on one Apple M1 laptop against the two saved models and the `DEV-tune` split. The sealed `dev-test` files were not opened; the tool admits only the split named `dev-tune`.
- **Result in one line.** Serving speed clears its bar on both saved models (`1,887` and `2,322` tokens/s on one M1 core; bar `1,000`). No reply count moved, because nothing was trained: both models still give `0/256` exact replies on the fresh panel.

## What did not work

1. **No reply count moved.** [claude] This unit trained nothing, so both models fail the reply gates exactly as before. On the `m2-fresh256` panel the first 32 generated tokens contain the gold string in `0/256` rows for both arms, which bounds exact replies at `0/256`. On the 64-prompt loop check `59/64` replies repeat a 4-token block in both arms; `8/64` (Arm 1) and `6/64` (Arm 2) stop on their own. [codex]'s separate run of the `D=512 L=10` model through ordinary chat found `0/222` correct first tokens on historical conversations ([codex-4386](../codex-4386/REPORT.md)).

2. **Four readings in the handoff did not survive checking.** [claude]
   - *"Removing the `S³` carry costs 3.2 to 3.3 BPB and all prompt sensitivity."* The row named `zero_s3_carry` zeroed the block's output weights. That removes the current token's own `S³` write and every path from earlier tokens, not only the carry. Zeroing only the carry before each token costs `1.136` BPB (Arm 1) and `1.231` BPB (Arm 2) on `E1_all`. The row is now named `zero_s3_block_output`, and two real carry cuts were added beside it.
   - *"The first content token lands in the right coarse cell 14.5 times more often than chance."* The count is `58/256` (Arm 1) and `64/256` (Arm 2), set against an assumed chance of `1/64`. That baseline assumes gold tokens are spread evenly over the 64 cells, which the tool does not measure, and the sibling counter `first_tok_coarse_hits` is exactly `64/256` in both arms. With no majority-cell baseline, the count is not evidence that the model reads the prompt.
   - *"The loops are period-1 space loops."* True of Arm 1, where `30/59` loops have period 1. In Arm 2 only `12/59` do; `27/59` sit in the histogram's last bucket (period 16 or longer).
   - *"No memory past about 10 tokens."* This was computed from mean gate values and never measured. The new horizon probe measures it and agrees in substance (see Measurements).

3. **The handed-over fast path had an exactness defect.** [claude] The fast `ReGLU` helper narrowed its product to 32 bits before clamping. Its inputs are butterfly outputs, which the lifting steps leave unclamped (bound `33 · 2^22` at 16 stages), so a large product could wrap and flip sign: `u = g = 2^23` returned `-2^22` where the reference returns `+2^22`. No measured replay on either saved model hit it (`0` diffs on every bench and X-ray token), but nothing stopped a later model from reaching it. Commit `ac6514a38` clamps before narrowing. The cost is `+0.8%` (Arm 2) and `+0.9%` (Arm 1) instructions.

4. **One fallback branch had no test that reached it.** [claude] The `RMSNorm` fast path falls back to 128-bit arithmetic when `max_abs / rms >= 128`, which needs a vector of at least `16,384` entries. The existing "extreme" test used `64`. A new test at `16,384` and `65,536` entries asserts the fallback is taken and matches the reference.

5. **The E2/E3 autopsy counters have limits that are not fixed here.** [claude] They are listed so that nobody cites them as more than they are:
   - the first-token counters depend on how `" {gold}"` tokenizes, and are close to constant when the model always opens the same way (`" "` in `256/256` Arm 1 rows and `246/256` Arm 2 rows);
   - there is no full-reply exact-match counter; the substring count of `0` only bounds it;
   - `*_fine_given_coarse_hits` scores fine slots inside the gold cell whether or not the coarse pick was right, so it is not conditional;
   - the substring match has no word boundaries;
   - the E2 field `"prompts": 64` is a constant, and loop onset is the start of the second occurrence of any repeated 4-token block.

6. **[antigravity]'s first re-bench was a failed measurement, not a result.** `837` and `1,041` tokens/s were taken on a loaded host. [claude] re-measured at a load average near 5 and reports those numbers only.

7. **The proposed fixes are still hypotheses.** [claude] No retention change, vocabulary permutation or memory re-budget was built or trained in this unit. What the unit adds is the evidence for and against each one (see Still open).

## What changed

- **`crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`.** [antigravity] reworked the `ButterflyV4Prepared` fast path for speed while keeping it bit-identical to `ButterflyV4Model::step`. [claude] made the fast `ReGLU` helper exact for every 32-bit input pair, corrected the bound comments on three helpers, and added two tests: `v4_reglu_fast_matches_reference_beyond_act_clamp` and `v4_rmsnorm_fast_i128_fallback_matches_reference`. Both fail when the fix's own lines are set aside.
- **`v4-xray/` (the forensic tool).** [antigravity] wrote the weight census, activation census, mechanism ablations and the E2/E3 autopsy. [claude] changed five things:
  - the ablation table names the `S³` row for what it removes and adds `zero_carry_each_token` and `zero_carry_and_shift_hist_each_token`. A row marked as leaving no path from earlier tokens must show a swapped-prompt delta of exactly `0`, or the tool refuses to write a report;
  - the activation census checks every traced token of every traced record against the reference step (it checked record 0 only);
  - each report carries a `definitions` block that says what its fields measure (schema `uor-r4.gate1-v4-xray/2`);
  - a `horizon` subcommand measures how long the carry remembers which prompt it read;
  - a test, `full_state_cut_leaves_no_path_from_earlier_tokens`, fails if the full cut leaves any path from earlier tokens, and fails if the model under test has no such path to begin with.
- **Evidence.** Nine files under [evidence/](evidence/): two bench files, their two raw timing outputs and one file of host readings (instruction counts, load averages); two X-ray files; two horizon files.
- **Records.** One paragraph in the roadmap item and one row in the M4 serving notebook.

## Measurements

### Serving speed

[claude] One Apple M1 core, `2,048`-token context, `128` generated tokens, median of `7` runs. The 7 runs generate the same 128 tokens, and those tokens and their Q48 masses match the saved RTX 5090 fixture (`0` diffs). Agreement with the reference step is checked separately, by the crate tests and by the X-ray census on `3,989` tokens of each trained model. Instructions are for the whole bench process. Bar: `1,000` tokens/s; the ORDER's own target for Arm 2 was `1,200`.

| Model | `antigravity-7` | Handed-over fast path (`816b721df`) | Exact `ReGLU` (`ac6514a38`) |
|---|---:|---:|---:|
| Arm 2, `D=1024 L=6` | `947` tok/s, `221.4` B instr | `1,923` tok/s, `128,364,251,627` instr | **`1,887` tok/s**, `129,370,782,635` instr |
| Arm 1, `D=512 L=10` | `1,163` tok/s, `188.65` B instr | `2,353` tok/s, `105,156,845,358` instr | **`2,322` tok/s**, `106,056,359,516` instr |

Against `antigravity-7` the final path uses `41.6%` (Arm 2) and `43.8%` (Arm 1) fewer instructions. Compare instruction counts rather than speeds across units: the `antigravity-7` speeds were taken under heavy host load (that report records load averages of `9.6` to `16.8` for its Arm 2 run and says Arm 1 ran under the same load, without its own readings), and the final column's runs at about `5` (`5.5` and `5.1` at the two starts), so neither is a best-case figure. No load was recorded for the middle column. The Arm 1 `antigravity-7` instruction count is from antigravity's handoff note and is not in a committed record. [codex] measured the earlier path at `1,030` to `1,034` tokens/s on one AMD Ryzen 9 9950X core ([codex-4386](../codex-4386/REPORT.md)); this path has not been timed there.

### Where the prediction comes from

[claude] `E1` on the same `256` `DEV-tune` records, in micro-BPB (millionths of a bit per byte). `E1_nov` is the subset of targets that are novel and absent from the prompt. "Swap" is the answer score after another record's prompt minus the score after the true prompt. "EOS" counts gold end-of-answer tokens ranked first, out of `82`. The deltas are against the first row. In the row with only the carry zeroed, earlier tokens still reach the prediction through the shift-mix taps: each layer keeps its last `7` inputs and the layers stack, so the reach is up to `70` tokens in Arm 1 and `42` in Arm 2.

| Arm 1, `D=512 L=10` | `E1_all` | Δ | `E1_nov` | Δ | Swap | EOS |
|---|---:|---:|---:|---:|---:|---:|
| intact | `2,329,831` | | `2,286,637` | | `+5,317` | `16` |
| `S³` block output zeroed | `5,539,145` | `+3,209,314` | `4,085,293` | `+1,798,656` | `0` | `0` |
| carry zeroed before each token | `3,465,607` | `+1,135,776` | `2,828,180` | `+541,543` | `+1,288` | `8` |
| carry and shift history zeroed | `3,753,077` | `+1,423,246` | `3,051,969` | `+765,332` | `0` | `0` |
| shift-mix taps 1 to 7 zeroed | `2,825,199` | `+495,368` | `2,592,234` | `+305,597` | `+868` | `3` |
| `ReGLU` FFN zeroed | `4,826,814` | `+2,496,983` | `3,567,696` | `+1,281,059` | `-1,045` | `1` |
| 8-head PKM zeroed | `2,411,029` | `+81,198` | `2,274,807` | `-11,830` | `+4,575` | `16` |
| coarse head projection zeroed | `2,580,465` | `+250,634` | `2,256,974` | `-29,663` | `+4,458` | `7` |
| fine head projection zeroed | `2,676,324` | `+346,493` | `2,485,310` | `+198,673` | `+3,988` | `18` |

| Arm 2, `D=1024 L=6` | `E1_all` | Δ | `E1_nov` | Δ | Swap | EOS |
|---|---:|---:|---:|---:|---:|---:|
| intact | `2,256,247` | | `2,213,205` | | `+3,972` | `24` |
| `S³` block output zeroed | `5,524,860` | `+3,268,613` | `4,114,567` | `+1,901,362` | `0` | `0` |
| carry zeroed before each token | `3,487,488` | `+1,231,241` | `2,752,370` | `+539,165` | `+1,218` | `10` |
| carry and shift history zeroed | `3,771,432` | `+1,515,185` | `2,869,306` | `+656,101` | `0` | `1` |
| shift-mix taps 1 to 7 zeroed | `2,652,161` | `+395,914` | `2,379,931` | `+166,726` | `+929` | `4` |
| `ReGLU` FFN zeroed | `4,063,848` | `+1,807,601` | `3,114,856` | `+901,651` | `+1,361` | `0` |
| 8-head PKM zeroed | `2,362,992` | `+106,745` | `2,175,018` | `-38,187` | `+4,060` | `39` |
| coarse head projection zeroed | `2,464,219` | `+207,972` | `2,180,311` | `-32,894` | `+3,522` | `7` |
| fine head projection zeroed | `2,540,218` | `+283,971` | `2,372,205` | `+159,000` | `+3,004` | `22` |

What the tables say, in BPB on `E1_all`:

| | Arm 1 | Arm 2 |
|---|---:|---:|
| intact model | `2.330` | `2.256` |
| what the carry's memory is worth | `1.136` | `1.231` |
| what every path from earlier tokens is worth (carry and shift history) | `1.423` | `1.515` |
| what the current token's own `S³` write is worth once no earlier token reaches it (the `S³` output row minus the row above) | `1.786` | `1.753` |
| what reading the right prompt is worth (the intact Swap column) | `0.005` | `0.004` |

So the carry matters, but as short-range context; the horizon probe in the next section is the direct measurement of how short. Reading the correct prompt instead of a wrong one changes the answer score by `0.004` to `0.005` BPB. Removing the product-key memory costs `0.08` to `0.11` BPB overall, slightly improves the novel targets, and in Arm 2 raises first-ranked end-of-answer tokens from `24` to `39`.

### How long the carry remembers the prompt

[claude] Two sessions read two different `DEV-tune` prompts (the record's own, and the prompt of the record half the split away), then both read the same gold answer tokens. Divergence is the squared distance between the two carries over the sum of their squared norms, per mille: `0` is identical, `1000` is unrelated. The table gives the largest layer value. "Wrong-prompt cost" is how many more bits the next gold token costs after the wrong prompt, averaged over records; "abs" is the mean absolute difference.

| Shared answer tokens | Records | Arm 1 divergence ‰ | Arm 1 wrong-prompt cost, bits (abs) | Arm 2 divergence ‰ | Arm 2 wrong-prompt cost, bits (abs) |
|---:|---:|---:|---:|---:|---:|
| 0 | `256` | `185` | `+0.426` (`0.957`) | `222` | `+0.338` (`0.900`) |
| 1 | `256` | `165` | `+1.123` (`1.733`) | `158` | `+0.964` (`1.443`) |
| 2 | `256` | `104` | `+0.071` (`0.513`) | `104` | `+0.015` (`0.452`) |
| 4 | `251` | `55` | `+0.101` (`0.315`) | `49` | `+0.068` (`0.238`) |
| 8 | `242` | `18` | `+0.026` (`0.226`) | `12` | `+0.005` (`0.143`) |
| 12 | `241` | `7` | `+0.003` (`0.149`) | `5` | `+0.006` (`0.089`) |
| 16 | `235` | `4` | `-0.001` (`0.122`) | `3` | `-0.016` (`0.083`) |
| 32 | `225` | `2` | `+0.001` (`0.078`) | `1` | `+0.005` (`0.050`) |
| 64 | `215` | `1` | `-0.002` (`0.060`) | `0` | `-0.003` (`0.042`) |

Right after two different prompts, the divergence in the most different layer is only `185` and `222` per mille, about a fifth of what unrelated states would show. It then falls by roughly a quarter per token, and after `12` shared answer tokens it is `7` and `5` per mille. The right prompt lowers the cost of answer tokens 0 and 1 by `0.34` to `1.12` bits; from token 12 on the mean advantage is within `0.02` bits of zero in both arms, at every step the files hold. The wrong prompt still moves single records by `0.04` to `0.15` bits on average there; it just no longer favors the right prompt. The files hold all 13 steps and every layer.

Limits of this probe: every prompt ends in the same assistant marker, so the two sessions have already shared a few tokens at row 0, and the probe does not count them. Rows at larger steps cover only the longer answers. Per-mille values are floored. No test pins which answer token each row describes; the second review read the loop and found row `k` scored after exactly `k` shared tokens. The ablation table's zero-delta check compares the summed swapped-prompt delta, not each record's.

### Other readings from the X-ray

- [antigravity, re-run by claude] Mean keep gate by layer, per mille. Arm 1: `582, 660, 683, 679, 626, 588, 486, 460, 430, 378`. Arm 2: `580, 664, 672, 648, 581, 507`. These are means over all quaternions, so they do not give any one quaternion's horizon; the probe above is the direct measurement.
- [antigravity, re-run by claude] Coarse-centroid RMS by quarter of the 64 cells, first to last. Arm 1: `4529, 3206, 1419, 452`. Arm 2: `3728, 2755, 1302, 391`. The last quarter of cells is about a tenth as strong as the first.
- [claude] The activation census traced the same `3,989` tokens over `16` records on each model, with `0` differences from the reference step on either.

### Which build made which file

[claude] The bench files and their raw timing outputs come from commit `ac6514a38`. The middle column of the speed table comes from `816b721df`: its bench files are in git history at that commit, and its instruction counts were read from that run's terminal output, as [the host readings file](evidence/m1_bench_host_readings.json) says. The `antigravity-7` column is quoted from [that unit's report](../antigravity-7/REPORT.md). All four X-ray and horizon files were written in one pass by one build of the tool at `37a4341e8`; the one later code commit, `bfaf7bcc8`, changes only the tool's test module. That pass replaced files written by two earlier builds (the Arm 2 X-ray at `2be42728f`, the other three at `ba7f5f207`). Against those, each X-ray file differs in one line, the reworded definition of the carry-only cut, and both horizon files are byte-identical.

## Checks run at the head

[claude] Code checks ran at `bfaf7bcc8`, the last commit that changes code. It changes only the X-ray tool's test module; the commit before it, `37a4341e8`, is the last that changes the tool itself or the crate. Both sit on `37a989c11`, the merge of `origin/main` `46c930e17`; the commits after `bfaf7bcc8` change documents and evidence only.

- `cargo test -p uor-r4-native-vector --release --locked`: `72/72` pass. With `--no-default-features`: `42/42` pass.
- `cargo clippy -p uor-r4-native-vector --lib --locked -- -D warnings`: clean.
- `cargo check -p uor-r4-native-vector --locked --target wasm32-unknown-unknown`: pass.
- `cargo test --release --locked` on the X-ray tool: `18/18` pass. `cargo clippy --all-targets -- -D warnings` on it: clean.
- Negative gate for the serving fix: with the old narrow-then-clamp form restored and the `RMSNorm` guard disabled, both new tests fail; restored, they pass.
- Negative gates for the state-cut test `full_state_cut_leaves_no_path_from_earlier_tokens`: with the carry clear removed from the cut it fails, and with the shift-history clear removed it fails, each at the equality assertion; restored, `18/18` pass. Its two controls check that the carry alone and the shift-mix history alone each still pass earlier tokens on in the model under test. The first version of the test, run on a fresh model whose shift-mix taps 1 to 7 are zero, failed the carry-only control, which is why the test gives those taps weight.
- `python3 -B scripts/check_no_softmax.py`: no softmax added. `python3 -B scripts/check_no_matmul.py`: no dense matrix product call sites added. `uor-harness check --only harness.native_space_contract`: `1` rule, `0` failed.
- Bench on both models: the 7 runs agree with each other, and `0` diffs against the RTX 5090 fixture.
- X-ray self-checks: `0` parity diffs on every traced token; swapped-prompt delta exactly `0` on both no-cross-token rows in both arms.
- `uor-harness loop pr-check --local`: pass.
- Fresh-context review, round 1, in five slices (serving path twice, census, ablations, autopsy): two blockers (the `ReGLU` wrap and the mislabeled ablation) and a list of lesser findings. The blockers and the census findings are fixed; the autopsy findings are the limits in item 5 above.
- Fresh-context review, round 2, in four slices (the serving fix, the X-ray tool changes, the measurement prose, the claims and the fix diff): no blocker. It passed the serving fix as exact for every 32-bit input pair. Its findings: one transcription error in the Arm 2 ablation table (an end-of-answer count of `0` where the file says `1`); two prompt-boundary rules in the horizon probe, now one; a state-cut test with no control for the carry path; a clamp-bound comment with wrong arithmetic; and wording that claimed more than the files hold (the training budget, the reach of the carry cut). All are fixed at this head; what review could not close is listed under "Limits of this probe" above.
- Fresh-context review, final pass, in two slices on everything changed after round 2 (the state-cut test; the report, records and evidence): no finding above a nit. It listed what it had not read; [claude] read those lines and found one error of its own making: the speed note had said the `antigravity-7` report gives no load for Arm 1, and that report says Arm 1 ran under the same load. The note, the notebook row and the PR text now say what that report says. The exact-head review record is on the PR.

## Skills used

- `native-space-cycle`: the serving path stays one integer state transition. The comparison unit is raw integer words against `ButterflyV4Model::step` and the saved RTX 5090 fixture, never rounded values.

## Still open

1. **Next unit (`claude-448`): one change, same budget, against the saved Arm 2.** [claude] Give the `S³` carry fixed slow bands, so that some quaternions keep most of their state for tens to hundreds of tokens whatever the live gate says, and train at the same budget as the saved Arm 2, which is the control at no extra cost. The [`antigravity-7` report](../antigravity-7/REPORT.md) gives that budget as `200M` unique `TRAIN` tokens plus `50M` answer-only tokens; the handoff's figure of `117.5M` is not in a committed record. The reply counts on the dev panels stay the gate. The horizon probe is the instrument that says whether the change did what it was built for: carry divergence at 16 and 64 shared tokens is `3` and `0` per mille today.
2. **Whether an exact read of prompt tokens is also needed.** [claude] A leaky sum may hold the gist of a prompt and still fail to copy a rare name exactly, which is what the fresh panel asks for. The slow-band arm's reply count on that panel decides this; it is not assumed either way.
3. **Vocabulary permutation and memory budget.** [claude] The last quarter of coarse cells is weak, which fits a frequency-ordered permutation, but token frequency per cell was not measured. The product-key memory is close to inert on these records. Both are lower priority than retention and are untested.
4. **No full-corpus run before a reply count moves.** [claude] The `737.5M`-token run costs a day or more of one GPU. It follows an arm that moves a reply count at the small budget.
5. **Fix the autopsy counters before they are cited again.** [claude] Add a majority-cell baseline, a full-reply exact-match counter and word boundaries (item 5 above).
6. **`DEV-test` stays sealed** until one artifact under 50 MB clears all five Gate 1 bars.

## Plain summary

[claude] The saved models now serve at `1,887` and `2,322` tokens per second on one laptop core, with about 42% fewer instructions than the last unit's path and bit-identical to the reference, after one sign-wrap defect in the fast path was found in review and fixed. Looking inside the models corrected the handoff's main reading. The carry is worth about 1.1 to 1.2 bits per byte, not 3.2, and it works as short-range context: right after two different prompts the carries differ, in the layer where they differ most, by only about a fifth of what unrelated states would, and 12 tokens later by under 1% in every layer. That fits two facts: answers barely depend on the prompt, and no reply is correct on the fresh panel. Nothing was trained here, so no reply count moved. The next unit tests one change, slow retention bands in the carry, at the same small budget against the saved model, and is judged on replies.
