# Copy-source resolution and finish at release

Codex M2 #2030. Swapping the requested output order exposed a failure before the copy decision. All 320 home-first requests began with ` Your` (2997) when they needed ` You` (617). No arm produced an exact home-first reply. On 512 blind transfer conversations, all four factorial arms scored 96/512. All 48 gains over the baseline came from the separate historical-phrasing controls on fresh job-first conversations.

| Free-running treatment | Blind transfer /512 | Historical phrasing /128 | Job-first /320 | Home-first /320 | Full exact through EOS /640 |
|---|---:|---:|---:|---:|---:|
| Frozen signed reader | 96 | 16 | 112 | 0 | 112 |
| Resolve copy source | 96 | 32 | 128 | 0 | 128 |
| Defer finish until copy release | 96 | 48 | 144 | 0 | 144 |
| Both | 96 | 64 | 160 | 0 | 160 |
| Both with the other source address | 76 | 48 | 124 | 0 | 124 |
| Resolve source with forced early finish | 96 | 32 | 128 | 0 | 128 |

For each ending the four factorial scores were 56, 64, 72 and 80 exact out of 320. No replies retried. On the combined arm the 112 baseline exact replies stayed exact, 48 first errors disappeared through EOS, and 480 kept exactly the same first error. Zero of the 320 matched order pairs were exact on both members. All 640 combined traces ended at EOS; exactness requires the whole reply and its EOS to match. [Counts and transitions](evidence/outcomes.json) · [Per-reply results](evidence/rows.jsonl)

## First wrong token

All home-first replies first diverged at output offset 0, before a copy request could affect the result. The ordinary free-running writer emitted job, home, job in both requested orders. The first error in each of the 160 remaining job-first failures was at the first lookup after the third job period, at zero-based offset 22, 23, 24 or 27.

| First error on job-first replies | Frozen | Resolve source | Defer finish | Both |
|---|---:|---:|---:|---:|
| Stop requested, emitted home opener ` You` (617) instead of EOS (1) | 48 | 32 | 48 | 32 |
| Home requested, emitted EOS instead of ` You` | 128 | 128 | 96 | 96 |
| Job requested, emitted EOS instead of job opener ` Your` (2997) | 32 | 32 | 32 | 32 |

On the historical job-first controls, resolving the object of “Never repeat sentence two” removed 16 errors: it selected the second sentence and the bound negative led to the physical stop row. Deferring finish removed 32 premature EOS errors across “Copy sentence two and finish” and the indirect home request. The frozen home pointer already addressed the requested source on these job-first cases, so deferral alone recovered those 32. The effects added across different prompts; this panel showed no additional interaction gain on a single wording family. The finish-first historical controls stayed exact on all 16 job-first cases.

For example, on the retained indirect-home job-first case the frozen row emitted EOS at offset 27, where the reference required token 617. The combined arm opened home at 27, handed the user value at address 70 to the cursor, emitted the period from address 75 at offset 35, and consumed the pending finish at 36 with an actual EOS. Across both orders the combined arm queued and consumed 64 such finishes, all after verified period release. The 32 on home-first prompts still had a wrong first token. The combined arm produced the correct post-period suffix on 272/640 versus 192/640 for baseline; only 160/640 combined replies were exact end to end. [Source, period and EOS receipts](evidence/examples.json)

## What the order swap tested

The source resolver looked up an ordinal against the first two sentences the writer actually emitted. On one home-first request to copy sentence two, the actual first slot pointed to job addresses 11–16 and the actual second slot to home addresses 70–75. The requested second sentence should have been job. The live resolver selected home from its actual inventory. Exchanging just the two authenticated slots in a separate read-only check selected job at 11–16. Across 224 recognized ordinal occurrences the isolated slot swap changed the address on all 224; on the 32 recognized role references it preserved the address on every one. That check supplied no generated tokens and is excluded from reply accuracy. No requested fourth-job suffix was exact in the combined arm (0/144).

In the control that supplied the other source, the job pointer conflicted with the frozen continuation row's home opener on 192 active attempts. The writer refused the handoff each time; 28 of those attempts nevertheless had exact full reply text through fallback. A text match by itself is insufficient evidence of the selected pointer. Forcing early finish removed the 32 job-first gains attributable to queued finish. [Address and release counts](evidence/trace.json)

## Why the transfer cases stayed at 96

No blind transfer conversation produced a joint copy-then-finish plan from the frozen final-clause reader. Across 512 cases the candidate saw finish alone on 256, copy alone on 128, and fell back without either ordered action on 128. For example, the final “then finish the reply” following a comma hid the ordinal copy in the preceding clause. Other wording expressed the object and finish using paraphrases outside this finite parser. Across separate sentences the last-clause reader could also retain a conditional copy and lose the earlier instruction to stop. Source resolution and delayed finish cannot repair an action that never reaches their input.

The next controlled fix is at the first output position. Test carrying the user's requested first role into the opening-form lookup, with both opening forms available, and verify that the first two copied sentences and their authenticated addresses exchange places on the same contrast. Keep this unit's full-reply and physical-address controls. Multi-clause action ordering and a continuation capable of starting a job sentence are separate unresolved requirements.

## Evidence boundary

The two-row entries, signed reader, D11 and copy primitives were held constant. The four factorial modes differ in source interpretation and finish scheduling at the post-period lookup. The source arm consults actually emitted spans. The deferral-only arm uses the frozen home pointer. The complete old and new baseline output matched byte for byte on the fresh packet. The [candidate recipe](../../../../labs/question-causal-state/source-finish/README.md) records the 104 runtime tests, including rejected same-token wrong-address reads, missed periods and early release.

Wick served 640 genuine two-turn conversations with 320 matched order swaps. The third sentence explicitly requested job in both orders. Stock matched 0/640 full references, with 598 EOS and 42 token-cap terminations. All cases were kept. The 128 historical-phrasing controls were added before candidate dispatch to exercise a two-action clause; they are reported separately from the 512 blind transfer cases. This is a finite integer-serving experiment. It measures neither training progress nor open-ended dialogue quality. [Capture](capture/README.md) · [FIT](FIT.md) · [Independent readback](independent/READBACK.md) · [Replay](REPLAY.md)

The capture author worked independently of the candidate. After implementing the parser, the writer author received a note that some transfer vocabulary was unsupported. The author reported no vocabulary change in response. No held candidate outcome was available before sealing. Independent grading of all 3,840 returned passes agreed case by case with the primary scorer. [Audit and timing](independent/READBACK.md)
