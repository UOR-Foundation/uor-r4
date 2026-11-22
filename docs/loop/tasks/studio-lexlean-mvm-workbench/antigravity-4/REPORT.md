# REPORT for Decision D90 and Qwen3-0.6B Foundry Webharness LoRA pre-registration

Lab: antigravity. Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (#3939).

## What did not work

- Not a retry of a failed build or training run; this PR records owner decisions received at `2026-11-22T21:39:18Z` and pre-registers the Phase 2 GPU LoRA + `UORR4V13` compilation run (`PREP.md`) before renting any Vast.ai pod.
- Caught and resolved two governance/record issues during pre-merge review:
  1. The interactive owner prompt referred to "D88" before checking [DECISIONS.md](../../../../integration/DECISIONS.md), where `D88` and `D89` were already assigned on `2026-11-16`; recorded cleanly as **D90** in the 6-column post-charter decision table (`Decisions after the charter (from D43)`) with explicit cross-reference.
  2. The pre-existing summary counter in [changes.md](../../../../rules/changes.md) was stale at `9` while `origin/main` already carried `20` dated `## ` entries; updated the counter accurately to `21` (entry `#21`).
  3. Non-author review of initial `PREP.md` (`8d05e94a`) flagged missing compiled-`UORR4V13` end-to-end `val.jsonl` evaluation, unpinned HuggingFace/lexlean commits & RNG seeds, an algorithmic Chat rubric replacement, and explicit `--count 1` on `uor-pod up`; all four were resolved in the revised `PREP.md`.

## What changed

- **[DECISIONS.md](../../../../integration/DECISIONS.md):** Added full 6-column table row `D90` (`2026-11-22`) under `Decisions after the charter (from D43)`, scoped strictly to `web/studio/` + `Casey-allard/lexlean-r4@weights-v13-qwen3-0.6b-foundry` (Charter `§3.2/§3.3/§3.4/§3.7/§3.10`), leaving `crates/**` and native M1–M8 training/serving quarantined under Charter §3.
- **[changes.md](../../../../rules/changes.md):** Added dated Charter change-log Entry `#21` (`22 November 2026`) quoting all three verbatim owner answers (`2026-11-22T21:39:18Z`) and updated the stale summary entry counter (`9` -> `21`).
- **[PLAN.md](../../../../../PLAN.md):** Updated the `2026-11-22` open owner-direction row (`studio-lexlean-mvm-workbench`) with the D90 two-stage overhaul sequence while keeping `src-tauri/` desktop work on hold.
- **[PREP.md](PREP.md):** Pre-registered the single-GPU (`--count 1`) Vast.ai `Qwen/Qwen3-0.6B` (`c1899de289a04d12100db370d81485cdf75e47ca`) Foundry webharness LoRA fine-tune (`DATA_SEED=20261122`, `TRAIN_SEED=42`), measured untuned baseline (`baseline_eval.json`), `UORR4V13` + Stitch XOR 2-of-3 compilation (`gpu/recompile_holo_v13.rs`), and end-to-end compiled `UORR4V13` evaluation (`foundry_v13_eval.json`) over `val.jsonl` (`N >= 400`).

## Measurements

- Pre-registration documentation & owner-decision PR only; baseline, BF16 LoRA, and compiled `UORR4V13` + Stitch pack measurements (`baseline_eval.json`, `lora_eval.json`, `foundry_v13_receipt.json`, `foundry_v13_eval.json`) will be produced in Phase 2 after PR A passes non-author `FIT` + exact-head review and merges to `main`.

## Checks run at the head

- Re-running `uor-harness check --staged`, `cargo run -q --locked -p xtask -- links`, `cargo run -q --locked -p uor-r4-claim-wording -- .`, `uor-harness ratchet d23/d25/d32`, and `uor-harness loop pr-check --base origin/main --head HEAD --local` after committing fixes; will record exact final outputs before merge.

## Skills used

- None outside standard harness / git workflow.

## Still open

- Re-run fresh-context non-author `FIT` + exact-head adversarial review on updated PR #4175 (`PREP.md`), record `TEST FITNESS: FIT` on `PREP.md` if cleared (and confirm final exact-head approval + CI green), merge via `uor-harness loop queue`, then execute Phase 2 GPU LoRA + `UORR4V13` pack publishing on Vast.ai.

## Plain summary

Recorded Owner Decision **D90** (`2026-11-22T21:39:18Z`) as row `D90` in `DECISIONS.md` and Entry `#21` in `changes.md` (correcting the stale pre-existing `9` counter to `21`), authorizing a temporary Studio-only (`web/studio/`) Charter §3 exemption for Foundry-tuned `Qwen/Qwen3-0.6B` (`UORR4V13`), `afflom/stitch` Linux 6.18.7 (`v86` + 9p + Stitch networking + secondary `uor-r4-mvm`), and vault-sealed browser-native GitHub REST/Git-Data integration while keeping `crates/**` §3-quarantined and `src-tauri/` on hold. Also tightened `PREP.md` with pinned base SHAs, fixed seeds, baseline eval, deterministic Chat rubric, `--count 1`, and mandatory end-to-end evaluation of the compiled `UORR4V13` runtime on `val.jsonl`.
