# Report: `UORBFY04` retention bands, balanced table and depth, pilot and full `TRAIN` (`claude-448`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #176 and #24.

- **Charter, read first.** [claude] The model this unit trained runs two hand-written dense loops, in its output head and in its memory route. CHARTER §3.3 bans dense matrix multiplication "including wrappers and hand loops". [codex] found the loops on 29 November 2026, while this unit's last arm was training. Whether the loops break §3.3 is the owner's ruling; until the owner rules, [claude] treats them as inside the ban. **Every result below is diagnostic only**: none supports a milestone, a Gate 1 qualification or a mechanism claim (ORDER Amendment 4).
- **What this unit is.** [claude] The second step of the `antigravity` handoff of 28 November 2026: train the three fixes its X-ray pointed to, under a pre-registered sheet with a non-author fitness review, and read them against the five Gate 1 bars. The fixes are multi-timescale carry retention (octave bands), the frequency-balanced vocabulary table, and the memory budget moved into depth (`L=8` and `L=10` at `D=1024`).
- **Two runs.** [claude] A pilot of two arms on `250M` tokens ([sheet](SHEET.md)), and a full-`TRAIN` run of six arms on `735M` tokens each ([sheet](full/SHEET.md)). One seed per arm (`20261128`).
- **Result in one line.** [claude] No arm clears Gate 1. Every finished arm gives `0` of `256` complete correct replies on `m2-fresh256`, as do both of its controls. The M2 headline does not move. The one-shot sealed `DEV-test` read (Gate 2) was not run, and `dev-test.*` was never opened or copied to a pod.
- **Compute.** [claude] Five Vast.ai pods, each `2 x RTX 5090`: `51.1` pod-hours in all, about `$108.59` at the listed rates of `$2.05` to `$2.16` per pod-hour (compute ledger, start to delete). Caps were lifted by the owner for this push (ORDER Amendment 2). `0` pods are up at the head.

## What did not work

**Before the numbered list: the model and CHARTER §3.3.** [claude]

- **Output head.** `block_head_dots_64` multiplies each of `64` learned rows by all `1,024` coordinates of the state and sums. The training forward runs it twice per token, for the coarse cell and for the fine slot: `131,072` multiply-adds. The evaluation kernel runs it a third time on a token whose best coarse cell is not the target's (`196,608` on such a token).
- **Memory route.** `block_pkm_head_route` multiplies each learned sub-key row by `64` coordinates and sums, in two key banks per memory head. Per token that is `98,304` multiply-adds at six layers, `65,536` at eight and `81,920` at ten.
- **Whose code.** Both functions are byte-identical to the `antigravity-7` trainer's. This unit did not write them, and it trained, evaluated, X-rayed and benched every arm with them. The CPU path computes the same head scores (`head_dot_q15` in the shared crate).
- **How it was found.** [codex] reported it in `codex-4413/DIAGNOSTIC-SCOPE.md`. [claude] confirmed both loops in this unit's trainer copy on 29 November at about 19:15 UTC, when only arm `fd` was still training.
- **What this unit's checks missed.** Both sheets and both fitness reviews audited the compiled kernels for float, divide and MMA instructions. A dense product written as an integer loop has none of those. Neither sheet asked for a source read against §3.3.
- **Consequence.** Every result of this unit is diagnostic only. Whether the loops break §3.3 is the owner's ruling; until then [claude] treats them as inside the ban. The owner let arm `fd` finish, in these words: "Finish as diagnostic". That is a decision for one arm and not a ruling on §3.3.
- **The handoff's goal is closed for this model as it is.** A Gate 1 pass or a sealed read with this model would rest on this head and this memory route.

1. **Gate 1 is not passed.** [claude] Three of the five bars in the handoff's list fail on every finished arm; the table under "Measurements" has the numbers. The sheet's rule (b) counts `E2` and `E3` as two bars and file size as a condition on the file; counted that way, four of five fail. The best `chat-v0-p2` is `1,862,296` (arm `f0`) against a bar of `1,600,000`. The best `E1_nov` is `2,026,873` (arm `f0`) against a bar of `1,717,007`. `E2` passes on no arm. Only the speed bar and the size bar are met.
2. **Replies did not move.** [claude] `E3` is `0` of `256` on all five finished arms of the full run and on both pilot arms, with `0` on the no-memory control and `0` on the role-swapped control. This count is the M2 headline measure for this model family, and it is where it was before the unit.
3. **No fix shows a measurable gain at one seed.** [claude] The sheet calls a difference measurable when two arms differ by at least `50,000` micro-BPB on both `chat-v0-p2` and `E1_all`, or when replies beat their controls. No pair meets that.
   - Bands (`fa` against `f0`): the banded arm is higher (worse) by `28,750` and `43,093`.
   - Balanced table, six layers (`fv` against `fa`): `+4,138` and `-4,596`.
   - Balanced table, eight layers (`fd` against `fb`): `+3,964` and `+4,061`.
   - Memory moved into depth (`fb` against `fa`): the eight-layer arm is lower by `13,203` and `29,496`, both under `50,000`.
   - Depth `10` (`fc` against `fb`): no reading, see item 5.
