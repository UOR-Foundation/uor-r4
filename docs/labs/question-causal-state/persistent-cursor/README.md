# Persistent cursor diagnostic

This isolated Wick instrument runs the frozen order-free D11 integer reader. It uses the stock writer's form lookup, proposal, retry and stopping code. Every substituted source and token feeds the normal native cursor, history and reply updates at the point a stock proposal exists. The checkpoint, reader tables and training path are fixed.

## Build and run

Use a private full copy of the original Wick snapshot at `/mnt/plexpool/uor-r4-corpus/runs/20261121-orderfree-trunk/integrated-client-v1/source`, inherited from source revision `6b6e28cb88829a7944467ebc7bfeddc57e8f4f26`. The original `crates/uor-r4-discrete/src/conjunction.rs` SHA-256 is `d0bfd18f2ca06cb24a5f105b258a3d3a4d1d978077eedeb2036a11b9bf965b84`. Put this package at `docs/labs/question-causal-state/persistent-cursor` in the copy. From its source root, with `OWNED_RUN` pointing to a new run directory and `ARTIFACT` pointing to the frozen `codex-reader/order-free-seed1.d11`:

```sh
p=docs/labs/question-causal-state/persistent-cursor
cp "$p/persistent_cursor_diagnostic.rs" crates/uor-r4-discrete/src/
patch -p1 < "$p/native.patch"
CARGO_TARGET_DIR="$OWNED_RUN/target" cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
CARGO_TARGET_DIR="$OWNED_RUN/target" cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
"$OWNED_RUN/target/release/persistent-cursor-trace" "$ARTIFACT" predict writer-input.json > predictions.json
```

The executable checks the artifact SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` and reader SHA-256 `9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b`. The input is a JSON object with `job_form: 1223`, `home_form: 1553` and `rows`. Each row supplies `id`, `role` (`job` or `home`), `prompt`, and `ordinary_reply` from the actual client. Job rows supply zero-based `job_entry_start`, the original prompt address of the first value piece, including a separately tokenized separating space. Home rows omit it or set it to null. The ordinary reply is a replay assertion. Dispatch rejects unrecognized fields.

## Interventions

The canonical opener is the exact emitted prefix `[2997, 1541, 435]`, spelling ` Your job is` in the bound tokenizer. This was calibrated on historical replies before the fresh run. The first value slot is offset 3 in a pass with that prefix. It has one opportunity per pass. The experiment supplies the question role and, in two arms, a source address from the first user assertion. It supplies no value string, answer length, end address or EOS label to the writer.

| Arm | Native intervention |
| --- | --- |
| `promoted` | Put the supplied form first and preserve the other lexical forms in order. |
| `current` | Reproduce the prior control. On the first concrete reread of the carried prompt source, attempt its successor once per pass. |
| `entry` | At the value slot, substitute the supplied original address and then release. |
| `continuation` | At the value slot, latch the stock proposal's concrete original prompt occurrence, then advance one prompt address at each subsequent step. This variant carries no supplied address. |
| `combined` | At the value slot, substitute and latch the supplied original address, then advance as in continuation. |

All four experimental arms reduce to the promoted arm for home rows. In the new arms a stock EOS always wins. The diagnostic cannot create an opportunity after native proposal exhaustion or after the 48-token limit. Continuation emits period ID 16 then releases. Before substituting or latching it rejects addresses outside the original prompt, BOS, EOS, newline ID 201, and every token of any full User or Assistant marker ID sequence. Those are the protocol boundaries recognized by this diagnostic. It preserves the stock proposal and releases on an invalid candidate. Each retry starts again from the same prompt with fresh cursor state. The native cursor used for the next autoregressive step is distinct from the experimental active address, which can be null while the stock writer still carries a source.

## Trace and controls

Output is an array with `id`, `role`, `prompt`, `promoted_forms`, `lexical` and the five arms above. An arm's `reply`, `steps` and `empty_read_retry` describe its retained pass. The five diagnostic arms also include `passes` with every pass's `discarded`, `empty_read` mode, observed `missed` flag, `terminal` (`eos`, `cap`, or `exhausted`), full reply and full steps.

The stock 23-word proposal is `proposal_raw` and the written result is `raw`. Fields zero through 20 retain stock row and slot provenance. Fields 21 and 22 store the actual selected source address and token; `action` labels the diagnostic operation when it substitutes a concrete address. Wrapper checks resolve every original proposal and actual source against the prompt and generated prefix before emitting JSON. Each step gives stock source and token, native entering cursor, experimental active address before and after the step, attempted address, and actual source and token. The lexical assertion records the retained stock pass.

The finite controls cover a standalone space with identical token IDs at different source addresses, advance to differing successors, punctuation release, missing and non-prompt sources, mismatched openers, role marker and newline boundaries, native EOS, native exhaustion at the canonical slot, and the legacy one-shot. The independent original optimized observer is the unmodified `20261121-codex-form-ordinary/target/release/supplied-form-trace` at SHA-256 `eea3a233b2631d9ab3ce476622057e2aa2e2ad912eba1a9f92bd04b8bfefb210`. The earlier cursor instrument is `20261121-codex-cursor-advance/target/release/supplied-form-trace` at SHA-256 `ea6b766ccbb0723a120f7390d095c192d70cd5a69bc1db55b851756f6db15380`. The 65 historical retained lexical and promoted raw traces match the first observer. Their one-step current raw traces match the second. Historical home rows match promoted in every arm.
