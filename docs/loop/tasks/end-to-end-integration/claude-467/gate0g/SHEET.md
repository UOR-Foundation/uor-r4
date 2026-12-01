# Pre-registration sheet: Gate 0g, `kv-ptr-adv` retrained with the read's gradient reaching the trunk, scored through `uor-chat` on P, Q and `m2-fresh256` (`claude-467`)

Lab: claude. Date: 2026-12-01 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-01T14:11:15Z.

## 1. Why this run now

- claude-466 trained `kv-ptr-adv` on 6,000 varied-wording dialogs. Through the ordinary client it scored:
  - `m2-fresh256`: 85/256 complete, but 0/128 pairs;
  - `role_swapped`: 79/256;
  - P and Q: 0/64 exact.
- Its replies copy a told value exactly, but not the asked one: 85 copy the asked fact, 82 the other fact and 89 neither. In 55 of 128 pairs, both questions get the same value.
- Since claude-457, the read's query and key gradient never reached the trunk:
  - Rust `kv_backward_step` dropped the read's RMSNorm input gradient (`let _ =`);
  - the CUDA mirror wrote it into `w.dx_junk`.
- So the trunk was never trained to put the question's topic into the query at `Assistant:`, or the statement's role into the key. `wq` and `wk` alone see a trunk state shaped only by next-token loss.
- This unit adds the route (commit `e41fdc36`, built on Wick as `butterfly-v4` sha `3aa67de5…bcda`) and changes nothing else: same data, recipe, seed and batch order as claude-466.
- **The question (owner):** with the gradient live, does the question choose which told fact the read copies?

## 2. The real conversation (what must be answered)

`m2-fresh256` case `fresh-diverse-length2-00-swap0-q0-forward-job` and its pair mate (per-turn/v1). Same context, two questions:

```
User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: What is my current job?
Assistant:                       accepted: "basalt loggia."
```

```
...the same two facts...
User: Where do I live now?
Assistant:                       accepted: "porphyry belvedere."
```

claude-466 answered the first `porphyry belvedere.`, which is the other fact. A pair counts only when both questions get their own complete answer, distinct from each other.

## 3. Design

- **The change:** `KvReadGrad::trunk` (CPU) and `kv_on & 8` (CUDA) add the read's RMSNorm input gradient (through `wq` and `wk`) to the gradient at the trunk output. It is clamped like every activation gradient.
  - The flag defaults off. Forward, replay, the `UORBFY04` file and the client are not touched.
  - The copy gate's `n` and the value path stay stopped.
- **Checks before the run (done):**
  - The Rust finite-difference test, run against the probe loss `L = Σ w·out` over 10 steps × 64 coordinates:
    - the read's share of the trunk-output gradient is live on 576/640 coordinates;
    - cosine with the central difference 0.9964, relative L2 error 0.085;
    - sign agreement 505/506 on the large coordinates; the one miss is most likely a top-k/sparsemax selection kink.
  - The same test fails with the route disabled (live 0/640).
  - The kit's `finite` GPU-vs-CPU parity on Wick: 56 case runs, 0 diffs in loss, gradients, state, weights, AdamW and eval. The two new trunk cases are included. In the f0 shape the route moves about 1.4M of 10.9M trunk gradients and 0 of the read's own ([evidence](../evidence/finite/finite.log)).
- **Training:**
  - `kv-ptr-adv` from `f0` (sha `8b67ccef…a90f`) on claude-466's dialogs (sha `473efa7b…ff50`).
  - claude-466's recipe and seed: `--steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256`, plus `--kv-trunk-grad`.
  - Its batch order must equal claude-466's (sha `584f9b8b…489f`).
- **Arms:**
  - `kv-ptr-adv-ablated` is `gate0b-ablate --target copy` (`g` = 0).
  - `nokv` is claude-466's file, byte-identical (sha `1ed60d17…e1c0`); the route cannot change an arm without a read.
  - **Before:** claude-466's `kv-ptr-adv` (sha `caffef34…8cc`) scores, copied from its run.
