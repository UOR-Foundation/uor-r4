# Replaying native pending-clause selection

The [order](ORDER.md) fixes the bindings, opening, integer artifact, original value addresses, copy and retry. The positional and content arms take identical strict packet bytes. The content CLI has no span argument. Both supplied-location controls use the same reader and consumer, varying only the address stream. The determinate and conflict interpretations live in evaluator sidecars.

The [dispatcher](evidence/dispatch-wick.sh) verifies seven independently pinned inputs, executes the predecessor and four experimental arms separately, then checks byte identity of predecessor and positional outputs. The [raw recount](evidence/read-row.jq) reconstructs the actual return, second period and consumed bit. It compares gold and emitted token tapes only on rows with a determinate instruction. The [paired controls](evidence/compare.jq) count ambiguity and test each supplied side separately. The recount was calibrated against the preceding release and a synthetic broken conflict control before running on fresh outputs.

The FIT binds the original absolute Wick paths to the runner, artifacts, binary and packets. The fresh replay driver reads from those paths and writes a new output directory. On Wick, from the repository root with the sealed originals present:

```sh
unit=docs/loop/tasks/m2-train-grounded-replies/codex-nativelocator23
root=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-native-locator
output="$(dirname "$root")/native-locator-replay-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$unit/evidence/replay-fresh-wick.sh" "$root" "$output"
cp -p "$root/grade/"{INSTRUMENT-REPAIR.md,grade-repair-wick.sh,join-readback.patch,join-initial.stderr,join-initial-example.json} "$output/grade/"
bash "$output/grade/grade-repair-wick.sh" "$output"
cmp "$output/grade/joined.json" "$root/grade/joined.json"
cmp "$output/grade/summary.json" "$root/grade/summary.json"
```

Wick reproduced the complete five raw results, decision and first-error recount, and independent source grades byte for byte. The [instrument repair](grade/INSTRUMENT-REPAIR.md) is required to reproduce the independent grade. The unchanged initial preflight is included for audit. [Fresh stream replay](evidence/replay-fresh.check) · [Fresh physical grade replay](evidence/physical-replay.check)

The [pinned archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/66e6bd5f569dbf97168e7d48a3d732bfcb106c10/results/codex/native-locator-20261123) contains 3,989 members and the 96-entry source delta against the [form-order base source](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst). ZFS restore, pinned download and local mirror verified the same SHA-256 over 24,801,035 compressed bytes. The archive supports offline raw-data inspection. To execute on a different host, restore dependencies at their pinned paths or bind their new locations in a fresh FIT. [Archive digest](evidence/archive.sha256) · [Wick verification](evidence/archive.check)
