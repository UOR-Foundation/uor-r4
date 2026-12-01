# Cold role replay of the two finite checkouts

The committed message contains one synthetic user turn, “Hello.” The separate token utility binds the original tokenizer, uses `literal_roles_v2` directly and encodes the assistant prefix to derive the input IDs. It also decodes a single emitted token to its raw stdout bytes. The script checks the independently derived input against the registered token array and its little-endian digest before calling the ordinary client.

Build `tokens.rs` against an existing locked release build of the repository's `uor-r4-tokenizer` library. On Wick the standalone helper reused the verified #4367 tokenizer rlib, SHA-256 `fdbf07190ac1a6fb39172add1ee29e817b9b73cd37f9edfc10b906d6dd0f2f8b`, and rustc 1.97.1. Preserve the selected rlib and dependency directory when reproducing the tool.

```sh
rustc --edition 2024 -O tokens.rs -L dependency="$TOKENIZER_DEPS" \
  --extern uor_r4_tokenizer="$TOKENIZER_RLIB" -o cold-tokens
bash verify.sh ORIGINAL_CLI TOKENIZER COLD_TOKENS CHECKPOINT_DIR GPU_READBACK GPU_READBACK_SHA NEW_COLD_DIR
```

Use the separate physical `verify-export` receipt and its independently obtained hash. Both exported checkpoint files must match the prior step-3334 hashes. The verifier checks the GPU receipt's artifact, prompt, cap, and token linkage before launching a fresh pinned `uor-chat` for each arm. It checks each manifest hash, full prefix trace, first emitted ID, cap or EOS stop and exact stdout bytes. It seals the raw traces, stdout, stderr and summary in the fresh output directory. This is a fixed client-loading and emission test.
