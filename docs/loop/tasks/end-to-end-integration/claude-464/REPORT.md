# REPORT: end-to-end-integration, claude-464 (CUDA mirror of the advancing copy, then Gate 0e: `kv-ptr-adv` trained on claude-462's data): **FAIL on W only: M 17 → 33/64 and S 41 → 52/64 pass their bars; W 2 → 8/64 misses ≥ 20; 17 of 56 two-word misses stop at the space; P and Q 0 copied**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0e/SHEET.md](gate0e/SHEET.md) (FIT, two non-author rounds). Follows [claude-462](../claude-462/REPORT.md) and [claude-463](../claude-463/REPORT.md). Owner approval: "Yes, mirror + Gate 0e" (about 2026-12-01T01:00Z).

## What did not work, first

- **[claude] The Wick verdict is FAIL: rule 3 (W) missed; rules 2, 4 and 5 held** ([`evidence/run1/verdict.json`](evidence/run1/verdict.json)). The instrument checks (rule 1) all passed, so this is a model result, not an instrument one (L-007).

  | Rule | Bar | `kv-ptr-adv` | claude-462 `kv-ptr` | Met |
  |---|---|---|---|---|
  | 2, M exact | ≥ 32 and ≥ `kv-ptr` + 10 | 33 | 17 | yes |
  | 3, W exact | ≥ 20 and ≥ `kv-ptr` + 10 | 8 | 2 | **no** |
  | 4, S exact | ≥ 36 | 52 | 41 | yes |
  | 5, ablated ≤ `nokv` + 5 on M exact and Q copied | | 0 and 0 | (`nokv` 0 and 0) | yes |

- **Predictions that missed:** W exact 8 (predicted 10–45), P copied 0 (3–30), Q copied 0 (3–35), all below their ranges. M 33 (25–55), S 52 (35–60) and ablated 0 (≤ 5) fell inside theirs.
- **[claude] Many two-word values now stop at the space.** In these replies the advancing copy finishes the first word and then the reply ends. On W, 17 of 56 misses are the expected sentence cut exactly at the space between the two words, against 7 for claude-462's `kv-ptr` ([`evidence/run1/miss-kinds.json`](evidence/run1/miss-kinds.json)):

  | Expected | Reply |
  |---|---|
  | The answer was dedicate ochraceous. | The answer was dedicate. |
  | The answer was convictism gyrene. | The answer was convictism. |
  | The sign says polyantha parathion. | The sign says polyantha parath. |
  | Tomas named the boat parotic dislocated. | Tomas named the boat parotic dislike. |

  W reply kinds, `kv-ptr` → `kv-ptr-adv`: exact 2 → 8, cut at the space 7 → 17, cut mid-word 10 → 13, other 45 → 26.
