# Third-period lookup

The diagnostic branches at the actual pass-local `JobCarry::needs_restore` decision, after the carried third-job period has been emitted and its global integer history updated. All five policies use the verified original job witness, prior home rebase and release, form 1223 carry, selective retry, same prompt and addresses, and the unchanged D11. The first pass and any returned retry each have their own carry lifecycle and can reach the boundary once. The original query is observed through the native answer resolver and ladder using separate miss accounting. Only the selected query can advance state or affect retry.

| Policy | Query at restore |
|---|---|
| `native` | Original promoted form list and neutral eligibility |
| `stored-nothing` | Original promoted forms, EOS-only remaining-state eligibility |
| `stored-home` | Explicit existing home form 1553, ordinary row eligibility |
| `populated-nothing` | Same nothing query with both temporary control rows available |
| `populated-home` | Same home query with both temporary control rows available |

Home form 1553 can be selected for this one query even when the original promoted list lacks it. Both populated policies use the same row candidates with minimum qualified support, own-row history, tail and empty-pass key. The EOS token entry uses the first non-home carrier in the original list, and the home opener entry uses form 1553. Existing rows at those keys take precedence and are logged as collisions. The regular read order, eligibility, standing, fallback and emission resolve each state query. The overlay exists only within this lookup and supplies no successor row. The next step uses the unchanged native generator and its normal state transition from the token that actually won.

Input has the exact strict #4150 dispatch shape and no experiment class. Pair labels and correct/swapped selections belong to grading. Output preserves all prior fields and adds `third_period` on each pass. It is null when the pass never attempts restore. An attempt records both query traces, with `state_lookup` null in native, and `job_carry.restore_lookup` remains the actual query. Each trace includes effective form ids, actual packed global history, own/tail/shared rows, slot eligibility, winning row and token, and fallback outcome. The event separately records original and actual token/source and the placements, including whether the promoted list originally contained the home form. The following raw step or exhaustion is in the same pass record.

## Replay on Wick

Use a private copy of sealed `20261121-codex-source-witness/source`. Put this package at `docs/labs/question-causal-state/third-period-lookup` within each source copy. The program enforces D11 SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` and the original question reader digest.

```sh
p=docs/labs/question-causal-state/third-period-lookup
patch --fuzz=0 -p1 < "$p/native.patch"
export CARGO_TARGET_DIR="$OWNED_RUN/target"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml third_period_controls -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
for policy in native stored-nothing stored-home populated-nothing populated-home; do
  "$CARGO_TARGET_DIR/release/third-period-trace" "$D11" "$policy" "$SEALED_INPUT" > "$OWNED_RUN/$policy.json"
done
```

The finite fixture uses the actual carry, restored cursor and packed global history. It checks the original winner, stored winners, absence and non-EOS rejection with native fallback, matched populated row selection, occupied-key preservation, no attempt when the cap ends at the period and an ordinary read after the supplied home opener. Historical parity compares native output with predecessor verified output after deleting only the new `third_period` field. The independent source rebuild uses the same patch on a separate clean predecessor copy and compares full output bytes.
