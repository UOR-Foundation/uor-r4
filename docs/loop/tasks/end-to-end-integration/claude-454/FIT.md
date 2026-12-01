# Test fitness review: the conversation look-back run (`claude-454`)

- **Reviewers:** fresh-context `[claude]` review subagents, one new agent per read. Each saw the files or the diff, and the exact commit; none saw the plan. A fresh-context subagent counts as non-author (CHARTER §4.5).
- **Date:** 2026-11-30 (UTC).
- **Result:** `SCRIPT VERDICT: PASS` and `TEST FITNESS: FIT`, reached after two full reads that each said `NOT FIT` and one confirmation of the last four fixes.
- **After the first launch:** the sheet, the trainer and the launch script changed for the told-fact slice (ORDER Amendment 5) and were read again. That record is under "Amendment 5" below: `TEST FITNESS: FIT` on the amended sheet, and `PASS WITH LOW` on the code.

## Reads

| Read | Commit read | Verdict | What it found |
|---|---|---|---|
| Code: look-back library | `c7d01437382434ed6986c49c3e10db0c5d4c761a` | `PASS WITH LOW` | Four low findings (below). |
| Code: trainer and CUDA kernels | `c7d01437382434ed6986c49c3e10db0c5d4c761a` | `PASS WITH LOW` | Two low findings. The reader ran out of room before its third item, the shuffled-prompt stream. |
| Sheet and smoke stage, first read | `8eb06482661b071110164139fb5f5ee0d58e066e` | `TEST FITNESS: NOT FIT`, `SCRIPT VERDICT: FAIL` | Three high, two medium, three low. |
| Sheet and smoke stage, second read | `0aec49488f151da375a158718221e4e41112ced5` | `TEST FITNESS: NOT FIT`, `SCRIPT VERDICT: PASS` | All first-read fixes present. Two medium and two low, each with a named smallest fix. No high finding. |
| Confirmation of the four fixes (diff only) | `0aec49488f151da375a158718221e4e41112ced5` to `aa36bf23b9029400b713e84dae48fd818981691d` | **`TEST FITNESS: FIT`** | All four resolved; no new fault. |

The owner's cap is two review rounds per change. The two full reads are those rounds. The last line of the table is not a third read of the design: a new reader was given the four findings and the diff, and asked only whether each was resolved.

## First read: eight findings and what was done (`0aec4948…`)

1. **High. [claude] had added an exception to bar 2 after the owner's yes.** Removed. Bar 2 reads as the owner was shown it: both pairs must differ, and two identical replies fail it.
2. **High. A pass did not need the control to fail.** Added: `c0` must fail bar 1, bar 3 and the off-panel line (L-010).
3. **High. Nothing tied the ordinary client to the scored path (L-009).** Added check I8.
4. **Medium. "Answered" was not defined for the off-panel line.** Defined: own value present, mate's value absent, last user message not echoed.
5. **Medium. An instrument failure could lead to repeated reruns.** Now one rerun at most; I6, I7 and I8 are redone on the saved files with no retraining.
6. **Low. The smoke did not check three report fields the sheet reads.** Added to the check.
7. **Low. A missing report field ended the smoke with no named line.** It now ends on `SMOKE_FAILED`.
8. **Low. The sheet did not say `sorted` is the trainer's default.** Stated.

## Second read: four findings and what was done (`aa36bf23…`)

1. **Medium. I8 checked the client only on the `lb` file,** while a pass reads the control's off-panel replies through the same client. I8 now covers both saved files, `40` comparisons.
2. **Medium. The stricter pass rule was not recorded as a decision review.** Recorded in the sheet and in ORDER Amendment 2. It can turn a pass into "anything else" and never the reverse.
3. **Low. "Contains" was not exact.** It is a case-sensitive byte match in the reply text the client prints.
4. **Low. A pass did not say the instrument checks must pass.** It now opens with "I1 to I8 all pass".

One cosmetic point was left as it is: if a smoke arm prints no stage-0 line, the script stops at that line without the `SMOKE_FAILED` text. It still stops with a non-zero exit.

No bar, threshold, arm or budget changed after the owner's yes, except the two changes ORDER Amendments 1 and 2 record: batch `170` for both arms, and the control-must-fail rule.

## Code reads: low findings

- **Fixed.** No test pinned that an end-of-reply token keeps the history. Added in `0aec4948…`; on Wick the look-back tests are `10` of `10`, and with the end token made to forget, `4` fail, this one included.
- **Not fixed, to be filed as one issue:** the session's history advances before two fallible checks in `step` and `step_greedy`; the table's row length is checked for a minimum only; the history grows without bound on a stream that never sends a start token.
- **Answered by an existing gate:** the two trainer findings (the gradient buffer for the table, the backward pass rebuilding rows) are both exercised by the finite parity gate, which runs `20` of its `40` runs with a non-zero table, and by the two negative gates that turn it red.
- **Not read by a non-author:** the shuffled-prompt stream. [claude] read it: the swapped stream is the donor's prompt followed by the record's own reply, and the scorer builds the reads from the stream it is given. That is the author's check and is named as such.

## Amendment 5: the told-fact slice (read on 2026-11-30, after the first launch)

The owner approved told-fact training in both arms after the first launch had started (ORDER Amendment 5). Each reader was a new fresh-context `[claude]` subagent. They read the working files before the commit; the text they passed is at `67e6fc8d18df432f53c29653d2028a0fd92a953b`.

| Read | Verdict | What it found |
|---|---|---|
| Amended sheet, first read | `TEST FITNESS: NOT FIT` | One blocker, three medium, four low. |
| Trainer and launch-script diff | `PASS WITH LOW` | Three low findings and two notes. |
| Amended sheet, second read | `TEST FITNESS: NOT FIT` | Every fix present but one: the rule for a hit in the I11 search contradicted itself. A one-sentence fix was named. No new high finding. |
| Confirmation of that one fix | **`TEST FITNESS: FIT`** | Resolved; no new high fault. One low edge case. |

