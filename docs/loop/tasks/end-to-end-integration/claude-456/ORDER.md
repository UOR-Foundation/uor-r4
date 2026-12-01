# ORDER: end-to-end-integration, claude-456 (the owner's rescope: §3.3 amended, a freeze until Gate 0, recorded as D94)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24.
Base: `d9bbd27df` on `origin/main`.

## Goal

Record one owner directive where every lab reads it. Change no code, model or score.

- **The directive.** It reached the [claude] top session's chat at about `2026-11-30T04:10Z`, headed "OWNER DIRECTIVE — RESCOPE (D92), UORBFY04 IN-CONTEXT READ, AND GATE 0". Its Part 1 amends CHARTER §3.3, names the hard rules that stay, and freezes three lines of work across all labs. Parts 2 and 3 set the next work: an in-context read in `UORBFY04`, then Gate 0 on Wick.
- **Two answers the owner gave.** Before either was asked, `D92` and `D93` were already on `main`. The lab asked which number to use. The owner answered "Record as D94 (Recommended)". The lab also asked whether the hold stops `claude-454`'s live run on `vast-63260412`. The owner answered "Let it finish (Recommended)".
- **Milestone.** M2. This unit moves no number of it. It records the rule change that lets the next unit build its read lawfully.

## Cancel probe (run first)

Is the directive already recorded? At the base, a search for "D94" and for "Bounded integer dot products" in `CHARTER.md`, `PLAN.md`, `docs/integration/DECISIONS.md` and `docs/rules/changes.md` finds nothing. The task stands. Class: `instrument` (a check of the record).

## Files in scope

- `CHARTER.md` §3.3: one added passage, in the owner's terms.
- `docs/integration/DECISIONS.md`: one appended row, D94. D92 and D93 are not edited.
- `docs/rules/changes.md`: one dated entry.
- `PLAN.md`: one "Owner directions" row, the "D94 Gate 0" sequence first under "Approved sequences", and two "Not doing" lines.
- `docs/loop/tasks/end-to-end-integration/claude-456/**`.

## Audits

The directive asks that audit scripts reflect the amendment and still reject float, softmax or exp, and MMA instructions. The lab read every audit that enforces §3.3: `scripts/check_no_matmul.py`, `scripts/audit_zero_matmul_serving.py`, `scripts/audit_zero_matmul_wasm.py`, `scripts/check_native_cuda_vendor.rs` and the harness ratchet (`crates/uor-r4-harness/src/ratchet.rs`, `loopprcheck.rs`). They match `.matmul(`, `MatMul`, `cublas`, the word `gemm` and the tensor-core names (`wmma`, `mma_sync`, `wgmma`, `tcgen05`, `mma.`). None flags a hand-written integer dot product, so no audit needs a change for the amendment. Tensor-core and MMA instructions are rejected by `scripts/check_native_cuda_vendor.rs` and the harness ratchet and PR check; `scripts/check_no_matmul.py` only reports them. The unit changes no audit.

## Done when

- The records carry the owner's terms in quotation marks, and every statement beyond them is marked as the lab's reading.
- `docs/harness/milestones.json` and every crate and script file are identical to the base.
- `uor-harness check` and the local PR check pass at the head, and CI is green there.

## Stop and ask if

- Recording the directive would need a change to a milestone field, or would stop a run other than the ones the owner named.

## Owner approval

Casey (owner), in the chat of the [claude] top session, at about `2026-11-30T04:10Z`: the directive headed "OWNER DIRECTIVE — RESCOPE (D92), UORBFY04 IN-CONTEXT READ, AND GATE 0". Its Part 1, item 1, verbatim: "Record Owner Decision **D92** (Option B) in: `CHARTER.md` (§3.3), `docs/rules/changes.md`, `docs/integration/DECISIONS.md`, `PLAN.md` (Owner directions + active sequence), `local/bench/INBOX.md` (broadcast to `all` labs)". Before `2026-11-30T04:15:25Z`, to the lab's two questions: "Record as D94 (Recommended)" and "Let it finish (Recommended)".

- `CHARTER.md` (§3.3), `docs/rules/changes.md` and `docs/integration/DECISIONS.md` (row D94) are owner paths named in those words. `docs/rules/changes.md` and row D94 carry the owner's terms in quotation marks; `CHARTER.md` §3.3 states them in the charter's own wording with the `D94` reference. Everything beyond them is marked as the lab's reading.
- `AGENTS.md` is not touched. The owner did not name it, and its item 3 still summarizes the old §3.3; where they differ the charter wins. A change to it is left to the owner.

## Not claimed

No run, no build of a model, no number. Nothing is deleted, moved or reverted (§4.7).
