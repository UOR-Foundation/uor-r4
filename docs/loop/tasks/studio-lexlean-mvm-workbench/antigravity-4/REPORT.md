# REPORT for Decision D90 and Qwen3-0.6B Foundry Webharness LoRA pre-registration

Lab: antigravity. Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (#3939).

## What did not work

- Not a retry of a failed build or training run; this PR records owner decisions received at `2026-11-22T21:39:18Z` and pre-registers the Phase 2 GPU LoRA + `UORR4V13` compilation run (`PREP.md`) before renting any Vast.ai pod.
- Caught and resolved a sequential numbering conflict before writing records: the interactive owner prompt referred to "D88" before checking [DECISIONS.md](../../../../integration/DECISIONS.md), where `D88` and `D89` had already been assigned on `2026-11-16`; recorded cleanly as **D90** with explicit cross-reference to the prompt wording.

## What changed

- **[DECISIONS.md](../../../../integration/DECISIONS.md):** Appended `D90 — Studio-only external Qwen3 Foundry LoRA and real Linux GitHub Stitch runtime`, scoped strictly to `web/studio/` + `Casey-allard/lexlean-r4@weights-v13-qwen3-0.6b-foundry`, leaving `crates/**` and native M1–M8 training/serving quarantined under Charter §3.
- **[changes.md](../../../../rules/changes.md):** Added dated Charter change-log Entry #10 (`22 November 2026`) quoting all three verbatim owner answers (`2026-11-22T21:39:18Z`) and updated the summary entry counter (`9` -> `10`).
- **[PLAN.md](../../../../../PLAN.md):** Updated the `2026-11-22` open owner-direction row (`studio-lexlean-mvm-workbench`) with the D90 two-stage overhaul sequence while keeping `src-tauri/` desktop work on hold.
- **[PREP.md](PREP.md):** Pre-registered the Vast.ai `Qwen/Qwen3-0.6B` Foundry webharness LoRA fine-tune and `UORR4V13` + Stitch XOR 2-of-3 compilation run (`float_ops == 0`, held-out `<tool_call>` JSON schema validity `>= 90%`, Chat-mode pass `>= 95%`, `UORR4V13` `top-1 >= 90%`, `mean KL <= 0.08`, bundle `<= 48 MiB`).

## Measurements

- Pre-registration documentation & owner-decision PR only; GPU training and shard compilation metrics (`lora_eval.json`, `foundry_v13_receipt.json`) will be produced in Phase 2 after PR A passes non-author `FIT` + exact-head review and merges to `main`.

## Checks run at the head

- `uor-harness check --staged`: passed (`0` errors, `0` warnings)
- `cargo run -q --locked -p xtask -- links`: `0` broken links across PR A touched files (`DECISIONS.md`, `changes.md`, `PLAN.md`, `ORDER.md`, `PREP.md`, `REPORT.md`)
- `cargo run -q --locked -p uor-r4-claim-wording -- .`: passed
- `uor-harness ratchet d23` / `d25` / `d32`: passed (`4451` / `93` / `31`, unchanged from baseline)
- `uor-harness loop pr-check --base origin/main --head HEAD --local`: run after final commit and re-run after non-author `FIT` update before queue.

## Skills used

- None outside standard harness / git workflow.

## Still open

- Complete non-author `FIT` + exact-head adversarial review on PR A, merge via `uor-harness loop queue`, then execute Phase 2 GPU LoRA + `UORR4V13` pack publishing on Vast.ai under `PREP.md`.

## Plain summary

Recorded Owner Decision **D90** (`2026-11-22T21:39:18Z`) authorizing a temporary Studio-only (`web/studio/`) Charter §3 exemption to fine-tune and serve external quantized `Qwen/Qwen3-0.6B` (`UORR4V13` + Stitch shards on `Casey-allard/lexlean-r4`), boot `afflom/stitch` Linux 6.18.7 (`v86` + 9p + Stitch networking, keeping `uor-r4-mvm` RV64IMAC secondary), and wire real browser-native GitHub REST/Git-Data API integration via ChaCha20-Poly1305 vault-sealed PAT, while keeping `crates/**` strictly §3-quarantined and `src-tauri/` on hold. Also wrote the Charter §4.5 pre-registration sheet (`PREP.md`) ahead of Phase 2 GPU compute.
