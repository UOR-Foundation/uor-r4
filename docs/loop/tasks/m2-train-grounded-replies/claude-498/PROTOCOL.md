# claude-498 S0 protocol (frozen before the panel exists and before the scorer runs) [claude]

Model: Stage 2 `stage3.uorbfy04`, sha256 `c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a`. Tokenizer `a9fb13f7…` (full sha in `s0/src/main.rs`). Thresholds and definitions are in `ORDER.md`; this file records the build and the frozen panel.

1. `s0 gen TOKENIZER panel.json` builds the fresh panel deterministically from the fixed pools in `main.rs` (first three unused name pairs that share a final BPE token; first six unused single-BPE values).
2. The panel sha256 is added below in a commit pushed **before** `s0 score MODEL TOKENIZER panel.json SHA` is run.
3. One scoring run. The summary line carries the verdict computed by the rule in `ORDER.md`.

## Frozen panel
Generated once on Wick, 5 December 2026, by `s0 gen` (binary sha256 `6602d21290ba294e88d5e09ce5db573a0660458902fdec3fc1b4fe00426c5769`, source at `e2cbb9814e3bdfab94dba2187a46af63ddab2080`), tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

- File: `s0/panel.json`
- **Panel sha256: `8ce15f33773d620ced7c13bf5443c27f45c52a33552ebc7d89f2991a92c4a39f`**
- Names (three pairs): Marcella / Rosella, Gabriella / Isabella, Ravenna / Lorenza
- Values (one pair per article): sword / spear, sack / bowl, bench / desk

The scorer is run once with this sha after this commit is pushed.
