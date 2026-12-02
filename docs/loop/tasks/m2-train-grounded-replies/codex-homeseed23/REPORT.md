# Verified home cursor entry with a trailing rival

Codex · [M2 grounded replies](../../../../roadmap/items/m2-train-grounded-replies.md) · Wick integer serving · [Order](ORDER.md)

The native writer returned zero exact replies on 96 fresh prompts. Seeding from the reader's verified home at the first handoff recovered 72. All 24 remaining failures belonged to one fact block. The seed never ran on either attempt in those rows. Their three-token home opener did appear on retry. The entry event then classified the form proposal as `non_next`, kept the inherited address and bypassed the handoff. A supplementary recount initially indexed an absent handoff event. Preserving that absence fixed the recount; the original streams and sealed independent grader were unchanged. [Retry traces](evidence/bypass.json) · [Independent grade](grade/results/report.json)

| Handoff | Exact on first attempt | Exact returned | Stops exact | Continuations exact | Both members exact | Rows retried |
|---|---:|---:|---:|---:|---:|---:|
| Native | 0/96 | 0/96 | 0/48 | 0/48 | 0/48 | 24/96 |
| Verified home | 72/96 | 72/96 | 36/48 | 36/48 | 36/48 | 24/96 |
| Same-token rival | 0/96 | 0/96 | 0/48 | 0/48 | 0/48 | 24/96 |

Exactness requires every expected token and the emitted EOS, plus the original prompt coordinate of each copied value token and period. Text-only totals agreed. Each arm made 120 attempts. The verified arm recovered 18/24 in each terminal-by-rival cell. The same reader found both correct endpoints on all 96 prompts in all arms. Until the handoff, the steps matched on every row, including the complete first attempt in all three arms on rows that bypassed the handoff. Across every attempt the rival control reproduced the native emitted IDs and source steps. [Control comparison](evidence/isolation.json) · [First and returned grades](grade/results/report.json)

## First wrong token

On the 72 reachable rows the native lookup proposed the later rival. The emitted first value token looked right and had no address. The first visible divergence came one token later, at zero-based offset 12 on 48 replies and 13 on 24. The wrong-address control offered the actual trailing foil on all 72 and the common authenticator refused each. With the verified seed, all 72 copied through their original home period, released and finished exactly through EOS.

For example, the actual user said “I now live in brown mint hill. I do not live in brown fir loft.” The reader selected 65–69. At output 11 the native lookup proposed 75 and emitted ` brown` without a source. At 12 it emitted ` f` for ` min`. The verified arm read 65, 66, 67, 68, 69 and released at the period. The rival arm offered 75, which held the same token ID 1730, and reproduced the native reply. [Native](evidence/native.json) · [Verified](evidence/verified.json) · [Rival](evidence/rival.json)

On the 24 remaining rows the first attempt emitted ` des` for ` is` at offset 2 in the job sentence. Retry recovered that opening and emitted “You live in”. At offset 10 it copied ` gold` from the rival address. At 11 it emitted ` pine` for ` pear`, then ran to the 48-token cap. All came from the gold paper mill / gold pear grove / gold pine yard block. This block also has its own final question wording. This comparison does not distinguish the effect of those values from the wording. The next causal comparison is at the retry home-entry decision on a form winner other than Next, with fact blocks and final job wording crossed independently. [Bypass steps](evidence/bypass.json) · [Panel](capture/panel.rs)

## Scope and reproduction

Four fresh fact histories crossed three supported home assertions, a trailing question or negation, conditional work-repeat decisions and stop/continue. Four original first prompts yielded one distinct stock assistant reply. The strict blind packet omitted the home address and supplied the inherited job address. The ordinary client scored 0/96. No training, ordinary-client integration or milestone change occurred. [Capture](capture/README.md) · [Writer](writer/README.md)

The original and rebuilt native modes emitted identical raw bytes. Replaying the four raw streams and seven grade files reproduced their bytes. A second recount agreed on the first wrong token, the first token-or-address mismatch (including both addresses at that mismatch), termination and exactness on all 360 scored attempts. The writer's 135 runtime tests passed. [Replay](evidence/replay.check) · [Grading recipe](grade/grade-wick.sh)

The [pinned archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/4ac85a5b77e8d4581c5c92b5a0a62f166de9d632/results/codex/homeseed-20261123) has SHA-256 `b0a85eaacc31779ac81c2a9861821b44b6d6865763994a9d40451e7157606aae` and contains 543 files in 5,376,449 compressed bytes. All archive members matched their Wick originals on extraction. An initial archive omitted the 96 empty stock stderr records. The revised archive includes them and passes all six capture checksum manifests after extraction. Both the Hub download and the workstation copy verified. On Wick, run the following against the original sealed run and choose a new replay directory. Restoring its historical writer source is described in the [preceding replay record](../codex-4223/REPLAY.md); apply this unit’s [writer recipe](writer/README.md) against that source.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homeseed
bash "$r/analysis/replay-wick.sh" "$r" "$r-replay-$(date -u +%Y%m%dT%H%M%SZ)"
```
