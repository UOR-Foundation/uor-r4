# PREP for D90 Qwen3-0.6B Foundry Webharness LoRA and UORR4V13 Compilation

- Lab: antigravity
- Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (#3939)
- Owner decision: [D90](../../../../integration/DECISIONS.md#d90--studio-only-external-qwen3-foundry-lora-and-real-linux-github-stitch-runtime) (`2026-11-22T21:39:18Z`)
- Run: `d90-foundry-lora-v1`
- Scope boundary: Studio-only (`web/studio/` + external `Casey-allard/lexlean-r4@weights-v13-qwen3-0.6b-foundry`); `crates/**` and M1–M8 native training/serving remain strictly quarantined under Charter §3.

TEST FITNESS: PENDING — awaiting non-author review by fresh-context subagent

## Bar

Every gate below is evaluated on the held-out `val.jsonl` split (`N >= 400`), `lora_eval.json`, `foundry_v13_receipt.json`, and packed Stitch outputs (`manifest.json`, `manifest.stitch.json`) before teardown or publishing:

1. **Pure-integer runtime parity (`float_ops == 0`):** `foundry_v13_receipt.json` reports `float_ops == 0` in the compiled `UORR4V13` runtime execution.
2. **Held-out `<tool_call>` JSON schema validity (`>= 90%`):** Across all tool-use validation episodes in `val.jsonl`, at least `90%` of model responses emit valid parseable `<tool_call>{"name": ..., "arguments": ...}</tool_call>` JSON (or `<prism-write>` workspace file edits where requested) conforming to Foundry's declared tool registry (`workspace_*`, `linux_exec`, `mvm_exec`, `github_*`, `prismpm_*`, `lexlean_*`, `standards_lookup`, `stitch_*`).
3. **Held-out natural Chat mode pass rate (`>= 95%`):** Across conversational Studio Home Chat-mode episodes in `val.jsonl` (without a build/tool request), at least `95%` produce non-empty, non-looping, coherent natural-language replies without spurious `<tool_call>` hallucinations.
4. **Quantized `UORR4V13` teacher parity (`top-1 >= 90%`, `mean KL <= 0.08`):** `gpu/recompile_holo_v13.rs` running on merged `Qwen/Qwen3-0.6B` BF16 safetensors achieves `top-1 >= 90%` agreement and `mean KL <= 0.08` against the merged BF16 reference on the verification slice (`>= 512` positions).
5. **Stitch XOR 2-of-3 pack integrity:** Every `pack_XX.pack` bundle is `<= 50,331,648` B (`48 MiB`), all pack SHA-256 digests match `manifest.json` (`uor-r4.holo-pieces/1`), all XOR 2-of-3 parity groups match `manifest.stitch.json` (`stitch/xor-2-of-3/1`) and reconstruct dropped pieces identically, and `container_sha256` matches across both manifests and `foundry_v13_receipt.json`.

## Base artifact

- **Pretrained BF16 model:** `Qwen/Qwen3-0.6B` (HuggingFace) fine-tuned with PEFT LoRA (`r=16`, `lora_alpha=32`) and merged via `merge_and_unload()`.
- **Reference compiler & shard format:** `Casey-allard/lexlean-r4` (`gpu/recompile_holo_v13.rs`, `holo_geometric_runtime.rs`, and reference manifest schema at branch `weights-v13-qwen3-0.6b` commit `081cb4f9c`).
- **Workspace baseline:** `UOR-Foundation/uor-r4` PR A (`antigravity/d90-studio-overhaul` from `main` `3c01e23fd`), with zero changes under `crates/**`.

## Data split

- Deterministic seed-fixed generator `generate_foundry_sft.py` emits ChatML episodes with disjoint path, identifier, repo, file, command, theorem, standard, and prompt phrasing sets between `train` and `val`:
  - **`train.jsonl`:** `~6,400` synthetic ChatML episodes covering natural Home Chat mode, Studio workspace read/write/`<prism-write>` edits, Linux 6.18.7 (`linux_exec`) and RV64IMAC (`mvm_exec`) command/diagnostic loops, GitHub repository/branch/commit/pull/push workflows, PrismPM capsule workflows, LexLean `.lex.tex` modeling/checking/verification workflows, UOR standards lookup, Stitch peer/fetch networking, and multi-hop `<tool_call>` -> `<tool_response>` recovery.
  - **`val.jsonl`:** `>= 400` held-out ChatML episodes stratified across all tool domains (`~320`) and pure Chat-mode turns (`~80`), asserted to have `0` prompt-hash overlap with `train.jsonl`.

## Steps

1. Run `bash scripts/pod/uor-pod status`; provision one GPU pod via `uor-pod up --lab antigravity --session d90-foundry-lora --purpose "D90 Qwen3-0.6B Foundry webharness LoRA + UORR4V13 recompile" --hours 2` and `uor-pod lease` it exclusively. Copy ZERO tokens, PATs, or credentials to the pod (Charter §3.13).
2. Clone public `https://github.com/Casey-allard/lexlean-r4.git` on the pod and verify GPU/Python/Rust toolchains.
3. Generate `train.jsonl` and `val.jsonl` locally or on the pod (`0` train/val overlap verified by hash check).
4. Run LoRA training (`train_foundry_lora.py`, BF16 `Qwen/Qwen3-0.6B`, LoRA `r=16`, `alpha=32`, assistant-turn loss masking), evaluate held-out `val.jsonl` (`lora_eval.json`), and merge LoRA weights into clean BF16 safetensors.
5. Run `gpu/recompile_holo_v13.rs` on the merged safetensors to compile `UORR4V13` pieces, compute XOR 2-of-3 parity pieces, pack `<= 48 MiB` `pack_XX.pack` bundles, write `manifest.json`, `manifest.stitch.json`, and `foundry_v13_receipt.json`, and assert all 5 Bar checks pass.
6. Copy `v13_pieces_foundry/`, `foundry_v13_receipt.json`, `lora_eval.json`, and training receipts off the pod to `/Users/casey.allard/uor-r4/local/antigravity/d90-foundry-lora/`; immediately release the lease and run `uor-pod down <POD>`, then confirm `0` running pods in `uor-pod status`.
7. From the laptop only, push orphan branch `weights-v13-qwen3-0.6b-foundry` to `https://github.com/Casey-allard/lexlean-r4.git` and verify HTTP `200` on `manifest.json`, `manifest.stitch.json`, and `pack_00.pack`.

## Stop rule

- **Stop on regression or budget:** Pause and inspect (never leave an idle pod billing) if `val.jsonl` loss rises over two consecutive evaluations, if held-out `<tool_call>` JSON schema validity is `< 90%`, if `recompile_holo_v13.rs` fails `float_ops == 0`, `top-1 >= 90%`, or `mean KL <= 0.08`, or if spend approaches `$3.00` / `2h`. Allow at most one bounded SFT/LR or calibration retry inside the `$3.00` ceiling; on a second failure, tear down the pod (`uor-pod down`) and hand back via `enter_plan_mode`.
- **What pass unlocks:** Proceeding via `enter_plan_mode` to plan Phases 3–5 (porting `lexlean-r4` WASM runtime and pinned `weights-v13-qwen3-0.6b-foundry` shards into `web/studio/`, wiring `afflom/stitch` Linux 6.18.7 `v86` + Stitch WebRTC/`afflom/me` + ChaCha20-Poly1305 GitHub vault + Chrome E2E + `gh-pages` `/studio/` publish).
- **What fail unlocks:** Preserves clean `main` (`web/studio/` unchanged) and triggers an investigation/re-plan via `enter_plan_mode` before any UI integration or further GPU spend.

## Cost

- **Target hardware:** `1× RTX 5090` (`~$0.56/h`) or `1× RTX 4090` (`~$0.87/h`) through `scripts/pod/uor-pod` (strictly inside the `4` pod / `$8.00/h` fleet cap).
- **Budget cap:** Hard ceiling `2.0 hours` wall clock and `<= $3.00` total spend; expected run time `25–45 minutes` (`~$0.30–$0.70`). Tear down immediately after SCP copy.

## Minimum test power

- `val.jsonl` contains `N >= 400` held-out episodes (`~320` tool-use + `~80` Chat-mode), providing `<= 2.5 percentage point` binomial standard error (worst case at `0.5`) and `95%` Wilson CI half-width `<= 3.1 pp` around the `90%` bar (`>= 360/400` total or domain-stratified equivalent), decisively distinguishing Foundry-adapted `UORR4V13` tool calling from untuned baseline.
- `recompile_holo_v13.rs` parity verification spans `>= 512` token positions so mean KL (`<= 0.08`) and top-1 agreement (`>= 90%`) detect quantization drift before shipping shards.

## Fitness review

TEST FITNESS: PENDING — awaiting non-author review by fresh-context subagent
