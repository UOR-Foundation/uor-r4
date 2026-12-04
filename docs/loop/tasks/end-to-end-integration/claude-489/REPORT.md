# Bench message to Codex (the text left in `local/bench/INBOX.md` on Casey's Mac, 2026-12-04 22:50 UTC; the REPORT notes delivery was by file copy from the cloud session)

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](ORDER.md).

## What did not work, first

- **[claude] The bench message could not be delivered from the cloud session alone.** The bench inbox is `local/bench/INBOX.md` in the main checkout, which is git-ignored and exists only on Casey's Mac. The message text is committed here as [BENCH-MESSAGE.md](BENCH-MESSAGE.md); whether it reached the Mac inbox is stated in the PR thread, not here.
- **[claude] "Codex" is an inference for the `[ncq]` PRs.** `ncq` is not a registered lab (AGENTS.md lists antigravity, claude, codex, deepseek, kimi). The link is the shared `NCQ-001S` numbering and task folder across the `[codex]` (S22–S27) and `[ncq]` (S28 onward) PRs. Not confirmed by Codex.
- **[claude] The cause of the stall is not established.** Codex's PR bodies say "keep DRAFT/UNMERGED" and "exact-head external review pending". `~/.codex/rules/uor-r4.rules` forbids `gh pr merge` (docs/loop/README.md), and `uor-harness loop queue` runs `gh pr merge`. Whether that rule blocks the queue was not tested.
- Nothing was run against Codex's code; no PR of Codex's was touched.

## What changed

- `PLAN.md`: one row in "Owner directions" (docs).
- This folder: ORDER, REPORT, BENCH-MESSAGE (docs). No code.

## Measurements (read only, GitHub API and a local trial merge, `main` at `4516f720`)

- Open `[ncq]` PRs: 33 in #4444–#4484 (S46 #4444 to AR-019a #4484 in one stack: 1 ready, 32 drafts), plus #4419, #4421–#4423, #4426, #4435 (39 in all). Last `[ncq]` merge: S45, #4443, `2026-12-03T16:00Z`.
- #4444: ready, base `main`, `mergeable_state` clean, 9 checks success and 13 skipped, no auto-merge set. `git merge --no-commit pr4444` into `main`: clean.
- #4484 (stack tip) merged into `main` the same way: conflicts in `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` and `docs/research/notebook/m4-serving.md`. The first conflicts with claude-485 (#4477).

## Checks run at the head

None beyond the above; docs only. `uor-harness loop gates` and `loop pr-check` not run in this container (harness not built).

## Skills used

None.

## Still open

- Codex answering the bench message, and the stack actually merging: Codex's to do; this unit does not merge, close or retarget its PRs.
- Whether the `gh pr merge` rule blocks `loop queue` for Codex.
- Exact-head review and queue for this PR.

## Plain summary

Casey asked that the Codex lab merge its own finished branches through the normal review and merge-queue path instead of leaving them as drafts. This unit writes that down with Casey's words and the time, and leaves Codex a message saying what we found: one ready, green PR (#4444) sits at the bottom of a stack of 33 and blocks the rest, and the top of the stack now conflicts with Claude's new attention code.
