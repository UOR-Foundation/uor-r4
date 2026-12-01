# TRAIN role and assertion fixture

[codex] This offline Rust generator renders synthetic TRAIN prompts from the released [D24 role families and name/value inventory](../../codex-24/panel/prose.rs) and the [D12 span-connector TRAIN vocabulary](../../../../../../crates/uor-r4-tokenizer/examples/span-connector-panel.rs). It checks the original ordinary V4 tokenizer SHA-256 and uses the project's protocol-2 encoder. It opens no model or dataset split.

The 3,072 factorial rows cross three focal roles with four assertion statuses in each of 256 matched variants. Four wording families and four name sets define 16 groups. Within each group, four independent binary choices change the focal identity, focal value, fact order and question-clause order. The same rival and its direct assertion remain present in every variant. The rival is excluded in all ordinary questions. Ambiguity controls qualify both mentions as ambiguous. The identity and value swaps change only the focal side.

| Category | Rows | Rows with one licensed source |
| --- | ---: | ---: |
| Factorial | 3,072 | 256 |
| Ambiguous | 64 | 0 |
| Conflict | 256 | 0 |
| Corrective | 256 | 256 |
| **Total** | **3,648** | **512** |

The foil wording in a missing-fact row lists the focal value without naming an owner. The corresponding graded focal fact has null occurrence and value spans. Denials and unendorsed hypothetical quotes retain both physical spans. A conflict gives the focal person two different values and explicitly claims each is their only recorded item. A correction marks one earlier entry wrong and asserts the other directly. Ambiguous controls use one shared wording in the `near` groups because the unresolved question would otherwise repeat across the four families.

For the first direct row, the requested Alice and excluded Chris have original token ranges `[42,44)` and `[47,50)`. Alice's fact occupies `[9,15)` and its complete value occupies `[13,15)`. The same question paired with a denial, an unendorsed hypothetical quotation or an ownerless entry has an empty licensed-source list. An empty list leaves the assistant response unspecified.

## Files and coordinates

- `blind.json` stores an array of one-message records. Each record has `messages` with `role` and `content` alone.
- `grade.json` stores the independent grading records in the same row order. Each row carries the complete original protocol-2 prefix and the anchored mentions, factual occurrences and licensed sources. All endpoints are zero-based and half-open. Byte positions are relative to message content. Token positions are relative to the full ordinary prefix. The span includes the preceding blank when that blank is part of the first native token.
- `receipt.json` binds the tokenizer and exact output bytes. The producer rejects duplicate visible prompts or duplicate full native prefixes.

Use only the role messages from `blind.json` as ordinary input. Keep the grade and receipt in the evaluation environment.

## Reproduce on Wick

From the repository root on Wick, use the retained tokenizer at `inputs/tokenizer.json` in the recorded run directory and create a new output path. The generator refuses to overwrite an existing directory.

```sh
set -eu
umask 077
unit=docs/loop/tasks/written-state-count-model/codex-4392/panel
run=/mnt/plexpool/uor-r4-corpus/runs/codex-4392-role-assertions.AwzItIB8
trial=$(mktemp -d "$run/panel-repro.XXXXXXXX")
CARGO_TARGET_DIR="$trial/target" cargo run --offline --locked \
  --manifest-path "$unit/Cargo.toml" -- "$run/inputs/tokenizer.json" "$trial/fixture"
(cd "$trial/fixture" && sha256sum blind.json grade.json receipt.json)
```

The retained TRAIN files are in `panel-dev.xIOGZJiC/fixture-v3` under the same run directory. A second locked offline generation matched all three files byte for byte.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `blind.json` | 890,881 | `d4ba4771faa2ae269b669b2700fd4aed59f1e262fcb1871e0115660fe7d6cea4` |
| `grade.json` | 3,952,715 | `4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8` |
| `receipt.json` | 521 | `6dd163da0e6416a1fc82502eccc6e1c2137a860ece31a546371a65e6f84f388b` |
