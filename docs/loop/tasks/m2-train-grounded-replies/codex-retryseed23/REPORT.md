# Verified home entry on the non-Next retry

Codex · [M2 grounded replies](../../../../roadmap/items/m2-train-grounded-replies.md) · Wick integer serving · [Order](ORDER.md)

All three arms still failed on the first attempt for 32 of 128 fresh conversations. At output offset 2, form 1223 emitted ` des` from the final user question’s “describing my job?” where the gold job opening required ` is`. The first wrong required copy address followed at 3. Each of these attempts emitted EOS and was discarded by the fixed selective retry. [First-attempt source](evidence/opening.json) · [Decoded first differences](evidence/native.movement.json)

On the second attempt, the native form proposal copied from the trailing question or negation after the visible “You live in”. It had the same first value token as the home. The original address first diverged at offset 11 on 16 rows and 12 on 16. The first visibly wrong token was one step later, at 12 or 13 respectively. Each of those native replies hit the 48-token cap. The verified offer restored the original address at entry, copied through the source period and eliminated the first visible error all the way through emitted EOS on all 32. Offering the independently labeled same-token rival through the identical guard produced 32 address refusals and the native output on every row. [Attempt grades](grade/results/report.json) · [Cursor and control checks](evidence/isolation.json)

| Retry home entry | Exact first attempt | Exact returned | Exact stops | Exact continuations | Both exact in pair | Exact among 32 retries |
|---|---:|---:|---:|---:|---:|---:|
| Native | 96/128 | 96/128 | 48/64 | 48/64 | 48/64 | 0/32 |
| Verified home | 96/128 | 128/128 | 64/64 | 64/64 | 64/64 | 32/32 |
| Same-token rival | 96/128 | 96/128 | 48/64 | 48/64 | 48/64 | 0/32 |

Exact means the expected reply tokens through an emitted EOS and the original address for each copied job/home value token and period. Text-only scores agreed. Native includes the preceding experiment’s verified first-handoff seed. Only the first non-Next home value entry on an actual retry can receive the new offer. All 128 reader receipts, complete first attempts and retry decisions were identical across arms. There were 160 attempts per arm. All 96 nonretry replies were preserved, as were the retry steps through the opener. The common reader consumed the strict blind packet. The prior job address was supplied. [Writer](writer/README.md) · [FIT](grade/FIT.md)

## Facts and final wording

Each question appeared with each of four fresh fact triples. Every fact/question cell had eight prompts crossing rival question or negation, work repeat owed or unowed, and stop or continue. Each terminal pair shared its ordinary history. Consequently the 32 rescues do not depend on the gold-colored fact block that coincided with the failing question in the preceding run.

| Final question | Rows that retried | Native exact | Verified exact | Rival exact |
|---|---:|---:|---:|---:|
| Which work location did I mention in my opening message? | 0/32 | 32/32 | 32/32 | 32/32 |
| What place did I give when describing my job? | 32/32 | 0/32 | 32/32 | 0/32 |
| Which place was my stated job location? | 0/32 | 32/32 | 32/32 | 32/32 |
| Can you identify the workplace from my first message? | 0/32 | 32/32 | 32/32 | 32/32 |

Within the second wording, all four fact triples scored native/verified/rival 0/8, 8/8, 0/8. Both rival types and both terminal actions each contributed 16 rescues. The comparison identifies a dependence on the final question across these facts. Testing individual words would require independently changing them. [Factor design](capture/design.json) · [Paired counts](grade/results/report.json)

In the red case, the user asserted “I currently live in red vine stair.” and later asked “I currently live in red fern dock?” The reader located addresses 70–74. At reply offset 12 native emitted ` red` from 83. At 13 it emitted ` f` instead of ` vine`. Verified read 70, 71, 72, 73, 74 through the period and returned the complete continuation through EOS. The wrong-address arm offered 83, rejected it, and its unchanged native fallback still emitted from 83. This distinction matters when reading a refusal in the audit stream. [Native](evidence/native.movement.json) · [Verified](evidence/verified.movement.json) · [Rival](evidence/rival.movement.json)

## Reproduction and limits

This is a bounded integer-serving intervention. Four ordinary first prompts yielded one distinct genuine first assistant sequence. The stock ordinary client scored 0/128. The comparison used canonical “I currently live in”, a fixed job-first opening and 12 novel source values. The initial preflight comparator and shell quoting were corrected before fresh dispatch. The final FIT verified input, source, candidate and old-fixture sensitivity before all four raw streams. No training, client deployment, speed measurement or milestone qualification occurred. The next causal test is the first-pass form-1223 read at offset 2, preserving this retry path. [Capture](capture/README.md) · [Checksums and chronology](grade/results/chronology.check)

The writer passed 135 runtime tests. The prior binary and native comparison emitted identical raw streams. Replaying the original binary and all three arms reproduced their raw bytes and grading manifest. The two scorers agreed on all 480 attempts for first wrong visible token, first wrong required original address, first token-or-address mismatch, terminal outcome and exactness. [Recount](evidence/verify-wick.sh) · [Replay receipt](evidence/replay.check)

The [archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/5428e1c8b30c76dd9a66fef751a8623d951646b8/results/codex/retryseed-20261123) contains 616 files in 6,492,577 compressed bytes. Its SHA-256 is `64552335c8440603f0d6636940d41c03f6273d18d5aa7ead54e81f7363d964e8`. All members were compared with the original on Wick, and the restored capture, raw, grade and binary checks passed. Pinned Hub and workstation downloads verified. This is an incremental archive. It uses the [preceding writer and grading source](../codex-homeseed23/REPORT.md), the inherited D11 and vocabulary named in the FIT receipts, and the new [writer patch](writer/writer.patch). From the sealed Wick run, choose a fresh destination and execute:

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-retryseed
bash "$r/analysis/replay-wick.sh" "$r" "$r-replay-$(date -u +%Y%m%dT%H%M%SZ)"
```
