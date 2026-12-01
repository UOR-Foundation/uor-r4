# ORDER: end-to-end-integration, claude-467 (the read's query and key gradient reaches the trunk; `kv-ptr-adv` retrained on claude-466's data and scored through `uor-chat`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-466](../claude-466/REPORT.md).

## Owner approval

At the end of claude-466 the [claude] top session asked whether to open a design unit on making the question choose what the read copies. Casey (owner) first answered "Not now" (`2026-12-01T14:07:52Z`). Then at `2026-12-01T14:11:15Z`, in the same chat, Casey sent this message. Quoted verbatim:

> Yes — and keep it tightly scoped. Before inventing any new architecture, fix the obvious root cause already in the code:
>
> In `crates/uor-r4-native-vector/src/butterfly_kvread.rs` (line 655) and `butterfly_kernels_v4.cu` (line 1747), `KvRead`'s backward pass throws away its input gradient into `w.dx_junk` instead of adding it into `dx_trunk`. Because zero pointer-read gradient reaches the 6-layer trunk, the trunk is never trained to encode the question's topic (`"job"` vs `"live"`) at `"Assistant:"` or the statement's role at the write step — so `wq`/`wk` can only learn "copy *a* told fact" (85 asked vs 82 other).
>
> Do this one focused unit (Wick only, $0 rental, D94 pod freeze stays in force):
>
> 1. **Unblock the `KvRead` → trunk gradient (Rust + CUDA):**
>    - Propagate `dx_kv` from `rmsnorm_backward_fast` into `s_dx` (`dx_trunk`) instead of discarding it into `w.dx_junk` (no change to the forward pass, file format, or 1,582 tok/s M1 serving path).
>    - Add a finite-difference gradient check proving trunk parameters receive exact nonzero gradients from the pointer-read loss, and verify 0-diff GPU ↔ CPU parity.
> 2. **Re-run the exact `claude-466` training & eval on Wick** (`kv-ptr-adv` from `f0`, same 6,000 varied-wording dialogs, same `uor-chat` client scoring on `m2-fresh256`, `P`, and `Q`, plus `role_swapped`, `no_memory`, and `g = 0` ablation).
> 3. **Hard stop & report:**
>    - Report `m2-fresh256` pairs (vs. 52/128 M2 bar), `m2-fresh256` complete, `role_swapped` (to confirm it now actually drops when roles are swapped), `P`/`Q` exact & copied, and verbatim pairs.
>    - **If `m2-fresh256` pairs jump cleanly (or pass ≥ 52/128):** stop and report before touching anything else.
>    - **If pairs still stay near 0/128 even with trunk gradients live:** stop and inspect `x_trunk` cosine/dot separation between `"job"` and `"live"` queries at `"Assistant:"` (and whether `KV_KEY_DIM = 64` or `f0`'s no-band carry decay is erasing the question word before `"Assistant:"`) before proposing any architectural change.

## What [claude] checked before this ORDER

- The Rust backward (`kv_backward_step`, `butterfly_kvread.rs`) ends with `let _ = rmsnorm_backward_fast_q15(...)`. The CUDA mirror (`block_kv_read_backward`, `claude-457/butterfly-v4/src/butterfly_kernels_v4.cu`) writes the same result into `w.dx_junk`. Both doc comments call this a declared stop: "no gradient through `n` into the trunk". So since claude-457, the trunk got no gradient from the read's choice of entry.
- The owner's reading holds on main at `ea34c8e1c`.

## Work

1. **The route (Rust and CUDA, one flag).** `kv_backward_step` takes `dx` mutable. When `KvReadGrad::trunk` is set, it adds the read's RMSNorm input gradient (from `wq` and `wk`) to `dx`, clamped like every other activation gradient. The CUDA kernel does the same under `kv_on & 8`.
   - The flag defaults off, so every earlier unit's training replays bit for bit.
   - The forward pass, the replay kernel, the `UORBFY04` file and the serving client are not touched.
   - Two stops stay: none through the copy gate's `n`, none through the value `u` into the embedding rows.
2. **Checks.**
   - A finite-difference test of the read's share of the trunk-output gradient (Rust, `butterfly_kvread.rs`). It fails if the route is disabled.
   - The kit's `finite` GPU-vs-CPU parity, with two new cases (route on: d64, and the f0 shape). Each checks that the route moves trunk gradients and leaves the read's own unchanged. Every case must have 0 diffs.
3. **Wick.**
   - Train `kv-ptr-adv` from `f0` with `--kv-trunk-grad`. The data (sha `473efa7b…`), recipe and seed are claude-466's.
   - Ablate it (`g = 0`).
   - Score both through `uor-chat --butterfly-v4` on P, Q and `m2-fresh256`, with `role_swapped` and `no_memory`. The replay `--gpu` is the oracle.
   - `nokv` has no read, so the route cannot change it. Its claude-466 scores stand.
4. **REPORT** with exact scores, verbatim pairs, the ablation drop and M1 tok/s. One notebook row. Then a hard stop. If pairs stay near 0/128, the report carries the separation diagnostic the owner named (`x_trunk` at `Assistant:` for job vs live questions) and proposes nothing.

## Native-space contract (D85)

- **State, operator, file:** unchanged. The update rule changes only in which gradient reaches the trunk.
- **Replay oracle:**
  - GPU and CPU agree on loss, gradients, state and AdamW with 0 diffs on every parity case.
  - The CUDA replay has 0 token, read and gate diffs.
  - The client equals the replay on every scored row.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_kvread.rs`, `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` (the call site only)
- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/**`
- `docs/loop/tasks/end-to-end-integration/claude-467/**`
- `docs/research/notebook/m4-serving.md` (one row)

## Stop list

- No architecture change, no new mechanism and no design unit (owner: hard stop after the numbers).
- Never rent a pod, and never touch another session's GPU job or files. Wick's GPU is shared.
- No GPU training run before the SHEET is rated FIT by a non-author.
- The HF token never goes to Wick. Never open `dev-test.*`.
