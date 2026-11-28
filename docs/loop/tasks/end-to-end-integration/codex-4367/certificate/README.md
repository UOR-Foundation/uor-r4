# Certificate for fixed coarse-score offsets

This check uses the 12 opening score rows from the original #4364 readout and the independent #4366 readout. Both source files have SHA-256 `fe463c5e4c4f89eaf895ef956dd55289f96124363a2c11f2ef171eaa761dd8f0`. Both passed the same certificate and produced byte-identical output. The pinned parent maps original BOS ID 0 to slot 4095, read as a little-endian u16 at byte 60. The calculation uses existing scores and runs no model.

With verified, private input files restored via [#4366](../../codex-4366/RESTORE.md), run these commands in this directory using jq 1.7.1.

```sh
jq -nes --arg mode finite -f offsets.jq | diff -u finite.json -
for capture in "$HISTORICAL_ROWS" "$REPEAT_ROWS"; do
  printf '%s  %s\n' fe463c5e4c4f89eaf895ef956dd55289f96124363a2c11f2ef171eaa761dd8f0 "$capture" |
    sha256sum --strict -c --status || exit 1
  jq -ces --argjson bos 4095 -f offsets.jq "$capture" | diff -u result.json - || exit 1
done
```

For each required gold group `g` and each of its 63 rivals `r`, an offset vector must satisfy `b[g] >= b[r] + s[r] - s[g] + t`. The strict rule uses `t = 1` for every rival. Ordinary stable election uses `t = 1` when the rival slot is lower and `t = 0` otherwise. Offsets apply after computing each Q15 score word. The diagnostic sums use exact integers without a subsequent clamp.

Each constraint is a directed edge from rival to gold. The solver starts with all offsets zero. A shared constant leaves every election unchanged, so a feasible vector can always be made nonnegative. If the selected rows have no positive directed cycle, a longest improving walk can be reduced to a simple path. Its length is at most the number of distinct gold groups because every edge ends in a gold group. The solver relaxes all edges once per selected row and checks one further pass. A change proves infeasibility. On feasible subsets a separate sort of all 64 shifted scores checks the witness directly. The solver enumerates all 16 subsets for each arm and election rule. Witness entries omitted from the result have offset zero.

The paired bounds give the inclusive interval for `b[gA] - b[gB]`, considering the two gold groups directly. The associated full-election witness also meets the constraints from the other 62 groups. The certificate independently ranks each masked gold-group fine vector and verifies the saved fine gaps. Fine scores receive no offset. The output publishes only aggregate constraints, groups and offset witnesses, and excludes the raw score arrays, passages and conversation text.
