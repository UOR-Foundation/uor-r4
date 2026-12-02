# Read the Wick evidence

The sealed source run is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-stmtrelease` on Wick ZFS. The ordinary D11, tokenizer, original reader and auxiliary learned state are inherited by digest from the earlier fact-binding unit. The new compact archive contains the fresh prompts, references, raw writer traces, model-side additions, scoring and distinctive controls. Shared compiled caches, cloned trees and the old D11 package are omitted. [Predecessor state and restore instructions](../../codex-factbind24/evidence/RESTORE.md)

To replay an individual primary lane on Wick, give the script the verified detached digest for that lane and a new path on ZFS. The script creates that path, re-executes every arm with the original permissions and inputs, then checks the new raw and graded results against their saved digests.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-stmtrelease
bash "$r/analysis/replay-wick.sh" "$r" statement /path/to/new-statement-replay "$statement_fit"
bash "$r/analysis/replay-wick.sh" "$r" release /path/to/new-release-replay "$release_fit"
```

For offline grading, verify the downloaded `SHA256SUMS`, extract the evidence archive, and run the following inside its extracted root with a new destination for each lane. `raw.sha256` covers every arm and the ordinary transcripts; `graded.sha256` covers every per-row grade, score table and causal control.

```sh
bash grade/grade-wick.sh "$PWD" statement "$PWD/results/statement" /path/to/new-statement-grades
bash grade/grade-wick.sh "$PWD" release "$PWD/results/release" /path/to/new-release-grades
cmp /path/to/new-statement-grades/graded.sha256 grades/statement/graded.sha256
cmp /path/to/new-release-grades/graded.sha256 grades/release/graded.sha256
```

To reproduce the supplemental speaker-attribution counts, run the following from the extracted archive. Set `evidence_dir` to the absolute path of this PR's `evidence` directory. The filter reads the sealed ordinary transcripts and their registered grades.

```sh
for arm in baseline candidate; do
  jq -n --slurpfile grades "grades/statement/$arm.rows.json" \
    -f "$evidence_dir/transcript-claims.jq" "results/statement/$arm-client/"*.json |
    cmp - "$evidence_dir/measured/transcripts/$arm.json" || exit 1
done
```