The two sheet reads are the two rounds the owner's cap allows. The confirmation is not a third read of the design: a new reader was given the one finding and the two edited sentences, and asked only whether it was resolved.

Sheet findings and what was done:

1. **Blocker. READ NEEDED could be read while the control answered far facts.** A control with told-fact replies on `m2-fresh256` "failed bar 3" whenever its no-memory count was also above `0`, and that was enough. READ NEEDED now needs the control's told-fact count to be exactly `0` and `far(c0) = 0`. The other case is named under ANYTHING ELSE.
2. **Medium. READ NEEDED did not need `lb` to answer a far conversation.** It now needs `far(lb)` of at least `1`.
3. **Medium. The I11 search had no written method.** Written in section 3: the slice decoded with the pinned tokenizer, then a case-sensitive byte search for the `16` off-panel strings and every told value of `m2-fresh256`.
4. **Medium. An I11 hit had no workable remedy,** because the slice is pinned and both arms train on it. The rule is fixed in section 4 before any read. The second read found its first wording at odds with "any of I1 to I11 fails". It now reads one way: a hit on an `m2-fresh256` value fails I11 and the outcome is INSTRUMENT; a hit on an off-panel value does not fail I11, drops that number's two conversations and is reported.
5. **Low. The text said a told-fact reply shows a value never seen in training.** It now says the search covers the slice and not the pretrain tokens, and what a reply does and does not show after this fine-tune.
6. **Low. The owner's second shown outcome overlapped the other classes.** A paragraph says where it meets them.
7. **Low. I10 compares against the first launch's lines, which had to exist as a file.** They are in [evidence/run1-pretrain-lines.txt](evidence/run1-pretrain-lines.txt).
8. **Low. Bar 1 had no margin between the arms.** READ NEEDED now needs `lb`'s lower 95% bound above `c0`'s upper bound.

The confirmation's edge case: if hits dropped all four far wordings, `far(lb)` could not reach `1`. The rules already decide that case; [claude] added one sentence to the sheet saying so, after the confirmation. No rule changed.

Code findings and what was done:

1. **Low. The test of the "more than half" refusal could not fail,** because another refusal caught its case first. It now uses a case only that rule refuses, and every refusal is matched on its own message.
2. **Low. A fine-tune span that starts inside a conversation could keep only that conversation's tail as its TRAIN share.** The trainer now refuses a share with no whole conversation; a test covers it.
3. **Low. The case where the TRAIN share ends exactly on a start token was untested.** Test added.
4. **Two notes, nothing changed:** what the new flag does with a zero fine-tune budget, which this run does not use; and that the smoke's fine-tune is about `40` times longer than before, which the real slice needs.

After those fixes, on Wick: `23` of `23` host tests. Four negative gates, each switching one rule off, each red on that rule's test: the cut-back to a whole conversation, the half rule, the whole-conversation refusal, and the scan's starting point. The fixes are about `45` lines, mostly tests, and were not read again by a non-author.

Files at `67e6fc8d18df432f53c29653d2028a0fd92a953b` (SHA-256):

- `fcc8779ad4264c90113dbea5d6029a7f38d540a236cc9cfc8f07c8f98841bf47`  `docs/loop/tasks/end-to-end-integration/claude-454/SHEET.md`
- `ba0369575f0e3764ab2bcdd011704be0a124488161770a6c35d82c6aa30e41cc`  `docs/loop/tasks/end-to-end-integration/claude-454/dispatch.sh`
- `89a787876bd620fc40b5f9943039a820fba5fa6e9663166c9050e740b92c5a5b`  `docs/loop/tasks/end-to-end-integration/claude-454/butterfly-v4/src/main.rs`
- `0580f586f2fb68f1a3b0dbaaec2f808487ece226715eac856df33b364a9d33e6`  `docs/loop/tasks/end-to-end-integration/claude-454/ORDER.md`
- `69777742fecc8be48b1e8699b26da3aab7deab38ad3b1523fb5ec2dc8412a644`  `docs/loop/tasks/end-to-end-integration/claude-454/evidence/run1-pretrain-lines.txt`

## Audited files (SHA-256)

At `aa36bf23b9029400b713e84dae48fd818981691d`:

- `9b300f7baacc8b3f5e745985ddafe18ea7753a61fa2b1b5d977911935f933088`  `docs/loop/tasks/end-to-end-integration/claude-454/SHEET.md` (before the fitness line was set)
- `efd3667fc128e0bbebfee637eb420def7414de15f32a218b7c7e7cfc96fafd75`  `docs/loop/tasks/end-to-end-integration/claude-454/dispatch.sh`
- `a1af81e2365f4e92f15eb4e35a0adf1b489db53dc96f4d18ada13e8a52955cd3`  `docs/loop/tasks/end-to-end-integration/claude-454/ORDER.md`
- `3947995a012bd4ecf940ec09c69bbbb87768a8995bbdd4a6e33bf5f8ee39604c`  `docs/loop/tasks/end-to-end-integration/claude-454/offpanel.sha256`
- `5edab524e2282d7c73fcb4d5d4a2153df5084ad62390da57b696023976c9fb34`  `docs/loop/tasks/end-to-end-integration/claude-454/butterfly-v4/src/main.rs`
- `c3a2fab15c2ac7ce7e3d4c30b9567cf011c1a7977d27f25f04ca8a7a43d3e11b`  `crates/uor-r4-native-vector/src/butterfly_lookback.rs`
- `3a747ddc4e143c5ad694b25f66fe625d9a369010bd990755289b1fe0b089143e`  `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
