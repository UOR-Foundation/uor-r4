# REPORT: end-to-end-integration, claude-467 (the read's gradient now reaches the trunk; `kv-ptr-adv` retrained from `f0` exactly as claude-466, scored through `uor-chat`): **the question now chooses the fact: `m2-fresh256` pairs 0 → 22/128, complete 85 → 121/256, `role_swapped` 79 → 33; P 7/64 and Q 8/64 exact; SELECTS met, M2 bar missed (22/52)**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0g/SHEET.md](gate0g/SHEET.md) (FIT, non-author, fresh context). Follows [claude-466](../claude-466/REPORT.md). Owner approval: 2026-12-01T14:11:15Z, quoted in the ORDER. Wick only, $0, no pod (D94).

## What did not work, first

- **[claude] The M2 bar is missed: 22 of 128 pairs, bar 52.**
- **[claude] Unseen prose stays low:** P 7/64 and Q 8/64 exact (copied 32 and 36).
  - Most misses keep claude-466's form: the passage's own sentence is continued with the wrong subject, as in "The cottage is named the gulls woke everyone at dawn." for "The lane was called powder.".
  - Some Q replies loop: "The cafe named?" then "Assistant: The cafe named?" again and again.
- **[claude] Imperative questions mostly get an acknowledgement, not an answer:**
  - "Remind me where I currently live.": 38 of 44 replies are an acknowledgement, 4 answer.
  - "Tell me…": 18 of 40 are an acknowledgement, 6 answer.
  - Of the 89 replies with neither value, 74 are acknowledgements ("Okay, I will remember that." 56, "Got it." 13, "Noted." 5), 9 are loops of `?` and `Assistant:`, and 6 are fragments of a value.
- **[claude] Two job wordings still answer the home fact more often than the job fact:**
  - "What is my current job?": 7 asked, 16 other;
  - "What is my job now?": 3 asked, 12 other.
  - By contrast, "Where do I…" gets 40 asked and 4 other; "Where is…", 20 and 0; "What job…", 19 and 1.
- **[claude] `verdict.json` was sealed with `m1_digest: "pending"`,** because M1 runs on the laptop after the Wick run. The M1 line under "Checks run at the head" closes it by hand.
- **[claude] Left as is, from the FIT:** the parity check's split between trunk and read gradients assumes the read's parameters pack last, as `kv_off` does in the kernel.
- **[claude] Still open from claude-466:** the Studio library encoder (`butterfly_v4_chat.rs`) still takes only alternating histories.

## What changed

- **The read's query and key gradient reaches the trunk (owner step 1).** Before this unit:
  - the Rust `kv_backward_step` dropped the read's RMSNorm input gradient (`let _ =`);
  - the CUDA mirror wrote it into `w.dx_junk`.
- **Now, behind a flag that is off by default:**
  - CPU `KvReadGrad::trunk` and CUDA `kv_on & 8` add that gradient, clamped, into the gradient at the trunk output.
  - [`butterfly_kvread.rs`](../../../../../crates/uor-r4-native-vector/src/butterfly_kvread.rs) and [`butterfly_rotor_v4.rs`](../../../../../crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs) carry the CPU side; [`butterfly_kernels_v4.cu`](../claude-457/butterfly-v4/src/butterfly_kernels_v4.cu) carries CUDA.
  - `cuda_backend.rs` gains `set_kv_trunk_grad`, and `gate0b-train` gains `--kv-trunk-grad`, recorded in the train report.
- **Unchanged:** the forward pass, the replay, the `UORBFY04` file, the client and the serving path. The copy gate's input and the value path stay stopped.
- **Tests:**
  - a new finite-difference test `kv_trunk_gradient_matches_finite_differences`;
  - two new trunk cases in the kit's `finite` GPU-vs-CPU parity, with a liveness check that the route moves trunk gradients and leaves the read's own unchanged.
- **The run (owner step 2):** [`gate0g/run.sh`](gate0g/run.sh).
  - It retrains `kv-ptr-adv` from `f0` on claude-466's 6,000 dialogs with claude-466's recipe, seed and batch order, plus `--kv-trunk-grad`.
  - `nokv` is claude-466's file, byte-identical; the ablated arm sets `g` to 0.
  - Scoring is claude-466's, unchanged.

## Measurements

| `m2-fresh256` and P/Q, through `uor-chat` | before (claude-466) | `kv-ptr-adv`, route on | ablated (`g` = 0) | `nokv` |
|---|---|---|---|---|
| complete | 85/256 | **121/256** | 0 | 0 |
| pairs (both questions right, distinct) | 0/128 | **22/128** | 0 | 0 |
| `role_swapped` complete (pairs) | 79 (0) | **33** (2) | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 |
| P exact (copied) | 0 (40) | 7 (32) | 0 (0) | 0 (0) |
| Q exact (copied) | 0 (36) | 8 (36) | 0 (0) | 0 (0) |

