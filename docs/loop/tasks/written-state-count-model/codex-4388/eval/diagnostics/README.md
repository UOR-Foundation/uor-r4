# Historical first-error diagnostics

Run on Wick after the released 4388 score has completed and its member ledger has verified. This standalone reader binds the score completion and its row trace ledger to independently recorded hashes. It authenticates the historical reference tape, checks each count trace against its released grade, and emits aggregate JSON. Keep the individual references and traces in Wick custody.

```sh
unit=docs/loop/tasks/written-state-count-model/codex-4388/eval/diagnostics
CARGO_TARGET_DIR="$wick_root/diagnostics-target" cargo test --locked --release --manifest-path "$unit/Cargo.toml"
CARGO_TARGET_DIR="$wick_root/diagnostics-target" cargo build --locked --release --manifest-path "$unit/Cargo.toml"
history=/mnt/plexpool/uor-r4-corpus/runs/20261129-codex-4386-historical.ouoXDWmn
umask 077
"$wick_root/diagnostics-target/release/v4-matched-count-diagnostics" \
    "$wick_root/score" "$trusted_score_complete_sha" \
    "$wick_root/score.members.sha256" "$trusted_score_members_sha" \
    "$history/custody/held.jsonl" > "$wick_root/diagnostics.json"
```

The paired comparison partitions both-error cases by whether count diverged earlier, later, or at the same zero-based offset. Cases with an exact arm have separate counts. Each arm reports its first-error offset histogram and wrong emitted original-ID histogram at offset zero. Missing emissions remain separate from numeric IDs. Reference lengths include EOS. An emitted wrong EOS participates in the count depth/support histogram. A miss or cap without an emitted ID has no suffix decision to count. Exact replies have no first error. The output contains no row IDs, plaintext, per-row traces, or candidate ranks.
