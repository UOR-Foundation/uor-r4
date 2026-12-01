# Pre-Run Review & Go Decision (`antigravity-7`)

- **Lab:** `antigravity`
- **Date:** 2026-11-28
- **Roadmap Item:** `end-to-end-integration` (References `#4064`, `#2030`)
- **Decision:** **GO** — authorized under `CHARTER.md` §5.1 / §5.10 after whole-project pre-run review and non-author `TEST FITNESS: FIT` (`FIT.md`, subagent `ced57ecd`).

## Pre-Run Checklist

1. **Whole-project chain:** Directly addresses every structural bottleneck quantified in `antigravity-6` (`9e36f3eb8`) X-ray and `codex-4360`/`4361`/`4363`: shared-`b_in` `4x` bilinear `ReGLU` FFN (`-25%` butterflies/layer), `8`-head subspace sparse PKM (`32` top-4 reads/layer, `±512` init, `no_wd` keys), untied `readout_emb` + dual residual `head_proj_{coarse,fine}` + `no_wd` `coarse_centroids`, `8`-tap causal shift-mix, carry-preserving `seq_len=512` streaming on `200M` unique `TRAIN` tokens + `50M` `4x`-EOS answer-only SFT, equal-budget width-vs-depth comparison (`Arm 1: D=512 L=10 20.40 MB` vs `Arm 2: D=1024 L=6 21.73 MB`).
2. **Tools & inputs verified:**
   - `uor-r4-native-vector`: `66/66` tests PASS, `0` clippy warnings, `wasm32-unknown-unknown` PASS, `check_no_softmax.py` & `check_no_matmul.py` PASS.
   - `butterfly-v4`: `16/16` host tests PASS, `0` clippy warnings; local Apple M1 `ButterflyV4Prepared` verified at `1,258 tok/s` (Arm 1, `0` diffs) and `1,071 tok/s` (Arm 2, `0` diffs) — both clear `>= 1,000 tok/s`.
   - Corpus pinned on Wick ZFS (`/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus/{train.tokens.u16,train.mask.u8,dev-tune.*,id-bytes.u8}`) + local `heldout.u16`, `tokenizer.json`, `m2-fresh256` (`dev-test.*` NEVER copied or opened).
3. **What pass / fail unlock:** Pre-registered in `SHEET.md` §4 (`(a)` instrument repair, `(b)` Gate 2 + sealed `DEV-test`, `(c)` `737.5M` `TRAIN` scale on winning arm, `(d)` winning width/depth lock + targeted scaling/refinement, `(e)` pivot note & X-ray).
4. **Non-author FIT:** **`TEST FITNESS: FIT`** (`FIT.md`, `10/10` SHA-256 matched).
5. **Compute lease & caps:** `2 × RTX 5090` Vast.ai pod (`<= $2.50/h`, within global `<= 4` pods and `<= $8.00/h` cap), `4`-hour lease renewed every `<= 25 min`, archived to Wick ZFS (`receipts.sha256 OK`), and torn down immediately upon completion (`L-004`).
