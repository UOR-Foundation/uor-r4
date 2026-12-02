# uor-r4-harness

The multi-lab research harness: it reads and validates the frozen harness state in
[`docs/harness/state-formats.json`](../../docs/harness/state-formats.json), renders the loop
documents, and answers *what is true now* for a session.

This crate is **not** a model. It is the instrument the research loop runs on: the same checks are
run by every lab, so a claim can be re-checked by someone else.

## What it does

- `uor-harness status` — the headline, the lines, and the delivery state.
- `uor-harness brief -m <milestone>` — context for a task, with its sources named.
- `uor-harness check` — every machine-checkable rule, with the fix for each.
- `uor-harness loop next` — the next unit of work; a session ends on this, never on a wait.
- Renders the lesson block and the loop documents from the state formats, so the text cannot drift
  from the rules.

## Build and test

```sh
CARGO_TARGET_DIR=local/harness-target cargo build -p uor-r4-harness
cargo test --locked -p uor-r4-harness
```

The harness tests are part of `ci` (`harness rules and tests`). They are not a required status name
in the `main` ruleset, but a red run is still a red run.

## Where it sits

- Rules it enforces: [CHARTER.md](../../CHARTER.md) and [AGENTS.md](../../AGENTS.md).
- The loop it serves: [docs/loop/README.md](../../docs/loop/README.md).
- The state formats it reads: [docs/harness/](../../docs/harness/README.md).
