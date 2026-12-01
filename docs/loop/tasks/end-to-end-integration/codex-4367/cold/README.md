# Ordinary cold first-opening verifier

Build with `cargo build --locked --release --manifest-path cold/Cargo.toml`. The Linux release build used the Ubuntu 24.04 CUDA 12.8.1 image without GPU access. Run the wrapper on Wick after retrieving and verifying the physical result packet. Supply the independently obtained hash of its `rows.jsonl` file.

```sh
bash cold.sh VERIFIER VERIFIER_SHA ORIGINAL_CLI TOKENIZER ACTIVE PROMPTS GPU_OUTPUT GPU_ROWS_SHA NEW_COLD_OUTPUT
```

The verifier pins the registered prompts, original CLI and bundle inputs and checks all eight physical rows before invoking the CLI. The bundle manifest is generated deterministically and checked against its frozen SHA-256. Each ordinary process receives one five-message causal conversation, the original tokenizer and the active step-3334 checkpoint. The cap is one emitted content token. An opening EOS instead produces empty stdout and a trace that records the EOS ID.

The complete trace prefix and its little-endian token hash must agree with the registered prompt and physical row. The trace must also record the exact physical opening ID and correct stop reason. Stdout must match the exact decoded bytes from the pinned tokenizer. The fresh output directory preserves each conversation, stdout, stderr and trace and records their relevant hashes in `report.json` after all eight checks. Keep this directory private.
