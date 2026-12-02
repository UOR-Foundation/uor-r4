# Reproduce this result on Wick

The verified raw archive is on Wick ZFS at `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-hometransfer-archive/evidence.tar.zst`. It contains 2,824 files and is 7,514,133 bytes. SHA-256 is `cff502fe3e7d95d961613bcbbcd1620a4bcac38f23ec7d89763dbc80c82b0458`. The compact per-case results are in Git. The full streams, executable builds chosen for dispatch, and tokenizer were retained on Wick. Preserve the registered Wick tokenizer path for the existing writer grader. [Archive verification](measured/archive.check) · [Independent model reloads](measured/replay.check)

To verify the archive and rescore it on Wick, choose a new destination under the same ZFS mount.

```sh
set -eu
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-hometransfer
a="$r-archive"
(cd "$a" && sha256sum --strict -c SHA256SUMS)
o=$(mktemp -d "$r-restore.XXXXXXXX")
tar --zstd -xf "$a/evidence.tar.zst" -C "$o"
bash "$o/evidence/ordinary-grade-wick.sh" "$o" "$o/ordinary/results" "$o/new-ordinary"
cmp "$o/new-ordinary/graded.sha256" "$o/ordinary/grades/graded.sha256"
bash "$o/grade/grade-wick.sh" "$o/capture/primary/reference.json" "$o/results/primary" "$o/new-controlled"
cmp "$o/new-controlled/rows.json" "$o/grades/primary/rows.json"
bash "$o/evidence/recount-wick.sh" "$o" "$o/results/primary" "$o/new-recount"
cmp "$o/new-recount/recount.sha256" "$o/recount/recount.sha256"
bash "$o/evidence/loci-wick.sh" "$o" "$o/new-loci"
cmp "$o/new-loci/loci.sha256" "$o/ordinary/loci/loci.sha256"
```

To repeat actual generation on the original Wick layout, use the same D11 and tokenizer recorded by the parent run. The two flags change read selection and enable its observer respectively. The default client continues to use the saved selection policy. The debug observer recorded the same ordinary replies as the uninstrumented executable. [Reader build, invocation and finite tests](../ordinary/reader/README.md) · [Controlled writer build and finite tests](../writer/README.md)

```sh
set -eu
r=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-hometransfer
out=$(mktemp -d "$r-replay.XXXXXXXX")
fit=c365f3ed1b65095afeb2498bbc148794ae569c74ae5e850d6393483ad8b1a6ae
bash "$r/evidence/dispatch-wick.sh" "$r" "$out/writer" "$fit"
cmp "$r/results/primary/raw.sha256" "$out/writer/raw.sha256"
stock=$(awk 'NR==1 {print $2}' "$r/ordinary/panel/fixed.sha256")
candidate="$r/ordinary/reader/build/target/release/uor-chat"
for section in roles regress long; do
  bash "$r/ordinary/holdout/run-wick.sh" "$r/ordinary/panel" "$section" "$stock" "$out/$section-stock"
  bash "$r/ordinary/holdout/run-wick.sh" "$r/ordinary/panel" "$section" "$candidate" "$out/$section-candidate" --question-reader-pair-agreement
done
bash "$r/evidence/ordinary-grade-wick.sh" "$r" "$out" "$out/ordinary-grades"
cmp "$out/ordinary-grades/graded.sha256" "$r/ordinary/grades/graded.sha256"
```
