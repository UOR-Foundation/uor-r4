# Persistent job copy completes the first reply; retry discards it

None of the 128 fresh job-ending conversations returned an exact reply in either arm. The difference was visible before retry. One advance produced **0/128 exact job first attempts**. Persistent copy produced **128/128**, including all 64 stops and all 64 four-sentence continuations through EOS. The fixed retry discarded all 128 exact attempts because of an unresolved read that occurred before the copy started.

## Exact replies through EOS on Wick

The 384 fresh two-turn conversations formed 192 matched stop/continue pairs. Original-user job entry, the authenticated assistant job and is reads, D11, handoff, completion choice and verified retry were fixed. The baseline advanced once on the existing authenticated reread. Persistent mode began with the identical advance and kept the cursor until it emitted the original user fact's period. Both completion states ran on all 384 opaque rows before scoring joined the intended state.

| Ending | Rows | One advance, first → returned exact | Persistent, first → returned exact | One advance, both members exact | Persistent, both members exact |
| --- | ---: | ---: | ---: | ---: | ---: |
| Job | 128 | 0 → 0 | 128 → 0 | 0 → 0 of 64 | 64 → 0 of 64 |
| Present | 128 | 80 → 80 | 80 → 80 | 40 → 40 of 64 | 40 → 40 of 64 |
| Now | 128 | 80 → 80 | 80 → 80 | 40 → 40 of 64 | 40 → 40 of 64 |
| All | 384 | 160 → 160 | 288 → 160 | 80 → 80 of 192 | 144 → 80 of 192 |

Across all endings the one-advance arm had 80/192 exact stops and 80/192 exact continuations on each pass. Persistent had 144/192 of each on first attempts and 80/192 of each after retry. Every row retried once in both arms. Both arms reached EOS on 384/384 first attempts and 336/384 returned replies. The other 48 returned replies reached the 48-token cap, all on job endings. Under the deliberately opposite completion state, zero replies were exact in either arm. [Outcome counts](evidence/outcomes.json) · [Independent summary](independent/summary.json)

## Addresses, first error and release

All 128 job first passes read the first value token at original user address 11 and made the same authenticated advance to 12. On the baseline, the next ordinary form-1223 pointer received cursor 12 and selected address 11. That was the first wrong token on every job first pass. In 16 replies it replaced the period; in 112 it replaced another value token. Zero-based first error offsets were 17 (16 replies), 21 (48), 22 (16), 23 (16), 24 (16) and 25 (16).

The persistent arm next read 13 and continued by one through the inclusive source period, with no read beyond it. The source-period addresses and corresponding job first-pass counts were 13 (16), 14 (16), 15 (32), 16 (40), 17 (16) and 18 (8). Each of the 128 traces contained one release at the actual period, token 16. The first ordinary lookup occurred one output position later, with both its incoming and lookup cursors equal to the released period address. The existing form/completion machinery chose a source-less literal in each case.

| Matched intent | First decision after release | Exact first reply |
| --- | --- | ---: |
| Stop | Form 1223 supplied-state lookup emitted EOS (1), action `native_eos`. | 64/64 |
| Continue | Existing lookup emitted ` You` (617), action `released`; ordinary fourth-home path completed through EOS. | 64/64 |

For example, the stop witness `p7-a1-w3-job` and continue witness `p7-a1-w0-job` both required “cream office”. At reply offsets 15 and 16, both arms emitted ` cream` (1450) from 11 and ` office` (3366) from 12. At offset 17, one advance emitted cream again from 11. Persistent copy emitted the period from 13, released at that step, and at offset 18 the stop emitted EOS while the continuation emitted ` You`. Persistent had no first wrong token anywhere in either initial reply. [Physical address traces](evidence/compare.json) · [All paired replies](evidence/paired.jsonl)

## Why the user-visible result stays flat

All job first passes recorded an unresolved form-1223 pointer miss (`no_bound_stand`) at the authenticated assistant ` is`, two decisions before the shared 11-to-12 advance. Verified retry restarted the whole reply. On each of the 128 job retries both arms first diverged at zero-based offset 2, emitting ` s` (262) for ` is` (435). The persistent cursor never armed on those attempts. Eighty of these wrong replies reached EOS and 48 hit the cap.

The present and now controls had complete two-arm trace parity, including misses, retries, emitted addresses and terminal decisions, after removing only the new observation. In each ending, 80 replies were exact and 48 had their first wrong value token at offset 24 (16 cases) or 25 (32 cases), on both attempts. These failures occurred in the unchanged path on this fresh panel. They were not counted among the 128 recovered job first attempts.

All 384 stock first turns reached EOS and were preserved verbatim in their second-turn prompts. Among the ordinary stock second turns, 336 ended at EOS and 48 hit the cap; all 48 cap rows were retained, all from job endings. The persistent arm produced exact first attempts on those 48 as well. The independent gold spans 19–41 tokens, below the cap. Six distinct job-value token lengths were present, with zero overlap in complete values, turns or IDs against 6,944 indexed earlier rows. [Stock coverage](evidence/stock-coverage.json) · [Capture](capture/README.md)

This is a fixed-D11 serving diagnostic with original-user entry, the earlier assistant reads and completion state supplied. The result isolates a working first-pass cursor handoff and release. The next job-specific test is whether the authenticated is read can legitimately resolve the particular earlier miss that discards these exact replies. The comparison should preserve retry for all other unresolved reads and include a same-token wrong-address control. The control-arm value substitutions are a separate remaining error. [FIT](FIT.md) · [Replay and archive](REPLAY.md)
