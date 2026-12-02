# Restore the two Wick captures

The runs live on Wick's ZFS dataset at `/mnt/plexpool/uor-r4-corpus/runs`. Both archives include the integer D11, tokenizer, ordinary executables, selected source blobs, registered inputs, scripts, all plain and traced records, independent process replays, both attempts, and the two independent graders. Their parent working directories retain build caches and instrument-development negatives.

| Study | Archive on Wick | Public digest and readback |
|---|---|---|
| First six-arm comparison, next lower proposal required for checkpoint | `20261124-codex-homeentryretry-archive` | [Archive receipts](measured/archive-identity.sha256), [readback](measured/restore.check) |
| Independent three-read checkpoint, with same-prompt preceding binary controls | `20261124-codex-homeentryretry-independent-archive` | [Archive receipts](../independent/measured/archive-identity.sha256), [readback](../independent/measured/restore.check) |

For either archive, take the committed SHA-256 for `archive.sha256` from the corresponding receipt above. On Wick, run the following with its absolute archive directory and that digest.

```bash
set -euo pipefail
cd "$archive"
echo "$manifest_sha256  archive.sha256" | sha256sum --strict -c -
sha256sum --strict --quiet -c archive.sha256
readback=$(mktemp -d "$archive/readback.XXXXXXXX")
zstd -dqc evidence.tar.zst | tar -C "$readback" -xf -
cd "$readback"
sha256sum --strict --quiet -c "$archive/files.sha256"
```

The following regrades a chosen arm inside the extraction. Use `group=fresh` or `group=regress`. The second archive additionally contains `conditional_opener` and `conditional_both` from the first executable, run on the second panel.

```bash
group=fresh
arm=both
jq -en --argjson test false --slurpfile reference "panel/frozen/$group/reference.json" \
   --slurpfile raw "raw/$group-$arm/rows.jsonl" --slurpfile codec portable/tokenizer.json \
   -f panel/frozen/recipe/grade.jq | cmp - "grades/$group-$arm/rows.json"
```

The ordinary client receives the user script. Select the corresponding archived executable and run on the extraction. The case below tests the two mechanisms together.

```bash
case_id=$(jq -r '.[0].id' panel/frozen/fresh/reference.json)
build/target/release/uor-chat --discrete portable/model.d11 --tokenizer portable/tokenizer.json \
  --max-tokens 48 --protocol 2 --question-reader-pair-agreement --question-reader-role \
  --question-reader-cursor --question-reader-home-entry --question-reader-keep-opening \
  --question-reader-trace --script "panel/frozen/fresh/scripts/$case_id.json" \
  | cmp - "raw/fresh-both/trace/$case_id.json"
```

`portable/previous-chat` is the signed #4253 baseline. In the second archive `portable/conditional-chat` is the executable from the first study. `raw/<group>-<arm>/ablation.txt` gives the original binary and its exact switch list. The token/state manifests retain their original absolute Wick paths. The commands above work from the extraction alone. The same four-worker, single-arm runner and its registered scorer remain under `panel/frozen/recipe`. The lower-reader candidate, named winning address, actual selected physical read, cursor release and retry checkpoint are distinct fields in the evidence. [First FIT](../audit/FIT.md) · [Independent-control order](../OPENING-CONTROL.md) · [Package verifier](package-wick.sh)
