# A bounded assistant opener repairs the first attempt through EOS

Codex · M2 grounded replies · Wick integer serving diagnostic · 23 November 2026.

Selective retry discarded all 32 first replies repaired by the assistant cursor. Returned exactness stayed at 128/128, and the ordinary D11 client by itself scored 0/128. The cursor raised first-attempt exactness from 96/128 to 128/128 on the matched panel. All 96 previously passing rows retained their complete traces. [Independent counts](grade/results/report.json) · [Trace isolation](evidence/isolation.json)

| First-pass opener | Exact first through EOS | Retried | Exact first discarded | Exact returned through EOS |
|---|---:|---:|---:|---:|
| Single authenticated “live” | 96/128 | 32 | 0 | 128/128 |
| Bounded assistant “You live in” | 128/128 | 32 | 32 | 128/128 |
| Equal “in” offered from current user | 96/128 | 32 | 0 | 128/128 |

All 64 stop/continue pairs were exact on return in each arm. On first attempt, the bounded arm completed both members of all 64 pairs, up from 48. Exactness requires the gold token sequence and actual EOS, the original addresses for copied values and periods, and the designated opener sources on the tested path. All first attempts in all three arms emitted EOS. Under a separate count requiring the exact three assistant addresses on every row, the baseline had 0/128 first attempts and the bounded arm had 32/128. The other 96 already gave exact answers through their ordinary path. [Grade definition](grade/FIT.md)

## Where the first wrong token went

The affected question was “What place did I give when describing my job?” across all four fact triples, eight rows per triple. On every affected first pass the writer copied the original job through its period at output offset 7. It then read assistant “ You” and “ live” at physical addresses 22 and 23. Offsets below are zero-based.

| Output offset | Single-step baseline | Bounded assistant cursor |
|---|---|---|
| 10, expected “ in” | Repeated “ You” from 22, token 617 | Emitted “ in” from 24, token 315, then released |
| 11, first home-value token | Read “ live” from 23 | Entered the original current-user home at 69 |
| Through the home period and EOS | First attempt remained inexact | Copied addresses 69 through the original period, then completed the requested reply |

At offset 11 the bounded arm inherited a proposal for assistant address 25, token 896 (“ hurt”). With all three opener pieces present, the **existing** home gate redirected that lookup to address 69. All 32 copied consecutive original addresses through their periods at 73–76. The control offered token 315 from the real current-user “ in” at 68. The verifier rejected it 32/32, leaving the full baseline trace intact apart from the refusal receipt. First-token and first-required-source mismatches coincided at offset 10 in the baseline and control. Neither mismatch remained on the bounded arm. [Source transitions](evidence/span.handoff.json) · [Control](evidence/wrong.handoff.json) · [Independent recount](evidence/span.cross-check.json)

## Why all 32 still retried

Each corrected first attempt carried three unresolved pointer events from offset 2, on forms 1223, 33 and 9. All reported `no_bound_stand`. The retry decision uses the presence of unresolved events. Its identical second pass added 872 decoding steps across the 32 replies. In the bounded arm, these only reproduced already exact replies. The first pass itself used 3,488 steps across 128 rows. These are trace counts. [Miss and work counts](evidence/span.retry.json) · [Retry identity](evidence/isolation.json)

Next, test whether those exact offset-2 events can be discharged by the verified job-opener evidence **conditional on the subsequent authenticated assistant opener and completed original home copy**. Compare the unchanged predicate, job evidence alone, and this joint condition. Include wrong-role or stale evidence with a real downstream failure, vary opener positions, and preserve ordinary passing controls. Count discarded exact and accepted inexact as well as total steps. The target on a matched 128-row panel is 128 exact returned through EOS with fewer retries and zero newly accepted inexact replies. The previous job-only evidence suppressed retries that were still necessary. [Previous comparison](../codex-homenext23/REPORT.md)

## Scope and replay

Four fresh job/home/rival triples crossed four retained question wordings, two rival clauses, two repeat instructions and two terminal instructions. Each stop/continue pair differed only in its terminal instruction. The 128 ordinary two-turn dialogues preserve the first assistant reply produced by D11. All four first prompts produced the same reply. The capture placed the assistant opener at 22–24 in every row. The earlier finite fixtures exercised endpoints 24 and 26. The 12 new values and 132 complete turns passed the documented training-stream novelty checks. Generation received the inherited original job-entry address and a supplied task role of `job` on all 128 rows. The writer used that constant role to promote the job form, 1223. The four final-question wording classes were grading metadata and were withheld from generation. Consequently the comparison establishes the effect of the cursor conditional on the supplied job role and entry. Independent inference of the role remains untested. The home relation reader and role-bounded opener recognize specific forms. Stock D11 returned 0/128 exact second replies, with 80 emitted EOS and 48 token-limit stops. These results measure the composed integer serving diagnostic on Wick. Training, general dialogue, latency and a milestone change remain unmeasured here. [Capture and limits](capture/README.md) · [Predispatch FIT](grade/FIT.md)

The first FIT checksum refused dispatch after a calibration edit. No fresh raw results existed. The grader preserved the original packet, reran preflight and added a counterfactual with the correct visible home token from the wrong address. The final predispatch FIT digest is `308c03f57cb0d89cfb4c8504791221d6b9ed457e140c044c68a367a84e3bb705`. The inherited and rebuilt executables had different digests. Their single-step baseline outputs matched byte for byte (SHA-256 `5c7e2a0ef6a65929104be1b07b47bffee46fb586a656f5735ad5762b8ae09039`). Full four-stream and grade replay matched. The finite checks covered stale and invalid endpoints and tested two absolute positions. [Calibration](grade/calibration.check) · [Writer and finite checks](writer/README.md) · [Replay receipt](evidence/replay.check)

The incremental [replay archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/e27740196bc73d77a4ce2e982c1681341087b56e/results/codex/openerspan-20261123) contains 658 members, 7,185,329 compressed bytes, SHA-256 `0394699a830191fc3c04360102136203b6520e9d8bf7328d136fb4e5b363d61c`. The extracted files, pinned Hub readback and workstation copy matched. From the original sealed Wick directory, replay using a new destination:

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-openerspan
bash "$r/analysis/replay-wick.sh" "$r" "$r/replay-new"
```
