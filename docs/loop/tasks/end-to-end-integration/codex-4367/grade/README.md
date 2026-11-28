# Opening contrast grader

Run with paths from the pinned intake and authenticated device capture.

```sh
./finite.sh | diff -u finite.json -
./grade.sh "$PROMPTS" "$INTAKE" "$ORIGINAL_TAPE" "$ACTIVE_CHECKPOINT" "$GPU_OUTPUT_DIR" > "$GRADE"
```

The grader checks the four registered hashes for the prompts, intake, original tape and active checkpoint. It authenticates the row file against the physical reader receipt and checks checkpoint, cubin and transition provenance. It recomputes all eight little-endian prefix hashes and compares them to the public intake. Original opening IDs and diagonal token arrays must agree with the restored #4366 tape. The grader derives the source group IDs and emitted token slot from the full checkpoint permutation.

For each cell it independently ranks all 64 coarse groups and the elected fine group using the original stable slot order and BOS mask. It reports each source group’s raw score and rank, its gap from the strongest third group, the globally elected group and opening ID, and all maximum ties. Source IDs name competitors in the hybrid rows. Reference and correctness fields appear only in the original diagonals.

The response vectors contain three margins in integer Q15 score units. For any margin `M`, the passage contrasts at histories A and B are `M(AA)-M(BA)` and `M(AB)-M(BB)`. The history contrasts at passages A and B are `M(AA)-M(AB)` and `M(BA)-M(BB)`. The cross difference is `M(AA)-M(BA)-M(AB)+M(BB)`. A positive A-minus-B contrast increases the relative score of source A. The strongest third group is recalculated separately for each cell, so its identity may change across a contrast.

The fixture verifies the orientation and interaction arithmetic, checks stable coarse and fine ties, and rejects planted hybrid gold, changed prefix hash, altered source ID and an incorrect fine tie winner. The grader performs no model execution.
