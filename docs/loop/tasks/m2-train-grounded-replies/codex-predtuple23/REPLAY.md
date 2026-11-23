# Replaying the opening comparison

The [order](ORDER.md) follows the [Wick scope experiment](../codex-scopegate23/REPORT.md). The candidate and the predecessor take the same strict ordinary packet. The six supplied-operand modes use one opening/relation/target triple for their entire run. They receive no per-case reference, clause address, sign, applicability or expected reply. The correct and relation-swapped results are joined by the evaluator only after all streams are sealed. A source-backed action is still required to consume a bit at the original second period.

The [dispatcher](evidence/dispatch-wick.sh) checks the FIT and its five absolute input hashes, then verifies that the candidate's installed mode byte-replays the predecessor on the fresh packet. The [additional readback](evidence/row.jq) reconstructs consumed bits, terminal and token differences from raw output. The [reduction](evidence/summary.jq) counts field identities separately from predicate truth. Its finite calibration changes one predicted field without changing the resulting Boolean and requires the field score to fall. The opposing-relation control differs in truth at target one only. Equality and lower-bound results agree at targets two and three on a physical opening of two sentences.

The fresh-root replay uses the original sealed Wick inputs and executable paths to create new outputs in an unused sibling directory. The raw archive supports inspection on other hosts. Computational replay needs those same dependency paths or a newly bound FIT.

On Wick with the original pinned inputs in place, use an unused sibling directory.

```sh
unit=docs/loop/tasks/m2-train-grounded-replies/codex-predtuple23
root=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-predtuple
out="$(dirname "$root")/predtuple-replay-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$unit/evidence/replay-fresh-wick.sh" "$root" "$out"
bash "$out/grade/grade-wick.sh" "$out"
cmp "$root/grade/joined.json" "$out/grade/joined.json"
cmp "$root/grade/summary.json" "$out/grade/summary.json"
```

[Raw replay](evidence/replay-fresh.check) · [Physical grade replay](evidence/physical-replay.check) · [5,504 independent grades](evidence/cross-check.json) · [12,688 same-decision returned trajectories](evidence/trajectory.json). The finite calibration rejected a wrong count label that left the Boolean unchanged and a corrupted source period. Setup and calibration attempts are retained on Wick. The writer's clean rebuild embeds its alternate absolute source path, giving a different binary hash. It reproduced the historical and finite raw receipts byte for byte. The scored run and fresh replay used the original sealed binary. [Writer identities and calibration](writer/README.md)

The [pinned 33,535,351-byte evidence archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/65f96c00205161a95baf7f3f26efc4bf398f8296/results/codex/predtuple-20261123) has 2,692 members including 98 source delta entries against the [form-order source base](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst). The restored source tree, all archive members, model outputs, pinned Hub readback and laptop archive digest were checked. [Archive digest](evidence/archive.sha256) · [ZFS check](evidence/archive.check) · [Store revision](evidence/store-verify.check)
