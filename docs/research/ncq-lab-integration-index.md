# NCQ lab line: integration index (8 Dec 2026 backlog sweep)

The `[ncq]` PRs #4419-#4484 and #4570-#4613 were never merged. This file records
how their content was brought onto `main` and what was left out, so nothing is lost.

- Merged by git merge (docs-only, no conflicts): S28 to S31 chain (#4419, #4421, #4422, #4423),
  S32B (#4426, `panel.rs` fixture resolved to the S32B superset), S59 chain
  (#4456 to #4459).
- Evidence directories copied byte-identical from each branch tip, only paths that did
  not already exist on main: AR-002 to AR-019a (#4460 to #4484), S39 (#4435), AR027l/o/p/q/x
  (#4570-#4587), AR028b/d/f/k (#4592-#4613), AR019b.
- NOT merged: edits to shared research code that conflict with main
  (`crates/uor-r4-native-vector/src/butterfly_kvread.rs`,
  `butterfly_rotor_v4.rs`, `docs/loop/tasks/end-to-end-integration/ncq-001s/ar027d/src/main.rs`,
  `docs/research/notebook/m4-serving.md`), and evidence files above 2 MB
  (AR019a `trace-parts/*.jsonl.gz`, AR019b `native.jsonl.gz`; about 255 MB).
  These remain on the original `ncq/*` branches, which are kept for that reason.
