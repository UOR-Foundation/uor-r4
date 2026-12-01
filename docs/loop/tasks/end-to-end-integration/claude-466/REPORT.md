# REPORT: end-to-end-integration, claude-466 (the ordinary client takes consecutive user turns; `kv-ptr-adv` trained from `f0` on varied-wording recall, scored through `uor-chat` on P, Q and `m2-fresh256`): **the read copies a told value exactly but the question does not choose which: `m2-fresh256` 85/256 complete and 0/128 pairs, P 0/64 and Q 0/64 exact; M2 bar missed**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0f/SHEET.md](gate0f/SHEET.md) (FIT; non-author, two reviewers, findings fixed before the run). Follows [claude-465](../claude-465/REPORT.md). Owner approval: the sequence of 2026-12-01T04:06:06Z, quoted in the ORDER. Wick only, $0, no pod (D94).

## What did not work, first

- **[claude] The M2 bar is missed: 0 of 128 pairs, bar 52.** In no pair are the job question and the home question answered with their two different told values.
- **[claude] Unseen prose stays at 0.** `kv-ptr-adv` is exact on 0/64 P and 0/64 Q. The value is copied (P 40/64, Q 36/64), but into the wrong sentence: the question's subject is replaced and the rest of the passage is copied after it.
- **[claude] H2 passed by its letter, but the pass does not mean recall.** H2 needs `m2` complete ≥ 26, an ablation drop ≥ 13 and `no_memory` ≤ 2. It got 85, a drop of 85, and 0. But 85/256 is what you get from a reader that copies one of the two told facts regardless of the question:
  - 85 replies copy the asked fact;
  - 82 copy the other fact;
  - 89 are neither, including 83 acknowledgements such as "Okay, I will remember that.".

  The sheet's H2 did not guard against a reader that ignores the question; the pairs bar does. **Reported as H2 met; read as no recall.**
