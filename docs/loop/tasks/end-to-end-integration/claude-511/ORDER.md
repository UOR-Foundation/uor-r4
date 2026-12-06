# ORDER: end-to-end-integration, claude-511 (workstream E: put the 5 Dec CPU serve profile into the repo)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md).

PM coordinator, 6 Dec 03:04Z: the 5 Dec serve profile and the Wick serve numbers are cited by the trunk spec (PR #4569) but are not in the repo. The profile showed about 74% lifting butterflies and 4.6% kv_score, along with hotspot tables, machine state and commands. The brief: "Land them in a REPORT or the notebook from the saved target-notes (docs only, no binaries, no perf.data)."

This is a records unit. It runs no new measurement and changes no code, bar, status or scope.

## What lands

- The text outputs of the 5 Dec `e-profile` session on Wick (`~/work/claude/e-profile/notes`): bench JSON and logs, eval digests, `perf report` call-graph, source-line and symbol tables, the build logs, machine state, and the build script with its source commit.
- `perf.data` files and binaries stay out. The call-graph symbol tables are cut to their first 400 lines, so the flat self-time tables (`*.self.txt`, `perf report --no-children -g none --sort symbol --percent-limit 0.1`, made from the same `perf.data` on Wick) carry every symbol share.
- A REPORT with the hotspot tables, and the serve numbers already on main, gathered in one place for the spec to cite.

## Check

Every figure in the REPORT is quoted from a file in `evidence/`, or from a REPORT on main named next to it.
