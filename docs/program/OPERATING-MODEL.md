# UOR-R4 operating model (draft v1, 5 Dec 2026)

Status: binding on bet cards, panel custody and the blind-read schedule from 5 Dec 2026 (CHARTER 5.2 amended on the owner's direction); recommendation elsewhere. Not a rule source in `rule-sources.json`. Owner-path edits made with it: one sentence in CHARTER 5.2 plus a changes.md entry, and the M2 headline in milestones.json, both approved by Casey on a decision card (5 Dec 12:42Z). Section 6 lists what would need Casey. Where this file says a lab "stops" or the PM "decides", read it as a recommendation until CHARTER 5.2 (PM seat) is settled. It sits on top of the existing harness and removes work from it, it does not add a second system.

## 1. Why change

Facts from the repo, not opinion (checked 5 Dec):
- 85 PRs merged since 1 Nov (30 `[ncq]`, 26 `[claude]`); on 5 Dec 12:20Z about 42 open (count drifts), most of them one stacked Codex draft chain. M2's headline has not moved: best blind read 51/128 (claude-469, bar 52), latest 21/128.
- The harness is heavy: 313 pre-registration sheets, 229 entries in `docs/labs`, 25 lessons (L-025 not yet indexed in LESSONS.md). L-008 ("48 merged PRs and no milestone moved") and L-016 already describe this failure; the rules that detect it have no one whose job is to act on them.
- Every lab picks its own work, reviews itself, and decides its own stop. Nobody owns the portfolio, the panels, or the question "which bets are we running and why".

So the problem is structure, not effort: no portfolio, no independent measurement, no calendar gate that kills.

## 2. Principles (five)

1. **Bets, not units.** Work is organized as at most three bets. Each has one lead, one hypothesis, one headline, one kill criterion, one compute budget.
2. **Whoever builds does not measure.** Panels, scorers and bars belong to the measurement owner. A lead never sees a sealed panel, and a probe that gives the scorer help the model will not have (name positions, gold windows) is labelled a probe, never a result.
3. **Kill on a calendar.** Every bet has a decision date. At the date the PM applies the pre-registered kill criterion and logs the outcome. A killed bet frees its compute and its lead.
4. **Lighter, not heavier.** For CPU probes and ORDERs inside a bet, the bet card replaces the roadmap issue, the prep sheet and the notebook row. A one-page ORDER and a negatives-first REPORT remain. The no-softmax/no-matmul ratchets, claim-wording gate, preservation and exact-head review stay unchanged.
5. **Geometry is the constraint, not the plan.** The direction lock ("USE GEOMETRY. THAT IS THE END OF IT.") bounds the search space. The PM does not propose anything that violates it and does not ask anyone to re-argue it.

## 3. Roles

| Role | Who fills it | Owns | Does not |
|---|---|---|---|
| **Program manager** | Claude PM thread (proposed; CHARTER 5.2 currently names Kimi as the PM seat, see section 6) | Portfolio, bet cards, weekly review, decision log, kill calls under pre-registered criteria, Casey's one-page brief | Write research code or edit panels |
| **Research lead (per bet)** | One lab session per bet: claude for the M2 read bets, codex for its own bet if it keeps one (proposed) | Hypothesis, ORDERs, REPORTs, at most the existing `open_pr_limit` (3) open PRs | Choose its own kill rule after seeing numbers; read sealed panels |
| **Measurement owner** | A lab different from the lead of the bet being measured (default: antigravity, with deepseek as cover); fresh-context subagent for scorer audits | Panels, scorer, bar definitions, blind reads, the milestones.json headline wording | Tune models |
| **Red team** | Fresh-context skeptic subagent (no repo scratch, no plan) | FIT of every pre-registration; a one-page challenge of every PASS before it is quoted in BRIEF or sent to Casey | Veto spend. It reports; the PM decides |
| **Infra / compute** | deepseek (serving lab) with the PM as tiebreaker | The Wick queue (one GPU job at a time, `nvidia-smi` check, no disk fill), builds, replay digests, CI gate health | Choose experiments |
| **Repo maintainer** | Casey (sole maintainer); Rajaykumar12 (outside collaborator with Write per Casey, 5 Dec; recorded in draft PR #4495) for hygiene PRs | Merge queue, owner paths, contributor policy | Review science |
| **Repo steward** | Steward session per [docs/ops/STEWARDSHIP.md](../ops/STEWARDSHIP.md) | Front door, contributor and maintainer files, CODEOWNERS, fork-PR adoption, twice-weekly hygiene pass | Change CHARTER or the direction lock; delete anything (R6) |

Rules for filling roles: one person or lab holds at most one of {lead, measurement owner} for the same bet. Subagents fill red team and scorer-audit roles only; they never claim a branch, open a PR or decide (CHARTER 5.2 unchanged).

## 4. Cadence

- **Daily (PM, 5 minutes):** read open-PR and Wick state, `docs/program/STATUS.md` (one table) is rewritten only when a bet's state, gate date or blocker changes, never as a receipt log (CHARTER 5.6). No standup meeting.
- **Weekly program review (Monday) is a written checkpoint, not a start gate:** units start as soon as their pre-registration passes red-team review, never waiting for the review or a weekend (owner, 5 Dec 15:24Z). The review page: the PM writes `docs/program/reviews/YYYY-MM-DD.md`, one page: per bet, what was spent, what evidence arrived, kill criterion status, decision (continue, kill, pivot), next seven days. The red team's challenge of any PASS goes in the same page. Casey gets a five-line summary, not the page.
- **Decision log:** `docs/program/DECISION-LOG.md`, append-only, one line per decision: date, decider, decision, evidence link. Owner decisions stay in `docs/decisions/owner-decisions.json`; the PM log only records program decisions and points at owner ones.
- **Gate dates, not session timeouts:** each bet card carries a gate date and a CPU or GPU budget. The 2-hour session check-in stays as is.

### When Casey is consulted

Only for: CHARTER, AGENTS.md or owner-path edits beyond the 5 Dec CHARTER 5.2 sentence, and closing a mechanism (CHARTER 4.1: a negative closes a configuration, and stopping a mechanism needs the owner); any spend beyond the $0 Wick and the $8/h pod cap, and lifting the D94 pod freeze; changing the registered M2 bar or unsealing the DEV-test panel; adding a fourth bet, or dropping the M2 definition; anything published outside the repo. Everything else (start a probe, end a bet's configuration under its own pre-registered criterion, rotate a lead, merge a docs PR) the PM recommends and logs; a lab or the PM seat holder (CHARTER 5.2) acts.

### Ops rule: no job depends on a laptop session (5 Dec)
Stalls come from sessions ending after a step, not from machine sleep (the owner's Mac keep-awake settings are all on). So: any job longer than a few minutes runs detached on Wick (`tmux` or `nohup`) with a watcher that writes status, exit code and timestamp to a file in the unit folder; the lead reads that file instead of holding a session open. Leads reach Wick with `start_remote_control` on the Mac's `~/uor-r4` folder, then `ssh wick`; no step waits on a human paste. A lead does not end its session with a queued next step unstarted: it starts the step or records in the unit REPORT why not. The PM treats a bet with no heartbeat file and no open step as stalled and says so in the weekly page.

## 5. Bet card (the one new artifact, 12 lines)

```
Bet:        <id and name>            Lead: <lab/session>      Gate date: <date>
Headline:   <milestone headline it moves, today, target>
Hypothesis: <one sentence, falsifiable>
Why not a variant: <which killed attempts this differs from and how>
Budget:     <Wick GPU hours, CPU hours, PRs>
PASS:       <number, on which sealed panel, read by whom>
KILL:       <number or condition; what is stopped and freed>
Controls:   <non-neural baselines, shuffled control, the model's own read vs scorer-side read>
Owner calls needed: <none | list>
```

Cards live in `docs/program/bets/`. A bet whose card has a "Why not a variant" line the red team rejects is returned to its lead; starting anyway is the lead's call (CHARTER 5.3 self-direction).

## 6. Proposed charter-side changes (for Casey, not made here)

1. CHARTER 5.2: done 5 Dec on Casey's direction (changes.md entry); Kimi stays the registered `pm` lab for harness hygiene.
2. CHARTER 4.4 / L-008: replace "after three results that do not move the headline, write a pivot note" with the bet-level gate date and kill criterion. The note keeps working as a backstop.
3. CHARTER 5.1 ("never wait"): add one sentence that a lab may not self-approve its own bet's kill criterion or bar after seeing numbers. Today the lab's own decision review can.
4. `docs/harness/owner-paths.json`: add `docs/program/panels/` (sealed panel manifests) so a lead cannot edit them in a PR.
5. milestones.json M2 headline: done 5 Dec, now the blind count 21/128 against the registered bar 52 with the interval stated.

## 7. Proposed stops

- Proposed to Codex and Casey: no new stacked `[ncq]` draft PRs; consolidate the existing chain into one summary REPORT plus an archive patch (R6 preserves it); Codex may keep one bet through a bet card. Not a hold: CHARTER 5.1 says other labs speed work up or reverse it, never hold it.
- No separate lab "question-reader" units (D92/D93 unchanged).
- Proposed: no separate pre-registration sheet for an exploratory CPU probe inside a bet; the bet card and the red team's one-page challenge replace it. Any GPU run and any run a milestone claim rests on keeps its sheet and FIT (CHARTER 4.5); a fresh-context subagent counts as non-author.
