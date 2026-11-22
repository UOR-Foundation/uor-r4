# Reproduce the post-job trace

Use a new results directory on Wick. The original run is under `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-post-job`. Its predecessor is the sibling `20261121-codex-fourth-home`. The frozen D11 SHA-256 is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The frozen executable SHA-256 is `f0b736158ae9584fe962c807eec78a15bae138f8c4090acaa34205923368445a`. Build the passive trace against the sealed predecessor source using the [Rust package and patch](../../../../labs/question-causal-state/post-job-lookup/README.md). Its Wick executable SHA-256 is `77cceb1183364beec0cd4f849a7bbd1598063d1a50255d1797885f43cb30b634`.

1. Reproduce the [ordinary capture](capture/README.md) or verify its two manifests. Cross-check [independent FIT](FIT.md). The writer takes only `home-writer-input.json`. Use the predecessor's independent Rust `third-period-reference` with the frozen tokenizer and new `manifest.json` to produce the reference tokens in a separate directory.
2. [Run the two constant states](evidence/dispatch-wick.sh) with both binaries. The script expects the saved FIT seal under `audit` and refuses to overwrite a results directory. Use the package's `verify-parity.jq` and `verify-observations.jq` to compare the traced result to the complete frozen trajectory for each state. The fresh raw seal was written before scoring. [Raw hashes](evidence/raw.sha256)
3. Grade the rows and reconstruct history from actual emitted IDs and addresses. `$u` below is the local task directory on Wick and `$n` the run root. Use a new empty directory for `$out`. Keep all candidate enumerations and the recorded source alongside the per-reply grades.

```sh
jq --slurpfile nothing "$n/results/frozen-nothing.json" \
   --slurpfile home "$n/results/frozen-home.json" \
   -f "$u/evidence/score.jq" "$n"/audit/independent.*/reference.json > "$out/grades.json"
jq -f "$u/evidence/summarize.jq" "$out/grades.json" > "$out/summary.json"
for intent in stop continue; do
  state=nothing
  if [ "$intent" = continue ]; then state=home; fi
  jq --arg intent "$intent" --slurpfile manifest "$n/capture/manifest.json" \
     -f "$u/evidence/first-binding.jq" "$n/results/traced-$state.json" > "$out/$intent-bindings.json"
done
jq -s 'add|sort_by(.pair,.intent)' "$out/"{stop,continue}-bindings.json > "$out/bindings.json"
```

The [independent audit](AUDIT.md) re-graded first and retained passes, independently checked the reference and addresses, and reconstructed the actual row selection and ladder result. The prior Rust runtime suite passed 62 checks against the trace build. [Graded rows](evidence/grades.json) · [Source witnesses](evidence/bindings.json) · [Boundary and fallback records](evidence/lookups.json)

The separately verified archive lives on Wick ZFS at `/mnt/plexpool/uor-r4-corpus/archives/codex-post-job-lookup-20261121/evidence.tar.zst`. The local verified mirror is `~/uor-r4/local/codex/post-job-lookup-20261121/`. [SHA-256](evidence/archive.sha256) · [Archive member checks](evidence/archive-check.txt)

Archive readback caught three missing capture executables in the first packing attempt. Wick retains that attempt separately with the suffix `-incomplete-capture-binaries`. The final archive includes those binaries and passes all 164 preseal and 278 capture checks from the extracted files.

Upload to the private Hugging Face dataset was attempted. Its commit endpoint rejected the write because the account's private storage limit had been reached. Both verified archive copies remain available.
