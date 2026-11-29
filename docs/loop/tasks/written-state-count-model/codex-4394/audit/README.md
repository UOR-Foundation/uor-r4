# Reproduce the exact suffix-table comparison on Wick

[codex] This finite audit reads the released 4392 blind messages, detached source labels and the three authenticated 4388 deployed files. It enumerates 23 matched strata. Each prefix is constructed by the ordinary protocol-2 encoder. An answer is present only when the labeled value occupies its original source range and the same IDs followed by EOS round-trip as the assistant response. Missing references have no prescribed output.

```bash
set -euo pipefail
u=docs/loop/tasks/written-state-count-model/codex-4394
f=/mnt/plexpool/uor-r4-corpus/runs/codex-4392-role-assertions.AwzItIB8/panel-dev.xIOGZJiC/fixture-v3
p=/mnt/plexpool/uor-r4-corpus/runs/codex-4388-count-fit.k6ljUxeu/fit-compact.Xnu1ckGg
r=$(mktemp -d /mnt/plexpool/uor-r4-corpus/runs/4394-replay.XXXXXXXX)
export CARGO_TARGET_DIR="$r/target" RUSTC=/usr/bin/rustc
/usr/bin/cargo test --manifest-path "$u/audit/Cargo.toml" --locked --offline --release
/usr/bin/cargo build --manifest-path "$u/audit/Cargo.toml" --locked --offline --release
"$CARGO_TARGET_DIR/release/role-count-key-support" "$f" "$p" > "$r/primary.json"
jq -S .summary "$r/primary.json" > "$r/summary.json"
cmp "$r/summary.json" "$u/evidence/summary.json"
(cd "$r" && awk '$2=="primary.json" || $2=="summary.json"' "$OLDPWD/$u/evidence/primary.sha256" | sha256sum --strict -c -)
```

[codex] The reused key reader checks whether any retained key has a prefix that matches enough of either original history to distinguish it after appending any shared token string. If it finds such a key, the certificate is inconclusive. The two lookups can still predict the same next token. A unit test plants a reachable key that distinguishes two histories only after another ID is appended and another compares the certificate exhaustively with concrete continuations on small tables. [Original key reader and tests](../../codex-4389/audit/src/keys.rs)

[codex] To check the membership decisions with a second implementation, use the same variables and fresh Wick output directory as above. The independent program scans the 601,563 physical records, indexes original history suffixes, independently constructs the matched row set and compares all diagnostic fields.

```bash
/usr/bin/cargo test --manifest-path "$u/independent/Cargo.toml" --locked --offline --release
/usr/bin/cargo build --manifest-path "$u/independent/Cargo.toml" --locked --offline --release
"$CARGO_TARGET_DIR/release/role-count-4394-independent" "$f" "$p" "$r/primary.json" > "$r/independent.json"
printf '%s  %s\n' "$(jq -er .reconciled_sha256 "$u/evidence/independent.json")" "$r/independent.json" | sha256sum --strict -c -
```
