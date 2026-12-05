# Program status (PM, updated 5 Dec 2026 21:15Z)

M2 headline: blind 21/128 against a bar of 52. All four M2 bets closed their first gates negative on 5 Dec; the pivot is [PIVOT-2026-12-05.md](PIVOT-2026-12-05.md), coordinator call option 3. Numbers below come from the PRs named, which win over this page.

## Closed on 5 Dec (configurations only; closing a mechanism is the owner's, CHARTER 4.1)
| Bet | Result | Where |
|---|---|---|
| 1 Output head and copy gate | Step 0 KILL. A KILL ends hand-built reads on this checkpoint | #4524 merged |
| 2 Native read on Stage 2 trunk | Gate not met: probe479 624 per mille at s300 against 800 | #4538 merged |
| 3 Train the binding inside the model | Butterfly-class read 16/24 on the fresh strict panel, under the 17 KILL line | #4525 merged |
| 4 Slot addressing, step 1a | Step 0 passed; step 1a KILL with a successor proposal | #4520 open, green |

## Running now
| Unit | Lead | State | Next gate |
|---|---|---|---|
| Write-time slots keyed from name-end state (pivot option 1) | bet 4 lead | Step 2 ORDER in #4541 (open) | CPU gate: lower 95% bound >= 80% slot selection on a held-out generator in both seeds, then >= 17/24 strict-fresh; Wick GPU only after that |
| Quality gate Q0: V4 against the D87 count reference, then table-size probe (pivot option 2, gap G2) | bet 3 lead | Pre-registration merged (#4536) | Count-model gate readout on Wick's free card; a pod only if Wick cannot hold the 96M rung, Casey told before spend in the hundreds (D95) |
| Workstream E, serve speed | efficiency lead | #4516 merged (652 to 1,044 tok/s on Wick), #4521 merged (935 to 1,498 tok/s), #4529 open (1.02x, exact, two negatives recorded) | Bet E1 step 0: state the read's share of step time, then >= 1.5x kernel against a tuned int8 SIMD reference |

## Stopped
No new read probes on the frozen checkpoint, no second variant of bets 1 to 3, no further Stage 2 snapshots.

## Repo health
`docs` workflow has a concurrency group (#4534). The `uor-r4-training` tests now run in CI as a non-required job (#4543); the oracle receipt pin that was red on main is fixed (#4542).

## Open for the owner
None blocking. D95 and D96 numbers await the maintainer's entry in docs/integration/DECISIONS.md.
