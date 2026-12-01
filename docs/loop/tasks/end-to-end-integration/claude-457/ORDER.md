# ORDER: end-to-end-integration, claude-457 (an in-context associative read for `UORBFY04`, then Gate 0 on Wick)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24.

## Owner approval

Casey (owner), in the chat of the [claude] top session, at about `2026-11-30T04:10Z`, the directive recorded as D94. Its Part 2, verbatim in part: "Add **one dynamic in-context associative/KV read over past tokens in the current sequence** (causal)", "Keep static shared memory `<= 48 KB` on CUDA, preserve lossless native serialization (D85), and implement the exact same operator in both CUDA and the Rust CPU/M1 reference." Its Part 3: "Local Wick GPU only ($0 rental). Do NOT rent pods or run corpus pretraining." Its stop rule: "If Gate 0 FAILS (<20/20): **STOP immediately.** Do NOT launch another variation of the same test."

## Goal

M2 headline: complete correct replies on one saved model. `UORBFY04` `f0` (the band-0 artifact of `claude-448`, `v4f_d1024_l6_h8sk16_band0_sorted.uorbfy04`) scored `0` of `256` on `m2-fresh256`; its only cross-token state is the carry and an 8-tap shift window. This unit adds one causal read over the conversation's own past positions and asks, on 20 conversations, whether a fine-tuned `f0` with the read answers from the passage where the same model without it cannot.

## The read (the operator, one definition)

Per sequence, after the last layer, on `x_pre_final[t]` (i32 Q15, the residual that enters the final norm):

1. `n_t = rmsnorm(x_pre_final[t], kv_norm_q12)` (the existing integer rmsnorm, its own gain).
2. Query `q_t = Wq(n_t)[0..64]`, key `c_t = Wk(n_t)[0..64]`, both `ButterflyLinear` (the head-projection operator, already in Rust and CUDA). Value `u_t = Wv(e[x_t])`, `ButterflyLinear` on the input embedding row of token `x_t`.
3. Memory entry `j` (for `1 <= j <= t`) pairs key `c_{j-1}` with value `u_j`: the state one token earlier is the address, the token that followed it is the content. A BOS resets the memory.
4. Scores `s_j = round_shift(sum_d q_t[d] * c_{j-1}[d], Q15 + 3)` in i64, clamped to i32. The bounded integer dot product of D94.
5. Selection: the top `K = 8` scores (ties to the lower `j`), then exact integer `sparsemax` over them in Q15 (`1.0 = 32768`): sort descending, the largest `k` with `32768 + k*z_k > sum_{i<=k} z_i`, `tau = floor((sum_{i<=k} z_i - 32768) / k)` by the project's divide-free integer division, `p_i = max(z_i - tau, 0)`. No exponential, no float.
6. `r_t[d] = round_shift(sum_i p_i * u_{j_i}[d], 15)`; `x_pre_final[t] += round_shift(o_gain_q12[d] * r_t[d], 12)`, clamped as the residual is. `o_gain` starts at `0`, so an untrained read computes exactly what `f0` computes.

Gradient (declared, exact for the forward above with two declared stops): through `o_gain`, `r`, the sparsemax Jacobian on its support (`dz_i = dp_i - mean_S(dp)`), the dot products to `q_t` and `c_{j-1}`, and into `Wq`, `Wk`, `Wv`, `kv_norm`. Stops: no gradient from the read into the residual stream through `n` (the trunk is fit only through `o_gain * r` reaching the head), and none into the embedding rows through `u`. Finite-difference checks cover every parameter the gradient reaches.

## Native space (D85), the five items

- **State schema.** `UORBFY04 v1` plus one optional block written after the layers: `kv_norm_q12[D]` i16, `Wq`, `Wk`, `Wv` (`ButterflyLinear` i16 Q15 layout), `o_gain_q12[D]` i16. Header reserved byte 0 (of the two written as zero) is `1` when the block is present; a file without it has the same bytes as before (`v4_band_code_zero_keeps_artifact_bytes_and_carry_of_main` stays green). Session state gains the per-sequence memory: keys `[T][64]` i32 and values `[T][D]` i32 and the previous position's key.
- **Shared operators.** One read definition in `crates/uor-r4-native-vector` used by the reference step, the prepared fast path (the ordinary client), the training backward; CUDA training and evaluation kernels implement the same steps in the same order. Keys and values live in global workspaces; static shared memory stays `<= 48 KB` per kernel (the training kernel has about 2.5 KB free; the read adds at most 64 bytes of scalars).
- **Replay oracle.** CUDA against CPU finite parity on the existing cases plus new cases with a non-zero read (raw words of scores, selected positions, weights, `x_pre_final`, token ids, `0` diffs), with negative gates (CUDA without the read's add; CUDA without its gradient) red on the read's cases only; prepared against reference `0` diffs; a multi-turn sequence with a planted fact replayed GPU, Wick CPU and the M1 laptop with `0` diffs on read choices and token ids.
- **Gradient and update.** The read's parameters are new slices at the end of the flat AdamW buffers; nothing before them moves. i64 gradients, the same AdamW kernel.
- **Serialization.** Lossless `to_bytes`/`from_bytes`, no conversion.

## Gate 0 (fixed before any training)

- **Data.** 10 short English prose passages written for this unit, each in an original and an edited version that changes one fact (20 conversations). Each conversation: the passage, question 1 on the edited fact, its answer, question 2 on an unchanged fact, its answer. Every answer is one complete English sentence ending in EOS. 40 scored replies: 20 fact replies (each switches with the edit) and 20 partner replies (identical in both versions). The lab's reading of the directive's "20 turns" and "unaffected partner answers stay identical": both sets are scored and both must be complete, which asks no less than the directive.
- **Arms**, all from saved `f0`, the same data, seed, steps and schedule, on Wick's RTX 4090: `kv` (the read); `nokv` (the same model and steps with the read absent); `swap` (the read, trained with each pair's two fact answers exchanged between the original and edited passage).
- **Score.** Through the ordinary self-fed client (`uor-chat --butterfly-v4`, greedy, cap 48), never teacher-forced: exact byte match through natural EOS.
- **Pass:** `kv` 20/20 fact replies and 20/20 partner replies; `nokv` and `swap` each below 20/20 on the true fact replies; `0` replay diffs GPU, Wick CPU and M1 on all 40 `kv` replies; M1 one-core decode tok/s and resident bytes reported.
- **Fail:** anything else. Stop. Report the failed replies verbatim, the read's top-8 positions and sparsemax weights on the fact span against distractor positions, whether the failure is in key addressing, value readout or EOS margin, and what the lab does not understand. No further variant.
- **Afterward:** the 15 baseline conversations of `claude-453` through the client, `f0` beside each arm, for what was lost.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` and a new `butterfly_kvread.rs`; `lib.rs`.
- `crates/uor-r4-integer/src/bin/uor-chat-butterfly-v4.rs` only if the client needs the flag.
- `docs/loop/tasks/end-to-end-integration/claude-457/**` (a copy of `claude-448/butterfly-v4` with the read in its kernels, a fine-tune subcommand that starts from a saved artifact, the Gate 0 data, the sheet, evidence).
- `docs/research/notebook/m4-serving.md` (one row).

## Cancel probe and stop list

- Stop before training if the kernel audit finds any float, `MUFU`, divide or MMA instruction, if any parity case has a diff, if a file without the block changes a byte or an output, or if Wick's GPU lacks the measured memory beside other work.
- Never rent a pod; never open `dev-test.*`; never touch another session's GPU job, lease or files; never write into a sealed run folder.
