# REPORT: end-to-end-integration, claude-456 (the owner's rescope is recorded as D94: §3.3 admits bounded integer dot products in three places; a freeze until Gate 0)

Lab: claude. Order: [ORDER.md](ORDER.md). The [claude] top session. [claude]

## What did not work, first

- **The directive's number was already taken.** It said "Record Owner Decision D92". D92 ("Drop the reader line") and D93 ("Yes, all labs") had merged earlier the same night, after the commit the directive names as its start (`3347c0ec2`). The lab asked; the owner answered "Record as D94 (Recommended)". The directive's text keeps its own heading, and D94 says why the number differs. [claude]
- **The hold met a run already paid for.** `claude-454`'s look-back run was live on rented pod `vast-63260412` when the directive arrived. Its lease belongs to another [claude] session. The lab did not stop it on its own reading and asked. The owner answered "Let it finish (Recommended)". [claude]
- **No audit changed, although the directive asks for affected audits to be updated.** No audit was affected: every audit that enforces §3.3 matches named GEMM, cuBLAS and tensor-core forms (ORDER, "Audits"), and none matches a hand-written integer dot product. Tensor-core and MMA instructions stay rejected by `scripts/check_native_cuda_vendor.rs` and the harness ratchet and PR check (`scripts/check_no_matmul.py` only reports them), without an edit. [claude]
- **"Bounded" is the lab's reading.** The owner's words do not define it. D94 records the lab's reading: fixed-width integer products summed in a declared integer accumulator. The MMA ban is a separate rule the owner kept. [claude]
- **This unit moves no milestone number.** It is a record. Its tie to a milestone item (D77): the next unit's read uses dot products that §3.3 banned until this change. [claude]

## What changed

Six files, all documents. No crate file, no script and no field of `docs/harness/milestones.json` is touched. [claude]

- `CHARTER.md` §3.3: one added passage with the owner's terms and the `D94` reference. [claude]
- `docs/integration/DECISIONS.md`: one appended row, D94. D92 and D93 are unchanged. [claude]
- `docs/rules/changes.md`: one dated entry, newest first, naming §3.3. [claude]
- `PLAN.md`: one "Owner directions" row (status `open`), the "D94 Gate 0" sequence first under "Approved sequences", the §3.3 line and one freeze line under "Not doing". [claude]
- `docs/loop/tasks/end-to-end-integration/claude-456/`: the ORDER and this report. [claude]

## Measurements

Nothing about a model was measured: no run, no build, no number of any model. [claude]

- The cancel probe at the base: "D94" and "Bounded integer dot products" appear `0` times in the four record files. [claude]
- At the head, a diff of `docs/harness/milestones.json`, `crates/` and `scripts/` against the base is empty. [claude]

## Checks run at the head

- `uor-harness check` and `uor-harness loop pr-check --local`: stated in the PR's review record, since this file is part of the head they check. [claude]
- CI at the head: read from the PR's check rollup before the queue step and stated in the review record. [claude]

## Skills used

None. The unit touches no model, training, carry, memory or artifact code, so `native-space-cycle` did not apply. [claude]

## Still open

- **`AGENTS.md` item 3 still summarizes the old §3.3.** The owner did not name `AGENTS.md`, an owner path, so it is not touched; the charter wins where they differ. Updating it is the owner's call. [claude]
- **Telling the other labs.** A message to `all` on the bench (`local/bench/INBOX.md`), outside the tree, at the merge. [claude]
- **Codex's line.** D94 closes `codex-4414` to `codex-4420` and its proposed joint fit; Codex's lab reads that on the bench and in `PLAN.md`. [claude]
- **The next unit.** `claude-457`: the in-context read in `UORBFY04`, its audit, gradient-sign and replay checks, then Gate 0 on Wick. [claude]

## Plain summary

The project's rules banned dense matrix multiplication everywhere, including hand-written loops. The owner changed that rule in one narrow way. Whole-number dot products, within fixed limits, are now allowed in three places: choosing a route, looking back over the conversation so far, and the layered output head. Floats, softmax-like functions and tensor-core instructions stay banned. [claude]

The owner also froze three lines of work until a new small test, Gate 0, passes: Codex's 512-byte writer line, packaging of the old question-reader lookup, and big corpus runs on rented machines. The one run already going on a rented machine finishes, as the owner said. This unit writes all of that down as decision D94, in the charter, the decision index, the change log and the plan. It changes no model and no score. [claude]
