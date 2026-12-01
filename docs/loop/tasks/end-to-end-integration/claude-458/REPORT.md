# REPORT: end-to-end-integration, claude-458 (Gate 0b: novel-fact generalization of the merged `UORBFY04` read): **Gate 0b FAILED, stopped**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0b/SHEET.md](gate0b/SHEET.md) (FIT, round 2). Follows [claude-457](../claude-457/REPORT.md).

## What did not work, first

- **[claude] Gate 0b FAILS.**
  - **`kv`:** 0/64 exact held-out fact replies and 0/32 complete pairs. The bar was ≥ 32/64 and ≥ 16/32.
  - **`nokv`:** also 0/64, so the rule "`nokv` at most `kv` − 20" fails too.
  - **`kv-ablated`:** 0/64. Its rule ("at most `nokv` + 5") holds only trivially, at 0 = 0. That says nothing about the read's effect.
  - **Machine-computed verdict:** `FAIL` ([`evidence/run1/verdict.json`](evidence/run1/verdict.json)).
  - **Stop:** as the owner directed, the lab stopped. No further arm, step count, learning rate, initialization or variant was run.
- **The FAIL is the model, not the instrument** (L-007). Each item below was checked before the verdict was written, and any one of them failing would have stopped `run.sh` first:
  - **GPU against CPU:** 0 token diffs and 0 read diffs over 10,948 positions, on every arm.
  - **Client against replay:** equal on reply text and stop for all 128 turns, on every arm, with 0 client errors.
  - **Counts:** the client and the replay agree on every count.
  - **Batch order:** the two training arms used identical batch orders (`e22a18f3…`).
  - **M1 against Wick:** the M1 replay of `kv` has the same digest as Wick (`e06fbf17…`).
  - **Pool overlap:** 0 Pool A/Pool B fact-token overlap, checked before training.
  - **Earlier dry run:** on `f0`, client and replay matched on 128 of 128 turns.
- **(a) The failed held-out replies, verbatim.** All 64 fact replies of all three arms are in [`evidence/run1/REPLIES.md`](evidence/run1/REPLIES.md). Each is a complete sentence ending in natural EOS. In each, the passage's value is replaced by a **Pool A training value**, and the rest of the sentence is word-for-word right:

  | Conversation | Wanted | `kv` | `nokv` | `kv-ablated` |
  |---|---|---|---|---|
  | B-bakery-00 orig | Felix bakes cookies every morning. | Felix bakes eggs every morning. | Felix bakes eggs every morning. | Felix bakes eggs every morning. |
  | B-bakery-00 edit | Felix bakes pizza every morning. | Felix bakes eggs every morning. | Felix bakes eggs every morning. | Felix bakes eggs every morning. |
  | B-picnic-00 orig | Lena brought a basket of apples. | Lena brought a basket of soup. | Lena brought a basket of pie. | Lena brought a basket of soup. |
  | B-picnic-00 edit | Lena brought a basket of berries. | Lena brought a basket of soup. | Lena brought a basket of cake. | Lena brought a basket of soup. |
  | B-book-01 orig | The hero is a brave little zebra. | The hero is a brave little puppy. | The hero is a brave little goat. | The hero is a brave little puppy. |
  | B-book-01 edit | The hero is a brave little panda. | The hero is a brave little puppy. | The hero is a brave little goat. | The hero is a brave little puppy. |

  Counted over the 64 fact replies, the same in every arm:
  - 64/64 keep the sentence frame exactly, with one word differing;
  - 64/64 use a Pool A value;
  - 0/64 use any Pool B value.

  The orig and edit replies differ in 13/32 pairs for `kv` and 20/32 for `nokv`. Partner replies are exact in 64/64 for every arm.
