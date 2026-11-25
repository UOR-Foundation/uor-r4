# Wick evidence and replay

The verified ZFS archive is on host `wick` at `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-rolecursor-archive`. Its `evidence.tar.zst` SHA-256 is `e2cf4b4e25a9d490e0b958df2e04e129be950822d5a1038b1dbf8321ef25285d`. It contains the model, tokenizer, both ordinary client executables, eight build source files, exact flags, frozen references and prompts, all three invocations per script and arm, both graders and the full traces. The original run root is the same path without `-archive`. The archive holds the rejected novelty draft, the pre-seal formatting failure, the selected calibration receipts and the successful build logs. The full work directories remain on Wick. [Archive hashes](measured/archive.sha256) · [Readback result](measured/restore.check)

## Check the package

Run these commands on Wick. They use a new directory for each extraction. The first checksum authenticates the manifest itself.

```bash
set -euo pipefail
archive=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-rolecursor-archive
cd "$archive"
echo 'f2b0d219219c08b82ec44d30da930029d4c8d33939b19c6a46311b70dadfa001  archive.sha256' | sha256sum -c -
sha256sum --strict --quiet -c archive.sha256
readback=$(mktemp -d "$archive/readback.XXXXXXXX")
zstd -dqc evidence.tar.zst | tar -C "$readback" -xf -
cd "$readback"
sha256sum --strict --quiet -c "$archive/files.sha256"
```

## Regrade without serving

From the checked extraction, the following uses only its portable files. It verifies every graded step for the three sets against the original rows. The pre-run freeze and runtime manifests also retain their original absolute Wick paths.

```bash
for group in roles long regress; do
  jq -en --argjson test false --slurpfile reference "panel/frozen/$group/reference.json" \
    --slurpfile baseline "raw/$group-baseline/rows.jsonl" --slurpfile role "raw/$group-role/rows.jsonl" \
    --slurpfile cursor "raw/$group-cursor/rows.jsonl" --slurpfile combined "raw/$group-combined/rows.jsonl" \
    -f panel/recipe/grade.jq | cmp - "grades/$group/rows.json"
done
```

## Replay the ordinary client

The script below chooses the first issued role case. The user JSON contains the conversation inputs. The grader references remain outside the serving process.

```bash
case_id=$(jq -r '.[0].id' panel/frozen/roles/reference.json)
build/target/release/uor-chat --discrete portable/model.d11 --tokenizer portable/tokenizer.json \
  --protocol 2 --max-tokens 48 --question-reader-pair-agreement --question-reader-role \
  --question-reader-cursor --question-reader-trace --script "panel/frozen/roles/scripts/$case_id.json" \
  | cmp - "raw/roles-combined/trace/$case_id.json"
```

| Identity | SHA-256 |
|---|---|
| Frozen D11 | `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` |
| Frozen tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |
| Reader carried by D11 | `9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b` |
| Candidate ordinary client | `8be721e21bcf5b1bc353d26c8d9394d0937d675093c929a1036846673eeff60e` |
| #4252 ordinary client | `1235a17c5a9f89a36491204bc2569f9b4bf00594aadff3498ee9a26566589ff7` |
| Frozen panel manifest | `3c1c08729f99752060240a845ce373d92e84cc355d3deb2aa6aae11f296bbf27` |
| Pre-run FIT manifest | `69f8b5d1585f0c131e11c2b183ee42afca91ecc2342de7644a3359f772bac432` |
| Twelve stream manifests and flags | `4fa7ce94ac2b34410ca959ceecc28cd2e87633a7e6213044807946e9a2007c9e` |

The candidate build used `reader-serving,p1-count-serving` from integration base `c88cdbcf1c5680e7d5029a7cc341dd276cc94acc` with the eight recorded source blobs. On Wick 43 reader tests, 14 tokenizer tests, 13 CLI tests and the D11 carrier test passed. The client also compiled with the reader feature disabled. The smoke check exercised both flag orders, the scripted and single-message paths, legacy raw-ID operation and refusal of unframed raw IDs for the new policies. The all-case baseline comparison covered 208 scripts. The independent grader compared 832 first/returned case-arm records, including the original first-source addresses inferred from the live user tape. [Source digests](source.sha256) · [Build](build-wick.sh) · [Smoke checks](smoke-wick.sh) · [Comparison](measured/baseline.check) · [Independent recount](verify-counts.jq)

The three public case files record both attempts and the first source span. Their summaries contain counts by wording and role. Source counts in those files use the address exposed to the writer. The supplemental home traces reconstruct a selected lower-level copy, and the long first-error traces record the competing lower-level candidate even when it lost. The raw evidence preserves those two meanings independently. [Home provenance](measured/home-addresses.jsonl) · [Long first errors](measured/long-first-wrong.jsonl) · [Full study](../REPORT.md)
