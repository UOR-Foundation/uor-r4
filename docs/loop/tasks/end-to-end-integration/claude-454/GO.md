# Pre-run review and go decision (`claude-454`, the conversation look-back run)

- **Lab:** `claude`
- **Date:** 2026-11-30 (UTC)
- **Roadmap item:** `end-to-end-integration` (References #176, #24)
- **Decision:** **GO**, taken by the `[claude]` top session under CHARTER §5.1 and §5.10 after its own pre-run review and the non-author `TEST FITNESS: FIT` in [FIT.md](FIT.md). Logged for Casey, who can reverse it.
- **Owner's words in chat, verbatim:** "Yes, run it" (`2026-11-30T02:45:19Z`), in answer to "Run the look-back test as laid out — yes, or not yet?". On compute: "you may rent vast gpu's if you need as much as you need to complete this work".
- **The lab's reading, not the owner's words:** the yes releases this one run of this one test. It releases no Studio listing, no public hosting of a Butterfly file, no milestone change and no ruling on CHARTER §3.3.
- **A second go, after the first launch.** The owner approved told-fact training in both arms once the first launch was under way. The first launch was stopped and the same two arms were launched again with it. That decision, its owner words and its checklist are under "Relaunch with the told-fact slice" below; the sections before it describe the first launch as it was.

## Pre-run checklist

1. **Whole-project chain.**
   - M2 counts complete correct replies on one saved model. Every finished arm of `claude-448` gives `0` of `256` told-fact replies.
   - [claude]'s diagnosis: the model keeps no record of the conversation. Two conversations that last differ `58` tokens before the reply get the same `48` reply tokens.
   - The free check cleared its bar: the read names the right next reply token, where saved `f0` picks wrong, on `22,358` per million reply targets against a bar of `20,000` ([evidence/lookback-count-f0.json](evidence/lookback-count-f0.json)).
   - This run asks one thing: when the model is handed that read at its input, does it learn to use it.
2. **Tools and inputs.**
   - **Code.** Library, trainer and both CUDA kernels at `c7d01437382434ed6986c49c3e10db0c5d4c761a`; one more test at `0aec49488f151da375a158718221e4e41112ced5`. Two fresh-context code reads: `PASS WITH LOW` each ([FIT.md](FIT.md)).
   - **Parity.** GPU against CPU on `40` finite runs, `20` of them with a non-zero table: `0` diffs ([evidence/finite-454.json](evidence/finite-454.json)). The run repeats this gate on the pod before any arm starts.
   - **Native space (D85).** One `i16` Q15 state and one set of operators for training and serving; the read is one function called by the trainer, the scorers and the serving session. Replay oracles in this run: the parity gate, the batch-`192` prefix against the saved control's log, the untrained arms printing equal losses, the CUDA-against-CPU replay fixture, and the client against the scored free-run path (I8).
   - **Inputs.** `STAGE_OK` on the pod at `2026-11-30T04:01:29Z`: the eleven files hash to the trainer's pins; the corpus folder holds exactly the seven named files; no `dev-test` name is on the pod. Sources: the seven corpus files and `heldout.u16` from Wick ZFS, `tokenizer.json` from Wick, the two `m2-fresh256` files from the project store.
3. **What a pass and a fail unlock.** [SHEET.md](SHEET.md) §4. A pass leads to one full-size build with the look-back, put forward for the Studio; a listing still needs the owner's word. Anything else leads to a stop: no further memory, band or window variant, the replies shown in words, and an account of what [claude] does not understand. Neither outcome leads to another run of this test.
4. **Non-author FIT.** `TEST FITNESS: FIT` and `SCRIPT VERDICT: PASS`. Two full reads said `NOT FIT`; every finding was applied; a third reader confirmed the last four fixes from the diff. The record is [FIT.md](FIT.md).
5. **Compute lease and caps.**
   - One Vast `2 x RTX 5090` pod, `vast-63260412`, Alberta, `$2.042/h`, created `2026-11-30T03:47:11Z` through `scripts/pod/uor-pod`.
   - Lease `claude/c454`, GPUs `0` and `1`, until `2026-11-30T15:47:11Z`.
   - `uor-pod status` at `04:00` UTC: `1` pod of `4`, `$2.04/h` of `$8.00/h`.
   - A completion watcher runs on the laptop. Results go pod to laptop to Wick with hashes compared; stage saves go to Wick only, so the laptop disk does not fill. The pod is deleted when the results are saved (L-004). A healthy run is not cancelled for time: the lease is renewed.

## Changes from the ORDER, each a decision review by the top [claude] session

- **Batch `170` for both arms** (ORDER Amendment 1).
- **A pass also needs the control to fail** (ORDER Amendment 2).
- **The host check runs beside the GPU run, not before it** (ORDER Amendment 4). It is not in the ORDER's cancel probe. The table's wiring is covered before any arm starts by the parity gate, the smoke and the equal untrained losses. The host check's reading is used when a result is classified.

## Open rule question

- The V4 head (`block_head_dots_64`) and its memory route (`block_pkm_head_route`) are hand-written dense loops. Whether they break CHARTER §3.3 is the owner's to rule, and the owner has not ruled.
- Every reading of this run is therefore **diagnostic only**. A full-size model that follows a pass is not called a milestone model while those loops are in it.
- **Answered by D94 (`2026-11-30`), after the first launch.** The owner amended CHARTER §3.3, owner's words: "Bounded integer dot products are permitted in routing, dynamic in-context associative/KV reads, and hierarchical output heads (including `block_head_dots_64`, `block_pkm_head_route`, and dynamic in-context KV reads)." Both loops are permitted by name. The lab's reading, not the owner's words: this unit's readings stay diagnostic for a different reason, which is that the owner was asked for one test run and no milestone field was put to the owner.

## On-pod pre-flight and launch

Written after the launch. All times are UTC on 2026-11-30.

- **Source on the pod.** A `git archive` of `8789829904df2b7f81aeb080fa5d1cb5d7c417a8` for the smoke and for the run. The pod's stamp for both:
  - `dispatch.sh` `efd3667fc128e0bbebfee637eb420def7414de15f32a218b7c7e7cfc96fafd75`
  - `SHEET.md` `f50034253d4ebc80a20d5725343a0ff7b2c78a5b56842fb47d808074218c72d4`
  - trainer `main.rs` `5edab524e2282d7c73fcb4d5d4a2153df5084ad62390da57b696023976c9fb34`
- **Smoke** (`20261130-claude-454-smoke`: both arms end to end on `2,000,000 + 500,000` tokens, one per GPU). Its losses and replies are not readings.
  - Parity on the pod: `Gate 2 V4 finite parity PASSED (0 diffs across all 5 configs, with and without the conversation look-back, including D=1024 & carry streaming)`, `40` finite runs.
  - Untrained, both arms print `[v4 stage 0] chat-v0-p2=4925768 E1_all=7400176 E1_nov=4687344`.
  - `smoke bytes: control 21734468, look-back 46900292`.
  - Last step lines: `tok/s=18329` (control) and `tok/s=17843` (look-back).
  - `SMOKE_OK: /workspace/uor-r4/runs/20261130-claude-454-smoke`, log closed `04:15:54`.
- **Run** (`20261130-claude-454-run1`, mode `full`), dispatch started `04:16:31`, pid `9518`.
  - Parity gate repeated before any arm: `0` diffs.
  - **I4, the batch-`192` prefix on GPU 1.** `BAND0_PREFIX_MATCH: stage-0 line and step-100 loss equal the saved control log`. Its step-100 line, printed `04:34:07`: `100/1013 gstep=100] win_loss_q15=1154802 st_loss_q15=1154802 tok/s=10324`. The prefix is the saved control's own command, which has no sorted table, so it runs at about `10,300` tokens/s against about `18,300` for the arms.
  - **Control `c0`, GPU 0**, started `04:17:49`: `[v4 stage 0] chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180 params=10863104 bytes=21734468 D=1024 L=6 ReGLU=4 H=8 sk=16`. Step 100: `win_loss_q15=1161356 tok/s=18291`. Step 200: `win_loss_q15=490192 tok/s=18310`.
  - **Look-back `lb`, GPU 1**, started `04:34:19`, after the prefix: `[v4 stage 0] chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180 params=23446016 bytes=46900292 D=1024 L=6 ReGLU=4 H=8 sk=16`.
  - **I5, equal untrained losses.** The two stage-0 lines agree on `chat-v0-p2`, `E1_all` and `E1_nov`. With the table all zero the look-back arm scores exactly as the control does.
  - The look-back arm starts about `17` minutes behind the control because the prefix holds GPU 1 first. Both arms see the same batches in the same order; nothing in the sheet depends on the two finishing together.
- **Watchers.** Two on the laptop: one for the prefix (ended on the match) and one for `CLAUDE_454_COMPLETE` or `CLAUDE_454_ENDED_WITH_FAILURE`.
- **Save path rehearsed.** The pod to laptop to Wick copy with receipts compared was run on a small sealed folder on the pod before the run ends: `SAVE_OK three copies agree`.

## Relaunch with the told-fact slice (ORDER Amendment 5)

All times are UTC on 2026-11-30.

- **Decision:** **GO** for one relaunch of the same two arms with the slice, on the same pod. Taken by the `[claude]` top session under CHARTER §5.1 and §5.10 after its own pre-run review and the non-author `TEST FITNESS: FIT` on the amended sheet ([FIT.md](FIT.md)). Logged for Casey, who can reverse it.
- **Owner's words, verbatim:** "Yes, add it" (`04:19:01`), typed in the chat of the [claude] session that built the slice, in answer to "Should I add told-fact training to both arms of the look-back run before it starts: "Yes, add it" or "No, run as approved"?" (`04:18:02`).
- **What the owner was told that was wrong.** The question said the run "hasn't started" and that the cost was "none extra". The first launch had started at `04:16:31`, before the question was asked. [claude] says so to the owner in chat.
- **The lab's reading, not the owner's words:** the yes covers the slice in both arms of this one run. It covers no second pod, no longer budget and no build.
- **D94, owner's words:** "Hold all multi-hundred-million-token full-corpus runs (`claude-448` style) and all rented GPU pods until Gate 0 below passes." Asked whether that stops this pod, the owner answered "Let it finish (Recommended)". The lab's reading, not the owner's words: this pod finishes this unit, nothing is rented after it, and any full-size build waits for Gate 0.

### Why the first launch was stopped, and how

- The trainer saves weights only at the end of a stage and keeps one optimizer state, so a slice cannot be added to a run in flight. The three options and the one taken are in ORDER Amendment 5.
- The first launch trained for `52` minutes. The control reached step `600` of `1,145` in its first pretrain stage and the look-back arm step `400`. Its weights are not used. It was left training until the patched trainer had passed its host tests; it was stopped while the second fitness read of the sheet was out.
- **Stop**, `05:08:49` to `05:08:51`, by exact process id: the dispatch `9518`, the two arm shells `9840` and `10508`, the two trainers `9846` and `10511`, each checked by its command line first. `0` were left alive. No `receipts.sha256` was written, and a note `20261130-claude-454-run1.stopped.txt` sits beside the folder on the pod.
- **Kept.** Its logs are on Wick under `~/work/claude/c454/out/run1-logs/`, `8` files with hashes. Its pretrain lines are in [evidence/run1-pretrain-lines.txt](evidence/run1-pretrain-lines.txt); check I10 compares the relaunch against them.

### Pre-run checklist: what changed since the first launch

1. **Whole-project chain.** The question is the same. One of the rival explanations was that training never asks for recall; the fine-tune now does, in both arms, so `lb` against `c0` is still a single difference.
2. **Tools and inputs.**
   - **Code.** Trainer and launch script at `67e6fc8d18df432f53c29653d2028a0fd92a953b`. Host tests on Wick: `23` of `23`. Each of the four rules of the fine-tune span has a test that fails with that rule switched off. One fresh-context code read: `PASS WITH LOW`, its three low findings fixed ([FIT.md](FIT.md)).
   - **The slice.** `83,000` generated conversations, `10,157,943` tokens, `3,383,633` of them answer tokens. Built by another [claude] session; it sits on Wick ZFS under `/mnt/plexpool/uor-r4-corpus/inputs/20261130-claude-recall-slice/` and this session only reads it. Staged on the pod at `05:00:46`, both files hashing to the pins in `dispatch.sh`: `tokens.u16` `b6a2fbce62b89293ab8bf707689c6ef4f3a8ce13f96f88a46feb8026595f7ebb`, `response_mask.u8` `a543b6b31ed7461e9d69cf4d606b8bef427639207440dd896831064ee75940f1`.
   - **A name check that fired on the wrong thing.** The staging step looked for any `dev-test` name under `/workspace/c454` and stopped. It had matched two small tracked repo records named `dev-test.json` (`4,786` and `2,118` bytes, under `antigravity-1/evidence/` and `claude-420/run1/`), which arrive inside every `git archive` of the repo. They were listed by name and size and not opened. The sealed corpus is not on the pod: checked again after the stop, the inputs folder holds no `dev-test` name and the corpus folder holds exactly the seven named files.
3. **What each outcome unlocks.** [SHEET.md](SHEET.md) §4, amended: INSTRUMENT, READ NEEDED, CONTROL ANSWERS FAR FACTS, ANYTHING ELSE. No outcome leads to another run of this test and none starts compute. The full-size build that follows READ NEEDED is held by D94.
4. **Non-author FIT.** Two reads of the amended sheet said `NOT FIT`; every finding was applied; a third reader confirmed the last fix and said `TEST FITNESS: FIT`. The record is [FIT.md](FIT.md).
5. **Compute lease and caps.** The same pod and lease. `uor-pod status` at `05:14`: `1` pod of `4`, `$2.04/h` of `$8.00/h`, lease `claude/c454` until `15:47:11`. The relaunch is expected to end between `11:00` and `11:30`; the lease is renewed if it runs longer. The restart costs about two hours of pod time, about `$4` (ORDER Amendment 5).

### Smoke and relaunch

Written after the launch. All times are UTC on 2026-11-30.

- **Source on the pod.** A `git archive` of `67e6fc8d18df432f53c29653d2028a0fd92a953b` for the smoke and for the run. The pod's stamp for both equals the hashes listed in [FIT.md](FIT.md):
  - `dispatch.sh` `ba0369575f0e3764ab2bcdd011704be0a124488161770a6c35d82c6aa30e41cc`
  - `SHEET.md` `fcc8779ad4264c90113dbea5d6029a7f38d540a236cc9cfc8f07c8f98841bf47`
  - trainer `main.rs` `89a787876bd620fc40b5f9943039a820fba5fa6e9663166c9050e740b92c5a5b`
- **Smoke** (`20261130-claude-454-smoke2`, started `05:13:12`: both arms end to end, one per GPU, on a `2,000,000`-token pretrain and a fine-tune that holds the whole slice). Its losses and replies are not readings.
  - Parity on the pod: `Gate 2 V4 finite parity PASSED (0 diffs across all 5 configs, with and without the conversation look-back, including D=1024 & carry streaming)`, `40` finite runs.
  - Both arms print `[v4 sft-mix] 10157943 tokens, 3383633 answer-mask tokens, from /workspace/c454/inputs/recall-slice` and `[v4 sft-mix] SFT span 20397469 tokens: 10239526 from TRAIN, 10157943 from the slice`.
  - Untrained, both arms print `[v4 stage 0] chat-v0-p2=4927956 E1_all=7355480 E1_nov=4674889`.
  - `smoke bytes: control 21734468, look-back 46900292`.
  - Last step lines, step `232` of `232` of the fine-tune: `tok/s=18317` (control) and `tok/s=17806` (look-back). The fine-tune took `1,102` and `1,134` seconds.
  - `SMOKE_OK: /workspace/uor-r4/runs/20261130-claude-454-smoke2`, log closed `05:41:01`.
- **Check I11, the leak search, was run before the launch.** The sheet places it after the launch; running it first is the stricter order, and nothing else about it changed. Record: [evidence/slice-search-i11.json](evidence/slice-search-i11.json), made by `butterfly-v4/src/bin/slice_search.rs` on Wick's CPU.
  - The slice decodes to `26,012,604` bytes from `10,157,943` tokens.
  - **I11 passes:** `0` of the `26` distinct told values of `m2-fresh256` are in the slice, with case kept and with ASCII case folded.
  - **One off-panel value is in the slice:** `9035`, the second value of number `07`, `8` times. By the rule fixed in SHEET §4 both conversations of number `07` are dropped before any reply is read. `near` is counted out of `6`, `far` out of `8`, and the off-panel line out of `14`. The other `15` off-panel values have `0` hits.
  - An earlier pass of the search read the file's `64`-byte header as `32` tokens. The token count disagreed with the manifest, the reader was fixed and given a test, and that record is kept on Wick beside the final one, marked superseded.
- **Run** (`20261130-claude-454-run2`, mode `full`), dispatch started `05:41:20`, pid `14071`.
  - Parity gate repeated before any arm: `0` diffs.
  - **Control `c0`, GPU 0**, started `05:42:41`: `[v4 stage 0] chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180 params=10863104 bytes=21734468 D=1024 L=6 ReGLU=4 H=8 sk=16`, the same three losses as the first launch. Its fine-tune span: `[v4 sft-mix] SFT span 49997818 tokens: 39839875 from TRAIN, 10157943 from the slice`.
  - **Look-back `lb`, GPU 1**, started `05:59:11`, after the batch-`192` prefix, `16` minutes `30` seconds behind the control: `[v4 stage 0] chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180 params=23446016 bytes=46900292 D=1024 L=6 ReGLU=4 H=8 sk=16`.
  - **I4, I5, I9 and I10 pass.** Read at `06:17:09` by the third watcher, which compares the pod's lines with [evidence/run1-pretrain-lines.txt](evidence/run1-pretrain-lines.txt) and then exits.
    - **I4:** the dispatch log prints `BAND0_PREFIX_MATCH: stage-0 line and step-100 loss equal the saved control log` before `lb` starts.
    - **I5:** untrained, both arms print `chat-v0-p2=4920893 E1_all=7362138 E1_nov=4675180`, the three losses of the first launch.
    - **I9:** both arm logs print `[v4 sft-mix] 10157943 tokens, 3383633 answer-mask tokens, from /workspace/c454/inputs/recall-slice` and `[v4 sft-mix] SFT span 49997818 tokens: 39839875 from TRAIN, 10157943 from the slice`.
    - **I10:** the pretrain lines equal the first launch's, as `win_loss_q15` / `st_loss_q15`. The sheet's four lines: control step `100` `1161356` / `1161356`, step `200` `490192` / `825773`, step `400` `315620` / `584415`; look-back step `200` `477018` / `810812`. Two more lines were on the page and are also equal: control step `300` `370492` / `674014`, look-back step `100` `1144609` / `1144609`.
    - Speed at the last of those lines: `18,429` tokens per second (control, step `400`) and `17,776` (look-back, step `200`).
- **Watchers.** Three on the laptop: one for `CLAUDE_454_COMPLETE` or `CLAUDE_454_ENDED_WITH_FAILURE`, one that wakes on a failure line or `45` quiet minutes, and one that compares the early lines for I4, I5, I9 and I10.
- **Scoring kit.** The off-panel count now reports `near` and `far` for each arm and takes the dropped numbers from the committed I11 record. Rehearsed on the first smoke's saved files: `14` conversations counted, `6` near and `8` far, the two locker conversations printed as dropped. Those replies are not readings.
- **A power cut at about `05:30`.** The laptop stayed up on battery and lost its link to the pod for three watcher polls. The pod was not affected: the smoke kept training and closed with `SMOKE_OK`. Wick restarted; this unit had nothing running there, its storage pool reports healthy, and the saved first-launch logs, the I11 record and the slice files hash as before.

## Host check (CPU, Wick, beside the run)

ORDER plan step 4. A toy conversation of `47` tokens: a two-token key, one of `64` values, `40` fillers drawn from `32` kinds, then the key again; the model must give the value. Model `D=64`, `L=2`, batch `16`. `256` fresh conversations are scored through the serving session; chance is `4` of `256`. The binary was built from the trainer at `e66a26241e81cdb6a295eb7348688336566b0266` (its `main.rs` hashes to `7a85b4103ae7dbfc…`); the later commit changes this subcommand only by refusing a zero `--scored`, `--steps` or `--batch` and by a wrapping counter.

| Steps | With the table | Same model, table set to zero | Trained without the table | Record |
|---:|---:|---:|---:|---|
| `400` | `256` of `256` | `2` | `6` | [host-check-steps-400.json](evidence/host-check-steps-400.json) |
| `2,000` | `256` of `256` | `4` | `4` | [host-check-steps-2000.json](evidence/host-check-steps-2000.json) |
| `10,000` | `256` of `256` | `4` | `79` | [host-check-steps-10000.json](evidence/host-check-steps-10000.json) |

- **Reading, by the rule fixed in the code before the first rung ran:** `READ_USED` at every rung. Handed the read, this stack learns to use it on the CPU and the serving session returns the value; with the table set to zero the same model is at chance.
- **What the check does not show.** It is a toy with one fact, one fixed key and a `64`-value answer set. It says nothing about ordinary conversations; that is the GPU run's question.
- **A number that cuts the other way.** Trained without the table, the model reaches `79` of `256` at `10,000` steps, against `4` to `6` at the shorter rungs. On this toy the stack's own carry can move part of the value across `40` tokens when it is trained long enough. So "this stack cannot carry a fact at all" is not what the toy shows; "it has not learned to on real conversations" is what `claude-448` measured (`0` of `256`).

## Merge with main while the run is live (30 November, 07:05 UTC)

Main gained the in-context read of unit `claude-457` in `butterfly_rotor_v4.rs`, the file where this unit adds the look-back read, and PR 241 could no longer merge. Main at `a61b46726d96203cac2e7b7d59e296795d53c360` is merged into the branch at `bf025b5eaf199841eaf1feca8a5379c9377bdda9`. The pod was not touched: it trains from `67e6fc8d18df432f53c29653d2028a0fd92a953b` and nothing on it was rebuilt.

- **Both reads are kept.** A model may hold the look-back table, the in-context read, both or neither. The look-back row is added to the token embedding at the input; the in-context read acts before the final norm, as on main.
- **Decision by the top [claude] session, logged for Casey, who can reverse it: header byte 38 is a bit set.** Each unit had given the value `1` to its own trailing block. Bit 0 (`1`) keeps main's meaning, the in-context read's block. Bit 1 (`2`) now marks the look-back table. With both, the table comes first in the file.
- **The run's `lb` files carry the earlier value.** The pod's trainer writes the table under the value `1`. The reader accepts that one earlier encoding: value `1` with a remainder after the layers that has the table's size and not the in-context block's size. A file read this way is saved again with bit 1, so a re-save differs from the pod's file in the flag byte and the checksum. Scoring reads the pod's own files and compares the hashes of those.
- **Optimizer stream.** The table's update keeps its place right after the layers; the in-context read's slices stay last.

| Check at the merged tree (Wick, CPU) | Result |
|---|---|
| Every test of `uor-r4-native-vector` | `106` pass, `0` fail |
| New test of the earlier encoding, with its reader set aside | fails; passes with the reader restored |
| New test of one model with both reads | one file with both blocks reloads equal; reference step and prepared engine agree on `22` tokens |
| `uor-chat` with the `butterfly-v4-client` feature | builds |
| This unit's trainer crate | `28` tests pass |
| The `claude-457` trainer crate against the merged crate | `18` tests pass |
| First smoke's saved files, the look-back one in the earlier encoding | `60` reply files and `40` client traces equal the rehearsal made before the merge |
| `host-check` at `400` steps | equals [host-check-steps-400.json](evidence/host-check-steps-400.json) with and without the table |

- **What these checks do not show.** No GPU build was made from the merged tree, and no model was trained with both reads at once. The smoke files are untrained, so their replies are an instrument check and not a reading.

## Run end, save and pod deletion (30 November, 09:55 to 10:05 UTC)

- **The run finished.** Both arms wrote stage `3` and the trainer printed its completion line at about 09:55 UTC. Both completion watchers exited by themselves.
- **Three copies, then the pod.** `receipts.sha256` (sha256 `fc409d49913a95663afa103e58b55b30e0e2a82200700d007465b81a9f3d8741`) verified `17` of `17` lines on the pod, on the laptop and on Wick (`/mnt/plexpool/uor-r4-corpus/runs/20261130-claude-454-run2`). Pod `vast-63260412` was then deleted at `2026-11-30T10:00:33Z`. `uor-pod status` read `0` pods afterwards. The post to the Compute board failed with a warning; the event is in the ledger.
- **Scored on Wick's CPU, from the merged tree's binaries.** The `lb` file carries header flag `1` (the earlier encoding) and loads with the merged reader. Score and talk outputs: [evidence/run2/score/](evidence/run2/score/), [evidence/run2/talk/](evidence/run2/talk/).
- **Laptop check I6 and speed.** [evidence/run2/bench-m1.txt](evidence/run2/bench-m1.txt): `0` replay differences for both files.
- **Outcome.** ANYTHING ELSE under the sheet. The reading is in [REPORT.md](REPORT.md).
- **Second merge with `main`** (10:10 UTC): `main` had added unit `claude-458`. No file of the shared crate changed in that merge.