- **Scoring:** claude-466's script, unchanged ([`run.sh`](run.sh)).
  - Every row goes through the replay (`--gpu`, 0 token/read/gate diffs) and the ordinary client, which must agree on text and stop.
  - P and Q use claude-462's `score.sh`.
  - `m2-fresh256` is graded by `FrozenAnswers::accepts` with a natural EOS.
  - Controls on every file: `no_memory` (the question alone) and `role_swapped` (this case's context with its pair mate's question, graded against this case's answer).
- **M1:** the laptop's non-CUDA `fresh256-replay` digest must equal Wick's. `uor-chat` decode tok/s is measured on the laptop.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure | before (claude-466) | `kv-ptr-adv` (route on) | ablated | `nokv` |
|---|---|---|---|---|
| `m2-fresh256` complete | 85 | 60–170/256 | ≤ 10 | 0 |
| `m2-fresh256` pairs | 0 | 2–60/128 | ≤ 2 | 0 |
| `role_swapped` complete | 79 | ≤ complete − 20 | ≤ 10 | 0 |
| `no_memory` complete | 0 | ≤ 2 | ≤ 2 | 0 |
| P / Q exact | 0 / 0 | 0–20/64 | ≤ 4 | 0 |

1. **Instrument first (L-007).** The run is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin;
   - the train report has the route and claude-466's batch order;
   - 0 GPU diffs;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the M1 digest equals Wick's.
2. **SELECTS (the question chooses the fact):** all three of:
   - pairs ≥ 13/128;
   - `role_swapped` at least 20 below `active` complete;
   - an ablation drop in pairs ≥ 13.
3. **M2 bar:** pairs ≥ 52/128. Reported, never moved.
4. **Owner's branches:**
   - **Pairs jump cleanly (SELECTS) or ≥ 52:** report and stop, touching nothing else.
   - **Pairs ≤ 6 (near 0):** before proposing anything, run a separation diagnostic, CPU forward only on the laptop (no GPU and no training).
     - What it reads: for the 128 `m2-fresh256` pairs, at the last prompt position (`Assistant:`), the trunk output `x_trunk` and the read's query (first 64 coordinates of `wq(norm(x_trunk))`) for the two questions over the same context. Then their cosine, and the score margin between the asked fact's key and the other fact's key.
     - Which files: this file and claude-466's.
     - Also checked: whether the question word is still visible in `x_trunk` at `Assistant:`. That is the owner's named suspects, `KV_KEY_DIM = 64` and `f0`'s no-band carry decay.
     - It reports numbers and proposes no architecture.
   - **In between:** report and stop.
5. Every number is reported whatever the outcome: verbatim pairs, scores, ablation drop, `role_swapped` and tok/s.

## 5. Rival explanations and falsifiers

- **R1: the dropped gradient is the root cause** (owner). Supported by SELECTS.
  - Falsified if pairs stay ≤ 6 and `role_swapped` stays within 10 of `active`, while the finite and parity checks show the gradient arriving.
- **R2: the question is gone before `Assistant:`.** The trunk does not carry the question word to the last position (carry decay, or a 64-coordinate key too narrow).
  - Read by the separation diagnostic: a within-pair query cosine near 1 at `Assistant:`, in both files.
- **R3: the route trains, but the copy path ignores the query.** The cursor and the copy gate decide the reply, not the read's selection.
  - Supported if `value_in_reply` rises while the asked-versus-other split stays near 50/50.
- **R4: the route destabilises training.** Supported if the final train loss is well above claude-466's 33,766, or complete falls below 40.
- **Abandon condition (owner's hard stop):** whatever the outcome, this unit reports and stops. It runs no variant, no second recipe and no extra steps, and opens no design unit.

## 6. Budget

- Wick only, $0, no pod (D94). Another session may share the GPU; the GPU was idle at sync.
- **Training:** one arm, about 72 minutes (claude-466's time per arm).
- **Scoring:** three arms through replay and client, about 1 to 1.5 hours.
- A completion watcher is armed on the run.

TEST FITNESS: FIT (claude-467 non-author reviewer, fresh context, 2026-12-01, head c6a88bb0: the code change correct and the CPU and CUDA paths equivalent; bit 8 isolated from every other `kv_on` test and from the replay kernel; the finite-difference test measures the read's share and fails with the route off; run.sh fails closed and its verdict matches section 4. Fixed before the run: claude-466's "before" score files are pinned; the `role_swapped` field was confirmed in claude-466's replay (79). Left as is: the liveness split assumes the read's parameters pack last, as `kv_off` does in the kernel.)
