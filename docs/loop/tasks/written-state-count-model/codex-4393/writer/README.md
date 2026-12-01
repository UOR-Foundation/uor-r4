# [codex] Finite shipping D11 exact-copy release

The correct seven-token source reached the protocol-2 EOS through delimiter completion. At eight tokens the cap took precedence over the delimiter. At nine tokens the cap released before the ninth token. The original prompt fence released without completing the span. A duplicate value at the wrong address replayed identical IDs through EOS. With no input source, the writer emitted the supplied ordinary prediction from the first step.

| Fixture | Release at output offset | First wrong ID | First wrong original address | EOS offset |
| --- | --- | --- | --- | --- |
| Seven, delimiter | 7, delimiter | — | — | 7 |
| Eight, delimiter | 8, cap | 8, expected 1, observed 901 | — | — |
| Nine, delimiter | 8, cap | 8, expected 309, observed 901 | 8, expected 9, no copy | — |
| Seven, original prompt fence | 7, fence | 7, expected 1, observed 901 | — | — |
| Seven, duplicate IDs at wrong address | 7, delimiter | — | 0, expected 1, observed 9 | 7 |
| Seven, absent source | None | 0, expected 301, observed 901 | 0, expected 1, no copy | — |
| Eight, supplied ordinary EOS | 8, cap | — | — | 8 |
| 4392 licensed source at row zero | 2, delimiter | — | — | 2 |

All offsets are zero-based. Release values are 1 for delimiter, 2 for original prompt fence and 3 for cap. The fallback ID is 901 except for the explicit ordinary-EOS control. The latter emits EOS because the supplied ordinary prediction is 1 and the cap leaves that prediction intact. Forced completion comes only from a delimiter after at least one copied token.

The probe calls the [typed writer and completion operator](../../../../../../crates/uor-r4-integer/src/discrete_d11.rs) in the same sequence as the [shipping role-carrier branch of `uor-chat`](../../../../../../crates/uor-r4-integer/src/bin/uor-chat.rs). It supplies an immutable slice of original prompt IDs, the starting address and a fixed ordinary prediction. It records the eight u32 ABI words at each step, along with independent first differences for output IDs and copied addresses. The 4392 case re-encodes the authenticated blind message with the ordinary V4 tokenizer, checks it against the detached grade and compares the output to the ordinary protocol-2 serialization of the licensed answer. Row zero copies original addresses 13 and 14 for “blue cups” before EOS.

This is a finite supplied-source operator result on Wick. Learned source selection, ordinary client output, GPU parity and held behavior remain unmeasured in this probe.

## Reproduce on Wick

Run from the repository root. The tokenizer and both fixture files are checked by SHA-256 before use. The binary checks all eight expected trace outcomes before writing its receipt.

```sh
set -eu
umask 077
unit=docs/loop/tasks/written-state-count-model/codex-4393/writer
root=/mnt/plexpool/uor-r4-corpus/runs/codex-4393-role-projection.qORD8VKx
prior=/mnt/plexpool/uor-r4-corpus/runs/codex-4392-role-assertions.AwzItIB8
trial=$(mktemp -d "$root/writer-repro.XXXXXXXX")
CARGO_TARGET_DIR="$trial/target" cargo run --offline --locked \
  --manifest-path "$unit/Cargo.toml" -- "$prior/inputs/tokenizer.json" \
  "$prior/panel-dev.xIOGZJiC/fixture-v3" > "$trial/receipt.json"
cmp "$unit/receipt.json" "$trial/receipt.json"
```

Wick built the probe offline with Rust 1.93.1 on the AMD Ryzen 9 9950X. Two executions produced the same 5,955-byte [receipt](receipt.json) with SHA-256 `2227efba7e2957342934d24978addbdfee25f1f5079053fc18bd2f6b5f44efa5`. Supplying the fixture receipt in place of the tokenizer failed at the tokenizer hash check before any output.
