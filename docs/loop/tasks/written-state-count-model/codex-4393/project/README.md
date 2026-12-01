# Stock D24 role feature extraction on the 4392 TRAIN roster

The extractor rebuilds the 3,648 ordinary one-user protocol-2 prefixes from the checksum-pinned blind messages. It applies the stock [candidate enumeration and feature calculation](../../../../../../crates/uor-r4-integer/src/ordered_role.rs) to every complete candidate in the user content. Features are the 32 exact signed words in each mode. `Positional` uses the left and right distance-indexed actions. `Identity` uses the identity action for the same slots. Each feature excludes the candidate's own span and uses up to 12 tokens on each side. The only structural bounds passed to the feature function are the entire original prefix, `0..prefix.len()`, and the user content discovered by `RoleFraming`. This is the scope used by the [shipping ordered paired-copy arm](../../../../../../crates/uor-r4-integer/src/discrete_d11.rs). The [historical D24 comparison](../../codex-24/panel/main.rs) used the same action modes and clipped each candidate's feature slots to authored clause bounds. Its clause-clipped results address a different input scope.

The seed-1 original site export supplies all 4,096 packed roots and word classes. The extractor checks the complete export against the [original manifest](../../codex-24/panel/seed1.sha256) and verifies that its final 640 orbit and action bytes have the shipping digest. The [receipt](receipt.json) binds the tokenizer, blind file, stock tables and framing/operator contract. The extractor consumes only the ordinary blind text and representation metadata. It has no grade input, and computes no prototype score, role prediction or model output. The detached grade is opened by the separate analyzer and joined on row index, exact prefix and candidate endpoints.

The result contains 3,648 distinct prefix rows and 122,880 stock candidates. In the finite check, swapping two root-bearing tokens across the complete original candidate changed 32 of 32 Positional words and zero Identity words. The stock operator also refused an out-of-range token and an incomplete span. Two Wick processes produced byte-identical features and receipts. Three truncated inputs failed their SHA-256 checks before output creation. An existing output path was refused and the retained bytes still matched. [Control results](controls.tsv)

## Wick reproduction

From a Wick source checkout containing the unit and its dependencies, build with a fresh local target and output directory on ZFS. The retained run used runtime source at commit `3869a2b60245b889b1a4e734af5e0bfb3f4c917e` with the projection tool at this path. The authenticated TRAIN fixture is in the recorded 4392 directory.

```bash
set -euo pipefail
umask 077
unit=docs/loop/tasks/written-state-count-model/codex-4393/project
run=/mnt/plexpool/uor-r4-corpus/runs/codex-4393-role-projection.qORD8VKx
fixture=/mnt/plexpool/uor-r4-corpus/runs/codex-4392-role-assertions.AwzItIB8
tables=/home/callard/uor-codex/20261119-clause-role-24/observations-custody/readback/panel/tables.bin
tokenizer="$fixture/inputs/tokenizer.json"
blind="$fixture/panel-dev.xIOGZJiC/fixture-v3/blind.json"
original="$run/project.WiFy9FnF/raw"
trial=$(mktemp -d "$run/project-repro.XXXXXXXX")
CARGO_TARGET_DIR="$trial/target" cargo build --locked --offline --release \
    --manifest-path "$unit/Cargo.toml"
bin="$trial/target/release/project-d24-role"
"$bin" "$tokenizer" "$tables" "$blind" "$trial/raw"
cmp "$original/features.jsonl" "$trial/raw/features.jsonl"
cmp "$unit/receipt.json" "$trial/raw/receipt.json"
sha256sum "$trial/raw/features.jsonl" "$trial/raw/receipt.json"

refuse() {
    local label=$1 expected=$2
    shift 2
    local status=0
    "$bin" "$@" >"$trial/$label.stdout" 2>"$trial/$label.stderr" || status=$?
    test "$status" -eq 1
    test ! -s "$trial/$label.stdout"
    rg -F "$expected" "$trial/$label.stderr" >/dev/null
}
head -c -1 "$tokenizer" > "$trial/truncated-tokenizer"
head -c -1 "$tables" > "$trial/truncated-tables"
head -c -1 "$blind" > "$trial/truncated-blind"
refuse truncated_tokenizer 'tokenizer SHA-256 mismatch' \
    "$trial/truncated-tokenizer" "$tables" "$blind" "$trial/refused"
refuse truncated_site_table 'site table SHA-256 mismatch' \
    "$tokenizer" "$trial/truncated-tables" "$blind" "$trial/refused"
refuse truncated_blind 'blind TRAIN input SHA-256 mismatch' \
    "$tokenizer" "$tables" "$trial/truncated-blind" "$trial/refused"
test ! -e "$trial/refused"
refuse existing_output 'File exists' "$tokenizer" "$tables" "$blind" "$trial/raw"
cmp "$original/features.jsonl" "$trial/raw/features.jsonl"
cmp "$unit/receipt.json" "$trial/raw/receipt.json"
```

The original `features.jsonl` is 26,326,220 bytes with SHA-256
`b61b368e1d7bc8dd546c4fd351066baa6a36daab09bd1c23435f4fb6b0fbd967`. The raw Wick path is
`$run/project.WiFy9FnF/raw/features.jsonl`. Each JSON line contains the zero-based `index`, original `prefix`, half-open `content` interval and all `candidates`. Each candidate carries its half-open `span` and the exact `positional` and `identity` arrays. Wick retains the replay and input-control outputs at `$run/project.WiFy9FnF/replay.gNZGoS20`.
