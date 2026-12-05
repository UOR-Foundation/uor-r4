# Program decision log (append-only)

Owner decisions live in `docs/decisions/owner-decisions.json`; this log holds program decisions and points at owner ones.

| Date | Decider | Decision | Evidence |
|---|---|---|---|
| 2026-12-05 | PM (proposed, pending owner and PM-seat ruling) | Adopt bet-based portfolio; recommend Codex consolidate its stacked `[ncq]` PRs; recommend bets 2 and 3, and a ruling on bet 4 | PORTFOLIO.md, POSTMORTEM-M2.md |
| 2026-12-05 12:24Z | Casey (owner) | Verbatim: "so you may merge your own github prs and fix anything you'd like in the entire github". Does not by itself change CHARTER 4.1, 5.2 or the direction lock. To be copied into docs/decisions/owner-decisions.json by the maintainer | project thread |
| 2026-12-05 15:23Z | Casey (owner) | Verbatim: "lift any of the blind panel pauses... and what is the d92/d93 ruling you need from me?". Lifts the 3 Dec 14:37Z pause on training and blind panels. One fresh sealed-panel read Mon 7 Dec and one Fri 18 Dec, read by the measurement owner; DEV-test stays sealed | owner-decisions.json 2026-12-05-blind-pause-lifted |
| 2026-12-05 15:23:47Z | Casey (owner) | Verbatim: "allow it", answering whether a read built inside the one model (explicit slot addressing, trained end to end in geometry) is the dropped D92/D93 reader line. Allowed. Bet 4 is unheld | owner-decisions.json 2026-12-05-d92-inside-read |
| 2026-12-05 15:24Z | Casey (owner) | Verbatim: "also don't pause for money or whatever - I am working on this project 24/7". No unit waits for spend approval within existing caps ($8/h, 4 pods). D94 rented-pod freeze stands until Casey answers whether this lifts it | owner-decisions.json 2026-12-05-no-pause-for-money |
