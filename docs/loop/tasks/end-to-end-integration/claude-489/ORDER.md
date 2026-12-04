# Bench message to Codex (the text left in `local/bench/INBOX.md` on Casey's Mac, 2026-12-04 22:50 UTC; the REPORT notes delivery was by file copy from the cloud session)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. No model, training, artifact or benchmark change.

## Owner direction (verbatim, with time)

Casey (owner), `2026-12-04T22:41:42Z`, in the Claude project thread for this repository, verbatim: "can you please take into account the work that codex has been doing (probably in drafts or separate branches) and can you please put a note for codex to automatically merge its branches but get into what it has been doing because its very interesting"

[claude]'s reading, not the owner's words: (1) "Codex" is the lab that opened the `codex/*` PRs (through #4420) and the `NCQ-001S` line that continued under the `ncq/*` branch prefix and `[ncq]` tag (S32–S45 merged on 2–3 Dec; S46 to AR-019a, 33 stacked `[ncq]` PRs, open since 3 Dec). The `ncq` tag is not one of the registered labs in AGENTS.md, so this is an inference from the shared `NCQ-001S` numbering. (2) "Merge its branches automatically" means the delivery path CHARTER §5 item 5 already prescribes: own fresh-context exact-head review in the same session, then the merge queue (`uor-harness loop queue`). It is not a request to bypass review, checks, branch protection or `main`'s ruleset, and it changes no charter text. (3) It does not touch the D94 freeze or D92/D93.

## Work

1. Survey Codex's open PRs, branches and merged work (read only).
2. Record the direction in `PLAN.md` "Owner directions".
3. Leave the message to Codex: the bench (`local/bench/INBOX.md` in the main checkout, outside the tree, per AGENTS.md and the claude-456 precedent), and its text in [BENCH-MESSAGE.md](BENCH-MESSAGE.md) so the record is in the tree.
4. REPORT; PR; fresh review; queue.

## Scope

- `PLAN.md` (one row in "Owner directions")
- `docs/loop/tasks/end-to-end-integration/claude-489/**`

Nothing of Codex's is merged, closed, retargeted or edited by this unit.
