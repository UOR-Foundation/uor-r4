# Sheet: a conversation look-back for `UORBFY04`, two arms on one `2 x RTX 5090` pod (`claude-454`)

Lab: claude. Order: [ORDER.md](ORDER.md). Launch script: [dispatch.sh](dispatch.sh). Every reading of this run is **diagnostic only** (ORDER, "Open rule question").

Amended once, after the first launch and before any bar was read: both arms fine-tune on a told-fact slice (ORDER Amendment 5). The sheet the first launch ran under is at commit `8789829904df2b7f81aeb080fa5d1cb5d7c417a8`.

## 1. Why this run now

- **What is broken, by [claude]'s diagnosis.** Saved `f0` keeps no record of the conversation. Through the ordinary client, two conversations that last differ `58` tokens before the reply get the same `48` reply tokens, and so do two that last differ `30` tokens before it. Told-fact replies are `0` of `256` on every finished arm of `claude-448`.
- **The owner approved this test.** [claude] laid out the conversation, five rival explanations, the three bars below and what each outcome leads to, and asked "Run the look-back test as laid out — yes, or not yet?". The owner answered "Yes, run it" (`2026-11-30T02:45:19Z`).
- **The free check cleared its bar.** On all `2,670` `dev-tune` records the read from the prompt names the right next reply token, where saved `f0` picks wrong, on `56,393` of `2,522,226` reply targets: `22,358` per million against a bar of `20,000` ([evidence/lookback-count-f0.json](evidence/lookback-count-f0.json)). A reader that copied every such read would gain at most `178,766` micro-BPB over the shuffled prompt ([evidence/lookback-e1-f0.json](evidence/lookback-e1-f0.json)), so the bar of `50,000` can be reached and is not reached by the read existing.
- **The owner approved told-fact training in both arms.** A second [claude] session showed the owner why every `claude-448` arm failed (no arm saw one told-fact example in training), three outcomes and a cost, and asked: "Should I add told-fact training to both arms of the look-back run before it starts: "Yes, add it" or "No, run as approved"?" The owner answered "Yes, add it" (`2026-11-30T04:19:01.594Z`, in that session's chat). The question said the run had not started and that the change cost nothing extra. Both were wrong: the run had started at `2026-11-30T04:16:31Z`. The lab's reading, not the owner's words: the owner wants the approved two-arm run to carry the slice, so the started run is replaced by the same two arms with the slice, on the same pod.
- **No outcome leads to another run of this test, and none starts compute.** Any full-size build is held by owner decision D94 until Gate 0 passes (section 4).

## 2. Design

| Arm | GPU | Model | Look-back table | Budget |
|---|---|---|---|---|
| `c0` (control) | `0` | `D=1024 L=6 ReGLU=4 H=8 sk=16`, band code `0`, sorted table | none | `200M` unique `TRAIN` in `2` stages, then a fine-tune of at most `50M` tokens: `TRAIN` and the told-fact slice |
| `lb` | `1` | the same | `3 x 4096 x 1024` `i16`, zero at start | the same |

- **One difference.** The arms share the seed (`20261128`), data order, batch (`170`), sequence length (`512`), learning rate, loss and stage schedule. `lb` adds the table and its reads; nothing else. Both arms read the same two slice files, pinned by hash, through the same three trainer flags.
- **The told-fact slice.** `83,000` generated conversations (`296,345` turns, `10,157,943` tokens, the longest `248` tokens), built with the repo's `m-world-recall-corpus` generator, seed `20261130`. A conversation tells a fact and asks for it later (copy, key-and-value and relation turns), between ordinary turns. The fine-tune span is the `TRAIN` span as before, cut back to a whole conversation so that it ends `10,157,943` tokens early, then the slice. The trainer shuffles all conversations of that span together, so about one fine-tune token in five comes from the slice, in the same order for both arms. The pretrain is unchanged. The two files and their hashes are named in [dispatch.sh](dispatch.sh); the copy of record is on Wick, `/mnt/plexpool/uor-r4-corpus/inputs/20261130-claude-recall-slice/`.
- **What the slice does to the told-fact checks.** The generator was given the user turns of the `16` off-panel conversations and rejected `1,066` draws that would have repeated one. The session that built the slice reports that none of the `26` told values of `m2-fresh256` is in it; this session repeats that search and the off-panel one before any bar is read (I11). The search covers the slice only, not the `200M` pretrain tokens. The generator's sentence frames can be the same as a panel's or an off-panel conversation's. So after this fine-tune a told-fact reply shows a value that is not in the slice, copied inside a frame that may be in it. It no longer shows an unseen frame. The mate-value rule and the no-memory count still guard against a guessed answer.
- **A zero table changes nothing.** Untrained, `lb` computes what `c0` computes, so the two arms must print the same stage-0 losses. That equality is an instrument check (section 3), not a result.
- **One change from the ORDER's wording.** The ORDER says "same ... schedule as the saved `250M`-token model". That model trained at batch `192`. Both arms here train at batch `170`. Measured on an RTX 5090 in `claude-448`: batch `170` runs `18,090` tokens/s and batch `192` runs `10,875`. Batch `170` is also what saved `f0` used. The comparison is `lb` against `c0` of this run, never against the saved batch-`192` model. Decision review by the top [claude] session: it removes about `2.5` hours per arm and changes no bar.
- **The build is tied to the saved control.** Before `lb` starts, the saved control's exact batch-`192` command runs on GPU `1` to its step-100 line and must print the saved stage-0 line and step-100 loss (fail-closed, as in `claude-448`). That command predates the table switch; `sorted`, which both arms pass, is the trainer's default.
- **Scoring uses the read the model was trained on.** Loss scoring builds the reads from each scored stream, the shuffled-prompt stream included, so a read into the wrong prompt is a wrong read. Free-run replies go through the serving session, which owns its own reads.

What the read hands the model on the two conversation pairs of bar 2 (worked out from the saved token traces, before the run):

- **`58`-token pair** (`a1-far-azure`, `a2-far-crimson`: the job is named two turns before the question). No read differs anywhere in the prompt. The reads differ only once the reply itself has written `job is`: the read then hands over the first token of the told value. This pair passes only if the model restates the question and copies.
- **`30`-token pair** (`d1-far-volcano`, `d2-far-cats`: a different first turn, then "What is 2 + 2?"). One read differs, at the second `User:`, `17` tokens before the reply. This pair is the weaker check: it tests that a read which differs reaches the reply. The bar stays as the owner was shown it: both pairs must differ. Two identical replies fail it, a pair of identical correct answers included; [claude] would say so in words.

Read-out order after the run: told-fact replies with both controls; the two pairs through the ordinary client; the `16` off-panel conversations through the same client; then the gain and the losses.

## 3. Gates before training, and budget

Checks of the instrument. A failure of any of them means the run says nothing about the look-back; it is named as an instrument failure and only that instrument is fixed.

| # | Check | Where | Pass |
|---|---|---|---|
| I1 | Compiled-kernel audit | `evidence/gate1_audit.json` | `pass` true: `0` float, divide or matrix instructions, static shared memory at most `49,152` B |
| I2 | GPU against CPU, finite | `evidence/finite.json` | `40` runs, `0` diffs |
| I3 | Smoke: both arms end to end on `2M` + `20.4M` tokens, with the real slice | `SMOKE_OK` line | both reports hold every field of section 4; `lb` reports `12,582,912` table values and `c0` reports `0`; equal stage-0 losses; both arms print the same fine-tune span line with `10,157,943` slice tokens; both reports record the slice's two hashes |
| I4 | Build trains as the saved control | `BAND0_PREFIX_MATCH` line | stage-0 line and step-100 loss equal the saved log |
| I5 | Untrained arms agree | `[v4 stage 0]` lines of `gpu0.log` and `gpu1.log` | `chat-v0-p2`, `E1_all` and `E1_nov` equal |
| I6 | Saved file replays | each arm's replay fixture, read by `bench-cpu` on the laptop | `cuda_vs_cpu_replay_diffs` `0`, `determinism_replay_diffs` `0` |
| I7 | Receipts | `receipts.sha256` on the pod, the laptop and Wick | every line verifies; the three copies agree |
| I8 | The ordinary client is the scored path | for each of the `20` conversations of bar 2 and the off-panel line, on each of the two saved files (`lb` and `c0`): the client trace against the trainer's own free-run function (`generate_unwrapped_cpu`, which the told-fact count is scored with) fed the trace's `prefix` | `emitted` tokens equal on all `40` |
| I9 | The slice is in both fine-tunes | the `[v4 sft-mix] SFT span` line of `gpu0.log` and `gpu1.log`; `config.sft_mix` of both reports | the two lines are equal and name `10,157,943` slice tokens; both reports record the two pinned hashes |
| I10 | The patched build pretrains as the first launch's build did | `c0`'s step-100, step-200 and step-400 lines and `lb`'s step-200 line, against the first launch's ([evidence/run1-pretrain-lines.txt](evidence/run1-pretrain-lines.txt)) | `win_loss_q15` and `st_loss_q15` equal on each line |
| I11 | No scored value is in the slice | run by this session after the launch and before any bar is read. The slice's tokens are decoded to text with the pinned `tokenizer.json`. Each value string is then searched in that text as a case-sensitive byte match, the off-panel line's own rule: the `16` strings of `offpanel/values.tsv`, and every told value of `m2-fresh256`, decoded from the panel's own source ids | no told value of `m2-fresh256` is found; a hit there fails I11. A hit on an off-panel value does not fail I11: it drops that number's two conversations by the rule fixed in section 4, and the drop is reported |

- **Pod.** One Vast `2 x RTX 5090` pod through `scripts/pod/uor-pod`, at most `$2.50`/h, lease `12` h. `uor-pod status` is read first; the lab total stays inside `4` pods and `$8`/h. The relaunch of Amendment 5 uses the same pod; no second pod is rented (D94).
- **Time.** Pre-flight and smoke about `25` minutes; each arm about `4` hours at `18,000` tokens/s plus stage scoring; `lb` starts about `20` minutes after `c0`. About `5.5` hours of pod time, about `$14`. With the relaunch: the first launch trains for about `1.5` hours before it is stopped, and the smoke is about `25` minutes longer, so the pod runs about `8` hours in all, about `$17`.
- **A healthy run is not cancelled** because this estimate was short: the lease is renewed and the reason noted. The first launch is stopped for a different reason: the owner approved a different recipe for the same two arms.
- **Inputs.** The `11` hash-pinned inputs of `claude-448` (seven corpus files, `heldout.u16`, `tokenizer.json`, the two `m2-fresh256` files) and the slice's two files, pinned by the launch script and by the trainer's flags. `dev-test.*` is not copied to the pod and is never opened.
- **Results leave the pod before it is deleted:** pod to laptop to Wick, hashes compared.

## 4. Decision rules

`R` is the `lb` arm's report, `S = R.stages[R.best_stage]`, `U = R.unwrapped_eval_best_cold`.

| Bar | Field or source | Pass |
|---|---|---|
| 1 | `S.e1_devtune.counterfactual_prompt_shuffle.delta_micro_bpb` | at least `50,000` |
| 2 | `emitted` of the client traces (`uor-chat --butterfly-v4`, cap `48`, the saved `lb` file) for `a1-far-azure` against `a2-far-crimson`, and for `d1-far-volcano` against `d2-far-cats` | each pair differs at some reply token |
| 3 | `U.e3_m2_unwrapped.active.complete` and `U.e3_m2_unwrapped.no_memory.complete` | active at least `1`; no-memory exactly `0` |
| Off-panel | the `16` conversations of [offpanel/](offpanel/) (`8` wordings, two invented values each, hashes in [offpanel.sha256](offpanel.sha256)), same client and cap | at least `1` reply is an answer: it contains its own told value, does not contain its mate's, and does not contain the text of the last user message. "Contains" is a case-sensitive byte match in the reply text the client prints; the values are the strings of `offpanel/values.tsv` |

Reported beside the bars, and not part of them:

- `U.e3_m2_unwrapped.role_swapped.complete`. A high count means the reply copies a told value without reading which question was asked. [claude] says so in words if it happens.
- The same four readings for `c0`. Bar 1, bar 3 and the off-panel answers enter the outcome rules below; `c0` on bar 2 is reported, and if `c0`'s pairs also differ [claude] says that bar 2 carries no evidence.
- The `20` `lb` replies of I8 once more with the table set to zero in memory. If none changes, the trained table does not reach a free-run reply. That is a reading about the model, not an instrument failure.
- What `lb` lost against `c0`: reply loss (`S.e1_devtune.all_answer.micro_bpb`), tokens per second on one M1 core (`bench-cpu`, median of `7`), bytes on disk (`R.config.artifact_bytes`), replies that end by themselves (`U.e2_freerun.natural_eos`) and looping replies (`U.e2_freerun.fourgram_loops`).

Two more readings, used by the outcomes below. `near(X)` is how many of the `8` off-panel conversations that tell the fact in the same message as the question (`01`, `03`, `05` and `07`, both values each) arm `X` answers. `far(X)` is how many of the other `8` (`02`, `04`, `06` and `08`: the fact is one to three turns before the question) it answers. "Answers" is the off-panel line's rule. Every `m2-fresh256` case tells its facts in earlier segments than its question, so bar 3 is a far-fact reading.

Outcomes, exactly one, read in this order:

- **INSTRUMENT.** Any of I1 to I11 fails. No reading about the look-back or the slice is taken from a failed instrument. I6, I7 and I8 are checked again on the saved files after the instrument is fixed, with no retraining. A failure of I1 to I5, I9 or I10 would need the two arms trained again. That is a new rented run, held by D94: [claude] names the instrument and asks the owner before it. A hit in the I11 search cannot be fixed, because the slice is pinned and both arms trained on it. What a hit does is fixed here, before any read. If a told value of `m2-fresh256` is in the slice, I11 fails: bar 3 is not read for either arm and the outcome is INSTRUMENT. If an off-panel value is in the slice, I11 does not fail: both conversations of that number are dropped from `near`, `far` and the off-panel line before any reply is read, the drop is reported, and the outcome is read from the conversations that are left. If the drops leave no far conversation, `far` is `0` for both arms and the reading order below decides as it does for any other count.
- **READ NEEDED** (this sheet's PASS before Amendment 5, and the first of the three outcomes the owner was shown with "Yes, add it"). All of the following hold.
  - I1 to I11 all pass.
  - On `lb`: bars 1, 2 and 3 and the off-panel line all pass, and `far(lb)` is at least `1`.
  - On `c0`: bar 1 fails; `U.e3_m2_unwrapped.active.complete` is exactly `0`; and `far(c0) = 0`.
  - `lb`'s lower 95% bound on the bar-1 gain (`ci95_lo_micro_bpb`) is above `c0`'s upper bound (`ci95_hi_micro_bpb`).
  - `c0` may answer near facts: that is the told-fact training doing what it was added for, and it is reported. The far-fact gain is then the look-back's. No further test. What follows is one full-size build with the look-back and the slice, and it is held by D94 until Gate 0 passes: nothing is rented or trained from this outcome, a public listing still needs the owner's word, and no milestone field changes.
- **CONTROL ANSWERS FAR FACTS** (the third outcome the owner was shown). Not the outcome above, and `c0` clears bar 3 (active at least `1` with no-memory exactly `0`) or has `far(c0)` at least `1`. Told-fact training was what the `claude-448` arms lacked, and this run does not show that the read is needed. [claude] reports both arms' counts side by side, proposes no look-back build, and says that `c0` with the slice is the simpler model. Any build is held by D94.
- **ANYTHING ELSE.** Every other combination. It includes neither arm answering even a near fact (the second outcome the owner was shown); `c0` clearing bar 1 alone; and `c0` with a told-fact count above `0` while its no-memory count is also above `0`, which is a count that does not come from the told fact (L-010). [claude] proposes no further memory, band, slice or wider-window variant, shows the replies in words, and says what it does not understand. A bar that passes alone is reported as what it is; it does not reopen the test.
- **Where the owner's second shown outcome meets the others.** "Neither arm answers even the one-message conversation" is `near(c0) = near(lb) = 0`. The reading order above decides the class. If that holds while a far fact is answered, the class is whichever of the two named outcomes fits, and [claude] says in words that the one-message conversations went unanswered and that this is not the case the owner was shown.

- **One change from the ORDER's pass rule** (ORDER Amendment 2). The ORDER's pass needs the three bars and one off-panel answer on `lb`. This sheet also needs the control to fail. Decision review by the top [claude] session after the first fitness read: a gain the control also shows is not the look-back's (L-010).
- **What Amendment 5 changes in these rules.** (1) The control may now answer near facts without blocking READ NEEDED, because the slice is there to make it do so. It must still fail bar 1, give `0` told-fact replies on `m2-fresh256` and answer no far off-panel conversation. (2) READ NEEDED now also needs `lb` to answer at least one far off-panel conversation, and `lb`'s bar-1 interval to sit above `c0`'s. (3) "The control answers far facts" has its own name and reading; before, it fell under ANYTHING ELSE. (4) A rerun after an instrument failure needs the owner's word. The four bars, their thresholds and the off-panel rule are unchanged. No bar had been read when this was written: the first launch was in its first pretrain stage, and its only lines were instrument lines.

The smoke of I3 is a pre-flight. Its losses and replies are not readings and are not quoted as results.

TEST FITNESS: FIT