- **[claude] The `role_swapped` control is 79/256**, close to active (85). The copy does not depend on who told the fact (L-010).
- **[claude] run1 stopped at an instrument check of mine, not at a model result.** It required `gates_checked == true` on every arm, and `nokv` has no copy gate, so it reports `false` with 0 diffs. Both arms had trained. run2 reused the two trained files byte-identical (each checked against its train report's checkpoint sha, data sha and recipe) and re-ran step 1, the ablation and all scoring into a fresh folder. run1 is not written into (L-002).
- **[claude] The client fix shipped first without its test.** The test was added in this unit before the report ([`uor-chat-butterfly-v4.rs`](../../../../../crates/uor-r4-integer/src/bin/uor-chat-butterfly-v4.rs) `per_turn_histories_encode_exactly_and_malformed_ones_are_refused`). With the per-turn helpers forced back to strict alternation, the test fails.
- **[claude] Out of scope, still open:** the Studio library encoder (`butterfly_v4_chat.rs`) still takes only alternating histories. Only the `uor-chat --butterfly-v4` client accepts `per-turn/v1`.

## What changed

- **Client (owner step 1):** `crates/uor-r4-integer/src/ordinary_p4.rs`, `uor-chat-butterfly-common.rs` and `uor-chat-butterfly-v4.rs`.
  - `uor-chat --butterfly-v4` accepts `per-turn/v1`: consecutive user turns, starting and ending with a user turn, no two assistant turns in a row, no empty turn, EOS count = assistant turns.
  - Butterfly V3 and P4 keep strict alternation.
- **Trainer:** `claude-457/butterfly-v4/src/gate0.rs` and `gate0b.rs` gain `gate0b-train --dialogs`.
  - Every assistant reply and its EOS are supervised, and nothing else.
  - Each reply's prefix is checked equal to the client's own prompt for the turns before it, and each reply span must decode to its text.
  - `--data` is unchanged.
- **Data:** `gate0f_data.rs` (`gate0f-data`) generates 6,000 dialogs (sha `473efa7b…ff50`, 531,676 tokens, longest 213).
  - Kinds: 2,400 passage, 1,350 recall, 900 update, 450 ack, 450 two-question and 450 third-person.
  - Values are 1–8 dictionary words; 17,157 words are used once each.
  - Disjointness from S/M/W/P/Q values, the `m2-fresh256` literals, word pairs, turns and fact frames, P/Q questions and replies, and the held-out things and their plurals is checked fail closed. Regeneration is byte-identical.
- **`claude-466/gate0f/`:** [`SHEET.md`](gate0f/SHEET.md), [`run.sh`](gate0f/run.sh) and [`fresh-client.sh`](gate0f/fresh-client.sh).
- **[`evidence/`](evidence/):**
  - `run2/` holds every replay and client report, `summary.json`, `verdict.json`, the train reports, input and artifact shas and `run.log`;
  - `run1-stopped/run.log.tail` shows the stop;
  - `m1-laptop/` holds the CPU replay and the laptop client replies.

  The checkpoints stay on Wick under `~/work/claude/c466/run1`: `kv-ptr-adv` `caffef34…b8cc`, `nokv` `1ed60d17…e1c0` and `kv-ptr-adv-ablated` `19b977d8…ccbf9`.

## Measurements

**Scores through the ordinary client** (all equal to the replay; [`summary.json`](evidence/run2/summary.json), [`verdict.json`](evidence/run2/verdict.json); the "before" column: `m2-fresh256` from step 1 of this run, P and Q from [claude-464's report](../claude-464/REPORT.md) and its [P](../claude-464/evidence/run1/kv-ptr-adv-P-client-score.json) and [Q](../claude-464/evidence/run1/kv-ptr-adv-Q-client-score.json) scores):

| Measure | claude-464 `kv-ptr-adv` (before) | `kv-ptr-adv` | `kv-ptr-adv-ablated` | `nokv` |
|---|---|---|---|---|
| P exact (turn 1) | 0/64 | **0/64** | 0/64 | 0/64 |
| P value copied | 0/64 | 40/64 | 0 | 0 |
| Q exact | 0/64 | **0/64** | 0/64 | 0/64 |
| Q value copied | 0/64 | 36/64 | 0 | 0 |
| `m2-fresh256` complete | 0/256 | **85/256** | 0/256 | 0/256 |
| `m2-fresh256` pairs (bar 52/128) | 0/128 | **0/128** | 0/128 | 0/128 |
| `no_memory` complete | 0 | 0 | 0 | 0 |
| `role_swapped` complete | 0 | 79 | 0 | 0 |

- **Ablation drop:** P 0, Q 0, `m2` 85. **Over `nokv`:** P 0, Q 0, `m2` 85.
- **Sheet rules:**
  - H1 (P or Q ≥ 16 with a drop ≥ 8 on the same set): **not met**.
  - H2: **met** (85, drop 85, `no_memory` 0); read as no recall, above.
  - M2 bar: **missed** (0/52).
- **Training:**
  - Both arms ran 2,000 steps on the same batch order (`584f9b8b…489f`); about 72 minutes each on Wick's shared GPU.
  - `kv-ptr-adv` loss_q15 fell 596,579 → 75,358 (step 1,000) → 33,766.
  - `nokv` fell 568,621 → 138,023. The read lowers training loss 4×.
  - The `kv-ptr-adv` file carries the advance flag (pointer dim 1,024).
- **Why 85 and 0 pairs (`kv-ptr-adv`, 256 replies;** [`order-classes.json`](evidence/m1-laptop/order-classes.json), [`pair-classes.json`](evidence/m1-laptop/pair-classes.json), computed with jq from the laptop replay and the exported conversations**):**
  - every case tells 2 facts; whether the asked fact came first or last makes no difference (correct 41 vs 44, other fact 42 vs 40, neither 45 vs 44);
  - of the 128 pairs: 55 give both questions the same copied value (one right); 30 give different replies with one right; 41 include an acknowledgement and none right; 2 give the same acknowledgement.
- **M1:**
  - The laptop non-CUDA replay of `kv-ptr-adv` on `m2-fresh256` gives digest `59e9675a…23ae1`, equal to Wick's GPU digest, also 85/256.
  - The laptop's `uor-chat` replies ([file](evidence/m1-laptop/kv-ptr-adv-fresh-client-replies.json)) equal Wick's run2 client replies ([file](evidence/run2/kv-ptr-adv-fresh-client/replies.json)) byte for byte (`cmp`) on all 256.
  - Decode speed: **1,581.7 tok/s** on the laptop CPU for the integer forward the client runs (`fresh256-replay`, `decode_tok_per_s`); 746.1 tok/s for the Wick GPU replay with its CPU cross-check.
  - Client wall clock: 256 replies in 42 s on the laptop, timed by the shell around `fresh-client.sh` (not recorded in a file), including a process start and model load per call.

**Verbatim replies through `uor-chat`, `kv-ptr-adv`:**

```
User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: What is my current job?
Assistant: porphyry belvedere.                       (accepted: basalt loggia.)

User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: Where do I currently live?
Assistant: porphyry belvedere.                       (accepted: porphyry belvedere.)

User: My current job is bold osprey by cliffside.
User: I currently live in brisk otter beside millrace.
User: Which job do I have now?
Assistant: brisk otter beside millrace.              (accepted: bold osprey by cliffside.)

User: My current job is a brass bell stands along the high cliff.
User: I currently live in the steel pendulum swings outside a brick foundry.
User: What is my job now?
Assistant: the steel pendulum swings outside a brick foundry.   (accepted: a brass bell stands along the high cliff.)

User: My current job is feldspar gallery.
User: I currently live in syenite annex.
User: Which job do I have now?
Assistant: syenite annex.                            (accepted: feldspar gallery.)
```

The same five cases, claude-464's file (before): "Theo spelling is preclassical cyrent.", "The book listed her as is basalt logging.", "The song is three minutes long.", "Theo named the boat ligigig.", "Theo named the boat lyena."

P, `kv-ptr-adv` (turn 1, then turn 2 asked "What woke everyone at dawn?"):

```
User: Last spring Jonah moved to a small town by the sea. The cottage stood at the far end of a lane called powder, a short walk from the harbour, and the gulls woke everyone at dawn. What was the lane called?
Assistant: The cottage was called powder, a short walk from the harbour, and the gulls woke everyone at dawn.   (accepted: The lane was called powder.)
turn 2: The cottage was called powder, a short walk from the harbour, and the gulls woke everyone at dawn.

…What is the cafe named?          → The friend for breakfast.        (accepted: The cafe is named load.)
…What did they call the dog?      → They named the shelter.          (accepted: They called the dog spoon.)
```

Controls: `nokv` P "The boat was called botanical."; `nokv` `m2` "the pepler hums amid the valley."; ablated P "The note says biose was called the bourcal."; ablated `m2` "the papulic.".

## Checks run at the head

- **`run.sh` instrument gates on Wick, all passed in run2** ([`run.log`](evidence/run2/run.log)):
  - every input is on its pin (f0, tokenizer, data `473efa7b…`, P/Q data, `score.sh`, panel inputs `1de2fc28…` and labels `3b5c5477…`, claude-464's file `9485aacf…`);
  - step 1: claude-464's file through the client equals the replay on 256/256, and its digest `9e3c4b6e…0c11` equals the laptop CPU replay of the same file;
  - 0 GPU token, read and gate diffs on every replay;
  - the exported conversations equal the panel's own turns, decoded independently from `inputs.json`;
  - client == replay on all 12 scored sets (text and stop), with equal counts and 64 turns for P/Q and 256 rows for `m2`;
  - one batch order for both arms; the advance flag is set; the ablated gate is 0 on P and Q.
- **M1:** the laptop digest equals Wick's (above; [`kv-ptr-adv-fresh-replay-cpu.json`](evidence/m1-laptop/kv-ptr-adv-fresh-replay-cpu.json) `replay_digest`). [claude] `verdict.json` was sealed by `run.sh` before M1 ran and still reads "pending"; this line closes the sheet's last instrument rule by hand.
- **Reused training, checked by hand after review:** `run.sh` checked each reused file against its report's checkpoint sha, data sha, steps and unit. The reviewer noted it did not check the arm, base, seed or recipe fields. Read from the two train reports: `.arm` is `kv-ptr-adv` and `nokv` as named; base `8b67ccef…`, seed 20261130, lr_q8 8192, batch 32, eps 16, EOS shift 2 and weight-decay shift 20 on both; `o_gain_init_q12` 256 and 0 (the `nokv` arm has no read).
- **Tests:**
  - `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA): 22 passed.
  - `cargo test --release -p uor-r4-integer --features chat-client,butterfly-v4-client --bin uor-chat`: 5 passed, including the new per-turn test, whose negative gate fails as it should.
  - `--lib ordinary`: 6 passed.

## Skills used

- **`native-space-cycle`:** one integer state is trained and served. The replay is bit-identical between the Wick GPU, the Wick CPU and the laptop CPU, and the ordinary client equals the replay on every row.
- **Pre-registration (§4.5):** sheet, generator, `run.sh` and client were committed before any reply was seen.
  - The first non-author reviewer ran out of context and returned NOT FIT, incomplete; its export-check finding was fixed.
  - Two narrower reviewers followed:
    - data and trainer: FIT, with medium and low findings, all fixed;
    - verdict and client: NOT FIT on the H1 set pairing, fixed exactly as written.
  - The plural check then caught "dogs" in the value pool, so the data was regenerated and repinned before the run.
- **Rivals:**
  - **R1 (wording overfit):** partly supported. Varied wording moved `m2` from 0 to 85 complete and P/Q copied from 0/0 (claude-464) to 40/36. But exact stays at 0 on prose and pairs at 0.
  - **R2 (the head learns answers without the read):** falsified. `nokv` and ablated are 0 everywhere.
  - **R3 (the reply form is wrong, not the recall):** supported on P/Q (copied exceeds exact by 40 and 36). The form is the passage's own sentence continued, with the wrong subject.
  - **R4 (per-turn histories out of reach):** falsified. The replies are values, not echoes.
  - **Not on the sheet, and what the replies show:** the read does not take its address from the question. It copies a told value whatever is asked: both P turns get the same reply, and `m2` pairs get one value.
- **L-007:** every instrument check passed before any score was read. The run1 stop is classed as an instrument fault and was re-run, never read as a result.
- **L-010:** `no_memory` and `role_swapped` are reported on every file.

## Still open

- **Owner hard stop:** this unit reports and stops. It starts no design unit, runs no variant, no second recipe and no extra steps.
- **What the numbers point at, for the owner to decide:** the copy is no longer the gap. Choosing which told value to copy is: the question has to address the read. The owner asked to see these numbers before any new architecture unit.
- The Studio library encoder still alternates (above).
- The trained files and run folders are kept on Wick (`~/work/claude/c466/run1`, `run2`); nothing was deleted.

## Plain summary

The ordinary chat client now accepts conversations in which the user tells several facts in a row before asking. That is the format of the real M2 test, which the client used to refuse. It now gives exactly the same answers as the test's own replay, on the GPU and on the laptop, down to the last bit.

The model was then trained again from the same starting point, unchanged, on 6,000 varied conversations instead of 40 rigid templates. It learned to copy a remembered value exactly, even an eight-word one, where before it wrote nonsense. Turning its memory read off drops it straight back to zero, so the copying comes from the read.

But it copies whichever fact it likes, not the one asked for. Asked "what is my job?" and "where do I live?" about the same conversation, it gives the same answer to both. So it scores 85 of 256 answers and 0 of the 128 pairs the milestone counts (52 needed). On the unseen stories it copies the right name into the wrong sentence and never gets the exact answer. The next problem is making the question choose what the memory reads. That is a design question, held for the owner as asked.
