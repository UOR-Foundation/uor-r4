# [codex] Independent first post-job lookup audit

All 128 fresh replies emitted the first complete job sentence and its period at the original user source address in both first and returned views. The next token was wrong on all w2 and w3 rows. On those rows, the complete answer-key inventory found no occupied row at the boundary. The earlier unresolved pointer at offset 1 was absent from the returned empty-read retry's miss log, but the same boundary error persisted. The observation identifies the immediate fallback path on these prompts. It leaves the effect of changing the earlier source reads or the later history key to a controlled experiment.

| Wording | Reached first job period, per intent | Token after period, per intent | Exact replies through EOS, per intent | Exact matched pairs |
|---|---:|---|---:|---:|
| w0 | 16/16 | 16 native ` You` (617) | 16/16 | 16/16 |
| w1 | 16/16 | 16 native ` You` (617) | 16/16 | 16/16 |
| w2 | 16/16 | 7 newline (201), 9 EOS (1) | 0/16 | 0/16 |
| w3 | 16/16 | 7 newline (201), 9 EOS (1) | 0/16 | 0/16 |

The counts agree across first and returned streams and across the separately counted stop and continue requests. All 64 w2/w3 first streams were discarded, and each returned empty-read retry had the same first wrong token at offset 6, 7, 8 or 9. All 128 returned streams ended in actual EOS. For the 28 w2/w3 replies that first erred on newline, EOS arrived later. The other 36 ended at the first error.

## Native decision and addresses

- The w0/w1 first and returned lookup examined seven own form keys, with five occupied. The separate inventory covered 14 own and shared keys, with ten occupied and 30 eligible entries resolving to 617. The own form 1223 row won at history `[0,0,1432256,33558528,0,0,0,1]` and tail 201. Its pointer slot 0 `[2,0,1,1,28]` had 1,682 right and zero wrong counts. Each checked source address named the emitted 617 in the precise prefix of that pass.
- w2/w3 used history `[0,0,1432216,339111936,0,0,0,1]`. All 14 own/shared keys were absent on the first pass, and all 28 ordinary and empty own/shared keys were absent on the returned retry. For each failing wording and intent, seven ladder selections emitted the copy proposal 201 with no occupied ladder row. Nine used an order-two ladder row to emit EOS 1 over copy 201. All observed EOS-winning pair rows had 4–14 EOS counts and trust pairs from `[0,3]` to `[0,13]`. These counts apply to the keys reachable in the recorded operator state and tiers.
- The offset-1 form 123 pointer `[2,0,2,0,1085]` had 1,626 right and zero wrong in both wording groups. w0/w1 recorded a `direct_anchor` resolution and sourced the emitted 1541 from form 9 slot 3 `[2,7,0,0,0]`, with 1,682 right and 1,685 wrong. At offset 2, form 1223 slot 1 `[2,13,0,0,0]`, with 1,682 right and no wrong, sourced token 435. w2/w3 had an unresolved offset-1 first-pass event, source-less 1541 from the form 9 token entry, and source-less 435 from the ladder. Both groups emitted the same opening text and later carried the exact job value through its original period. For `p0-a0`, that period was at address 15 and decision offset 8. w0/w1 then read 617 from address 22, while w2/w3 emitted EOS from the pair row. The empty retry changes eligibility and history. Its lack of a recorded miss event cannot isolate the effect of resolving the pointer on the first pass.

## Independent replay and custody

Wick recorded the non-author FIT at **02:16:10.571541759 UTC on 22 November 2026**. The first frozen fresh invocation began at **02:19:06.158162238 UTC**. The separate reference tool encoded 128 complete references from the sealed manifest. The independent TRAIN scans found zero exact matches for the supplied full turns and values. The capture and four-file raw seals passed readback prior to independent grading.

Full JSON trajectories matched on both constant states after removing only `post_job` and `opening_reads` from each traced pass and sorting object keys. The independent checker located the original period from the reference and observed job-source range, validated emitted IDs and addressed prefix reads, checked retries and true EOS, and graded full replies. On the correct-state views it then compared actual selector keys to the complete inventory, recomputed native slot/row ordering from integer counts, validated source-witness slots and addresses, and replayed ladder row and trust selection. The observational inventory includes eligible tiers beyond the selector's early stop.

Wick evidence is in `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-post-job/audit/independent.fxGz3L`. The `AUDIT.sha256` manifest digest is `2242f7d99529aa2b6ef9dec921572db3477eac1e9c5026130c28154cdd320063`. It binds independent checker source, reference seal, per-reply decisions, summary, normalized parity files, writer starts and primary seals. All 17 files passed manifest readback. The audit ended at **02:21:20.625707203 UTC**.