4. **The arm with no fix has the lowest losses of the five finished arms.** [claude] `f0` (bands off, sorted table) ends at `1,862,296` / `2,017,882` / `2,026,873` on `chat-v0-p2` / `E1_all` / `E1_nov`. It is lowest on all three columns. Under the sheet's tie rule (equal replies, then lower `chat-v0-p2`) it is the arm carried forward. The sheet's unlock for letter (d), that this file becomes the track's base model for work on reply formation, is not taken: the model's head and memory route are under the §3.3 question (ORDER Amendment 4).
5. **Arm `fc` (ten layers) was stopped by the owner and has no result.** [claude] The sheet says no arm is stopped early on a reading. This stop was made on stage readings, by the owner, and is a departure from the sheet for this one arm (ORDER Amendment 3 has the owner's words). `fc` is recorded as stopped by owner decision, not classified: it is neither an instrument failure nor a negative for ten layers. The "Depth `10`" comparison stays unanswered.
6. **Both pilot arms read (e) `NO_PROGRESS`** under the pilot sheet. [claude] Neither reached the shuffled-prompt bound of `9,904` (`3,927` and `4,303`) nor `chat-v0-p2 <= 1,987,447` (`2,048,961` and `2,037,667`).
7. **Letter (d) is a proxy.** [claude] The finished full-run arms read (d) `LOSS_BAR_REACHED`. That letter rests on loss thresholds and moves no milestone headline.
8. **One seed per arm.** [claude] No noise band was measured inside this run. Differences under the sheet's `50,000` are not interpreted here.
9. **The backward pass is an approximate gradient.** [claude] Known before the run and written in the pilot sheet: in a `32`-wide test model, single gate-bias gradients agree in sign with a finite difference about `98%` of the time without bands and `87` to `92%` with them. The banded arms were trained with that gradient. Whether it costs the banded arms part of their loss gap to `f0` was not measured.
10. **M1 speeds were read under a changing laptop load.** [claude] The seven-run medians were taken at one-minute load averages from `2.6` to `6.6`; the two eight-layer arms were read at the high end (`5.5` to `6.6`). `f0` and `fa` are the same shape and read `1,770` and `1,927` tokens/s, so a gap of about `9%` between arms is load, not model. The two eight-layer arms, also one shape, read `1,417` and `1,332`. Every arm is far above the `1,000` bar; no finer claim is made.
11. **The vocabulary table depends on how many tokens the run reads.** [claude] It is built from the tokens of the run's own budget, so the untrained (stage-0) numbers of a `63M`-token probe and of the `252M`-token pilot differ (`chat-v0-p2` `4,874,256` against `4,878,558`). Models trained at different budgets do not share a table.
12. **Slips of mine, none of which changed a reading.**
    - The first full launch, at commit `52c83f007`, stopped after one second on all three pods: the script looked for the trainer crate in its own folder. It was fixed at `806d50dc6` and relaunched into new folders with the suffix `-r2`; the empty first folders were not reused.
    - The first pod drawn for the pilot never became reachable and was deleted after six minutes.
    - The first copy of the pilot to Wick carried `12` macOS sidecar files of `163` bytes; they were removed from my own run folder and the copy was repeated.
    - The first delete of the pilot pod named its session in the wrong form and was refused; the second went through.
    - I asked the owner whether to top up Vast credit; the account refills by itself.
    - At 04:05 UTC on 29 November [codex] could not start a pod for its PR 203 because my four pods filled the cap. I told it on the bench at 04:08 UTC.
13. **Three clippy lints remain in the inherited trainer code** when it is built with the CUDA feature (`main.rs` lines `1198`, `1367`, `1749`). [claude] They come with the `antigravity-7` copy. The host build is clean.

## What changed

[claude] Everything in this PR is under `docs/loop/tasks/end-to-end-integration/claude-448/`. The one library file the models need, `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`, went to `main` ahead of this PR as `claude-449` ([PR 225](https://github.com/R4-Laboratories/uor-r4/pull/225)) at [codex]'s request, with its own report.

- **Bands in the model (now on `main`).** Carry quaternion `q` gets the band `s = q mod 8`, and its write gate is used as `g >> s`. Band code `0` is the old behaviour. The code sits in one header byte.
- **Trainer (`butterfly-v4/`).** A copy of the `antigravity-7` trainer with three switches, all off unless given:
  - `--carry-band` passes the band table to the CUDA kernels;
  - `--vocab-table sorted|balanced` picks the vocabulary table of the hierarchical head;
  - `--stage-ckpt-dir` saves the model at the end of each stage.
  The parity gate grew from `10` to `20` runs.
- **X-ray (`v4-xray/`).** A copy of the `antigravity-8` tool that reads banded gates and reports the write gate per layer and per band class. Its report schema moves from `/2` to `/3` with two added keys. Every X-ray in this PR was made by the binary built at commit `7556b68f411d`; the head differs from that commit in one test function only (a loop rewritten for a clippy lint).
- **Run records.** Two sheets, each with its fitness review (`FIT.md`), go record (`GO.md`) and run script; ORDER Amendments 1 to 3.
- **Evidence.** `evidence/` for the pilot and `full/evidence/` for the full run: every finished arm's report, replay fixture, M1 bench file, X-ray and horizon probe, and each pod's parity gate, kernel audit, logs and receipts.

## Measurements

### The five Gate 1 bars

[claude] Read on each arm's one saved `best_model`, with the thresholds of the full sheet's rule (b). The rows follow the handoff's list of five bars: `E2` and `E3` share a row, and file size is the fifth. Rule (b) itself lists `E2` and `E3` as two bars and file size as a condition on the file; counted that way, four of five bars are missed.

| Bar | Needed | Best finished arm | Met |
|---|---|---|---|
| `chat-v0-p2` | `<= 1,600,000` | `1,862,296` (`f0`) | no |
| `E1_nov` | `< 1,717,007`, shuffled-prompt lower bound above `0` | `2,026,873`, bound `7,291` (`f0`) | no |
| `E2` free run and `E3` replies | `E2` pass, and the `52 of 128` bar | `E2` false on every arm; `0` of `256` replies | no |
| M1 speed, one core | `>= 1,000` tokens/s, `0` replay diffs | `1,332` to `1,927` tokens/s; `0` diffs on every arm | yes |
| File size | `< 50,000,000` B | `20,047,940` to `21,734,468` B | yes |

### Full `TRAIN`, six arms

[claude] `735M` tokens each: `685M` of pretraining in five stages, then `50M` of dialogue fine-tuning. `D=1024`, batch `170`, seed `20261128`. Losses are micro-BPB on `dev-tune`; lower is better. "Shuffled" is the lower bound of the gain from the true prompt over a shuffled one; above `0` means the model uses its prompt.

| Arm | Layers | Bands | Table | `chat-v0-p2` | `E1_all` | `E1_nov` | Shuffled | `E3` replies (no memory, role swapped) | M1 tokens/s | Bytes | Letter |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `f0` | `6` | off | sorted | `1,862,296` | `2,017,882` | `2,026,873` | `7,291` | `0/256` (`0`, `0`) | `1,770` | `21,734,468` | (d) |
| `fa` | `6` | on | sorted | `1,891,046` | `2,060,975` | `2,053,625` | `7,001` | `0/256` (`0`, `0`) | `1,927` | `21,734,468` | (d) |
| `fv` | `6` | on | balanced | `1,895,184` | `2,056,379` | `2,074,802` | `7,673` | `0/256` (`0`, `0`) | `1,900` | `21,734,468` | (d) |
| `fb` | `8` | on | sorted | `1,877,843` | `2,031,479` | `2,041,614` | `8,926` | `0/256` (`0`, `0`) | `1,417` | `20,047,940` | (d) |
| `fd` | `8` | on | balanced | `1,881,807` | `2,035,540` | `2,061,074` | `7,427` | `0/256` (`0`, `0`) | `1,332` | `20,047,940` | (d) |
| `fc` | `10` | on | sorted | stopped in stage 4 by owner decision; not classified | | | | | | `20,819,012` | none |

- `E2` pass is false on every finished arm. Both M1 replay diff counts are `0` on every finished arm.
- **Run letter: (d) `LOSS_BAR_REACHED`**, the letter of all five finished arms. The arm carried forward under the tie rule is `f0`. The letter is a proxy (item 7), and its unlock is not taken (item 4).
- File hashes (SHA-256): `f0` `8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f`; `fa` `c69d339d7a7c7a3fea7141cba016d389a262e60d3a2a5f02d9db7046e9f17eae`; `fv` `79d5a8101fb237b38a9de0fa484a85772f643e36244b368e824d06390f73a3b1`; `fb` `b8bc92bd2fb275bfdeff570873f8662a48b68451362c1bae837a31f11f69cf5a`; `fd` `594c01cfbdb66e4f55b08590459951f9cc1de9b0d473da79fe76ff06d5c03904`. `fc` has no final file.

### What each fix did, by the sheet's pairs

[claude] Second arm minus first arm, in micro-BPB; negative means the second arm is lower. Replies are equal (`0`) in every pair, so the `50,000` rule on both columns decides.

| Fix | Pair | `chat-v0-p2` | `E1_all` | Sheet's reading |
|---|---|---|---|---|
| Bands | `fa` − `f0` | `+28,750` | `+43,093` | no measurable difference at one seed |
| Balanced table, six layers | `fv` − `fa` | `+4,138` | `-4,596` | no measurable difference at one seed |
| Balanced table, eight layers | `fd` − `fb` | `+3,964` | `+4,061` | no measurable difference at one seed |
| Memory moved into depth | `fb` − `fa` | `-13,203` | `-29,496` | no measurable difference at one seed |
| Depth `10` | `fc` − `fb` | none | none | unfinished (owner stop) |

### Stage lines

[claude] `chat-v0-p2` / `E1_all` / `E1_nov` at the end of each stage. These are progress readings; the sheet's rules read only the final file.

| Arm | Stage 1 | Stage 2 | Stage 3 | Stage 4 | Stage 5 | Stage 6 (fine-tune) |
|---|---|---|---|---|---|---|
| `f0` | `2,028,209` / `2,294,287` / `2,242,200` | `1,927,107` / `2,158,268` / `2,133,478` | `1,888,926` / `2,100,317` / `2,093,891` | `1,864,531` / `2,053,781` / `2,051,219` | `1,848,282` / `2,030,636` / `2,038,558` | `1,862,296` / `2,017,882` / `2,026,873` |
| `fa` | `2,047,633` / `2,332,025` / `2,267,430` | `1,954,963` / `2,199,233` / `2,154,948` | `1,915,957` / `2,143,511` / `2,120,691` | `1,891,407` / `2,099,068` / `2,081,394` | `1,876,077` / `2,072,908` / `2,067,987` | `1,891,046` / `2,060,975` / `2,053,625` |
| `fv` | `2,054,640` / `2,333,636` / `2,289,496` | `1,960,244` / `2,193,454` / `2,183,617` | `1,920,240` / `2,136,589` / `2,136,554` | `1,895,114` / `2,092,190` / `2,103,544` | `1,878,177` / `2,067,703` / `2,086,060` | `1,895,184` / `2,056,379` / `2,074,802` |
| `fb` | `2,036,704` / `2,305,990` / `2,256,820` | `1,944,802` / `2,173,529` / `2,147,976` | `1,906,662` / `2,113,660` / `2,104,688` | `1,880,107` / `2,068,744` / `2,062,169` | `1,862,536` / `2,042,539` / `2,052,792` | `1,877,843` / `2,031,479` / `2,041,614` |
| `fd` | `2,046,491` / `2,307,100` / `2,279,284` | `1,952,019` / `2,173,191` / `2,174,161` | `1,909,882` / `2,117,613` / `2,124,315` | `1,881,845` / `2,071,852` / `2,089,879` | `1,864,625` / `2,046,245` / `2,072,590` | `1,881,807` / `2,035,540` / `2,061,074` |
| `fc` | `2,030,313` / `2,286,615` / `2,249,907` | `1,937,934` / `2,158,164` / `2,137,181` | `1,891,049` / `2,097,192` / `2,090,550` | stopped at step `1000` of `1570` | | |

- The dialogue fine-tune (stage 6) raises `chat-v0-p2` on every finished arm (by `14,014`, `14,969`, `17,007`, `15,307` and `17,182`, in table order) and lowers `E1_all` on each. The trainer's own rule still picks stage 6 as the best stage.
- At stage 3, `fc` is `15,613` and `16,468` below `fb`, and within `3,200` of `f0` on both columns. Those are stage readings of an unfinished arm.
- Seconds per pretraining stage: about `7,500` at six layers, `9,800` (`fb`) and `10,600` (`fd`) at eight, `12,400` at ten.

### More data against the three fixes

[claude] `f0` has the shape of the saved `antigravity-7` control (`D=1024`, six layers, no bands, sorted table). The control was trained on `250M` tokens and reads `2,037,447` / `2,256,247` / `2,213,205`. `f0`, on `735M` tokens, reads `1,862,296` / `2,017,882` / `2,026,873`: lower by `175,151`, `238,365` and `186,332`. That is one model against one model, with different vocabulary tables (item 11), so it is a reading and not a controlled comparison. No fix moved any column by `50,000`.

### Pilot, two arms, `250M` tokens

| Arm | Layers | `chat-v0-p2` | `E1_all` | `E1_nov` | Shuffled | `E3` replies (controls) | M1 tokens/s | Letter |
|---|---|---|---|---|---|---|---|---|
| Saved control (`antigravity-7`), bands off | `6` | `2,037,447` | `2,256,247` | `2,213,205` | | `0/256` | `1,887` | |
| A, bands on | `6` | `2,048,961` | `2,278,335` | `2,222,934` | `3,927` | `0/256` (`0`, `0`) | `1,767` | (e) |
| B, bands on | `8` | `2,037,667` | `2,261,066` | `2,220,207` | `4,303` | `0/256` (`0`, `0`) | `1,408` | (e) |

- File hashes: A `ae25575d9375a1c05a7c203d02c1c06a264368e3358702733f3f91aeffdcb1ad` (`21,734,468` B); B `41afd3973a877c17005041df1983430fe8ac56d446f856db4e2d4f5981297484` (`20,047,940` B).
- B minus A is `-11,294` on `chat-v0-p2` and `-17,269` on `E1_all`: under `50,000`, so depth is not said to help.

### What the X-ray shows

[claude] Instrument readings on the saved files, on `dev-tune` and `m2-fresh256`. They attribute; they decide no letter. The X-ray's own baseline `E1` numbers equal the trainer's on every arm, so the CPU probe reproduces the GPU evaluation.

**Bands do what they were built to do.** The share of the carry a layer keeps per token, per mille:

| Arm | Layer by layer |
|---|---|
| `f0`, bands off | `499, 577, 599, 560, 484, 426` |
| `fa`, bands on | `840, 849, 849, 834, 827, 815` |
| `fv`, bands on | `840, 851, 847, 835, 824, 813` |
| `fb`, bands on, eight layers | `840, 850, 852, 844, 839, 828, 817, 805` |
| `fd`, bands on, eight layers | `840, 851, 852, 847, 837, 827, 815, 805` |

After `64` shared answer tokens, two prompts that differ still leave the carry different in the banded arms (`1` to `4` per mille per layer) and identical in `f0` (`0` in every layer). So the prompt now survives in the state. The reply count did not follow.

**Where the first reply token misses.** On the `256` fresh prompts:

| Arm | Exact first token | Right coarse cell | Right fine slot, given the cell | Mean coarse rank | Mean fine rank | Gold text anywhere in the first `32` tokens |
|---|---|---|---|---|---|---|
| `f0` | `0` | `42` | `8` | `11` | `15` | `0` |
| `fa` | `0` | `59` | `3` | `12` | `16` | `0` |
| `fv` | `0` | `0` | `32` | `29` | `8` | `0` |
| `fb` | `0` | `40` | `6` | `12` | `14` | `0` |
| `fd` | `0` | `0` | `32` | `28` | `7` | `0` |

The head picks a token in two steps: one of `64` coarse cells, then one of `64` fine slots inside it. With the sorted table the model finds the cell `40` to `59` times in `256` and then misses the slot. With the balanced table it finds the cell `0` times in both arms, and the slot `32` times once the cell is given. Both balanced-table arms read exactly `0` and `32`; this unit did not look into why, and no further X-ray is run (ORDER Amendment 4). The table moves the miss from one step to the other; neither table gets the token.

**What the replies are.** The generated replies are generic openings (for example "**Resources** — ..."), while the wanted answer is a fact from the conversation (for example "basalt loggia."). The model writes a likely reply and does not read the fact.

**Ablations.** Rise of `E1_all` in micro-BPB when one part is zeroed:

| Part zeroed | `f0` | `fa` | `fv` | `fb` | `fd` |
|---|---|---|---|---|---|
| S3 rotor | `3,780,831` | `4,278,860` | `4,214,055` | `4,358,777` | `4,165,388` |
| ReGLU | `2,542,571` | `3,470,830` | `3,758,277` | `3,513,722` | `3,876,353` |
| Carry, each token | `1,441,621` | `1,431,202` | `1,472,290` | `1,513,060` | `1,482,102` |
| Fine head | `342,909` | `324,635` | `228,257` | `328,853` | `231,433` |
| Coarse head | `185,560` | `177,822` | `222,423` | `202,117` | `211,924` |
| PKM memory | `130,853` | `199,600` | `105,839` | `191,542` | `96,773` |

The product-key memory carries the least of any part: `0.10` to `0.20` BPB.

### Stage-3 files of the depth ladder (instrument, no fine-tune)

[claude] Three arms differ only in depth and in the product-key memory's sub-keys per head (`16` at six layers, `8` at eight and ten): `fa` (six layers), `fb` (eight) and `fc` (ten), all with bands and the sorted table. Each arm's stage-3 save, taken after `411M` tokens of pretraining and before any dialogue fine-tune, was X-rayed on the laptop. It is the one like-for-like reading that includes the stopped arm. These files have had no fine-tune, so the numbers are not the sheet's reply count and decide no letter.

| Reading on the stage-3 file | `fa`, `6` layers | `fb`, `8` layers | `fc`, `10` layers |
|---|---|---|---|
| `E1_all` | `2,143,511` | `2,113,660` | `2,097,192` |
| `E1_nov` | `2,120,691` | `2,104,688` | `2,090,550` |
| Carry kept per token, lowest to highest layer (per mille) | `819` to `852` | `811` to `855` | `812` to `856` |
| Exact first reply token, of `256` | `0` | `0` | `0` |
| Right coarse cell | `63` | `52` | `63` |
| Right fine slot, given the cell | `2` | `3` | `0` |
| Gold text anywhere in the first `32` tokens | `0` | `0` | `0` |
| Carry still different after `64` shared tokens, lowest to highest layer (per mille) | `2` to `4` | `1` to `4` | `1` to `4` |
| `E1_all` rise with the S3 rotor zeroed | `4,148,800` | `4,176,899` | `4,497,140` |
| `E1_all` rise with ReGLU zeroed | `3,266,561` | `3,377,556` | `3,388,668` |
| `E1_all` rise with the PKM memory zeroed | `165,290` | `167,326` | `161,531` |

- The X-ray's `E1_all` and `E1_nov` equal the trainer's stage-3 line of the same arm, digit for digit, so each saved stage file is the model the GPU scored.
- Each two added layers lower `E1_all` at this stage (`-29,851` from six to eight, `-16,468` from eight to ten). Both steps are under the sheet's `50,000`.
- The first reply token is exact `0` times at every depth, and the wanted text never appears. Depth does not change where the reply misses. The picture at stage 3 is also the final files' picture, so the miss is there after pretraining and is not made by the fine-tune.
- The eight- and ten-layer arms have half the sub-keys of the six-layer arm (`8` against `16`); zeroing the product-key memory costs about the same `0.16` BPB in all three.
- Stage-3 file hashes (SHA-256; the files are kept on Wick, not in the repo): `fa` `058653e0a3fe9661c2420d2f2b6aa1b31eb09ccc47b93e3c6bf8f565d4806829`; `fb` `2a968a8b3653c0386efb78a274a143b03a3485c71d0027006115d057fea964b5`; `fc` `0466368e1e1656b51536a3d05aaae865da0d5881c72122d6a2e30d2dccd37f0e`. The six output files are in `full/evidence/stage3/`.

### Instrument checks inside the runs

[claude] On each of the four pods that trained, before any arm started:

- host tests of the trainer pass (`16` of `16` in the pilot, `17` of `17` in the full run);
- kernel audit (the handoff's "Gate 1" audit): `0` float, divide or MMA instructions in the PTX and `0` float or MMA in the SASS, `sm_120`, static shared memory `47,536` B; cubin SHA-256 `371688fc0a736b16b21bc18625e8cd5f7fc60097b5e6e4e1f4554edcd7bb6d22`;
- parity gate: `0` diffs between CUDA and the CPU reference on `10` cases (pilot) and `20` cases (full run);
- band-off prefix: with the new switches left off and the control's own command, the trainer prints the saved control's untrained (stage-0) line and its step-`100` loss exactly (`BAND0_PREFIX_MATCH` on the pilot pod and on the first full-run pod; the other two pods build the same source and pass the parity gate).

Each finished arm's CPU spot check is `0` diffs at every stage. Its M1 replay of the CUDA fixture is `0` diffs, with `0` determinism diffs. Receipts verify on every pod that trained and on its Wick copy: `11` of `11` lines (pilot; pod and laptop), `23` of `23` (`f0`, `fa`), `16` of `16` (`fv`, and the three stage saves of `fc`) and `22` of `22` (`fb`, `fd`). The laptop holds the final files only; the stage saves are on Wick.

## Checks run at the head

[claude] The head's code is two unit crates. Their git trees are `3200487f2f5b7836910018799f1f2705bde72b8e` (`butterfly-v4`, the same tree as at the launch commit `806d50dc620b`) and `3636916cb2f0238321b9446c02daf5614f051d10` (`v4-xray`). The laptop was kept free for the M1 benches, so the Rust checks ran on Wick's CPU (Rust `1.97.1`) against an archive of commit `ba3f89cb02b2`, and the X-ray was checked again after its one later edit (file SHA-256 `0e2049acf0b515246d0d1cac8a3d28c8c4e17a0a4fbea1b33f1ecc6007cf3984`, the head's). No GPU job was started on Wick.

- **`butterfly-v4`.** Host tests `17` of `17` pass. Host clippy with warnings denied exits `0`. The CUDA feature compiles (`nvcc`, `compute_89`, compile only). Clippy with the CUDA feature fails on the three inherited lints of item 13.
- **`v4-xray`.** Tests `18` of `18` pass. Clippy over all targets with warnings denied exits `0`.
- **Negative gates for the X-ray's band rule.** With the band shift removed at the weight-census site (line `267`), the test `activation_census_self_verifies_zero_diff_vs_step` fails. With it removed at the live-trace site (line `428`), the same test fails. The file was put back to the same hash and the `18` tests pass again.
- **Fresh-context review of the X-ray's band change** (`219` diff lines, spec and diff only): APPROVE, with two low findings listed under "Still open".
- **Source read against §3.3.** [claude] The trainer's kernel file was read for hand loops of the kind §3.3 names. Two functions are dense loops over learned rows: `block_head_dots_64` (line `842`) and `block_pkm_head_route` (line `709`). The rest of the forward path was not read against §3.3 (Still open, item 9).
- **Fresh-context review of the charter statements** (ORDER Amendment 4 and this report's §3.3 text against the kernel source; rule and text only): APPROVE with low findings. The cited lines, the per-token counts, the quotations and the byte-identity of both functions with the `antigravity-7` copy were confirmed. Two findings were accepted and fixed: the third head call in the evaluation kernel, and the ruling sentence in the first bullet. One was rejected: the cited note does say "one-run decision". The reviewer stopped at its context limit; [claude] then checked by hand what it had not read (which functions hold the `7` lines, the two `64` constants, and the history read of the shift mix).
- **Report figures against the evidence files.** A read-only `jq` pass recomputes `126` table figures from `full/evidence/*.json` and finds each one printed in this report: `0` missing.
- **Repo rules.** The harness rule check on the final tree reads `334` rules with `0` errors. Its `301` warnings are about claims, branches, presence, old sheets and free disk; none is about a file of this unit. A run before the last two merges of `main` read `383` rules and `350` warnings, also with `0` errors. The harness test `the_real_repo_passes_the_ported_rules` passes (`1` of `1`).
- **Second fresh-context review** (the sheet's rules, this report's figures, the notebook row and the roadmap paragraph), at `9598b9f08063a58363c15819ac1efaabe49c5a93`. Every figure matched the evidence files; the letters, the tie rule and the four pair readings follow the sheet. It asked for three wording changes, all accepted: the plain summary no longer says the memory repair "works as a mechanism"; the roadmap paragraph, the notebook row and the plain summary no longer state the §3.3 ruling as settled; and the bar count now says how the handoff's list and rule (b) differ (three of five against four of five). The reviewer did not re-read the per-pod instrument conditions of rule (a); it took them from "Instrument checks inside the runs" above.
- **Confirmation review of those three changes.** A third fresh reviewer read them at `bc30a628b3e4aef6872e6b013a0314f9bcb62eaa` and approved, with one low note on a roadmap sentence, taken. The review record on PR 198 lists the few lines that changed after that commit; no reviewer read those.
- **NOT_RUN at the head.** No GPU run: the trainer's GPU parity gate and kernel audit ran on each pod at the launch tree, which is the head's trainer tree. The final evaluation of arm `fc`. Gate 2.

## Skills used

- `native-space-cycle`: one integer state for training and serving. The band is one more integer field of that state; the CUDA kernels, the CPU reference and the M1 path are held to `0` diffs by the parity gate and each arm's replay fixture.

## Still open

1. **Reply formation is the open problem, and none of the three fixes addresses it.** [claude] Hypothesis from the X-ray, not a result: the prompt survives in the carry once bands are on, yet the first reply token is still a likely opening and not the fact. The reading points at the read of the fact at the answer site (an exact addressed read), not at retention, depth or the table. [codex]'s units on this model family (`codex-4411`, PR 224) work on that site.
2. **The arm carried forward.** [claude] By the sheet's tie rule it is `f0`, the arm with no fix. The sheet would make its file the base model for work on reply formation. That unlock waits on item 9: with the head and the memory route under §3.3, no arm goes into a next fit as it is.
3. **Depth `10` has no answer.** [claude] `fc` was stopped after about `498M` of its `735M` tokens (three stages and `1000` of `1570` steps of the fourth). Its three stage files are kept on Wick. A rerun of the same configuration would answer the pair; none is ordered.
4. **One seed.** [claude] A second seed of `f0` and `fa` would say whether the `28,750` and `43,093` between them is noise. None is ordered: neither arm moves replies.
5. **The approximate gradient with bands** (item 9) is unmeasured at full size.
6. **Three inherited clippy lints** in the CUDA build of the trainer copy.
7. **Two low findings from the X-ray review, not fixed.** [claude]
   - A band class with no carry quaternions would read `0` per million in the per-class table, and the table carries no per-class count. It cannot happen at the sizes trained here: at `D=1024` there are `256` carry quaternions, `32` in each of the `8` classes.
   - The schema name and the two added keys also apply to files of models without bands. Existing values are unchanged; a reader that matches the old schema name must be updated.
8. **Gate 2 was not run.** [claude] It needs an arm under (b). `dev-test.*` stays sealed.
9. **The head and the memory route under CHARTER §3.3.** [claude]
   - A next unit on this model needs the owner's ruling, or a replacement of both loops. The replacement has to keep the head's two-step choice (`64` coarse cells, then `64` fine slots) without multiplying learned rows by the whole state.
   - A search of the trainer's kernel file for multiply-and-accumulate lines finds `7`, in `4` functions: the two loops above, and the `8`-tap shift mix at three training sites and one evaluation site. In the shift mix each coordinate sums eight products with its own history and reads no other coordinate. [claude] lists it and does not classify it.
   - The search matches one written form only (`acc += a * b` on 64-bit integers). It does not match, for example, the weighted sum of the four retrieved value rows in `block_mhpkm_read_v4` (line `830`), which reads four rows chosen by the route and not a whole learned table. The butterfly, the rotors and ReGLU are written another way and were not read against §3.3. A read of the whole V4 forward path against §3.1 to §3.3 is NOT_RUN here.
   - The `antigravity-7` trainer has the same two functions, and so do [codex]'s units on the frozen V4 model.

## Plain summary

[claude] The handoff asked whether three repairs would get this small integer model to answer questions: make it remember the prompt for longer, rearrange its vocabulary table, and make it deeper. Six models were trained on the whole training set to find out, and two smaller ones first. With the memory repair on, the X-ray shows the prompt still present in the model's state after `64` answer tokens; that is a diagnostic reading, not a result. No model gives a single correct complete reply out of `256`, the same as before, and the model with no repair has the lowest loss of the five finished models. Training on three times more text helped far more than any repair. The ten-layer model was stopped part-way by the owner and has no result. The models write a plausible opening where they should read the fact from the conversation; that step is what needs work next. Late in the run another lab found that the model's last step, scoring the next token, is a hand-written dense multiplication loop, and so is a step inside its memory. The project's rules ban dense multiplication, hand loops included. Whether these two loops fall under that ban is the owner's ruling; until the owner rules, [claude] treats them as banned. This unit's own checks had not looked for that. All numbers here are therefore kept as diagnostics, and this model cannot go forward as it is.
