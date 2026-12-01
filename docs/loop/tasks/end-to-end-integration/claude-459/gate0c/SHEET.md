# Pre-registration sheet: Gate 0c, integer pointer readout and high-entropy novel facts (`claude-459`)

Lab: claude. Item: [End-to-end integration](../../../../../roadmap/items/end-to-end-integration.md). References #24. The unit's ORDER is [`../ORDER.md`](../ORDER.md). The owner's directive fixes the arms and bars; this sheet fixes the numbers the directive left open.

## 1. Why this run now

- **Gate 0b (claude-458) failed:** `kv` got `0/64` held-out facts and `nokv` `0/64`.
  - The read put its weight on the passage's value, but no head was trained to emit a word it was never taught as a target.
  - Pool A had only 53 values, so the trunk could simply learn a small answer set.
- **The owner's fix, verbatim in part:** "Extend the merged `KvRead` … with a **direct integer pointer/copy path** from the retrieved past token IDs into the output distribution", and train on "**≥ 1,500 distinct single-token vocabulary words**". "If Gate 0c FAILS: **STOP immediately.** Do not run another variant."
- **The real conversation: `f0` as saved, on held-out Pool B, through the same replay** (`../pre/f0-B-replay.json`, on Wick):
  - User: "Felix wrote one word in the notebook: powder. The notebook has a blue cover and sits on the kitchen shelf. What word did Felix write in the notebook?"
  - `f0`: "The corresponding \(\sin \mathbb \mathbb E\), …" (LaTeX fragments to the cap, no EOS). Wanted: "Felix wrote powder in the notebook."
  - Over all 64 Pool B conversations, `f0` gets `0/64` facts, `0/32` pairs, `0/64` partners, and natural EOS on `13/128` replies (replay digest `48671e75…`).

## 2. Design

