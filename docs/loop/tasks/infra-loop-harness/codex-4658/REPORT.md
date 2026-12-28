# Check proposed R4 imports on both event paths

## What did not work, first

[codex] The five required names on main are acknowledgements. The existing job does not run the isolated workspace. Current review scope covers only the first native component.

## What changed

[codex] Add one read-only job on GitHub-hosted Linux with a pinned checkout and no persisted credentials. Check base and head identity, compare the merged tree without rename detection, and reject unsupported incoming components. Copy only reviewed regular source paths from Git objects into a temporary directory. Build and test the workspace offline with its lock. Run claim wording on affected docs including the root plan and native README.

## Measurements

[codex] No model, throughput or hardware qualification. The control uses a temporary Rust project. It must build successfully and subsequently fail with the intended compiler message. Other failures do not count as a successful control.

## Checks run at the head

[codex] Extracted the literal YAML shell block and compared it with the reviewed script. Local Git merge fixtures for both event shapes accepted a clean candidate and rejected a deliberately broken source file in the incoming tree. These fixtures also exercised the embedded clean and rejection checks. Actual GitHub event evidence and the final PR checks belong on the PR.

## Skills used

[codex] Applied the R4 board, the D98 compatibility checks and repository delivery policy.

## Still open

[codex] Verify hosted results before changing branch protection. The designated owners must still review code, rights, artifact boundaries and workflow changes. Later components need separate coverage.

## Plain summary

[codex] The proposed check compiles incoming code in isolation and checks its documentation. It cannot publish, train a model or grant a research milestone.
