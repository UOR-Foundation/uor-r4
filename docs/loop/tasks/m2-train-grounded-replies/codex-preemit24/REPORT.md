# Select EOS or “ You” before the fallback writes its first disputed token

Codex · M2 #2030 · 24 November 2026 · Wick integer serving diagnostic

Under persistent inversion the existing fallback returned the opposite instruction's complete reply in 128/128 cases. An independently offered opposite instruction caused 128/128 real abstentions in the new selector. Each abstention returned the shared prefix through its period with no terminal token or EOS, so none was an exact reply. On the same conversations, a verified read of the original instruction recovered **128/128 original replies through EOS**, including all required copies from the original user addresses. Supplying the same instruction through the control input reproduced the entire verified raw stream byte for byte. [Independent grades](grade/results/report.json) · [Paired witness check](evidence/witness-recount.json)

| Final choice on fallback | First pass exact | Replies retried | First steps | Fallback steps | Total steps | Abstentions returned | Returned exact for original | Returned exact for opposite |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Clean, new selector available | 128 | 0 | 3,680 | 0 | 3,680 | 0 | 128 | 0 |
| Persistent inversion, existing fallback | 0 | 128 | 3,680 | 3,680 | 7,360 | 0 | 0 | 128 |
| Persistent inversion, read live current instruction | 0 | 128 | 3,680 | 3,680 | 7,360 | 0 | 128 | 0 |
| Same, matching instruction supplied separately | 0 | 128 | 3,680 | 3,680 | 7,360 | 0 | 128 | 0 |
| Same mode, opposite instruction supplied separately | 0 | 128 | 3,680 | 2,992 | 6,672 | 128 | 0 | 0 |

Each arm used 128 conversations in 64 matched stop/continue pairs. A step is one emitted token including any emitted EOS. The 688 fewer steps under the opposing witness came from returning incomplete prefixes. No latency measurement was taken. The two authentic-witness arms each recovered both members of all 64 pairs. The persistent baseline returned both opposing replies for all 64 pairs. All challenged first passes emitted the full opposite reply, reached EOS and retried on a verified mismatch alone. No row received a third attempt. [First and returned outcomes](evidence/verified.outcomes.json) · [Refused outcomes](evidence/wrong.outcomes.json)

## First wrong token and first missing token

The swapped first pass preserved every token and required physical copy address through the common period. On all 64 stop requests it emitted “ You” (617) instead of EOS (1), completed the extra home sentence and emitted EOS. On all 64 continue requests it emitted EOS instead of “ You”. The existing fallback under persistent inversion made the identical error a second time. In both accepted arms the first wrong token disappeared through the original EOS. Under an opposing witness the fallback emitted no wrong token. Its first *missing* token was the original decision at precisely the index where the persistent baseline erred.

| Terminal site | Rows per requested direction | Zero-based first wrong index on an inverted attempt (count per direction) | Verified physical writer row |
|---|---:|---|---|
| After home, no job repeat owed | 32 | 17, 18, 19, 20 (8 each) | Stop used form 9 and emitted EOS. Continue used form 1553 and emitted “ You”. |
| After the owed job repeat | 32 | 26 (16), 30 (8), 31 (8) | Stop used form 1223 and emitted EOS. Continue used form 1553 and emitted “ You”. |

On every rejected fallback the final emitted step was the period from the original home or repeated job. There was no writer step at the disputed index, no EOS, and no exhaustion event. All 532 physical miss events recorded in these fallback prefixes also occurred before the same decision in the matched accepted and persistent controls. At refusal, 436 of those events remained unresolved on 80 rows. On the other 48 rows the final retry-cause list was empty. Abstention was an explicit end to the second attempt. [Prefix ledger](evidence/prefix-ledger.json) · [Counterpart references](capture/counterpart-map.json)

Each accepted fallback matched every physical writer step of the prior binary's uncorrupted fallback, including row, token, cursor and source addresses through EOS. On the 32 stop requests after a job repeat, direct stop selection left three auxiliary `source_finish` fields empty (`effective`, `operator_only`, `selected`). Those fields describe source resolution skipped by the existing direct stop path. The other 96 accepted fallbacks had identical `source_finish` fields. [Physical recount](evidence/matching.outcomes.json) · [Frozen controls](evidence/unchanged-streams.sha256)

## What the comparison isolates

The first attempt still executes the persistent swap and the original checker decides whether to use the sole fallback. During fallback the same physical inversion is applied at the decision after the copied home period or, when requested, after the repeated job period. Before that decision emits a token the experimental selector reads the instruction from the current user. Its witness carries an action, role start, original token IDs, and token and byte ranges for the instruction. The selector authenticates the offered witness against a fresh source read. An accepted witness sets the existing stop/home destination. The unchanged writer then looks up the row, emits its token, and handles any remaining copy and EOS. A rejected witness ends the second attempt before the disputed row emits. [Writer and finite controls](writer/README.md)

One control passes the original prompt as a separate witness. The opposing control changes only that file and uses the same binary, mode, row ID, decoding prompt and fallback. Its offered tape is the actual prompt from the other ordinary conversation in the pair. Both witnesses are well-formed instructions. The raw opposite tape is visible only to this intervention. Neither tape contains the expected second reply. A predecessor with an inversion confined to its first attempt supplies a physical fallback reference for the uncorrupted choice. [Witness capture](capture/README.md) · [Dispatcher](evidence/dispatch-wick.sh)

Four new job/home/rival triples cross four retained question wordings, a trailing rival question or negation, an owed or unowed job repeat, and stop versus another home sentence. There are four distinct first user turns and one distinct genuine first assistant reply. All models and diagnostic runs used Wick. The unmodified D11 ordinary client returned 0/128 second replies exactly through EOS, emitted EOS on 96 and hit the token cap on 32. The diagnostic receives the common job role and the original job entry at address 11. The two terminal instructions belong to the existing bounded grammar, and the fault is deliberately inserted at their common decision. The measurement is specific to that interface and fault. [Stock results](capture/stock-recount.json) · [Order](ORDER.md)

The witness comparison is strict about the terminal clause's source position and wording. A finite shifted-clause control abstained despite carrying the same action. An unrelated earlier-context change that preserved the authentic clause yielded the same output. A separate test forced the cached plan to disagree with a matching live and offered instruction in both directions. The selector assigned the authenticated action directly. This bounds the result to recovery from a wrong action when the instruction reader interprets the request correctly. [Writer tests and controls](writer/README.md)

## Verification and replay

The candidate passed 138 runtime tests and the native-space check on Wick. Independent validation rejected nine counterfeit records before dispatch. The two graders agreed on tokens, physical copy addresses, termination and first divergences across 1,152 actual attempts in the five experimental arms. Three additional raw streams from the preceding executable supplied independent clean, persistently inverted and correct-fallback comparisons. All eight raw arrays, graded rows and paired report replayed byte for byte. [Predispatch FIT](grade/FIT.md) · [Adversarial calibration](grade/calibration.check) · [Replay](evidence/replay.check)
On Wick, pass a new output directory to the replay recipe. It verifies the frozen inputs, invokes both binaries and checks all raw arrays and grades.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-preemit
bash "$r/analysis/replay-wick.sh" "$r" /path/to/new-replay
```

The incremental archive has 742 members and 13,036,404 compressed bytes. The extracted Wick copy, the download at the pinned store revision, and the workstation archive verified against SHA-256 `0c38da6a599f826d0f1df209dd516c05a26a34606e126adf79b484343b021545`. [Archive readback](evidence/store.check) · [Pinned evidence](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/1bcf33f151651a4ad85e493ff218b237043ba292/results/codex/preemit-20261124)
