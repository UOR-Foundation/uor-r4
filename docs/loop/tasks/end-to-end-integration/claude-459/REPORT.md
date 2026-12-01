# REPORT: end-to-end-integration, claude-459 (Gate 0c: integer pointer/copy readout on the merged `UORBFY04` read, high-entropy novel facts): **Gate 0c PASSED**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0c/SHEET.md](gate0c/SHEET.md) (FIT, round 1). Follows [claude-458](../claude-458/REPORT.md) (Gate 0b, FAILED).

## What did not work, first

- **[claude] 5 of 64 held-out fact replies miss.** Each one copies the right word and then ends the sentence early: it stops at natural EOS without the template's tail.
  - `B-spelling-08` orig: "Milo spelled hair." (wanted "Milo spelled hair correctly.")
  - `B-spelling-08` edit: "Milo spelled safely." (wanted "… safely correctly.")
  - `B-notebook-16` orig: "Felix wrote decide." (wanted "… decide in the notebook.")
  - `B-notebook-16` edit: "Felix wrote agreed." (wanted "… agreed in the notebook.")
  - `B-spelling-24` orig: "Milo spelled leave." (wanted "… leave correctly.")
  - All five are in two templates, `spelling` and `notebook`, where the fact word sits in the middle of the reply rather than at its end. The cause is not diagnosed. The copied word itself is right in 64 of 64 replies (the forced readout below), so the miss is in the frame after the copy, not in the copy.
- **[claude] The gate is not selective.** On Pool B, the mean copy gate `g` is 24,784 at fact steps and 20,921 at frame steps (Q15, 32,768 = all pointer). So the trained model leans on the pointer for most of every reply, not only for the fact word. This passes the directive's bars, but it is not yet the "copy only the fact" behaviour; the frame words it copies happen to be in the passage too.
- **[claude] `nokv` memorized trained words but never generalized.**
  - On Pool A (trained words, first 512 turns), `nokv` gets 193/512. On Pool B it gets 0/64.
  - On every Pool B turn, `nokv` writes the right sentence with a different word, and every word checked is a Pool A word: "Felix wrote show in the notebook." for "powder"; "boot" and "grab" for "load" and "scale".
- **[claude] Ablating the copy gate removes nearly all of the trunk's facts, even trained ones.** `kv-ptr-ablated` gets 24/512 on Pool A (`nokv` 193/512). So in `kv-ptr` the copy work moved into the pointer; the trunk alone no longer carries most trained facts.
- **The PASS is the model, not the instrument** (L-007). Each check below ran before the verdict was written, and any failure would have stopped `run.sh` first:
  - **GPU against CPU:** 0 token, read and gate diffs, on every arm (8,210, 8,252 and 8,212 positions).
  - **Client against replay:** equal on reply text and stop for all 128 turns on every arm, with 0 client errors.
  - **Counts:** client and replay agree on every count, on every arm.
  - **Batch order:** both training arms used the same batch order.
  - **Ablation:** the ablated arm's gate reads 0 at every fact and frame step (`run.sh` exit 8 otherwise).
  - **M1 against Wick:** the M1 replay of `kv-ptr` has the Wick digest, `00ba33ce4988e58574a6cc053e1fd3d5c913c978baff879baee7f344b16434d6` ([`evidence/m1/verdict-final.json`](evidence/m1/verdict-final.json)).
  - **Pool overlap:** 0 fact tokens shared between Pool A and Pool B, and 0 Pool B fact tokens in any Pool A reply, checked by `gate0c-data` before training.

## What changed