- **(b) `o_gain` magnitudes, `kv`, Q12:**
  - It started at 256 in every one of the 1,024 coordinates.
  - At step 2,000: mean |o_gain| 340 (≈ 0.083) and max |o_gain| 859 (≈ 0.21), with all 1,024 nonzero.
  - So the gain grew rather than collapsing. For contrast, Gate 0 ended at max 0.035 from a start of 0.
- **(c) Where the read looks: `fact_mass_q15` on the passage's value against distractors, held-out, at the first token where the two expected facts diverge:**
  - **Mass on the value:** 0 in **54/64** conversations; nonzero in 10/64. Mean 1,261 of 32,768 (3.8 %); the other 96.2 % falls on other positions.
  - **What gets the top weight instead:** names and word pieces (" P", " M", " N", "ert", "ser"), frame words (" locked", " made", " The", " early") and BOS.
  - **The value was the top pick in only 2/64:** B-book-01 orig (" zebra", 18,588 = 57 %) and B-book-01 edit (" panda", 13,664 = 42 %). In both the model still emitted " puppy".
- **(d) The bottleneck: key addressing (`wq`/`wk`) and value readout (`wv`/head) both fail. The evidence does not say which comes first. Not EOS.**
  - **EOS is not it.** Every arm ends 128/128 turns with natural EOS, and every reply has the right frame.
  - **Key addressing fails, held-out and in training.** On held-out passages the read's weight is not on the value in 54/64 turns. On the 1,024 **training** conversations, the `kv` read put at least half its weight on the value in only **40/1,024**, with mean mass 4.5 % ([`evidence/run1/poolA-diagnostic.json`](evidence/run1/poolA-diagnostic.json)).
  - **Value readout fails too.**
    - In the 2 held-out turns where the value *was* the read's top pick (57 % and 42 %), the emitted word was still a Pool A value.
    - Zeroing `o_gain` (`kv-ablated`) changes **0 of 128** held-out replies, in text and stop.
    - On Pool A, `kv` scores *below* `nokv` (838 against 876 of 1,024), even though its read has some weight on the value in 143/1,024 training turns. So the read adds nothing even on the data it was trained on.
    - The read's output (mean |`o_gain`| 0.083) may be too weak to move the choice wherever it points.
  - **Why neither part learned.** The trunk alone already fits most of the training objective: on Pool A, `nokv` answers **876/1,024** facts exactly by choosing the passage's value among the 53 values it was taught. So the loss gave the read little reason to learn either where the value sits or how to emit it. A token never trained as an output cannot come from the trunk's choice among taught values.
  - **The order cannot be separated here.** A read that pointed correctly but stayed too weak would show the same replies as one that never pointed. This run does not separate the two.
  - **Rivals from the sheet.**
    - Rival B (the trunk picks among known answers) is what both arms do.
    - Rival A (the read copies) is refuted on held-out Pool B.
    - Rival D (the read attends but cannot emit) appears in 2/64 turns.
    - Mostly the read does not attend, and where it does attend its output does not change the reply.

## What changed

- **`claude-457/butterfly-v4`:** subcommands only (`gate0.rs` items made `pub(crate)`, new `gate0b.rs`, dispatch in `main.rs`):
  - `gate0b-data`: the A/B generator with a fail-closed token-overlap check;
  - `gate0b-train`: minibatches in a seeded epoch order, with `o_gain` starting at a set value;
  - `gate0b-ablate`: zeroes `o_gain` only;
  - `gate0b-replay`: Pool B scoring, the GPU check, and `fact_mass_q15` at the diverging token.

  The read's math, the kernels (cubin `01fe3b89…`, identical to claude-457 audit-2) and D85 serialization are unchanged.
- **`claude-458/gate0b/`:** templates, data (`7fcdbf27…`), `run.sh` and `score.sh` (fail-closed after FIT round 1), and the sheet.
- **`claude-458/evidence/`:**
  - `pre/`: the `f0` baseline and the dry run;
  - `run1/`: training reports, replays, client scores, verdict, verbatim replies, the M1 replay and the Pool A diagnostic.

  Checkpoints are not committed. Their SHA-256s are in `evidence/run1/artifacts.sha256`, and the files are kept on Wick at `~/work/claude/c458/gate0b/run1/`.

