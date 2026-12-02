# Value-complete cursor diagnostic

This Wick-only instrument adds a one-decision completion bit to the previous persistent job-copy diagnostic. The D11, forms, user entry address, native lookup operations, and ordinary reader are fixed. The patch applies to a private copy of the original Wick source. The checked-in product source is untouched.

## Native decision

The combined copy acquires the original prompt address at the calibrated opener `[2997, 1541, 435]` and advances one original address per generated token. A successfully written period (ID 16) from that copy arms completion whether copied at entry or on continuation. The period is written with its actual copied address. The native aggregate history receives the same address and token as before. A native proposal of EOS always wins over copy. An incidental period, copy boundary, invalid address, or absence of a proposal does not arm completion.

| Arm | Decision after the copied period |
| --- | --- |
| Baseline | Use the actual carried period address in the old combined writer. |
| Signal | Pass a null cursor to the native place and answer lookup for this decision. Use the unchanged prompt and history. The prior period still has its actual source in history. Use the resulting native proposal or exhaustion. The decision produces the cursor for any following step in the usual way. |
| Forced | Look up with the original period address as in baseline. If a non-EOS proposal exists, substitute native EOS with no source at the point of emission. Retain an already native EOS and its source. |

At cap there is no following decision. On native exhaustion the consumed release decision is recorded with no emitted step. The existing first-pass missed-read rule governs the retry for all arms, including when the discarded first pass reached EOS or consumed completion. Every pass starts with fresh completion state.

## Replay

Use a private copy of `/mnt/plexpool/uor-r4-corpus/runs/20261121-orderfree-trunk/integrated-client-v1/source` at source revision `6b6e28cb88829a7944467ebc7bfeddc57e8f4f26`. Before applying the patch verify that `crates/uor-r4-discrete/src/conjunction.rs` hashes to `d0bfd18f2ca06cb24a5f105b258a3d3a4d1d978077eedeb2036a11b9bf965b84`. Place this directory under `docs/labs/question-causal-state/release-cursor` in the copy and build from the private source root.

```sh
p=docs/labs/question-causal-state/release-cursor
cp "$p/persistent_cursor_diagnostic.rs" crates/uor-r4-discrete/src/
patch -p1 < "$p/native.patch"
CARGO_TARGET_DIR="$OWNED_RUN/target" cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
CARGO_TARGET_DIR="$OWNED_RUN/target" cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
"$OWNED_RUN/target/release/release-cursor-trace" "$ARTIFACT" predict writer-input.json > predictions.json
jq --slurpfile previous previous-predictions.json -f "$p/verify-baseline.jq" predictions.json
```

The command also accepts `replay-baseline` in place of `predict` to produce only the baseline arm. For full historical replay, use the previous packet from `20261121-codex-persistent-cursor/fixture/historical-writer-input.json` or `20261121-codex-persistent-cursor/paired/writer-input.json`. Recreate the preceding result with `20261121-codex-persistent-cursor/target/release/persistent-cursor-trace` (SHA-256 `7766491649581a3dd509552dfd0e5e482595d618a9fbf8f0d88534cdca48f`), using the same `predict` arguments.

The CLI binds the D11 SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` and reader SHA-256 `9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b`. The input object allows only `job_form`, `home_form`, and `rows`. The forms are fixed at 1223 and 1553. A row allows only `id`, `role`, `prompt`, `ordinary_reply`, and `job_entry_start`. The ordinary reply is a stock-reader assertion. Only the supplied original address enters the copy mechanism on job rows. Home rows must omit that address or set it to null and all three arms use form promotion alone.

The output provides `id`, `prompt` and arm objects `baseline`, `signal`, and `forced`. Each arm includes the retained `reply`, retained `steps`, `empty_read_retry`, and all `passes`. Each step records both proposal and emitted words, the carried cursor when the decision entered, and the effective lookup cursor. Native proposal fields 14, 15, 21 and 22 respectively give lookup cursor, token ahead, proposal source, and proposal token. Emitted words 21 and 22 give the actual source and token. `release_armed` identifies the copy event; `release_pending` identifies the decision after it. `release_consumed` marks that decision for the signal and forced arms, including exhaustion. Passes record `exhaustion` and any `release_pending_at_end`. The baseline check projects away only the new trace fields, then compares IDs, prompts, both passes, raw words, proposal words, and all other previous fields.