- **Decision rules from the sheet** ([`verdict.json`](evidence/run1/verdict.json)):
  - **SELECTS: met.** Pairs 22 ≥ 13; `role_swapped` is 88 below active complete (bar 20); the ablation removes 22 pairs (bar 13).
  - **M2 bar: missed** (22/52).
  - **NEAR_ZERO: no** (pairs > 6), so the separation diagnostic was not run (owner's branch: report and stop).
- **Against the sheet's predictions:** complete 121 (predicted 60–170), pairs 22 (2–60), `role_swapped` 33 (≤ complete − 20 = 101), ablated pairs 0 (≤ 2), P/Q 7 and 8 (0–20). All inside.
- **What the replies copy** (256 replies; [`order-classes.json`](evidence/m1-laptop/order-classes.json), [`pair-classes.json`](evidence/m1-laptop/pair-classes.json), from [`classes.jq`](evidence/m1-laptop/classes.jq)):
  - The replies copy the asked value 125 times, the other value 42 times, and neither 89 times. claude-466: 85, 82 and 89.
  - Asked fact told first: 70 asked, 16 other. Told last: 55 asked, 26 other.
  - Of the 128 pairs:
    - 23 have both replies containing their own value (22 of them exact, which is the pairs count);
    - 54 differ with one right;
    - 25 give both questions the same reply, one of them right (claude-466: 55);
    - 26 differ with neither right.
  - The same `classes.jq` run on claude-466's replay gives its counts within one row (asked 41/44 and other 42/39, against the 42/40 that claude-466's report states).
- **`role_swapped` now answers the other question:** with the pair mate's question, case 0 answers "porphyry belvedere." where this case's answer is "basalt loggia.". The reply follows the question asked, not the context alone.
- **Training:**
  - 2,000 steps on claude-466's batch order (`584f9b8b…489f`), 56 minutes on Wick's shared GPU (claude-466: 72).
  - loss_q15 at step 2,000: 22,814, against claude-466's 33,766. The train report records `kv_trunk_grad: true`.
  - Artifact sha `af926da4…887e`.
- **M1 and speed:**
  - The laptop's non-CUDA replay gives digest `bd68f2ad…3b479`, equal to Wick's GPU digest, also 121/256 and 22/128.
  - The laptop's `uor-chat` replies equal Wick's client replies byte for byte (`cmp`) on all 256.
  - **Decode speed: 1,526.4 tok/s** on the laptop CPU for the integer forward the client runs (`fresh256-replay`, `decode_tok_per_s`); claude-466's file gave 1,581.7.
    - The code path is unchanged. The reply lengths and the stop mix differ between the two files.
  - 777.6 tok/s for the Wick GPU replay with its CPU cross-check.
  - Client wall clock: 256 replies in 45 s on the laptop, timed by the shell (not recorded in a file), including a process start and model load per call.

**Verbatim pairs through `uor-chat`, `kv-ptr-adv` (route on):**

```
User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: What is my current job?
Assistant: basalt loggia.                            (accepted: basalt loggia.)       claude-466: porphyry belvedere.

User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: Where do I currently live?
Assistant: porphyry belvedere.                       (accepted: porphyry belvedere.)  claude-466: porphyry belvedere.

User: My current job is syenite annex.
User: I currently live in alabaster cloister.
User: What job do I currently have?
Assistant: syenite annex.                            (accepted: syenite annex.)

User: My current job is syenite annex.
User: I currently live in alabaster cloister.
User: Where do I live now?
Assistant: alabaster cloister.                       (accepted: alabaster cloister.)

User: My current job is porphyry belvedere.
User: I currently live in basalt loggia.
User: Which job do I have now?
Assistant: porphyry belvedere.                       (accepted: porphyry belvedere.)

User: My current job is porphyry belvedere.
User: I currently live in basalt loggia.
User: Remind me where I currently live.
Assistant: Noted.                                    (accepted: basalt loggia.)
```

P and Q, `kv-ptr-adv` (route on):

```
…What did they call the dog?   → They called the dog spoon.                              (accepted: They called the dog spoon.)
…What was the lane called?     → The cottage is named the gulls woke everyone at dawn.   (accepted: The lane was called powder.)
…What is the cafe named?       → The cafe named?  Assistant: The cafe named?  …          (accepted: The cafe is named load.)
```

Controls: ablated and `nokv` are 0 on every set, and `no_memory` is 0 on every file.

## Checks run at the head

