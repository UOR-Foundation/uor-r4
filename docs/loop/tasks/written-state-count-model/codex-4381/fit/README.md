# Full matched count fit on Wick

The wrapper uses the 4380 integer CUDA shard and merge operators and the original
V3 tokenizer. The full panel is called `pilot` in the 4380 materializer's output.
The outer inventory authenticates both materialized panels and their original
source receipts. The deployed manifest records the selected panel manifest.

Run from a private staging root on Wick. Preserve the three sibling task
directories so the wrapper can find the 4380 manifest writer and the 4379 lease
and eligibility receipt. The preflight checks all source pins, validates the
ordered inventory against the 4379 parent/adaptation vote totals, budgets all
three simultaneously live count tapes for the two-level merge, and measures a
64 MiB write/sync/hash probe on the output mount.

```bash
wrapper="$staged_tasks/codex-4381/fit/run-wick.sh"
bash "$wrapper" preflight "$intake" "$job/preflight" "$outer_sha"
bash "$wrapper" finite "$intake" "$job/finite" "$outer_sha"
bash "$wrapper" run "$intake" "$job/full" "$outer_sha" "$go_file" "$go_sha"
```

Use the same command, working directory, private output root, input path, and
hashes on resume. A detached Wick session should retain process logs and exit
status outside the output root. Full fit requires a hash-pinned top-session GO
record after FIT with each of these lines once.

```text
fit_command=APPROVED
input_inventory_sha256=<outer inventory hash>
panel_manifest_sha256=<full SHA256SUMS hash>
binary_manifest_sha256=<qualified binaries manifest hash>
compiled_source_manifest_sha256=<qualified compiled source manifest hash>
fit_driver_sha256=<driver receipt hash from preflight>
```

The per-job exclusive lock guards the canonical paths and the shared Wick GPU
lease guards physical operators. The wrapper publishes each stage by renaming a
private sealed directory. A progress cursor is advanced only after publication.
A retry can recover the one shard published just ahead of the cursor and verifies
all retained shard seals, source identities and vote totals before using them.
The final stage independently streams the canonical global cell tape, validates
numeric cell order, matches all nine eligibility totals and compares cold Rust
and CUDA reader traces. Finite mode also compares the entire packed table with
the independent oracle.

The canonical `fit` directory holds the raw global count tape, deployed table,
tokenizer and manifest, the complete dependency receipts, and stage costs.
`COMPLETE` binds the canonical fit seal. Raw cells and intermediate outputs
contribute to fit cost. Only the table, tokenizer and manifest contribute to the
30,535,687-byte deployment envelope. The merge log records all physically
written intermediate cell bytes, including files the existing bounded merger
reclaims after use. Unsealed private attempts are retained for diagnosis.

For fresh-main verification, rebuild `uor-chat` with the existing
`p4-only-client` feature and run `verify-client.sh` against the finite
dialogue fixture and the qualified 4380 table reader. This checks emitted IDs,
effective order, winner support, decoded text, all three stop reasons and
hash-bound deployment refusals. It uses the fixture and a fresh output path.

`verify-output.sh WICK_RUN_ROOT` reads the canonical full fit without writing
to it. It checks the fit and shard seals, exact shard order, both input
inventories, and the nine eligible-vote totals, then prints per-stage elapsed
seconds, peak RSS, explicit device allocation and cell bytes. Shard times are
the sums of each invocation's elapsed time. The wrapper's separate
`full.time` records elapsed time for the whole run.