- **Pre-checks, all passed before this sheet** (`../pre/`):
  - **CPU tests** in `butterfly_rotor_v4.rs` `kv_tests`:
    - the codec is lossless;
    - the prepared path equals the reference;
    - a planted key match emits an unseen token;
    - central finite differences agree in sign on `wq`, `wk` and the gate.
  - **GPU finite parity** (`../pre/finite.json`): 40 cases, 0 diffs in loss, gradients (the gate's included), weights, Adam moments, eval mass, greedy choices and reads, up to the D=1024 `f0` shape.
  - **Kernel audit:**
    - static shared memory: 46,512 B (training kernel), 34,356 B (eval);
    - the SASS has 0 float, MUFU or MMA opcodes.
  - **`gate0c-plant` on `f0`** (`../pre/plant.json`):
    - 16/16 planted unseen tokens (8 tokens × 2 layouts) are emitted by the CPU reference, the prepared path and the GPU;
    - 0 token and 0 gate diffs;
    - with the pointer off (`g = 0`), none of them is emitted.
- **Data.** [`data.json`](data.json) (SHA-256 `e294e630e655c69be32b6bf094255550651f25fbbdfde3e47abee20bec7f5e5d`).
  - **Generation:** by `gate0c-data` from [`templates.json`](templates.json) (`ff6c366f…`), the tokenizer (`a9fb13f7…`) and `/usr/share/dict/words` (`be41ad97…`), seed `20261130`.
  - **Templates:** 16 "any-word" templates (a word in a notebook, a password, a boat's name, a label…) and 16 names. Each conversation has two turns:
    - turn 1: the passage plus a question on the slot, answered by one complete sentence;
    - turn 2: a question on an unchanged frame fact, answered by the partner sentence.
  - **Word pool:** every leading-space token of the 4,096-token vocabulary whose text is 3–12 lowercase letters and an all-lowercase dictionary word. Excluded:
    - 80 closed-class words;
    - every token of any frame text;
    - every word that is a substring of a frame text.
    - Each remaining word must stay that one token in every template's passage and reply.
    - That leaves **1,717 words**.
  - **Pool B (held out):** 64 words, 32 passages × 2 versions (`orig`, `edit`), two per template.
  - **Pool A (train):** the other 1,652 words, **each used once**, as 826 passages × 2 versions = **1,652 conversations**.
  - **Overlap, checked by the generator before any training:** Pool A ∩ Pool B fact tokens = `0`. Pool B fact tokens anywhere in any Pool A reply = `0`.
  - **Why this is a copy test:** a fact value is never a Pool B word in training, appears once in Pool A, and sits in a slot any word fits. The head cannot predict it from the frame; only the passage holds it.
- **Arms.** Each starts from `f0` (`8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f`). `kv-ptr` and `nokv` get the same batch order, steps and schedule; `run.sh` checks `batch_order_sha256`.
  - `kv-ptr`: the merged read (`o_gain` starting at `256` Q12, projections seeded `20261130 ^ 0x4B56`), plus the copy pointer. Its gate `w` starts at `0` and `b` at `4096` Q14, so `g = 8192` (≈ 0.25) at every step.
  - `nokv`: no read and no pointer.
  - `kv-ptr-ablated`: the trained `kv-ptr` file with the gate's `w` and `b` set to `0`, so `g = 0` at every step (`gate0b-ablate --target copy`). No training.
- **Fixed numbers, as Gate 0b** (the matched budget):
  - batch `32` conversations in a seeded epoch order and `2,000` steps, about 38.7 epochs;
  - the SFT learning-rate line from `lr_q8 = 8192`, `--sft-eos-shift 2`, `wd_shift 20`, `eps 16`, seed `20261130`;
  - every weight trains, with fresh AdamW.
  - A 10-step throughput check measured 1.5 s/step on the shared 4090 (10 `kv-ptr` steps in 15 s), so each arm takes about 50 minutes.
- **Score.**
  - Pool B is scored self-fed, greedy, cap `48`, through `uor-chat --butterfly-v4`, with turn 2 given the client's own turn-1 reply. A reply counts only if it matches exactly through natural EOS.
  - `gate0b-replay` (the prepared CPU path) must give the same replies and counts. Its `--gpu` check must show `0` token, read and gate diffs.
  - The M1 replay digest must equal Wick's.
- **Reported in every outcome:**
  - every arm's Pool B replies, verbatim;
  - Pool A accuracy on the first 512 Pool A conversations (256 pairs, all 16 templates);
  - the mean `g` at the fact step (the first step where a pair's expected replies differ) against every other reply step, counted on turns that reached the fact step on the expected path;
  - the mean `fact_mass_q15` at the fact step, on both pools;
  - a **teacher-forced** fact step on every turn: the expected reply fed up to the fact step, then `g`, `fact_mass_q15` and whether the greedy choice there is the expected word;
  - on the M1, single-thread decode tok/s and maximum resident bytes (`/usr/bin/time -l`).
- **Commands.** From `~/work/claude/c459` on Wick, run [`run.sh`](run.sh) `run1` with `UOR_459_BIN`, `UOR_459_CHAT`, `UOR_459_TOKENIZER` and `UOR_459_F0` set. Then, on the M1, `gate0b-replay --unit claude-459` on `kv-ptr` without `--gpu`, under `/usr/bin/time -l`.
- **Fail-closed checks.**
  - The data file must record a zero overlap.
  - Every training document must extend the client's prefixes token for token, with the loss mask exactly the two replies plus EOS.
  - The GPU check covers every choice, the stop decisions and the gate.
  - Ablation changes only the gate's bytes; the file length is checked.
  - `run.sh` stops before a verdict on any of these:
    - a GPU token, read or gate diff;
    - unequal batch orders;
    - a `kv-ptr` file without a pointer;
    - any client/replay difference in text, stop or counts;
    - a split that is not 64 turns.
- **Dry run of the instrument** (`../pre/dry/`, Wick): a `kv-ptr` file trained 10 steps (`52aaeb30…`), Pool B through `run.sh`'s own steps:
  - **GPU:** 9,702 positions, `0` token, read and gate diffs, gate checked.
  - **Client against replay:** the first comparison differed on 1 of 128 turns, only by a trailing `"\n\n"` on a cap reply. The client had written exactly the replay's bytes, but `score.sh` (copied from claude-458) read replies through `$(...)`, which strips trailing newlines. That would also have changed the turn-2 prompt.
  - **Fix:** `score.sh` now keeps trailing newlines.
  - **Re-run:** the client equals the replay on all 128 turns, text and stop, and the counts agree (`[64, 0, 0, 0]`).
  - **The 10-step file** gets `0/64` facts, mean `g` `8039` at fact steps against `8038` at frame steps, `fact_mass_q15` mean `511`. The gate has moved off its start: `w` is nonzero on 1,019/1,024 entries and `b` is `4032`.

## 3. Budget

- `$0`: Wick only, no pod.
- Another lab's job shares the 4090 and is left alone.
- About 2 hours in all: two 50-minute arms, then CPU scoring.

## 4. Decision rules (the owner's, on held-out Pool B)

- **PASS only if all of these hold:**
  - `kv-ptr` gets `>= 32/64` exact fact replies and `>= 16/32` pairs with both versions exact;
  - `nokv` gets at most `kv-ptr − 20` fact replies;
  - `kv-ptr-ablated` gets at most `nokv + 5` fact replies (the lab's reading of "drops back down to `nokv`'s level", as in Gate 0b);
  - there are `0` token, read and gate diffs, GPU against CPU, on every arm's Pool B replies;
  - the M1 digest equals Wick's for `kv-ptr`;
  - the client equals the replay on all three arms.
- **FAIL:** anything else. Stop with no variant, and report:
  - the held-out replies, verbatim;
  - `g` at fact steps against frame steps;
  - `fact_mass_q15`;
  - the bottleneck, classified as:
    - **key addressing** (`wq`/`wk`): the teacher-forced `fact_mass_q15` at the fact step is low, so the picks miss the value;
    - **`g_copy` gating:** the forced mass is on the value but the forced `g` is not above the frame steps, or is too low to win the cell;
    - **the mixture loss:** the forced mass and `g` are both high, yet the forced choice is wrong, or the fact word is right and the reply never reaches EOS.
- **On PASS:** merge, keep the D94 freeze, and propose one next step: scoring on `m2-fresh256` and multi-token or natural-prose facts.

## 5. Rival explanations and falsifiers

- **A, the pointer copies the passage's word.**
  - `kv-ptr` passes.
  - `kv-ptr-ablated` falls to about `nokv`.
  - `g` at fact steps is well above frame steps.
  - `fact_mass_q15` is high at the fact step.
- **B, the trunk or the read's residual already copies.**
  - `nokv` generalizes, and the `nokv` rule catches it.
  - Or `kv-ptr-ablated` stays high (the read's `o_gain · wv` residual), and the ablation rule catches it.
- **C, the gate stays near its start.**
  - `g` at fact steps ≈ `g` at frame steps ≈ 8192. The pointer then adds a quarter of its votes everywhere and rarely wins a cell.
  - Classified as gating.
- **D, the picks miss.**
  - Low `fact_mass_q15` at the fact step on Pool B but high on Pool A: the keys learned the trained words, not the slot.
  - Classified as key addressing.
- **What each outcome unlocks.**
  - Pass: one proposed next step, the owner's call.
  - Fail: the stop and the classified report.

## 6. FIT round 1 and the fixes

- A fresh non-author reviewer, at `bbf04ee51`, rated the sheet **FIT**: no instrument fault can reach a false PASS or FAIL. It checked:
  - the ablation gives `g = 0`;
  - `--limit` cannot split a pair;
  - the data overlap is zero, and each Pool A word is used once;
  - client and replay are compared on every value the verdict reads;
  - every instrument failure exits before `verdict.json`;
  - the newline fix is correct under GNU sed;
  - training reads split A only (the lab checked `load_split(&data, "A")`).
- **Its findings, all fixed before launch:**
  1. **(major, diagnostic)** The fact-step `g` and mass were read on the model's own path. A reply that left the expected text early would put a frame step under the fact label.
     - The means now count only turns that reached the fact step on the expected path.
     - Every turn also gets a teacher-forced fact-step reading, which the FAIL classification uses.
     - On the 10-step dry file: 0/64 turns on path, so the on-path fact mean is `null`. Forced on 64/64 turns: mean `g` `8020`, mean mass `860`, 0 expected choices. The replay digest is unchanged (`ca529c84…`).
  2. **(minor)** `score.sh` stripped a leading space on every line; it now strips it only on the first.
  3. **(minor)** A Pool A fault could withhold the Pool B verdict; `verdict.json` is now written before the Pool A step.
  4. **(minor)** `run.sh` now exits 8 unless the ablated arm's gate means are `0`.
- **Re-check after the fixes, on the 10-step file:** GPU 9,702 positions with 0 token, read and gate diffs. The client equals the replay on all 128 turns.

TEST FITNESS: FIT (non-author review, round 1, 2026-11-30)
