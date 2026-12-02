# ORDER: end-to-end-integration, claude-474 (Gate 0m: `KvRead` with 4 heads of 64 dims, trained from `fa` on the unchanged v3 data, dev scores only)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-473](../claude-473/REPORT.md).

## Owner approval

After claude reported claude-473's blind result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-02T13:24:17Z`, as one pasted block. Quoted verbatim:

> Good discipline on `claude-473` — running the blind read immediately saved us from chasing `"now"` in data. `15/128` blind pairs (with `role_swapped = 98` and 85/128 job questions falling back to home) confirms we've hit the architectural ceiling of single-head 64-dim `KvRead` on `f0` (bands off).
>
> Do NOT touch `v3` data. Move to one focused architectural upgrade on Wick ($0 rental, D94 pod freeze stays in force):
>
> 1. **Upgrade `KvRead` from 1 head × 64 dims → 4 heads × 64 dims (Rust + CUDA, D85 + D94 lawful):**
>    - `wq` and `wk` already output 1,024 coordinates and discard 960 of them. Split `q_out[0..256]` and `c_out[0..256]` into **4 independent 64-dim heads**, each running causal `kv_score`, `kv_top_k (K = 8)`, exact integer `kv_sparsemax`, advancing cursor, and its own learned integer copy gate `g_h` (Q15, zero float, zero softmax/exp, `<= 48 KB` static shared memory on CUDA).
>    - Keep `--kv-trunk-grad` live across all 4 heads, lossless `UORBFY04` serialization, and verify 0-diff GPU ↔ CPU ↔ M1 parity + finite-difference gradient check + kernel audit (`0` float/div/MMA).
> 2. **Start from `fa` (bands ON, `c69d339d…` from `claude-448`, already on Wick)** instead of `f0` (bands OFF), so the subject noun (`"job"`, `"occupation"`, `"home"`) does not decay out of the carry over the 5–7 tokens before `Assistant:`. (Keep `freeze_below = 4` as an option or run unfrozen first if `fa`'s banded carry is what needs to adapt — pick the cleanest single arm, no multi-arm sprawl.)
> 3. **Train on the exact unchanged `v3` data (`03987e05…`) for 5,000 steps on Wick ($0)** and score through `uor-chat` on `m2-fresh256` (dev), `P`, and `Q` (with `g = 0` ablated, `no_memory`, and `role_swapped`). Do NOT draw a blind panel yet.
> 4. **Hard stop & report:**
>    - **Pass bar to unlock a new blind read:** `m2-fresh256` pairs **≥ 80/128** with **both** unseen `"current"` job wordings (≥ 60/84) **and** `"now"` job wordings (≥ 32/44) working, `role_swapped ≤ complete/4`, `no_memory = 0`, `ablated = 0`, plus M1 decode tok/s.
>    - **If it misses that dev bar:** stop and report per-head attention weights and wording breakdown so we see whether the 4 heads actually specialized or collapsed onto the same cue.

## What [claude] checked before this ORDER

- **`fa` is on Wick** at claude-448's artifacts, `v4f_d1024_l6_h8sk16_band1_sorted.uorbfy04`, sha `c69d339d…f17eae`, as claude-448's REPORT lists it.
- **The owner's premise on `wq`/`wk` holds.** `kv_forward` takes the query as `q_out[..64]` and the key as `c_out[..64]` (`butterfly_kvread.rs` :436, :453); the backward zeroes the rest (:641–646). Four heads of 64 fit in the first 256 coordinates with no new projection parameters.
- **The value is already full width** (`wv` dim → dim, `r` and `o_gain` dim long), shared by all heads.
- **Bands reach training.** `cuda_backend.rs` passes the model's `carry_band` to the fused training kernel (:409, :605), and `gate0b-freeze-check` compares the band code with the base (`gate0b.rs` :297).
- **Serving reuses the same model code.** `uor-chat --butterfly-v4` runs `ButterflyV4Model` from `uor-r4-native-vector` (`crates/uor-r4-integer/src/butterfly_v4_chat.rs` :14), so the CPU change reaches the client with no second implementation.
- **Unit number:** claude-474 had no folder, branch or PR.

## The design (fixed here, so the builders take no design decision)

`H` is the head count, 1 or 4. `H = 1` must stay bit-identical to today in forward, backward, optimizer, file bytes and every existing test.

1. **Heads.** Head `h` uses `q_h = q_out[64h .. 64h+64]` and `k_h = c_out[64h .. 64h+64]`. The memory stores `H` keys per entry. Each head runs the existing causal `kv_score`, `kv_top_k` (K = 8) and `kv_sparsemax` on its own scores, unchanged, giving picks and weights `p_h`.
2. **Read output.** Each head combines the shared full-width values with its own weights: `r_h = kv_combine(p_h, values)`. The residual gets `r = clamp(Σ_h r_h)` through the one existing `o_gain`. With `H = 1` this is today's `r`.
3. **Copy gates.** Each head has its own `KvCopyGate` (`w_h[dim]`, `b_h`): `g_h = clamp(2 b_h + rs(w_h · n, 24), 0, 8192)` for `H = 4` (each head can take a quarter); `H = 1` keeps the clamp at 32768. Initial `b_h` is 1024 (Q14), so `g_h` starts at 2048 and the sum at 8192, which is today's starting copy weight.
4. **Copy mix.** Each head's picks vote with their own weights (`copy_h`, coarse and fine as today). The mixed score is `rs((32768 − Σ_h g_h) · s + Σ_h g_h · copy_h, 15)`. With `H = 1` this is today's `kv_mix`.
5. **Advancing cursor:** one cursor per head, each advancing exactly as today.
6. **Gradients.** Every per-head path gets its exact integer backward, as the one head has today: `--kv-trunk-grad` sends `dq` and `dc` for all 256 coordinates into the trunk. Integer sums are order-independent (the `:569` rule). The source-credit backward refuses `H > 1`.
7. **File.** A new header flag bit (`UORBFY04_KV_HEADS4 = 16`) marks `H = 4`. The three extra gates (`w_h`, `b_h`, h = 1..3) are appended after the existing gate. Files without the bit load and save byte for byte as today.
8. **Ablation.** `gate0b-ablate --target copy` sets every head's gate to 0; the replay's `active_reply_mean_g` is the mean of `Σ_h g_h`.
9. **Diagnostics (for the owner's step 4).** The replay reports, per head and per scored row, `g_h` at the first reply step and the share of `p_h` on entries of the asked told turn, the other told turn and the rest. A per-head summary is aggregated by wording.
10. **CUDA** mirrors 1–8 in the fused training kernel and the eval kernel. Static shared memory stays at or under 48 KB per block, with no float, no division instruction and no MMA in the PTX (audited by grep on the built PTX).

## The arm (one)

- **Base `fa`, `--freeze-below 4`, `--kv-heads 4`, `kv-ptr-adv`, `--kv-trunk-grad`.** All other flags, the seed, the steps (5,000, snapshots 2,000 and 3,500) and the data (`03987e05…`) are claude-471's.
- **Why frozen.** [claude]'s reading: this changes exactly the two things the owner named against claude-471, the head count and the base. claude-471's freeze kept the lower trunk as pretrained, and with bands the backward through the carry gates is approximate (claude-448: 87–92 % sign agreement), so freezing layers 0–3 keeps `fa`'s banded carry as pretrained and out of that approximation. The top layers 4–5, the read, the gates and the head train.

## Work

1. **CPU reference** (`uor-r4-native-vector`: `butterfly_kvread.rs`, `butterfly_rotor_v4.rs`, `source_credit.rs`) and the trainer flag `--kv-heads` (`gate0b.rs`). Tests: every existing test passes; a 4-head finite-difference gradient check (read parameters, gates and trunk input); a 4-head save/load round trip byte for byte; a 1-head file byte for byte as before.
2. **CUDA** (`butterfly_kernels_v4.cu`, `cuda_backend.rs`): 4-head forward and backward, with a CPU ↔ GPU parity test (0 token, read and gate diffs) on Wick, and the PTX audit.
3. **Replay diagnostics** (`fresh256.rs`) as in design item 9.
4. **The SHEET** ([gate0m/SHEET.md](gate0m/SHEET.md)) is rated FIT by a non-author before training.
5. **Wick:** train the one arm, ablate, score `s2000`, `s3500`, `s5000`, ablated and claude-466's `nokv` on P, Q and `m2-fresh256` through the replay (`--gpu`) and `uor-chat`, with the per-wording table and the per-head diagnostics.
6. **M1:** the laptop's replay digest of `s5000` on `m2-fresh256` equals Wick's, the laptop client's replies equal Wick's, and the laptop's decode tok/s is reported.
7. **REPORT**, one notebook row, then stop for the owner. No blind panel is drawn.

## Native-space contract (D85)

- **State:** the read's state widens from one key per entry to `H`; the gate set from one to `H`. Every value stays integer: i16 parameters, Q15 weights and gates, i32/i64 accumulators. The file carries all of it losslessly.
- **Operator:** one typed operator for training and serving: the same `kv_forward` serves the trainer, the inference engine and `uor-chat`.
- **Replay oracle:** CUDA replay with 0 token, read and gate diffs; the client equals the replay on every scored row; the M1 digest equals Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-474/**`
- `crates/uor-r4-native-vector/src/{butterfly_kvread,butterfly_rotor_v4,source_credit}.rs`
- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/{butterfly_kernels_v4.cu,cuda_backend.rs,gate0.rs,gate0b.rs,fresh256.rs,main.rs}`
- `docs/research/notebook/m4-serving.md` (one row)