- **[claude] Why the copy stops at the space is not settled by this run.** At the 17 space stops, the read's own re-query has its top pick on the next word's first piece in 4 of 17, with mean mass 8,375/32,768 on the passage (31,360 at the value's first piece). But in a cursor step the copy votes come from the cursor, and the replay report does not log the cursor. So this run cannot separate "the cursor sits on the next word and the head picks `.`" from "the cursor was lost at the space". That is an instrument gap in the report, not a measured mechanism.
- **[claude] New prose: P and Q copied 4 → 0 and 1 → 0.** The replies still borrow other passages' sentences:

  | Expected | Reply |
  |---|---|
  | The lane was called powder. | The box is kept under the gulls woke. |
  | The cafe is named load. | The word on the card is the cafe. |
  | They called the dog spoon. | The song is three minutes long. |
  | The lane was called alexanders. | The robot was the lane. |

  The pointer still reads on P and Q (forced mean gate 15,902 and 15,903; forced mass 7,607 and 8,545; claude-462 10,294 and 10,827). The expected token is the forced argmax on 8/64 P and 16/64 Q (claude-462: 15 and 17). The sheet did not grade P and Q (claude-462's R3; the advance does not target frames).
- **Some replies still loop or run on.** S: "Felix wrote overbrebrebrebre…" for "powder"; "The horse is named bed, and Jonah named the boat." for "bed". S run-ons fell from 7 to 4 against claude-462 ([`evidence/run1/miss-kinds.json`](evidence/run1/miss-kinds.json), S rows).
- **Training loss is higher:** 10,268 (Q15) at step 2,000, against `kv-ptr`'s 8,429, on the same batch order.

## What changed

- **CUDA mirror of the advancing copy** ([`claude-457/butterfly-v4/src/butterfly_kernels_v4.cu`](../claude-457/butterfly-v4/src/butterfly_kernels_v4.cu), [`cuda_backend.rs`](../claude-457/butterfly-v4/src/cuda_backend.rs)). The cursor, its weights and the kept votes join the per-sequence workspace. The copy votes come from the cursor when it is set, and the backward pass skips the picks' copy gradient on cursor steps, as claude-463's CPU path does. `kv_on` bit 4 carries the flag. claude-463's refusal of the flag on CUDA is removed.
- **Two finite parity cases with the advance** (`cmd_finite` in [`main.rs`](../claude-457/butterfly-v4/src/main.rs)). They use a d64 carry/BOS/EOS case and the D=1024, L=6 `f0` shape, on a token stream that repeats a 5-token span. Each also checks liveness: chunk 0's CPU loss must differ with the flag off, or the case fails as vacuous.
- **Arm `kv-ptr-adv`** in [`gate0b.rs`](../claude-457/butterfly-v4/src/gate0b.rs). The train and replay reports carry `copy_pointer.advance`.
- **Scripts:** [`gate0e/run.sh`](gate0e/run.sh). It pins the inputs and claude-462's controls to this build, then trains, ablates, scores five sets and writes the verdict. claude-462's `score.sh` and data are unchanged.
- **No recipe or data change.** The flags, seed and data are claude-462's; the batch order equals `kv-ptr`'s.

## Measurements

All on Wick's 4090, shared with another lab's job (its pid untouched), $0, no pod. `kv-ptr-adv` sha `9485aacf…28f9`, `kv-ptr-adv-ablated` `85ea2287…58c7` ([`evidence/run1/artifacts.sha256`](evidence/run1/artifacts.sha256)); `f0` `8b67ccef…a90f`, pinned.

| Set | File | Exact | Pairs | `value_copied` | Partner | Mean `g` fact / frame | Forced argmax | Forced mass (Q15) |
|---|---|---|---|---|---|---|---|---|
| S | `kv-ptr-adv` | 52 | 23 | 56 | 64 | 17,150 / 15,175 | 57/64 | 26,217 |
| M | `kv-ptr-adv` | 33 | 10 | 36 | 64 | 17,220 / 15,274 | 54/64 | 27,143 |
| W | `kv-ptr-adv` | 8 | 0 | 8 | 64 | 17,198 / 15,331 | 58/64 | 27,842 |
| P | `kv-ptr-adv` | 0 | 0 | 0 | 0 | — / 15,297 | 8/64 | 7,607 |
| Q | `kv-ptr-adv` | 0 | 0 | 0 | 0 | — / 15,090 | 16/64 | 8,545 |
| all five | `kv-ptr-adv-ablated` | 0 | 0 | 0 | 64 (S, M, W), 0 (P, Q) | 0 / 0 | ≤ 1/64 | as `kv-ptr-adv` |

- Against claude-462's `kv-ptr`: S 41 → 52, M 17 → 33, W 2 → 8, P copied 4 → 0, Q copied 1 → 0. `nokv` is 0 on every set (claude-462).
- **M replies the advance finished** (claude-462 reply → this reply): "crab" → "crablike", "rabbit" → "rabbitskin", "orsell" → "orseller", "slogen" → "slogger", "tyrocrocrocro…" → "tardily". M reply kinds: exact 17 → 33, cut mid-word 11 → 7, other 32 → 19, run-on 3 → 4.
- **R2 margin** (M `value_copied` − M exact): 36 − 33 = 3, below the sheet's 8.
- **Training:** 4,272 s, final loss 10,268. Batch order `44e3bb66…1386`, equal to claude-462's. Copy pointer `dim` 1,024, `b` 7,618, `advance: true`.
- Full table: [`evidence/run1/summary.json`](evidence/run1/summary.json); every reply, client and replay: `evidence/run1/*-replies.json` and `*-client-score.json`.

## Checks run at the head

- **Finite parity on Wick, before training** ([`evidence/parity/finite.log`](evidence/parity/finite.log)): "Gate 2 V4 finite parity PASSED (0 diffs across every config including D=1024, carry streaming and the advancing copy)". Liveness held on all eight advance chunks; for example d64 chunk 0 gave CPU loss 68,726,549 with the flag and 80,413,682 without.
- **Controls pinned to this build** ([`evidence/run1/controls-pin.jsonl`](evidence/run1/controls-pin.jsonl), 10/10 `equal: true`). claude-462's `kv-ptr` and `nokv`, replayed by this build with `--gpu` on all five sets, reproduce claude-462's digest, `fact_hits` and `value_copied` with 0 GPU diffs. Six inputs hash equal to claude-462's. The full control replays stay on Wick; their hashes are in the pin file.
- **`run.sh` gates, all passed:**
  - the `f0` pin, and a batch order equal to claude-462's;
  - `advance: true` in the trained file and in every scored replay;
  - 0 GPU token, read and gate diffs on all 10 scored replays;
  - every replay report has its metrics;
  - client == replay in reply text and stop on every turn, and in counts;
  - every set is 64 turns, and the ablated gate is 0 on every set.
- **M1** ([`evidence/m1/m1-digest-check.json`](evidence/m1/m1-digest-check.json), both `equal: true`). `gate0b-replay` was built without CUDA on this laptop from this branch and run on the copied `kv-ptr-adv` (sha checked). Its digests equal Wick's on M (`d5f235…53e3`) and Q (`abf2ee…7c83`) ([`evidence/m1/m1-kv-ptr-adv-digests.jsonl`](evidence/m1/m1-kv-ptr-adv-digests.jsonl)). `verdict.json` keeps the `m1_digest: "pending"` that `run.sh` writes, since M1 runs after it.
- `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA) at `444825dfc`: 22 passed.

## Skills used

- `native-space-cycle`: one integer state and file format (`UORBFY04` header bit 3 for the advance). Training and serving use the same typed operators. The replay is bit-identical across CUDA, the Wick CPU and the M1, reads and gates included.
- **Pre-registration (§4.5):** the mirror got a fresh-context non-author review (FIT). The sheet got two rounds: round 1 NOT FIT (the controls were not pinned to the build), round 2 FIT after the fixes ([SHEET §7](gate0e/SHEET.md)).
- **Rivals, as the sheet set them:**
  - **R1 (the gate closes after the first piece):** falsified as written, since rule 2 held (M 33). **[claude] Reading, set after the run:** a narrower form fits W, where the copy now stops at the space between two words (17 of 56 misses). Whether the cursor or the gate ends it is not measured (above).
  - **R2 (the gate never closes; run-on):** not supported. The margin is 3 < 8, and run-ons are few (M 4, S 4).
  - **R3 (the flag costs the single-token copy):** not supported. S rose 41 → 52.

## Still open

- **The sheet's §6 branch that applies is R1** (in its narrower, word-boundary form, read after the run). It says the next step is a design unit, not a run. **[claude] One step is proposed to the owner in the PR, not run:** log the cursor (entry and weight) in the replay's per-step reads, then re-score this same `kv-ptr-adv` on W, P and Q on Wick with `--gpu`. No training. That separates "cursor on the next word, head wins" from "cursor lost at the space" before any design.
- **No variant was run.** More steps, a different mix or a stop rule would each be a new configuration; the abandon rule ends the unit here (§4.1).
- **Code review notes, not blocking** (fresh-context exact-head review, APPROVE): `kv_on` with the advance bit but no copy bit is silently a plain read (Rust never sends it; a host-side refusal would make it explicit); `reset_votes` is cleared on every step, which is safe only while the advance stays inside the copy branch; the liveness check covers chunk 0 only (carry-chunk parity covers later chunks indirectly).
- **P and Q stay at 0.** They need a trained reply frame for new prose (claude-462's R3), which the advance does not address.
- **The panel instrument from claude-461** (the client refuses consecutive user turns) is unchanged. The M2 headline is unchanged.
- The D94 freeze stays. Both checkpoints stay on Wick under `~/work/claude/c464/run1`. The laptop M1 copy and builds are deleted at close.

## Plain summary

The last run taught the model to copy new words from a passage, but it stopped part-way through longer words ("pyridinium" → "pyridin"). claude-463 changed how the copy moves: after copying one piece, it steps to the next piece of the same passage instead of searching again. This run moved that change onto the GPU, checked it gives exactly the same numbers as the CPU version, and retrained the model with nothing else changed.

Longer single words now come out whole about twice as often: 33 of 64 instead of 17 ("crab" → "crablike"). The old one-word skill also improved, from 41 to 52 of 64. Two-word answers improved only from 2 to 8 of 64, short of the 20 the plan required, so the run is marked a fail. Of the 56 two-word answers it missed, 17 write the first word and stop at the space (the last run: 7). This run does not show whether the copy loses its place at the space or the model simply prefers to end the sentence. The proposed next step is to record where the copy points at each step, using this same model, before changing anything.
