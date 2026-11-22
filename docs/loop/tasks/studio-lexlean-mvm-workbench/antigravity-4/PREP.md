# PREP for D90 Qwen3-0.6B Foundry Webharness LoRA and UORR4V13 Compilation

- Lab: antigravity
- Item: [studio-lexlean-mvm-workbench](../../../../roadmap/items/studio-lexlean-mvm-workbench.md) (#3939)
- Owner decision: [D90](../../../../integration/DECISIONS.md#decisions-after-the-charter-from-d43) (`2026-11-22T21:39:18Z`)
- Run: `d90-foundry-lora-v1`
- Scope boundary: Studio-only (`web/studio/` + external `Casey-allard/lexlean-r4@weights-v13-qwen3-0.6b-foundry`); `crates/**` and M1–M8 native training/serving remain strictly quarantined under Charter §3.

## Bar

Every gate below is evaluated on the held-out `val.jsonl` split (`N >= 400`), BOTH in BF16 merged eval (`lora_eval.json`) AND directly through the **compiled `UORR4V13` pure-integer runtime** (`foundry_v13_eval.json`, executing `holo_geometric_runtime.rs`), alongside `baseline_eval.json`, `foundry_v13_receipt.json`, `manifest.json`, and `manifest.stitch.json` before pod teardown or shard publishing:

1. **Zero floating-point ops in compiled serving (`float_ops == 0`):** Both `foundry_v13_receipt.json` and `foundry_v13_eval.json` report `float_ops == 0` across all compiled `UORR4V13` forward/generation steps.
2. **Held-out `<tool_call>` / `<prism-write>` schema validity (`>= 90%` on both BF16 `lora_eval.json` and compiled `UORR4V13` `foundry_v13_eval.json`):** Across all tool-use validation episodes (`N_tool >= 320`), at least `90%` emit well-formed `<tool_call>{"name": ..., "arguments": ...}</tool_call>` JSON whose `name` is in Foundry's declared tool registry (`workspace_read`, `workspace_write`, `workspace_list`, `linux_exec`, `mvm_exec`, `github_status`, `github_list_repos`, `github_clone`, `github_pull`, `github_push`, `prismpm_verify`, `lexlean_check`, `lexlean_verify`, `standards_lookup`, `stitch_fetch`, `stitch_peer_status`) and whose `arguments` match the per-tool JSON schema (required keys present with valid JSON types), OR valid non-empty `<prism-write file_path="...">...</prism-write>` blocks when workspace code editing is requested.
3. **Held-out deterministic Chat mode pass rate (`>= 95%` on both BF16 `lora_eval.json` and compiled `UORR4V13` `foundry_v13_eval.json`, zero neural graders per D28 / §3.10):** Across all pure-Chat Home validation episodes (`N_chat >= 80`), an emission passes if and only if ALL four deterministic checks hold:
   - Non-empty valid UTF-8 text of `20..=512` generated tokens and `>= 40` non-whitespace characters, zero `\uFFFD` replacement chars, ending on EOS or terminal sentence punctuation (`.`, `!`, `?`, `` ` ``).
   - Zero spurious `<tool_call>`, `</tool_call>`, or `<prism-write>` tags on non-tool Chat prompts.
   - Non-looping bound: maximum count of any identical whitespace-delimited 4-word n-gram `<= 2`, and distinct 4-gram ratio `unique_4grams / max(total_4grams, 1) >= 0.55`.
   - Deterministic topic grounding: case-folded response contains at least `1` ground-truth domain anchor from `episode.expected_keywords` attached to that row of `val.jsonl`.
4. **Quantized `UORR4V13` teacher parity (`top-1 >= 90%`, `mean KL <= 0.08`):** `gpu/recompile_holo_v13.rs` running on merged `Qwen/Qwen3-0.6B` BF16 safetensors achieves `top-1 >= 90%` agreement and `mean KL <= 0.08` against the merged BF16 teacher over the first `>= 512` assistant-and-context token positions drawn deterministically from a fixed stratified `16`-episode calibration-parity subset of `val.jsonl` (`12` tool-use + `4` Chat episodes, sorted by episode ID).
5. **Stitch XOR 2-of-3 pack integrity:** Every `pack_XX.pack` bundle is `<= 50,331,648` B (`48 MiB`), all pack SHA-256 digests match `manifest.json` (`uor-r4.holo-pieces/1`), EVERY XOR 2-of-3 parity group in `manifest.stitch.json` (`stitch/xor-2-of-3/1`, `group_index` `0..parity_groups-1`) passes a byte-exact single-piece drop-and-recover check, and `container_sha256` matches across `manifest.json`, `manifest.stitch.json`, `foundry_v13_receipt.json`, and `foundry_v13_eval.json`.

## Base artifact

- **Pretrained BF16 model:** `Qwen/Qwen3-0.6B` pinned at HuggingFace commit SHA `c1899de289a04d12100db370d81485cdf75e47ca`, fine-tuned with PEFT LoRA (`r=16`, `lora_alpha=32`) and merged via `merge_and_unload()`.
- **Reference compiler & shard format:** `Casey-allard/lexlean-r4` pinned at `main` SHA `e782e7bc83bc45ab1881b13c045d39592f4cca06` and reference shard layout `weights-v13-qwen3-0.6b` (`081cb4f9c`, containing `gpu/recompile_holo_v13.rs` and `holo_geometric_runtime.rs`).
- **Training & evaluation scripts:** Author-supplied local scripts at `/Users/casey.allard/uor-r4/local/antigravity/d90-foundry-lora/{generate_foundry_sft.py,train_foundry_lora.py,eval_foundry_v13.py}` (SHA-256 digests of each script logged verbatim into `lora_eval.json` and `foundry_v13_eval.json` at execution time), pinned with `DATA_SEED = 20261122`, `TRAIN_SEED = 42`, and `PYTORCH_DETERMINISTIC = 1`.
- **Workspace baseline:** `UOR-Foundation/uor-r4` PR A (`antigravity/d90-studio-overhaul` branched from `main` `3c01e23fd`), with zero changes under `crates/**`.

## Data split

- Deterministic seed-fixed generator `generate_foundry_sft.py` (`DATA_SEED = 20261122`) uses disjoint template banks, file paths, repo/branch identifiers, Linux command arguments, `.lex.tex` theorem names, standard IDs, and Stitch hosts between `train` and `val`:
  - **`train.jsonl`:** `~6,400` synthetic ChatML episodes covering natural Home Chat mode, Studio workspace read/write/`<prism-write>` edits, Linux 6.18.7 (`linux_exec`) and RV64IMAC (`mvm_exec`) command/diagnostic loops, GitHub repository/branch/commit/pull/push workflows, PrismPM capsule workflows, LexLean `.lex.tex` modeling/checking/verification workflows, UOR standards lookup, Stitch peer/fetch networking, and multi-hop `<tool_call>` -> `<tool_response>` recovery.
  - **`val.jsonl`:** `N >= 400` held-out ChatML episodes (`N_tool >= 320` tool-use + `N_chat >= 80` Chat-mode with deterministic `expected_keywords`), asserted to have `0` prompt-hash overlap with `train.jsonl`.

## Steps

1. Run `bash scripts/pod/uor-pod status`; provision one single-GPU pod via `uor-pod up --lab antigravity --session d90-foundry-lora --count 1 --hours 2 --purpose "D90 Qwen3-0.6B Foundry webharness LoRA + UORR4V13 recompile"` (which creates the exclusive 1-GPU lease automatically). Copy ZERO tokens, PATs, or credentials to the pod (Charter §3.13).
2. Clone public `https://github.com/Casey-allard/lexlean-r4.git` (checking out pinned `e782e7bc83bc45ab1881b13c045d39592f4cca06` / `081cb4f9c` compiler sources) and upload the local SFT/train/eval scripts; record script SHA-256 digests and verify GPU/Python/Rust toolchains.
3. Generate `train.jsonl` and `val.jsonl` (`DATA_SEED = 20261122`) and assert `0` train/val prompt-hash overlap.
4. Measure the untuned baseline (`Qwen/Qwen3-0.6B` `@ c1899de289a04d12100db370d81485cdf75e47ca`) on `val.jsonl` -> `baseline_eval.json` (quantifying pre-LoRA tool-call & Chat scores before training).
5. Run LoRA training (`train_foundry_lora.py`, `TRAIN_SEED = 42`, BF16 `Qwen/Qwen3-0.6B`, LoRA `r=16`, `alpha=32`, assistant-turn loss masking), evaluate held-out `val.jsonl` (`lora_eval.json`), and merge LoRA weights via `merge_and_unload()` into BF16 safetensors.
6. Run `gpu/recompile_holo_v13.rs` on the merged safetensors using the 16-episode stratified `val.jsonl` calibration-parity slice (`>= 512` token positions) to compile `UORR4V13` pieces (`foundry_v13_receipt.json`), compute XOR 2-of-3 parity pieces, and pack `<= 48 MiB` `pack_XX.pack` bundles + `manifest.json` + `manifest.stitch.json`.
7. Execute `eval_foundry_v13.py` against the compiled `UORR4V13` integer runtime (`holo_geometric_runtime.rs`) across the entire `val.jsonl` split (`N >= 400`) -> `foundry_v13_eval.json`, and run the XOR 2-of-3 byte-exact drop-and-recover verification over every parity group. Assert all 5 Bar gates pass before teardown.
8. Copy `v13_pieces_foundry/`, `baseline_eval.json`, `lora_eval.json`, `foundry_v13_receipt.json`, `foundry_v13_eval.json`, and the scripts + receipts off the pod to `/Users/casey.allard/uor-r4/local/antigravity/d90-foundry-lora/`; immediately release the lease and run `uor-pod down <POD>`, then confirm `0` running pods in `uor-pod status`.
9. From the laptop only, push orphan branch `weights-v13-qwen3-0.6b-foundry` to `https://github.com/Casey-allard/lexlean-r4.git` and verify HTTP `200` on `manifest.json`, `manifest.stitch.json`, and `pack_00.pack`.

## Stop rule

- **Stop on regression or budget:** Pause and inspect (never leave an idle pod billing) if `val.jsonl` loss rises over two consecutive evaluations, if held-out `<tool_call>` / `<prism-write>` validity or Chat pass rate falls below Bar #2/`#3` on either `lora_eval.json` or compiled `foundry_v13_eval.json`, if `recompile_holo_v13.rs` fails `float_ops == 0`, `top-1 >= 90%`, or `mean KL <= 0.08`, or if spend approaches `$3.00` / `2.0h`. Allow at most one bounded SFT/LR or calibration adjustment inside the `$3.00` ceiling; on a second failure, tear down the pod (`uor-pod down`) and hand back via `enter_plan_mode`.
- **What pass unlocks:** Proceeding via `enter_plan_mode` to plan Phases 3–5 (porting `lexlean-r4` WASM runtime and pinned `weights-v13-qwen3-0.6b-foundry` shards into `web/studio/`, wiring `afflom/stitch` Linux 6.18.7 `v86` + Stitch WebRTC/`afflom/me` + ChaCha20-Poly1305 GitHub vault + Chrome E2E + `gh-pages` `/studio/` publish).
- **What fail unlocks:** Preserves clean `main` (`web/studio/` unchanged) and triggers an investigation/re-plan via `enter_plan_mode` before any UI integration or further GPU spend.

## Cost

- **Target hardware:** `1× RTX 5090` (`~$0.56/h`) or `1× RTX 4090` (`~$0.87/h`) through `scripts/pod/uor-pod --count 1` (strictly inside the `4` pod / `$8.00/h` fleet cap).
- **Budget cap:** Hard ceiling `2.0 hours` wall clock and `<= $3.00` total spend; expected run time `30–50 minutes` (`~$0.30–$0.75`). Tear down immediately after SCP copy.

## Minimum test power

- `val.jsonl` contains `N >= 400` held-out episodes (`N_tool >= 320` + `N_chat >= 80`), giving `<= 2.5 percentage point` binomial standard error (worst case at `p = 0.5`) and `95%` Wilson CI half-width `<= 3.1 pp` around `90%` (`N_tool = 320` -> `<= 3.4 pp` half-width; `N_chat = 80` around `95%` -> `<= 5.1 pp` upper/lower margin), directly compared against the measured untuned baseline (`baseline_eval.json` on pinned `Qwen/Qwen3-0.6B` `@ c1899de2`).
- `recompile_holo_v13.rs` parity verification spans `>= 512` token positions on the fixed `16`-episode `val.jsonl` subset (`12` tool + `4` Chat), plus end-to-end execution of the compiled `UORR4V13` runtime (`foundry_v13_eval.json`) over all `N >= 400` held-out episodes so autoregressive quantization drift cannot bypass single-token checks.

## Fitness review

TEST FITNESS: PENDING — awaiting non-author review by fresh-context subagent
