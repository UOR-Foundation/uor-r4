# Retaining a repeated job by verifying the selected source

**Codex · Wick · 21 November 2026 local.** No policy produced an exact two-sentence stop, and no stop/repeat pair was jointly exact. Verifying the original source at the repeated job's first value token increased **returned exact replies from 0/192 to 12/192**: 6/64 adjacent repeats and 6/64 relocated repeats, on the same six triplets. All four policies generated those same 12 exact replies on their first pass. The verified retry policy retained them. It also retained 52 complete three-sentence repeats that first missed EOS and 32 two-sentence stops that over-answered. [All first and returned replies](evidence/grades.json) · [Matched counts](evidence/paired.json)

## Held experiment

The 64 fresh triplets crossed eight job/home pairs, both assignments and four wordings. Each triplet shared its actual first assistant reply between the two-sentence stop and the two repeat requests. The repeat clause was adjacent to the home period or relocated before the home fact. All 192 conversations reached turn two; the presealed targets fit the 48-token budget. All fresh value entries began with a joint space-and-value token. The older calibration also includes standalone separators. The pinned TRAIN scan and earlier-panel comparison covered 16 fresh values, 208 complete user turns, and 1,472 earlier rows. [Capture and corpus checks](capture/README.md)

The D11, combined sentence-local history/form 1223 writer, supplied home/job entries, persistent home copy, controlled job opener and terminal lookup were frozen. Each eligible pass had already copied from the independently recorded original job address at the first job's entry. At the first repeated job-value token, the new rule can resolve only the specified losing rank-zero form-1223 pointer with no bound stand, and only when the distinct supported selected row supplies the unmodified emitted token and that same original address at this step. The verified path uses direct address checks. Only the wrong-address diagnostic scans the prompt for another occurrence of the token. [Native policy and repeatable fixtures](../../../../labs/question-causal-state/source-witness-retry/README.md)

| Policy | Target misses resolved / 96 | First passes retained / 192 | Exact first pass, stop / near / away (64 each) | Exact returned, stop / near / away |
|---|---:|---:|---|---|
| Off (prior combined writer) | 0 | 0 | 0 / 6 / 6 | 0 / 0 / 0 |
| Witness absent | 0 | 0 | 0 / 6 / 6 | 0 / 0 / 0 |
| Wrong source address | 0 | 0 | 0 / 6 / 6 | 0 / 0 / 0 |
| Verified selected source | 96 | 96 | 0 / 6 / 6 | **0 / 6 / 6** |

All **7,518** first-pass emitted token and source steps matched across the four arms. All 96 accepted cases had the losing entry `[2,7,4,0,268]` at H+3 (H is the zero-based first position after the home period). Each distinct winning read used the original user job address, checked against the actual earlier first-job copy. There were no later unresolved misses on those 96 passes. The other 96 retained their previous retry and complete output. The absent control rejected all 96 opportunities. The wrong-address control presented the same token at a genuinely different prompt address on **6/96** and rejected all six; **90/96 had no alternate prompt address**. Additional finite cases exercised an actual wrong-source winner and a later independent unresolved miss. That later miss still triggered retry after H+3 was certified. [First-pass parity](evidence/verified-parity.json) · [Wrong-address counts](evidence/wrong-address-counts.json) · [Independent FIT](FIT.md)

## First wrong token in the returned reply

| Held cases | Off, absent or wrong address | Verified |
|---|---|---|
| 32 reached adjacent repeats | Offset 2, ` s` for ` is` | 6 exact through EOS. On 26, the entire third sentence and period are correct; ` You` (617) for EOS (1) at offsets 21–26. |
| 32 reached relocated repeats | Offset 2, ` and` or ` in` for ` is` (16 each) | Same six exact triplets and same 26 EOS errors. |
| 32 reached two-sentence stops | Offset 2, ` and` or ` in` for ` is` (16 each) | Both requested sentences correct. At offsets 14–17, the supplied third-job opener ` Your` (2997) is the first error, where EOS belongs. |
| Other 32 triplets (96 replies) | After the first job period, expected ` You` at offsets 7–9; per placement 26 emitted newline and 6 emitted EOS. | Identical. Their first unresolved event is at offset 1, form 123, entry `[2,0,2,0,1085]`. They never reach the new check. |

On all 96 reached first passes, the writer read the job value through the repeated period from consecutive original addresses. The restored post-third lookup had no winning form and used the native fallback ladder. On the same six triplets the ladder emitted EOS for all three placements; on the other 26 it emitted ` You` for all three. Even when the ladder stopped after sentence three, the stop prompts had already requested termination after sentence two. The twelve exact replies establish that retaining the generation can improve end-to-end accuracy under this supplied opener. They give no evidence of request-sensitive stopping or of a generally learned repeat operation. [Restored lookup on each prompt](evidence/post-third-lookup.json) · [Source and miss on each verified pass](evidence/verified-rows.json)

Two relocated examples use zero-based offsets. For “yew camp” and “coal raft” (p6-a1-w0), the control returned “Your job in…” with its first error at 2. The verified reply was “Your job is yew camp. You live in coal raft. Your job is yew camp.” followed by native EOS at 21. For “sand lodge” and “fir hold” (p5-a0-w0), the same correction moved the first error from ` in` at 2 to ` You` instead of EOS at 21. [Decoded replies and IDs](evidence/grades.json)

## Verification and next unit

The 192-row prior combined control was reproduced on its old prompts and on the fresh prompts. On its old 96 target passes the new policy retained all 96 and produced zero exact replies through EOS across the three placements. Historical first-pass replay covered 9,162 token/source steps. Independent evidence also covers the older 128-row calibration. All four fresh output files matched separate clean builds byte for byte. The native suite passed 60 tests. An initial finite fixture inserted an extra BOS that fenced the original read; preserving the intended read and rerunning the test exercised the positive and negative branches. Fresh scores were obtained only after independent FIT. This is frozen integer serving on Wick; the unit makes no training or model-speed claim. [Replay and custody](REPLAY.md) · [Predecessor parity](evidence/prior-verified-parity.json)

Keep the verified retry policy. Test the decision **immediately after the third period** on fresh matched requests that either finish there or explicitly require another sentence. Compare the natural ladder with a supplied completion-state lookup and a swapped-state control. Retain both token and source traces. This would show whether the downstream writer can select EOS conditionally, and whether an earlier request state must be carried to that lookup. The two-sentence stop still needs a request-sensitive decision *before* the supplied third opener. Two other wording families fail earlier at the first job boundary.
