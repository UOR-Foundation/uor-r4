# Post-dispatch audit of terminal mismatch grading

The frozen grader could accept two coordinated false reports on an actual persistent fallback. A report could relabel the instruction’s copy and finish spans and claim the wrong reply matched. A report could also remove both the action swap and the check, then say the checker was unavailable. Both edits left the actual writer steps and emitted reply intact.

The patch binds a completed checker’s requested action to the independently reconstructed terminal instruction. It decodes the original user-token tape at the claimed verb and object ranges and checks both token and byte offsets. The expected literals for these two panel instructions are “Copy” or “copying,” “finish,” and “the sentence about where I live.” It derives the reached action site from the correct emitted prefix, the preceding physical source period, carried cursor, and ordinary stop/home row. A reached site requires the checker and the configured swap receipt on that attempt.

The audit uses a fresh derived grader. The original predispatch FIT is `0b676766ab2d1bc98eadb505ee5a5320e10eb0346453294c39803fe6f12bdff6`. The post-dispatch audit receipt is in `compact/audit.json`. All four adversarial variants were accepted by the original grader and rejected by the patched grader. All six genuine per-row grade arrays and the report matched byte for byte on both the original outputs and an independent replay of the nine writer streams.

Run the following on Wick from the directory containing this recipe. The last argument names a fresh output directory.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-mismatchretry
bash verify-wick.sh "$r" "$r/review-audit/independent-repeat"
```

The retained run uses `review-audit/verification`. Its `derived/` directory contains the patched sources. Its `mutants/` directory contains the original fallback, altered raw rows, and both graders’ outputs. Its `scored-original/`, `replay/` and `scored-replay/` directories retain per-row results. The receipt in `compact/READBACK.sha256` is identical to the original grade readback. The audit verifies the frozen FIT, raw-input and raw-output manifests and grade readback before and after execution.