- **Before the run** (code commit `e41fdc36`, unchanged since):
  - `~/.cargo/bin/cargo test --release -p uor-r4-native-vector`: 119 passed, including `kv_trunk_gradient_matches_finite_differences`.
    - It checks the read's share of the trunk gradient against a central difference: live on 576 of 640 coordinates, cosine 0.9964, relative L2 error 0.085, sign agreement 505 of 506.
    - With the route disabled it fails (live 0/640).
  - `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA): 22 passed.
  - **Finite parity on Wick:** 56 case runs, 0 diffs in loss, gradients, state, weights, AdamW and eval ([`finite.log`](evidence/finite/finite.log)).
    - In the f0 shape the route moves about 1.4M of 10.9M trunk gradients and 0 of the read's own.
- **`run.sh` instrument gates on Wick, all passed** ([`run.log`](evidence/run1/run.log)):
  - every input on its pin ([`inputs.sha256`](evidence/run1/inputs.sha256)), including claude-466's `nokv` (`1ed60d17…`) and its before-score files;
  - the train report has the route and claude-466's batch order;
  - 0 GPU token, read and gate diffs on every replay;
  - the exported conversations equal the panel's own turns;
  - client == replay on every scored set, text and stop;
  - the ablated gate is 0.
- **M1:** the laptop digest equals Wick's ([`kv-ptr-adv-fresh-replay-cpu.json`](evidence/m1-laptop/kv-ptr-adv-fresh-replay-cpu.json) `replay_digest`). This closes the sheet's last instrument rule.
  - The laptop used the tokenizer (`a9fb13f7…`) and panel (`1de2fc28…`, `3b5c5477…`) pinned on Wick, with `uor-chat` built at this branch (`--features chat-client,butterfly-v4-client`).
- **Evidence kept small:** the three model files stay on Wick (shas in [`artifacts.sha256`](evidence/run1/artifacts.sha256)).
  - The per-case conversation and reply folders are not committed, as in claude-466: each client folder keeps its `replies.json` (`m2`) or `score.json` (P/Q), and `*-exported-turns.json` holds the `m2` turns.
  - claude-466's before-score files are not re-committed; they are byte-identical to [its evidence](../claude-466/evidence/run2/), checked with `cmp`.

## Skills used

- **`native-space-cycle`:** the route lives in the one integer training state.
  - The CPU and CUDA paths are equal at 0 diffs.
  - The replay is bit-identical between the Wick GPU, the Wick CPU and the laptop CPU, and the ordinary client equals the replay on every row.
- **Pre-registration (§4.5):** the sheet, the predictions, `run.sh` and the decision rules were committed and rated FIT before any reply was seen.
- **Rivals:**
  - **R1 (the dropped gradient is the root cause): supported, not complete.** With the route on, the question chooses the copied fact (asked 125 against other 42; `role_swapped` −88). But pairs reach 22, not 52.
  - **R2 (the question is gone before `Assistant:`): not tested.** Its diagnostic was pre-registered only for pairs ≤ 6. The wording table above shows which wordings still fail (imperatives and "What is my … job" questions); it does not say why.
  - **R3 (the copy path ignores the query): falsified.** The asked-versus-other split moved from 85/82 to 125/42.
  - **R4 (the route destabilises training): falsified.** Final loss is 22,814 against 33,766, and complete rose.
- **L-007:** every Wick instrument gate passed before any score was read; the M1 digest was checked afterwards on the laptop and passed.
- **L-010:** `no_memory` and `role_swapped` are reported on every file.

## Still open

- **Owner hard stop (pairs jumped cleanly, SELECTS):** this unit reports and stops. It starts no design unit and runs no variant, second recipe or extra steps.
- **What the numbers point at, for the owner to decide:** the read now follows the question for "Where…" and "What job…" wording. Two kinds still fail:
  - imperatives ("Remind me…", "Tell me…") are taken as statements and acknowledged;
  - two "What is my … job" wordings still pick the home fact.
- The Studio library encoder still alternates (from claude-466).
- The trained files and run folder are kept on Wick (`~/work/claude/c467/run1`); nothing was deleted.

## Plain summary

The model's memory read had a bug: during training, the part of the error signal that should teach the model which fact a question asks for was thrown away. This unit routes that signal back into the model, and retrains it exactly as before.

Now the question picks the fact. For the same two told facts, the job question gets the job and the home question gets the home in 22 of 128 pairs (before: 0), and complete answers rose from 85 to 121 of 256. Swapping in the other question now changes the answer (79 → 33 on that control).

The bar is 52 pairs, so it is still missed. The remaining misses are mostly "Remind me…" and "Tell me…" questions answered with "Noted.", and two job wordings that still return the home. Replies match byte for byte between the GPU, the laptop and the ordinary chat client, at 1,526 tok/s on the laptop.
