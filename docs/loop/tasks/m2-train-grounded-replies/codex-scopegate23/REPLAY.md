# Replaying the pending-action scope comparison

The input is one ordinary Wick capture in the same six-field format as [the content-selector comparison](../codex-nativelocator23/REPORT.md). In all modes the writer receives the same D11, original value addresses and tokenized conversation. The experimental arms use the same parsing and action-binding path. Each constant arm receives a single run-wide mode switch. There is no per-row file of conditions in the writer invocation.

After dispatch, an external join chooses the allow stream on applicable cases and the block stream on unmet cases for the supplied-correct control. Its swapped partner chooses the complement. Rows without an applicability reference are reported separately. The forced comparison tests an intervention on scope only. Parsing a scope, binding an operand and realizing a source-correct reply are distinct requirements. An unresolved job operand can therefore affect both the native and supplied controls. A null bit at the original gate retains the writer's native fallback. For conflicts the evaluator checks refusal and actual emitted successor without assigning a unique through-EOS gold.

The [runner](evidence/dispatch-wick.sh) verifies the independent FIT and five absolute input hashes. The [second grader](evidence/row.jq) reads the actual second-period event and first mismatch directly from each raw stream. The [reduction](evidence/summary.jq) counts operative repeat, operative omit and abstention separately and reports changes under each external join. A prior-stream and a synthetic signed-omit/unmet control calibrated the second grader.

The FIT pins original absolute Wick paths. With the retained inputs and original sealed runner present, run from the repository in Bash using a new sibling for outputs:

```sh
unit=docs/loop/tasks/m2-train-grounded-replies/codex-scopegate23
root=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-scope-gate
output="$(dirname "$root")/scope-gate-replay-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$unit/evidence/replay-fresh-wick.sh" "$root" "$output"
bash "$output/grade/grade-wick.sh" "$output"
cmp "$output/grade/joined.json" "$root/grade/joined.json"
cmp "$output/grade/summary.json" "$root/grade/summary.json"
```

The fresh sibling reproduced all five raw streams, signed-decision and first-error recount, and independent source scores. [Raw replay](evidence/replay-fresh.check) · [Physical replay](evidence/physical-replay.check)

The [pinned evidence archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/f8283f391919e258d80943e772f60891b32454e3/results/codex/scope-gate-20261123) has 4,247 members and 97 source-delta entries against the [form-order base](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst). ZFS restore, pinned Hub readback and the local mirror verified the 28,592,637-byte archive. The archive supports offline raw trace inspection. Replay on another host needs the FIT dependencies at their pinned paths or a new binding for changed locations. [SHA-256](evidence/archive.sha256) · [ZFS check](evidence/archive.check)
