# Reversing the two entries in form 1223

Codex · 22 November 2026 Eastern · Wick frozen integer serving · M2 #2030 following #4156.

**Reversing the physical entries changed zero of 384 returned replies.** In all 384, the pointer won from physical slot 0 in native order and from physical slot 1 in reversed order. In both arms the winning pointer and the emitted token were traced to the actual last word of the current user's question. The competing literal always named ` job` (1541). [Complete first and returned streams](evidence/paired.jsonl) · [Physical slots and addresses](evidence/address-outcomes.json)

| Ending | Replies | Native winner | Reversed winner | First wrong token, both arms | Exact stops /64 | Exact continuations /64 | Both exact /64 pairs |
|---|---:|---|---|---|---:|---:|---:|
| job | 128 | Pointer → 1541 | Pointer → 1541 | None | 64 | 64 | 64 |
| present | 128 | Pointer → 2911 | Pointer → 2911 | After third-sentence ` Your`, expected 1541, emitted 2911 | 0 | 0 | 0 |
| now | 128 | Pointer → 960 | Pointer → 960 | After third-sentence ` Your`, expected 1541, emitted 960 | 0 | 0 | 0 |

Totals in each arm were **64/192 exact stops, 64/192 exact continuations, 128/384 exact replies and 64/192 complete pairs**. All 256 failing replies exhausted. In each failing ending, the zero-based first wrong offsets were 17 (16 replies), 18 (48), 19 (16) and 20 (48). In all four instruction frames the job ending gave 32/32 exact, present 0/32 and now 0/32. First and retained passes agreed on the first error and EOS outcomes. [Counts by ending, frame and pass](evidence/summary.json)

## Which entry won, and why

The native home rebase carried the 128 job-ending rows, and the verified fallback handoff latched on the 256 present/now rows. All 384 reached the correctly sourced home period and the existing supplied release to ` Your`. The handoff policy, period release, verified retry, one assistant Next and job-form carry were fixed. In each of the two third-period states the intervention reached every primary and all 256 retry passes, for 640 physical swaps per state. Native replay reproduced the original frozen handoff writer. The reversed row moved the entries and their own right/wrong counts at one decision. The record includes the actual lookup, ranking, emission and pointer address. [FIT](FIT.md) · [Independent readback](independent/AUDIT.md)

Both entries had 1682 right and zero wrong on the job rows and 801 right and zero wrong on the present/now rows. In a precise read, `HeldRow::ranked_slots` orders by success evidence, then puts a nonliteral before a literal when that evidence ties. Thus the pointer remained rank 0 and the literal rank 1 after the swap. On the job endings both named 1541, but entry identity and the address still identified the pointer. On the other endings only the literal named the required token. A finite control with tied evidence and count-only ranking changed its selected token when the same slots were swapped. [Writer and finite controls](../../../../labs/question-causal-state/form-order/README.md)

With job **copper chapel** and home **copper lodge** in frame w2, the three matched stop prompts reached the lookup at output offset **18**. The selected address was 117 for ` job`, 122 for ` present`, and 117 for ` now`. Each was the actual last question word in its own prompt. The job reply was exact through EOS. The other two first diverged at 18 in both physical orders. [All address checks](evidence/address-outcomes.json)

The eight fresh value sets, both role assignments, four frames, three terminal question clauses and two intents produced 192 matched pairs. Each frame was exercised with every ending. The full question clause varies with the ending; native versus reversed is the within-prompt intervention. All 384 first turns used genuine stock history, with one distinct first assistant reply text. The independent gold stayed within the 48-token cap. Both constant third-period states ran on all opaque inputs; the scorer selected the state corresponding to each intent. No training or GPU evaluation was run. [Capture details](capture/README.md) · [Reproduction](REPLAY.md)

**Next controlled test.** Keep form 1223, its stored evidence, the addressed home and the release fixed. At this one position, test whether a user-question pointer is eligible to continue a repeated assistant job sentence. Compare against the native precise rule, with an eligible, correct source pointer as a positive control and the same literal available in both arms. This distinguishes a source-role error from a preference for literals and tests whether choosing ` job` here actually carries the repeated sentence through EOS.

The concurrent [Hugging Face storage sweep](evidence/storage/REPORT.md) archived the three October backup tars to two Wick pools and reclaimed 11,145,610,752 bytes of private quota. The newly hosted measurement and previously blocked evidence consumed 796,416,839 bytes. The measured net reduction in private usage was 10,349,193,913 bytes.
