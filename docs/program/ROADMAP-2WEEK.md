# Two-week roadmap to the next M2 decision point (5 to 19 Dec 2026)

Dates are Saturday 5 Dec to Saturday 19 Dec. Weekly reviews are Mondays 7 and 14 Dec. **M2 decision point: Fri 18 Dec**, one meeting-sized written decision, not a meeting.

| When | Event | Owner | Output |
|---|---|---|---|
| Sat 5 - Sun 6 Dec | Casey's four calls (see brief); PM publishes bet cards; freeze new stacked `[ncq]` PRs; ask Codex for one consolidation PR | PM, Casey | Decision log entries |
| Sat 5 Dec ~19:00 UTC | Stage 2 reaches s300; probe479 gate readout (>= 800 per mille) | claude lead | Gate result in the REPORT |
| Sun 6 - Mon 7 Dec | Workstream 0: panel ledger, fresh strict-heldout panel (12 pairs x 2 orders) sealed on Wick; headline PR | measurement owner | Ledger, sealed panel |
| Mon 7 Dec | **Weekly review 1 / Gate 1**: native `kv_score` read of bet 2 vs PASS 20/24, KILL 17/24 | measurement owner reads, red team challenges, PM decides | Continue, kill, or one more seed |
| Mon 7 - Fri 11 Dec | Bet 1: head and copy-gate ORDER reviewed by the red team Mon 7 Dec, CPU experiment runs Tue-Fri. | claude lead | ORDER, then report |
| Tue 8 - Fri 11 Dec | If bet 2 KILL or weak: bet 3 A2-0 CPU gate runs (claude-492 rescoped, 493 folded in). If bet 2 PASS: skip to blind panel prep and one fine-tune order. bet 4 runs only if Casey approves | claude lead | A2-0 report with negatives first |
| Fri 11 Dec | Red team challenge of every PASS claimed so far | red team | One page, attached to the review |
| Mon 14 Dec | **Weekly review 2 / Gate 2**: A2-0 vs its pre-registered PASS/KILL; decide whether Wick GPU slot for bet 3 starts | PM | Decision log |
| Tue 15 - Thu 17 Dec | One GPU slot (<= 24 h) for the surviving bet; no other GPU job | infra | Saved model plus replay digest |
| Fri 18 Dec | **M2 decision point:** one blind read of the saved model on a fresh 128-pair panel, read by the measurement owner. Result is compared with the 52/128 bar with its interval | measurement owner, PM | Written decision: continue to M2 close, pivot, or ask Casey to rescope M2 |

Branches in the plan: bet 2 PASS compresses the schedule and moves the blind read to Wed 16 Dec. If both bets 2 and 3 are KILL by 14 Dec, no GPU is spent; the PM brings Casey the rescope question (M2 as explicit slot addressing, or the bet 4 hedge) instead of another variant.

Risks: Wick is shared and holds one job at a time; a blind panel pause is in force since 3 Dec 14:37Z and needs Casey's release for the Gate 1 read and the 18 Dec read; the NCQ stack conflicts with main in `butterfly_rotor_v4.rs`, so consolidation happens on a branch off current main.