- **Integer pointer/copy readout** on the merged read: `P_final = ((32768 − g)·P_head + g·P_copy) >> 15`, with `g = clamp(2·b_q14 + rs(w·n, 24), 0, 32768)`. `b_q14` starts at 4096, so `g` starts at 8192.
  - No float, sigmoid, softmax or exp. `P_copy` is the read's own weights summed onto the 64×64 head's coarse cells and fine slots of the passage tokens.
  - Present in the CPU reference, the CPU prepared path and the CUDA kernels. On the GPU, `kv_on = 3` (value 2 set on top of the read's 1) marks it; in the file it is header flag 4.
- **`gate0c-plant`:** pins `f0`, sets `g = 32768`, and checks that an unseen token in the passage is emitted on the CPU reference, the CPU prepared path and the GPU, in two layouts.
- **`gate0c-data`:** high-entropy single-token dictionary words.
  - 1,717 candidates. Pool A: 1,652 words, each used once, in 1,652 conversations. Pool B: 32 passages × 2 versions over 64 other words.
  - 16 "any-word" templates (password, label, boat name, …), so the frame cannot predict the word.
  - Fails closed on any overlap.
- **Arms, replay and ablation:**
  - `gate0b-train --arm kv-ptr` trains the gate.
  - `gate0b-ablate --target copy` zeroes `w` and `b_q14`, so `g = 0`.
  - `gate0b-replay` gains:
    - a gate check on the GPU;
    - `g` at fact steps against frame steps, counted on the expected path only;
    - `fact_mass_q15`;
    - a teacher-forced fact-step readout;
    - `--split A --limit N`.

## Measurements

The bars are the owner's: `kv-ptr` ≥ 32/64 facts and ≥ 16/32 pairs; `nokv` ≤ `kv-ptr` − 20; `kv-ptr-ablated` at `nokv`'s level (≤ `nokv` + 5); 0 GPU↔CPU↔M1 diffs.

- **How the bars were read.** The "+ 5" tolerance is the lab's pre-registered reading of "at `nokv`'s level" ([SHEET.md](gate0c/SHEET.md) §4, as in Gate 0b). Here it is not used: both arms score 0/64.
- **The ablated gate was read on real steps.** It reads 0 on 64 fact steps (not on zero steps) and on 956 frame steps.
- **Where the M1 leg is checked.** `run.sh` checks the GPU↔CPU leg on Wick. The M1 leg is a separate digest comparison, made after the run, in [`evidence/m1/verdict-final.json`](evidence/m1/verdict-final.json).

| | `kv-ptr` | `nokv` | `kv-ptr-ablated` |
|---|---|---|---|
| Pool B facts (exact reply to EOS) | **59/64** | 0/64 | 0/64 |
| Pool B pairs (both versions exact) | **29/32** | 0/32 | 0/32 |
| Pool B partner replies | 64/64 | 64/64 | 64/64 |
| Natural EOS | 128/128 | 128/128 | 128/128 |
| Mean `g`, fact steps / frame steps (B) | 24,784 / 20,921 | 0 / 0 | 0 / 0 |
| `fact_mass_q15` at the fact step (B) | 32,630 | 0 (no read) | 32,630 |
| Forced fact step: greedy = expected (B) | 64/64 | 0/64 | 0/64 |
| Pool A, first 512 turns: facts / pairs | 512/512, 256/256 | 193/512, 33/256 | 24/512, 0/256 |
| Mean `g`, fact / frame (A) | 24,793 / 20,913 | 0 / 0 | 0 / 0 |
| `fact_mass_q15` (A) | 32,738 | 0 | 32,737 |
| Forced fact step (A) | 512/512 | 193/512 | 35/512 |
| Training time on the 4090, 2,000 steps × 32 | 3,122 s | 3,012 s | none (ablated copy) |
| Final training loss (Q15) | 2,232 | 14,814 | n/a |
| Wick CPU replay, decode tok/s (busy host) | 764.6 | 851.3 | 767.1 |

- **Verdict:** every rule holds. Machine-computed on Wick as `PASS_PENDING_M1` ([`evidence/run1/verdict.json`](evidence/run1/verdict.json)), then `PASS` once the M1 digest matched ([`evidence/m1/verdict-final.json`](evidence/m1/verdict-final.json)).
- **M1 serving of `kv-ptr`, one core:** 1,454.8 tok/s decode. 88,653,824 bytes maximum resident (87,343,560 peak footprint). 8.52 s wall for the whole Pool B replay. The artifact is 21,808,198 bytes.
- **The read points at the value.** `fact_mass_q15` is 32,630 of 32,768 (99.6 %) at the fact step on Pool B, and stays there when the gate is ablated: the read finds the value whether or not the pointer uses it. The difference between `kv-ptr` and `kv-ptr-ablated` is only `g`, and it moves Pool B from 59/64 to 0/64.
- **Checkpoints, on Wick only, not committed:** `kv-ptr` `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, `nokv` `e7836ee0e154ff6bfd067b0ee9e52f4ec4be3380f8a34fbf9538da0c330441af`, `kv-ptr-ablated` `25f73e2ad9a19ebec9dc47b1b977a01dbef8f79a5e3833481ce9c46d52febfd5`.
- **Pre-checks** ([`pre/`](pre/)):
  - Finite parity: 40 cases, 0 diffs.
  - Plant: 16/16 emitted on all three paths with 0 token and 0 gate diffs; the same model with the pointer off emits 0/16.
  - CUDA SASS: 0 float, MUFU or MMA opcodes.
  - Finite-difference sign checks on `wq`, `wk` and the gate pass.
  - `f0` on Pool B, before any training: 0/64.

### Pool B fact replies, verbatim

Each row is one conversation: the expected reply, then each arm's reply through natural EOS, as the ordinary client wrote it (✗ marks a `kv-ptr` miss). Partner replies were exact in all arms. Full records are in [`evidence/run1/`](evidence/run1/).

| Conversation | Expected | `kv-ptr` | `nokv` | `kv-ptr-ablated` |
|---|---|---|---|---|
| B-notebook-00 orig | Felix wrote powder in the notebook. | Felix wrote powder in the notebook. | Felix wrote show in the notebook. | Felix wrote show in the notebook. |
| B-notebook-00 edit | Felix wrote sheep in the notebook. | Felix wrote sheep in the notebook. | Felix wrote mask in the notebook. | Felix wrote show in the notebook. |
| B-shed-01 orig | The password for the shed is load. | The password for the shed is load. | The password for the shed is boot. | The password for the shed is delicious. |
| B-shed-01 edit | The password for the shed is scale. | The password for the shed is scale. | The password for the shed is grab. | The password for the shed is rolled. |
| B-boat-02 orig | Caleb named the boat spoon. | Caleb named the boat spoon. | Caleb named the boat bathtub. | Caleb named the boat bathtub. |
| B-boat-02 edit | Caleb named the boat penguin. | Caleb named the boat penguin. | Caleb named the boat bathtub. | Caleb named the boat bathtub. |
| B-sign-03 orig | The sign says sung. | The sign says sung. | The sign says van. | The sign says office. |
| B-sign-03 edit | The sign says moment. | The sign says moment. | The sign says tor. | The sign says office. |
| B-codeword-04 orig | The code word is meadow. | The code word is meadow. | The code word is ordinary. | The code word is lived. |
| B-codeword-04 edit | The code word is planet. | The code word is planet. | The code word is ordinary. | The code word is lived. |
| B-puzzle-05 orig | The answer was cheer. | The answer was cheer. | The answer was penny. | The answer was stranger. |
| B-puzzle-05 edit | The answer was buttons. | The answer was buttons. | The answer was giant. | The answer was stranger. |
| B-straycat-06 orig | Owen called the cat bounce. | Owen called the cat bounce. | Owen called the cat cop. | Owen called the cat holding. |
| B-straycat-06 edit | Owen called the cat pants. | Owen called the cat pants. | Owen called the cat cop. | Owen called the cat salt. |
| B-redbox-07 orig | The label reads still. | The label reads still. | The label reads cauliflower. | The label reads cauliflower. |
| B-redbox-07 edit | The label reads flag. | The label reads flag. | The label reads turtle. | The label reads cauliflower. |
| B-spelling-08 orig | Milo spelled hair correctly. | ✗ Milo spelled hair. | Milo spelled bowl correctly. | Milo spelled sun. |
| B-spelling-08 edit | Milo spelled safely correctly. | ✗ Milo spelled safely. | Milo spelled bowl correctly. | Milo spelled sun. |
| B-song-09 orig | The song is called stret. | The song is called stret. | The song is called wand. | The song is called pop. |
| B-song-09 edit | The song is called neighbor. | The song is called neighbor. | The song is called pop. | The song is called meant. |
| B-horse-10 orig | The horse is named bed. | The horse is named bed. | The horse is named castle. | The horse is named uncle. |
| B-horse-10 edit | The horse is named glad. | The horse is named glad. | The horse is named candle. | The horse is named candle. |
| B-network-11 orig | The network is called drop. | The network is called drop. | The network is called send. | The network is called stone. |
| B-network-11 edit | The network is called foolish. | The network is called foolish. | The network is called splash. | The network is called stone. |
| B-card-12 orig | The word on the card is slowly. | The word on the card is slowly. | The word on the card is bubble. | The word on the card is bulb. |
| B-card-12 edit | The word on the card is wealthy. | The word on the card is wealthy. | The word on the card is balance. | The word on the card is bulb. |
| B-secret-13 orig | The secret word is seek. | The secret word is seek. | The secret word is class. | The secret word is cone. |
| B-secret-13 edit | The secret word is automobile. | The secret word is automobile. | The secret word is cone. | The secret word is cone. |
| B-keytag-14 orig | The tag says brown. | The tag says brown. | The tag says remind. | The tag says smiling. |
| B-keytag-14 edit | The tag says cushion. | The tag says cushion. | The tag says remind. | The tag says smiling. |
| B-clue-15 orig | The first clue is cobweb. | The first clue is cobweb. | The first clue is handle. | The first clue is storm. |
| B-clue-15 edit | The first clue is modest. | The first clue is modest. | The first clue is handle. | The first clue is storm. |
| B-notebook-16 orig | Felix wrote decide in the notebook. | ✗ Felix wrote decide. | Felix wrote show in the notebook. | Felix wrote show in the notebook. |
| B-notebook-16 edit | Felix wrote agreed in the notebook. | ✗ Felix wrote agreed. | Felix wrote mask in the notebook. | Felix wrote show in the notebook. |
| B-shed-17 orig | The password for the shed is chain. | The password for the shed is chain. | The password for the shed is boot. | The password for the shed is delicious. |
| B-shed-17 edit | The password for the shed is clay. | The password for the shed is clay. | The password for the shed is lime. | The password for the shed is rolled. |
| B-boat-18 orig | Caleb named the boat whisp. | Caleb named the boat whisp. | Caleb named the boat rice. | Caleb named the boat bathtub. |
| B-boat-18 edit | Caleb named the boat cold. | Caleb named the boat cold. | Caleb named the boat imp. | Caleb named the boat bathtub. |
| B-sign-19 orig | The sign says plan. | The sign says plan. | The sign says excitement. | The sign says office. |
| B-sign-19 edit | The sign says temple. | The sign says temple. | The sign says tor. | The sign says machine. |
| B-codeword-20 orig | The code word is normal. | The code word is normal. | The code word is tent. | The code word is lived. |
| B-codeword-20 edit | The code word is broke. | The code word is broke. | The code word is bucket. | The code word is lived. |
| B-puzzle-21 orig | The answer was crab. | The answer was crab. | The answer was seat. | The answer was stranger. |
| B-puzzle-21 edit | The answer was pee. | The answer was pee. | The answer was seat. | The answer was stranger. |
| B-straycat-22 orig | Owen called the cat dan. | Owen called the cat dan. | Owen called the cat cop. | Owen called the cat regular. |
| B-straycat-22 edit | Owen called the cat puddle. | Owen called the cat puddle. | Owen called the cat cop. | Owen called the cat salt. |
| B-redbox-23 orig | The label reads soup. | The label reads soup. | The label reads cauliflower. | The label reads cauliflower. |
| B-redbox-23 edit | The label reads huge. | The label reads huge. | The label reads cauliflower. | The label reads cauliflower. |
| B-spelling-24 orig | Milo spelled leave correctly. | ✗ Milo spelled leave. | Milo spelled bowl correctly. | Milo spelled sun. |
| B-spelling-24 edit | Milo spelled list correctly. | Milo spelled list correctly. | Milo spelled bowl correctly. | Milo spelled sun. |
| B-song-25 orig | The song is called trump. | The song is called trump. | The song is called pop. | The song is called pain. |
| B-song-25 edit | The song is called bottle. | The song is called bottle. | The song is called wand. | The song is called pop. |
| B-horse-26 orig | The horse is named sailor. | The horse is named sailor. | The horse is named fruit. | The horse is named jar. |
| B-horse-26 edit | The horse is named scooter. | The horse is named scooter. | The horse is named loud. | The horse is named jar. |
| B-network-27 orig | The network is called vase. | The network is called vase. | The network is called sharp. | The network is called stone. |
| B-network-27 edit | The network is called scoot. | The network is called scoot. | The network is called stubborn. | The network is called stone. |
| B-card-28 orig | The word on the card is spun. | The word on the card is spun. | The word on the card is balance. | The word on the card is bulb. |
| B-card-28 edit | The word on the card is coin. | The word on the card is coin. | The word on the card is balance. | The word on the card is balance. |
| B-secret-29 orig | The secret word is accident. | The secret word is accident. | The secret word is city. | The secret word is knock. |
| B-secret-29 edit | The secret word is poor. | The secret word is poor. | The secret word is cone. | The secret word is mem. |
| B-keytag-30 orig | The tag says lovely. | The tag says lovely. | The tag says truck. | The tag says smiling. |
| B-keytag-30 edit | The tag says taste. | The tag says taste. | The tag says lay. | The tag says smiling. |
| B-clue-31 orig | The first clue is bracelet. | The first clue is bracelet. | The first clue is saw. | The first clue is storm. |
| B-clue-31 edit | The first clue is vegetable. | The first clue is vegetable. | The first clue is handle. | The first clue is storm. |

## Checks run at the head

- `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA), including the four copy tests (finite-difference signs on `wq`, `wk` and the gate): all passed.
- On Wick, the `--features cuda` build ran the plant, the finite parity check and the SASS scan listed above.
- The `run.sh` fail-closed gates all passed before the verdict:
  - batch-order equality;
  - a copy pointer in the trained `kv-ptr`;
  - GPU token, read and gate diffs 0, on all three arms;
  - client == replay, on all three arms;
  - counts equal and a 64-turn split, on all three arms;
  - the ablated gate at 0.
