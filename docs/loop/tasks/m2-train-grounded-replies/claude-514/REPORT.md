# claude-514 report — KILL on control (i); the probe also turned out not to bear on the M2 gap [claude]

Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128. Not moved.** No model was trained, no sealed panel was read, $0 (Wick CPU, 58 minutes, head ff62e50a, binary built with `--features d1024`).

## Negatives first
1. **Control (i) fails, and the recorded rule makes that a KILL.** With the question vector taken from another held-out election with a different question, the fitted butterfly map still picks the original gold sentence on 72.2% of new-dialog elections and 72.2% of new-wording elections; chance is 41.2% and 41.4%. That is 31.0 and 30.8 points above chance against an allowance of 5. Most of what the map learned is a property of the sentence keys alone (which sentence looks like an answer), not a match between question and sentence.
2. **The control's reference is too weak, and that is a defect of this ORDER.** "Chance" was the mean of 1/candidates. Candidate sentences are not exchangeable: in `passage` the map is right on 973/973 and 945/945, which no question-dependent binding explains. A key-only fit was the right baseline and was not registered. So the 31 points cannot be split here into "ignores the question" and "the gold sentence is recognisable on its own"; the swap does cost about 20 points (93.7 to 72.2), so the question carries some of it. This is stated, not used to soften the verdict.
3. **A protocol step was skipped.** Held-out elections with four or more candidates number 164 (new dialogs) and 187 (new wordings), under the 200 at which PROTOCOL requires an added draw before any fit. The fits ran without it. The four-or-more gate (84.8% and 79.1%, bar 75%) therefore does not count.
4. **The strongest baseline was missing from the gate, and with it the probe says little about M2.** The gate compared against the native read of f0, which has no trained read (an untrained one was attached). On the claude-468 step-5000 model, whose read was trained on this distribution, the model's own single-frame read already picks the gold sentence on 1,764/1,945 (90.7%) and 1,855/2,017 (92.0%) of the same elections, and on 100% of `contrast`, `recall`, `two` and `third`. The pooled map on that model adds 5.0 and 1.4 points. That model family reads 7 to 51 of 128 blind. So on training-distribution dialogs the sentence election is already won by the existing read; the M2 loss is not in this election on this data. The held-out "wordings" here are held out of the probe's fit only; they are training wordings for claude-468.
5. `update` is the one kind where the pooled map is under "most recent statement": 57.0% on new wordings against 81.7% (f0), 73.2% against 81.7% (claude-468).

## Numbers (elections with two or more candidates; gold picks / elections)
| model, split | chance | native read | raw pooled dot | most recent | butterfly | bilinear | control (i), butterfly |
|---|---|---|---|---|---|---|---|
| f0, new dialogs | 41.2% | 1,094/1,945 (56.2%) | 33.2% | 43.9% | 1,822/1,945 (93.7%) | 89.9% | 1,404/1,945 (72.2%) |
| f0, new wordings | 41.4% | 1,147/2,017 (56.9%) | 33.5% | 47.1% | 1,827/2,017 (90.6%) | 88.1% | 1,457/2,017 (72.2%) |
| f0, new wordings, labels shuffled in the fit | 41.4% | | | | 800/2,017 (39.7%) | 40.1% | 39.0% |
| claude-468, new dialogs | 41.2% | 1,764/1,945 (90.7%) | 40.8% | 43.9% | 1,862/1,945 (95.7%) | 94.8% | 1,385/1,945 (71.2%) |
| claude-468, new wordings | 41.4% | 1,855/2,017 (92.0%) | 42.1% | 47.1% | 1,883/2,017 (93.4%) | 93.9% | 1,382/2,017 (68.5%) |

By gold position, f0 butterfly, new wordings: first 292/346 (84.4%), middle 670/720 (93.1%), last 865/951 (91.0%). By candidate count: two 92.1%, three 91.3%, four or more 148/187 (79.1%). Candidate histogram over all 9,975 elections: 512, 4,971, 3,791, 524, 159, 18 for one to six. Self-check: 9,975 elections, 0 failures; pooled vectors reproduce on a second pass (700/700). Report hashes are in the Wick outputs `~/work/claude/c514/{f0,c468}` and listed in PROTOCOL's result note.

## Against the recorded gates (butterfly, f0)
- New dialogs at least 90%: 93.7%, met. New wordings at least 80%: 90.6%, met. At least 10 points above the best baseline: +37.4 and +33.7 over the untrained native read, met as written (see negative 4).
- Four or more candidates at least 75%: not countable (negative 3).
- Each gold position with 200 or more elections above 65%: met.
- **Control (i) within 5 points of chance: FAILED (+31.0, +30.8).** KILL clause: "control (i) fails".

## Verdict
**KILL, by the rule recorded before the run.** The sentence-pooled read on frozen frames, as specified here, is closed; claude-515 is not ordered. No second probe variant (ORDER, "Between" and KILL clauses).

What the unit did establish, for the spec:
- Sentence-level pooled frames of the frozen f0 trunk, through a butterfly-class map fit offline, elect the gold sentence on 90.6% of elections with held-out question wordings; a label-shuffled fit falls to chance, so the pipeline is sound. How much of that needs the question is not resolved (negatives 1 and 2).
- The existing trained single-frame read already wins this election on its own training distribution at 91 to 92%. The blind gap of that family is therefore a transfer gap (new wordings, new identities), not a failure to elect on seen wordings. That points at the trunk's representation of unseen text, which is trunk quality (plan units P0 and P4), and is consistent with claude-479, claude-488 and claude-499.

## Decision for the program
Recommendation recorded in the ORDER for a KILL: no further read on frozen frames; M2 waits on trunk quality. The program manager took it as sequencing on 6 Dec 06:15Z: the M2 read line is paused, and the transfer question is first in line once a context-row trunk is frozen. The owner was told and has not ruled.

## Lessons for the next ORDER
- A swapped-input control needs a baseline fit without that input, not 1/n chance.
- The gate's "best baseline" must include the best existing trained model, not only the model the probe is fit on.
- If PROTOCOL makes a step conditional on a count, the driver must check the count and stop.
