# claude-498 S0 protocol (frozen before the panel exists and before the scorer runs) [claude]

Model: Stage 2 `stage3.uorbfy04`, sha256 `c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a`. Tokenizer `a9fb13f7…` (full sha in `s0/src/main.rs`). Thresholds and definitions are in `ORDER.md`; this file records the build and the frozen panel.

1. `s0 gen TOKENIZER panel.json` builds the fresh panel deterministically from the fixed pools in `main.rs` (first three unused name pairs that share a final BPE token; first six unused single-BPE values).
2. The panel sha256 is added below in a commit pushed **before** `s0 score MODEL TOKENIZER panel.json SHA` is run.
3. One scoring run. The summary line carries the verdict computed by the rule in `ORDER.md`.

## Frozen panel
_(filled in after step 1, before step 3)_
