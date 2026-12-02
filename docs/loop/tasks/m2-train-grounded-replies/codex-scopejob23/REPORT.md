# Fresh scope and job-wording ablation

**Job-reference binding recovered 32 pending bits and 12 exact replies through EOS. Scope binding recovered no bits.** Enabling both produced the same emitted, source and cursor steps as job-reference binding alone on all 1,024 fresh Wick conversations. All 32 newly bound bits came from the repeat/do-not-repeat control family; none came from the restate/omit, include/skip or twice/once families. No arm retried. Every previously exact reply stayed exact under each reader change.

| Arm | Correct pending bits read | Right first token after second period | Exact through EOS, initial and returned | Opposed intent pairs both exact |
|---|---:|---:|---:|---:|
| #4187 reader | 128/1,024 | 576/1,024 | 432/1,024 | 48/512 |
| Scope binding alone | 128/1,024 | 576/1,024 | 432/1,024 | 48/512 |
| Job-reference binding alone | 160/1,024 | 592/1,024 | 444/1,024 | 60/512 |
| Both bindings | 160/1,024 | 592/1,024 | 444/1,024 | 60/512 |
| Correct bit supplied | supplied | 1,024/1,024 | 768/1,024 | 384/512 |
| Swapped bit supplied | supplied | 0/1,024 | 0/1,024 | 0/512 |

All four readers made zero wrong non-null decisions. The baseline and scope-only arms abstained on 896 rows; job-only and combined abstained on 864. Both physical initial sentences were correct in every arm. Each exact reply verified every copied value through its source period and included EOS. The old and new baseline executable produced byte-identical raw output. The correct/swapped arms were constructed after both constant bits had actually run on every row. [Outcomes](evidence/outcomes.json) · [Independent readings](independent/READBACK.md)

## What each binding recovered

The 256 matched blocks each cross scope wording with job-reference wording, holding the intended action, operator/count, question, terminal choice, original facts/addresses and genuine assistant history fixed. The table counts **correct non-null bits**, with 256 cases in each cell.

| Command scope | Job wording | #4187 | Scope only | Job only | Both | Exact EOS, #4187 → both |
|---|---|---:|---:|---:|---:|---:|
| Plain | Familiar | 128 | 128 | 128 | 128 | 144 → 144 |
| Plain | Alternate | 0 | 0 | 32 | 32 | 96 → 108 |
| Alternate | Familiar | 0 | 0 | 0 | 0 | 96 → 96 |
| Alternate | Alternate | 0 | 0 | 0 | 0 | 96 → 96 |

There were 16 newly bound true bits and 16 newly bound false bits. All came from late, plain-scope requests to repeat or omit “the line describing my employment”. The recorded role span was “employment”. On 16 of the 32, fallback had already produced the same decode steps. On the other 16 the bit changed the post-period token. Neither a scope-only recovery nor a row requiring both additions occurred on this panel. The number of four-wording blocks with all replies exact stayed at 96/256 in all reader arms; supplying the intended bit reached 192/256. [Factor-level effects](evidence/effects.json) · [Decoded combined evidence](evidence/pending-scope-job-spans.json)

Placement accounts for the largest group of abstentions. The same instruction was placed before or after a neutral profile sentence. All four readers retained the locator that selects the sentence immediately before the terminal instruction. On all **512 early** cases it selected the neutral sentence. There were no inferred bits there and every reader had 192 exact replies. On the **512 late** cases it selected the actual pending instruction. The combined arm then resolved 160 and abstained on 352. The 352 consist of 256 alternate-scope cases with `unsupported_scope` and 96 plain-scope/alternate-referent cases with an unbound job object. These 96 were divided evenly among restate/omit, include/skip and twice/once. For example “the detail recording where I am employed” remained unresolved in the restate family. The scope extension did pass positive finite controls. Its zero fresh gain measures these independently authored phrases. [Location twins and cells](evidence/matching.json) · [Wordings and statuses](evidence/cases.json)

All 512 scope twins preserved the job constituent's exact bytes and token IDs, and all 512 job twins preserved the scope constituent's exact bytes and token IDs. Replacing scope added 1–10 tokens to the full prompt and replacing the job wording added 7–8. Location twins moved the same command nine tokens and preserved total prompt width. This bounds the wording comparison to natural phrase substitutions of these lengths. [Width readback](capture/width.json)

## Where the first wrong token moved

| Expected at offset 19 | Baseline emitted | Rows changed by job binding | Result |
|---|---|---:|---|
| EOS (1) | ` Your` (2997) | 4 | Exact through EOS |
| ` You` (617) | ` Your` (2997) | 4 | Exact through EOS |
| ` Your` (2997) | EOS (1) | 4 | Exact through EOS |
| ` Your` (2997) | ` You` (617) | 4 | The repeated job completes. The first error moves to offset 29 on two rows and 30 on two, where the writer exhausts before ` live` (2097). |

Offsets are zero-based. Scope alone preserved all 1,024 baseline decode trajectories. For example, case `55889fb7942a` authenticated the second period at reply index 18 and original prompt address 17. Baseline and scope alone then emitted ` You` at offset 19 instead of ` Your`. Job alone and both copied the requested extra job sentence and reached the terminal ` You`; the first missing token was ` live` at 30. [Case-level traces](evidence/rows.jsonl) · [First-error movements](evidence/effects.json)

The combined arm still failed 432 replies at the immediate branch and 148 at the successor of the final home opener. Supplying the correct bit made 324 of those 432 exact and moved 108 to the terminal home failure. All 256 failures remaining under the correct-bit control requested home first and an appended final home. The next discriminating change is to vary only the pending-clause locator against the supplied correct clause span over early/late pairs, with a neutral-clause swap as a negative control. Scope and job binding can then be evaluated on the addressed command. A locator fix by itself will still leave the measured unsupported late wordings.

## Verification boundary

The predeclared check found a real distinction between the older SlotBind control and #4187 abstention on 32 cases in every reader arm. SlotBind had a positive or negative inferred bit while the installed reader returned null and took its fallback. Sixteen produced different full step trajectories; the other sixteen selected differently but emitted identical steps. This occurred in the unchanged baseline as well. All arms retained the complete opening and prefix through the same physical gate; all 864 combined-arm abstentions matched the full #4187 baseline trajectory on the same prompt. The independently versioned fallback readback preserved the original refusal, used the same sealed runs and agreed on all 8,192 case/arm comparisons. [Original check](evidence/pending-scope-job-parity.json) · [Supplemental readback](evidence/supplement/pending-scope-job-fallback.json)

Wick hosted all model calls and the candidate build. This is a bounded integer serving diagnostic with the two original value addresses supplied. Ordinary stock serving returned 280 EOS stops and 744 token-budget stops, scoring 0/1,024 exact. The capture and candidate were developed in separate contexts on the same Unix account; stock capture started before candidate freeze. The authors attested to withholding fresh material, and independent seals predate all scored diagnostic calls. [Capture](capture/README.md) · [FIT](FIT.md) · [Reproduction](REPLAY.md)
