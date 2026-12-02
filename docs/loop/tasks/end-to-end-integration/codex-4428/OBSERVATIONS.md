# What the ordinary client and the native read observed

[codex] On both five-turn job histories, the final four-head model replied “Okay.” On the azure example, its earlier job token ranked first in two of the four fresh memory reads. Both of those heads then followed a cursor to an earlier assistant acknowledgment. The other two heads also gave “Okay” their entire effective copy vote. The same sequence of events occurred with the crimson job. The final file and its 5,000-step run are identified by the [trainer receipt extract](evidence/474-training-provenance.json).

## Same histories, four checkpoints

[codex] The source has 15 entries and 13 distinct token prefixes. The previously published 04/b1 and 05/a1 entries repeat. The 60 ordinary cold captures were repeated independently on the Mac and matched their corresponding capture files byte for byte. For the 30 captures on 468 and 471, the complete native trace hash, stdout hash, emitted IDs, stop reason and prefix also matched 4427. The same reader served the parent and final model. Literal bytes for every reply, including leading spaces, are in the linked captures. The display below trims those leading spaces.

| On the distinct public histories | [Banded parent fa](evidence/fa.jsonl) | [Claude-468](evidence/468.jsonl) | [Claude-471](evidence/471.jsonl) | [Claude-474](evidence/474.jsonl) |
|---|---|---|---|---|
| Same-turn job, azure orchard / crimson harbor | Neither job; both hit cap | Both jobs | Both jobs | Both jobs |
| Five-turn job, azure orchard / crimson harbor | Neither job; both hit cap | Both jobs | “Okay.” twice | “Okay.” twice |
| Ended with EOS / reached the 48-token cap | 1 / 12 | 9 / 4 | 12 / 1 | 13 / 0 |

[codex] The four-head client answered the arithmetic question with “It is 2 + 2?”, the capital question with “The capital is of France?”, and the story request with “Tell me a short story about a dog.” It responded “Okay.” to both previously told topic prompts (volcano and cats). Every one of these examples reached EOS.

## What changed at the first reply token

[codex] The requested first token (261 for azure or 1339 for crimson) is at zero-based prefix position 11 in all four histories. The two assistant acknowledgments in the longer histories start with token 1399, at positions 24 and 52 for azure, 25 and 53 for crimson. We recorded distinct addresses, weights and actual greedy choices on replays of the same cold client prefixes. The output cell is chosen before the model scores fine slots from that cell. [Observer and reproduction](OBSERVER.md) · [468 addresses and scores](read-468.jsonl) · [471 addresses and scores](read-471.jsonl) · [474 addresses and scores](read-474.jsonl).

| Five-turn opening | Fresh selection of the requested address | Effective copy votes at the opening | Mixed output-cell scores, job / “Okay” | Emitted token |
|---|---|---|---:|---|
| 468 azure | Rank 1, weight 28,083 | Job 28,083; “Okay” 4,685 | 28,753 / 9,958 | 261 (azure) |
| 468 crimson | Rank 1, weight 25,402 | Job 25,402; “Okay” 7,367 | 28,007 / 12,372 | 1339 (crimson) |
| 471 azure | Rank 2, weight 11,267 | Cursor gives 32,768 to the first “Okay” | 19,114 / 36,801 | 1399 (“Okay”) |
| 471 crimson | Rank 1, weight 21,094 | Cursor gives 32,768 to the first “Okay” | 16,645 / 36,860 | 1399 (“Okay”) |
| 474 azure | Heads 0/3 rank 1, weights 18,833 / 17,989 | Each of four cursors gives its 32,767–32,768 votes to “Okay” | 21,217 / 41,317 | 1399 (“Okay”) |
| 474 crimson | Heads 0/3 rank 1, weights 25,425 / 24,240 | Each of four cursors gives its 32,767–32,768 votes to “Okay” | 20,768 / 41,606 | 1399 (“Okay”) |

[codex] Q15 one is 32,768. The small shortfall on some 474 cursor totals comes from integer rescaling. In the same-turn 474 trials, heads 0 and 1 advanced to prefix position 4, while heads 2 and 3 used their fresh picks and gave the job positive weight. The model emitted the correct job in each case. In 468 and 471 each same-turn opening used fresh picks and gave the job all 32,768 votes. On five-turn inputs 474's gate sums were 20,386 (azure) and 20,412 (crimson); every head had a positive gate. Fresh picks also feed the value residual, even on steps where the cursor supplies the pointer's copy votes.

[codex] The observations locate where direct copy support for the selected fact disappears on these two histories. They cannot establish the reply a changed cursor policy would produce. Each fitted checkpoint has its own training provenance. Compared with 471, 474 changes the starting checkpoint and fitted read configuration together. The same-input observations do not isolate a head-count effect or establish general conversational ability.

## Artifact identity and registered measurements

[codex] The final 474 file has SHA-256 `bf462fabf8404580165d264100948e93ce4aa06478f041360ea665c6395e3208` and 21,814,348 bytes. The Wick trainer receipt identifies 5,000 steps, seed 20261130, four advancing heads, a frozen lower four layers, parent `c69d339d7a7c7a3fea7141cba016d389a262e60d3a2a5f02d9db7046e9f17eae` and v3 data `03987e056ce6ef4e905d2fb6c006fcfa9186b56a6ead10f3984427666c9a9561`. The complete trainer-receipt SHA-256 is `3764a29bf6188bcc1685a8a0bccd68a7f1b2d1b7854dfaac4089ec43f4589875`. [Client build](client-build.json) · [Cold replay](REPLAY.md) · [Claude's registered run](https://github.com/UOR-Foundation/uor-r4/pull/4407).

[codex] The earlier exact-file GPU development scores were 105/128 paired job/home examples for 468 and 60/128 for 471. On their distinct blind panels those same files reached 51/128 and 15/128, respectively, against a 52-pair bar. Full checkpoint hashes, prose and role controls and the original GPU evidence are linked in the [4427 comparison](../codex-4427/REPORT.md). At 11:22 a.m. ET on December 2, PR #4407 at `b62296ef` contained the smoke evidence and its registered DEV procedure. Final development scores had not been published on that head.