## Measurements

| Arm | File SHA-256 | Pool B facts | Pairs | Partners | EOS | Pool A facts (diagnostic) | Train time |
|---|---|---|---|---|---|---|---|
| `f0` (baseline) | `8b67ccef…` | 0/64 | 0/32 | 0/64 | 8/128 | — | — |
| `kv` | `5142fa9c…` | 0/64 | 0/32 | 64/64 | 128/128 | 838/1,024 | 4,151 s |
| `nokv` | `04d24c31…` | 0/64 | 0/32 | 64/64 | 128/128 | 876/1,024 | 3,339 s |
| `kv-ablated` | `ed000860…` | 0/64 | 0/32 | 64/64 | 128/128 | — | — |

- **Training:** 2,000 steps × 32 conversations from `f0`, on Wick's 4090 (shared with another lab's ~6 GB job, untouched), $0.
  - Final loss_q15: `kv` 3,089, `nokv` 3,007 (both from about 517,670).
  - **Ablation:** 1,749 bytes of the 21,806,148-byte file changed (`cmp -l`).
    - All of them are in the last 2,056 bytes: the 2,048-byte `o_gain` vector (1,024 × i16), which `ButterflyV4Model::to_bytes` writes last, and the 8-byte FNV-1a checksum after it.
    - Bytes that were already 0 did not change.
- **M1, `kv`, Pool B, one thread (the prepared path):**
  - 1,530 tok/s decode (1,242 tokens); 7.60 s wall for the whole replay.
  - **90,750,976 bytes maximum resident** (`/usr/bin/time -l`).
  - Digest `e06fbf17…`, equal to Wick's.
  - Wick CPU replay: 744 tok/s on a busy host.

## Checks run at the head

- `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA), including `shuffle_is_a_seeded_permutation`: 19 passed, 0 failed.
- On Wick, the `--features cuda` build is unchanged since the audit; the cubin hash matches.
- `run.sh` fail-closed gates all passed before the verdict: batch-order equality, GPU diffs 0 ×3, client == replay ×3, counts equal ×3, 64-turn split ×3.
- `data.json` overlap recorded at 0 and re-checked by `load_split`.
- M1 digest equality for `kv`.

## Skills used

- `native-space-cycle`: the D85 integer state is unchanged. The read and its gain serialize losslessly, and the replay is bit-identical across CUDA, the Wick CPU and the M1.
- Pre-registration (§4.5): two rounds of non-author FIT review.
  - Round 1 found fail-open paths in the scripts; these were fixed and dry-run before any training.
  - Round 2 rated the sheet FIT.

## Still open

- **The owner's decision.** Per the directive, the lab runs no variant.
  - The finding to decide on: on this data the trunk can fit training by choosing among taught values, so the merged read's keys never learned to point at the value. Even where the read did point there, its output never changed a reply.
  - Whether, and how, the read is given a reason to address is the owner's call.
- **The D94 freeze stays.** No rented pod, no full-corpus run.
- The CUDA checkpoints stay on Wick until the owner says otherwise. They are not on HF.

## Plain summary

We trained the model, with and without its new "look back at the passage" read, on 512 short passages. We then asked it about 32 new passages whose answers were words it had never been taught to say.

Neither version gave a single right answer. Both wrote perfect sentences, ending cleanly, but filled the blank with a word from training: "Felix bakes eggs" instead of "cookies".

The look-back read was not looking at the answer word in 54 of 64 cases. Even on the training passages it rarely did, because the model could already pass training by picking among the words it knew. Switching the read off changed nothing.

Every replay, on GPU, Wick CPU and the M1 laptop, agreed bit for bit, so this is the model's result, not a measuring error. As instructed, we stopped here and ran no variant.
