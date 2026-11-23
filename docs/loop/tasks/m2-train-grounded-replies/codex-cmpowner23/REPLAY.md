# Wick comparison-ownership test

The experiment follows the [opening comparison](../codex-predtuple23/REPORT.md). Each arm receives the same ordinary conversation, fixed D11 artifact and source addresses for the copied values. The strict sidecar for an addressed arm has only the row identifier and two half-open source-token ranges, one for the opening referent and one for the relation. The supplied arms therefore test externally located operands. Target count, requested action and expected output come from independent paths. The computed clause boundary governs whether an addressed field is eligible.

The dispatcher reads its inputs from the independent pre-run seal. It checks the previous executable, the candidate, D11, the strict conversation packet, correct and wrong address streams, and the dispatcher. A run-wide mode selects the experimental arm. The candidate's inherited native mode must reproduce the predecessor on the new packet. The two wrong-address arms repeat the same policies as their correct-address counterparts, using the separately sealed control addresses.

The [independent recount](evidence/row.jq) reads the actual sourced second period, consumed bit, emitted successor, first differing token and terminal on every returned attempt. The [matched action comparison](evidence/action-sign.jq) checks positive and negative action wording at fixed relation, target, placement and source history. The [paired comparison](evidence/summary.jq) separately checks the equality/lower-bound distinction when the target is one. Common-bit token/cursor/retry trajectories are compared across the six candidate streams. The original source and EOS grader checks both values and individual emitted source addresses.

With the sealed inputs mounted at their original locations on Wick, use an unused sibling directory. The fresh sibling uses the sealed downstream evaluator and contains newly generated outputs.

```sh
unit=docs/loop/tasks/m2-train-grounded-replies/codex-cmpowner23
root=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-cmpowner
out="$(dirname "$root")/cmpowner-replay-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$unit/evidence/replay-fresh-wick.sh" "$root" "$out"
```

“Held wording” here means the paraphrase families from the preceding failure analysis on newly captured prompts, histories and values. This is a targeted mechanism test. The qualifier and command vocabulary is known to the experiment designers. Generalization to a new comparison idiom requires a separate frozen-reader test.

Before diagnostic dispatch, the capture author identified a subject–verb agreement defect in one family's negative controls. The stock-only pilot is preserved separately on Wick. The corrected controls get their own capture and seal. Only the final sealed conversations enter the policy comparison.

The [pinned 32,603,505-byte archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/8b03dd6f660eb53b86c484744594a89c1b8fe810/results/codex/cmpowner-20261123) retains the new streams, original and pilot inputs, physical evaluations, runner, and source overlay. It contains 5,988 members including 98 source differences from the [pinned form-order writer base](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst). The archive restored byte for byte on ZFS. Its pinned Hub copy and local mirror matched the same digest. [Archive digest](evidence/archive.sha256) · [ZFS check](evidence/archive.check) · [Pinned readback](evidence/store-verify.check)

Fresh execution reproduced all seven raw streams, the source-addressed joined grade and the grade summary. The independent recount agreed with 4,512 returned case-arm grades. Across the 10,128 comparisons with the same returned decision, the raw token and cursor trajectories matched. [Replay](evidence/replay-fresh.check) · [Grader agreement](evidence/cross-check.json) · [Source trajectories](evidence/trajectory.json)
