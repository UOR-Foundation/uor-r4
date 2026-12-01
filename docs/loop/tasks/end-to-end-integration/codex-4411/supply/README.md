# [codex] Authentic TRAIN and sealed transfer passages

The 4411 input has one paragraph per SQuAD 2.0 article group, two verbatim human questions and their original annotated answers. An experimental passage changes one digit of a four-digit year. The ordinary client receives both questions in separate conversations on each passage version. One answer changes and the other remains supported. The builder checks half-open UTF-8 source ranges, re-encodes the complete reply through EOS and requires every changed original prompt ID to lie inside the edited fact span.

Wick holds 24 TRAIN articles and 50 separate transfer articles, with 12/12 and 25/25 earlier/later edits, respectively. There are 148 authentic human questions, 96 TRAIN prompt/reference pairs and 200 sealed transfer pairs. Rust selection repeated byte for byte. A separate jq verifier rejoined every question and answer to the pinned official TRAIN member and verified the single-character edits. Preparation ran without a model or GPU.

## Selection and prior exposure

`history-registry.tsv` names the 35 historical files inventoried first. It covers released SQuAD studies and their known reserve and DEV selections, original projections and crossover histories, and retained or reproduced CoQA previews. The builder matches normalized article names, original question IDs, normalized question text, passage digests and exact 16-word windows after Unicode alphanumeric normalization. Historical matches exclude the whole associated article. Exact passage-window screening applies to selected originals and edits across both splits. The audit identified 57 title keys, 1,906 question IDs, 1,673 normalized questions, 555 passage hashes and 153,869 historical windows. Of 442 upstream articles, 86 were excluded before sampling. There were 8,257 eligible pair/edit combinations before editorial review. [Input identities and inventory](supply-receipt.json)

Article and question identities drive deterministic hash ordering under separate position quotas. A confirmed group keeps its split and position in later rounds. Two independent blind readings agreed on support and the edit for every final group. Thirty-seven candidates were rejected or disputed across four rounds. Separate editorial records preserve vetoes and equivalent answer spans. An independent transfer readback rejoined the 50 accepted groups to 71 independently read candidates.

Overlap results cover the enumerated historical files and the registered exact-match rules. Earlier mechanical enumeration of upstream TRAIN, undocumented exposure, approximate semantic reuse and broader pretraining exposure remain unmeasured. This construction measures short, exact extractive answers involving a changed year in a supplied passage.

## Custody and reproduction

Run inside the existing private Wick staging area with mode 0700 and `umask 077`. The TRAIN release is `TRAIN-SEALED-v1` with manifest SHA-256 `8094bd760c89db9a423fa0d9c3298f01f09483eb52ad3319e0fe9e75293879fc`. The two aggregate reviewer receipts and concordance are under `TRAIN-REVIEW-v1` with manifest SHA-256 `d228f39e7a0de0f6ba1bb02b0a01d5106692e3d9cb0a1783b832d535ab13b896`. The opaque transfer manifest SHA-256 is `253039d78889b72ce724dc90304c0c86f9096eda25df285bcdf0a75099bf2be9`. Transfer text, IDs, labels and editorial inputs stay in restricted custody during fitting. The final roster consumes private cumulative editorial decisions from round four.

```sh
set -eu
umask 077
unit=docs/loop/tasks/end-to-end-integration/codex-4411/supply
runs=/mnt/plexpool/uor-r4-corpus/runs
cargo build --locked --offline --release --manifest-path "$unit/Cargo.toml"
source="$runs/20261127-codex-whole-turn-census/supply-inputs/squad-train-v2.0.json"
tokenizer="$runs/20261127-codex-visible-answer/panel/inputs/tokenizer.json"
jq -Rn --arg b "$runs" '
  [inputs|split("\t")|{family:.[0],kind:.[1],path:($b+"/"+.[2])}]
' < "$unit/history-registry.tsv" > "$PRIVATE_OUTPUT/history.json"
"$unit/target/release/v4-real-fact-supply" "$source" "$tokenizer" "$PRIVATE_OUTPUT/history.json" "$PRIVATE_OUTPUT/NEW-ROSTER" "$PRIVATE_DECISIONS"
jq -en --slurpfile source "$source" --slurpfile train "$PRIVATE_OUTPUT/NEW-ROSTER/train.jsonl" --slurpfile transfer "$PRIVATE_OUTPUT/NEW-ROSTER/transfer.jsonl" --slurpfile decisions "$PRIVATE_DECISIONS" -f "$unit/verify.jq"
```

The `round.sh` tool verifies the blind member seal and joins two independent answer receipts to the authenticated original answer spans. Explicit adjudications cover equivalent wording, span extent or units and preserve the published answer IDs. A rejection from either reader vetoes the candidate. Reviewer output stays private. The original text remains attributed to the [SQuAD 2.0 release](https://rajpurkar.github.io/SQuAD-explorer/).
