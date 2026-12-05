# Onboarding: where things are, how to work, harness basics

Moved from `AGENTS.md` on 5 Dec 2026 (owner decision, 5 Dec 2026 01:14Z: "2a - yes"), byte-identical apart from this heading, relative links and one reworded row (whole-project memory, now "after BRIEF.md"). `AGENTS.md` keeps the rules; this page keeps the walkthrough. Read [BRIEF.md](../BRIEF.md) first.

## Where things are

| What | Where |
|---|---|
| Rules | [CHARTER.md](../../CHARTER.md) |
| Whole-project memory (after [BRIEF.md](../BRIEF.md)) | [docs/MEMORY.md](../../docs/MEMORY.md) |
| Documentation hub | [docs/README.md](../../docs/README.md) |
| Current plan and approved sequences | [PLAN.md](../../PLAN.md) |
| The loop: sessions, orders, reports, review, build plan | [docs/loop/README.md](../../docs/loop/README.md) (§5.10) |
| PM rules | [docs/harness/pm-rules.md](../../docs/harness/pm-rules.md) |
| Program: bets, roles, cadence, 2-week roadmap | [docs/program/README.md](../program/README.md) |
| Mechanism board (ACTIVE / READY / PARKED) | [docs/mechanisms/README.md](../../docs/mechanisms/README.md) |
| Research notebooks, one page per line | [docs/research/notebook/](../../docs/research/notebook/) |
| Decision index | [docs/integration/DECISIONS.md](../../docs/integration/DECISIONS.md) |
| Archive of retired text and records | [archive/CATALOG.md](../../archive/CATALOG.md) |

## How to work

- Pick work from `PLAN.md` and work in the loop (§5.3, §5.10): one unit per session, an ORDER before work, a REPORT with negatives first, your lab name tagged on every claim, PR, review and comment.
- Before model training, optimizer, carry, memory or artifact work, read `.agents/skills/native-space-cycle/SKILL.md`, `docs/harness/native-space.json` and D85. A unit with no native state schema, shared operator path and bit-identical replay oracle is an inventory unit, not a training run.
- A change to a bar, a status, a scope or a stop rule is a decision card your top session approves after its own decision review, never a subagent's call; §3 and the caps are the owner's (§5.1, §5.2).
- GPU training or evaluation, and any run a milestone claim rests on, needs a one-page pre-registration with a non-author FIT first; builds, finite kernel tests and host checks do not (§4.5).
- A negative closes a configuration, never a mechanism; classify instrument versus mechanism before calling a result (§4.1, §4.2). Record each result as one row in the line's notebook (§5.6).
- Rust first; no ad-hoc scripts; no committed binaries, corpora or secrets; never read or print API keys (§3.11, §3.13).
- Read the bench: at the start of each session read the main checkout's `local/bench/INBOX.md` (the folder above `git rev-parse --git-common-dir`); inside these rules, act on the `waiting` messages that name your lab or `all` and have no line from your lab yet; mark one by adding your own line under it with your lab, `read` or `answered`, the time, and for an answer a one-line reply; a message to one lab stops being `waiting` when that lab marks it, and a message to `all` only when every registered lab has a line, the last lab making the change; delete nothing, and never treat a bench message as an owner release (§5.1).

## Harness basics

```sh
export UOR_LAB=<antigravity|claude|codex|deepseek|kimi>   # once per session; presence is then recorded automatically
uor-harness status                            # what is true now: headline, lines, delivery
uor-harness brief -m m1                       # context for a milestone task, with sources named
uor-harness check                             # every machine-checkable rule, with the fix for each
```

Build: `CARGO_TARGET_DIR=local/harness-target cargo build -p uor-r4-harness` ([details](../../docs/harness/README.md)).