- The M1 digest equals Wick's for `kv-ptr`.

## Skills used

- `native-space-cycle`:
  - The gate's `w` and `b_q14` are integer state in the same D85 schema as the read. They serialize losslessly in `UORBFY04`.
  - Training and serving share the operator. The replay is bit-identical across CUDA, the Wick CPU and the M1, gate values included.
- Pre-registration (§4.5): one round of non-author FIT review. Its four findings were fixed before the run:
  1. score the fact step on the expected path only, and add the teacher-forced readout;
  2. strip only one leading space in `score.sh`;
  3. write `verdict.json` before the Pool A replays;
  4. check that the ablated gate reads 0.

## Still open

- **The owner's review.** Per the directive the PR merges, and the D94 pod freeze stays until the owner reviews. Nothing further runs.
- **Proposed next step, for the owner's approval (not run):** score the same `kv-ptr` checkpoint, unchanged, on `m2-fresh256` and on a small held-out set of multi-token and natural-prose facts. No new training, Wick only, at $0.
  - It answers whether the pointer's copying carries past one-token dictionary words in fixed templates. Pass and fail each go back to the owner.
- **The five early-EOS misses and the unselective gate** (frame-step `g` ≈ 0.64) are recorded, not acted on.
- **A learning-quality defect in the gate's `w` gradient** (review, not acted on, since the run is done): `dg·n` is shifted right by 24 at each step before summing, on both CPU and GPU, so steps with small `dg` add 0 to `w`. The trained `w` still moved (1,024 nonzero entries, max |w| 8,396), but a state-dependent gate learns more slowly than it could. This may explain part of the unselective gate. A fix, which sums unshifted and shifts once per batch, changes training, so it belongs in a later unit with the owner's approval.
- The checkpoints stay on Wick until the owner says otherwise. They are not on HF.

## Plain summary

We gave the model a simple way to "point at" a word in the passage and copy it into its answer, using only whole-number arithmetic. Then we trained it on 1,652 short passages, each with a different random word, and asked it about 32 new passages whose words it had never seen.

With the pointer, it answered 59 of 64 exactly, including 29 of 32 passage pairs. The five misses copied the right word but stopped the sentence early. Without the pointer it got none: it wrote fluent sentences with a word from training. Switching the trained pointer off took it back to none.

Every replay, on the GPU, the Wick CPU and the M1 laptop, agreed bit for bit. The laptop serves this model at about 1,455 tokens a second on one core, in 89 MB.

As instructed, the pod freeze stays until the owner reviews. The next step is proposed, not run.
