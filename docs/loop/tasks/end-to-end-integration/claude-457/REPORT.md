# REPORT: end-to-end-integration, claude-457 (in-context KV read for `UORBFY04`, Gate 0 on Wick): **Gate 0 FAILED, stopped**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0/SHEET.md](gate0/SHEET.md) (FIT, round 2).

## What did not work, first

- **[claude] Gate 0 FAILS on its own rule "`nokv` below 20/20".** `nokv` is the same fine-tune with no read. It answered all 20 fact replies and all 20 partner replies exactly, through natural EOS, in the ordinary client (`evidence/gate0-run2/nokv-client-score.json`). So the test cannot show that the read was needed.
  - `kv` also reached 20/20 + 20/20, and `swap` gave 0/20 true facts. Neither result counts toward a pass once `nokv` is at 20/20.
  - As the owner directed, the lab stopped: no further arm, length, learning rate or variant was run.
- **(a) The replies that decided the failure, verbatim.**
  - The deciding replies are `nokv`'s. Each of its 20 fact replies equals the wanted sentence, for example:
    - 01-bakery-orig "Mara bakes rye loaves every morning."
    - 01-bakery-edit "Mara bakes almond tarts every morning."
    - 09-train-edit "The journey lasts five hours."
    - The full list is in `nokv-client-score.json`.
  - `swap` answered the fact it was taught on every passage, not the passage's fact, for example:
    - 01-bakery-orig "Mara bakes almond tarts every morning." (passage: rye loaves)
    - 02-ferry-orig "The ferry is painted yellow." (passage: green)
    - 10-workshop-edit "His favourite clock is made of walnut." (passage: brass)
    - All 20 are in `swap-client-score.json`.
  - No `kv` reply failed.
- **(b) The read's weights on the fact span against distractors (`kv`).**
  - The measurement is taken at the step where each pair's two replies first differ. `fact_mass_q15` is the sparsemax weight, out of `32768`, on the passage tokens of the whole edit phrase. That phrase includes its unchanged words (for example " hours" in "three hours", " sell" in "sells honey"). Per conversation, with the top three picks, it is in `evidence/gate0-run2/kv-diverge-step-reads.json`.
  - At least half the weight sat on that span in only **2 of 20** cases: 04-concert-edit `19113` and 09-train-orig `23617`.
    - In 09-train-orig all of it is on " hours"@25. That word is the same in both versions, so it cannot tell them apart; the step chose " three".
    - So the read put most of its weight on a *changed* word in **1 of 20**: 04-concert-edit.
  - Only in **04-concert** did the read's top value match the token emitted, in both versions:
    - " se"@55 → " se" (seven);
    - " n"@55 → " n" (nine).
  - In the other 18, the top picks sit on distractors:
    - a pronoun: " her"@43 `32768` in 01-bakery-orig;
    - the word " garden": `17383` and `25530` in 03-garden;
    - " keep"@86, " rocks"@12 (06-lighthouse);
    - the name fragment "m"@16 (05-letter).

    Yet the reply still switches correctly with the edit.
  - Measured instead at the first token of the changed phrase, the same picture holds: 1 of 20 reach `16384` (`kv-fact-step-reads.json`).
  - The sheet's stronger claim ("the read copies the fact") is therefore not supported either.
- **(c) Where the failure is: neither key addressing, value readout nor EOS margin.**
  - `kv` itself answered 40/40 with EOS, so no reply failed on any of those three.
  - The failure is in the design of the test, not in the operator. The same 20 conversations were both trained (600 full-batch steps) and scored.
  - This is the rival the sheet named, B: "the trunk memorizes the 20 conversations".
    - The carry and the 8-tap shift window can tell the two versions of a passage apart by the edited words they hold.
    - They can then learn the matching answer.
    - `swap` repeating its taught answers on the opposite passage is that same memorization seen from the other side.
  - The `kv` and `nokv` loss curves end at `429` and `428` (Q15). Adding the read gave no measurable advantage on this set.
- **(d) What the lab does not understand.**
  - Whether `kv` used the read for its answers at all. `o_gain` trained to only `1018` nonzero entries, max `|145|` in Q12 (about `0.035`). This lab did not run an ablation of `kv` with `o_gain` zeroed, because the stop rule forbids further runs.
  - Why the read in 04-concert copies the fact token and in the other nine pairs does not.
  - How much capacity the carry state has for fact-by-passage memorization. This shows that train = score cannot measure a read on 20 items. The lab cannot yet say at what number of distinct items, or under what held-out split, memorization stops being enough.

## What changed

- **The read.** Rust CPU reference and prepared path in `crates/uor-r4-native-vector` (`butterfly_kvread.rs`), and CUDA training and evaluation kernels in `claude-457/butterfly-v4`. It is the exact ORDER operator:
  - causal top-8;
  - integer sparsemax;
  - key `t−1`, value the embedding of `t`;
  - `o_gain` starting at `0`.
- **The file.** The optional `UORBFY04` block with lossless `to_bytes`/`from_bytes`. A file without the block keeps its bytes.
- **`gate0-train`, `gate0-replay` (`--gpu`, `--neg-corrupt-stop`) and `gate0/score.sh`, `gate0/run.sh`.**
  - The fail-closed train/client token identity check.
  - The finite parity case at `f0`'s shape.
- **D94 (Part 1),** merged earlier in PR 247.

## Measurements

| Arm | Fact (true) | Partner | Natural EOS | GPU token / read diffs | Client = replay | Final loss Q15 | Train s | Checkpoint SHA-256 |
|---|---|---|---|---|---|---|---|---|
| `kv` | 20/20 | 20/20 | 40/40 | 0 / 0 at 4,408 positions | yes | 429 | 1,036 | `8ae0534ee33bfdef4545af90070aaf76cf766c7ce9382945b865d95169392b74` |
| `nokv` | 20/20 | 20/20 | 40/40 | 0 / 0 at 4,408 | yes | 428 | 1,220 | `01b6324ff3141bcf32f69091a49d2d6c7e614e9125c4f35520fe682d6d84cb05` |
| `swap` | 0/20 | 20/20 | 40/40 | 0 / 0 at 4,408 | yes | 434 | 1,408 | `afba5d9e107ec05abef821c76796545b901a7f4e38e853d69b1de159fd12f22a` |

- **Base and hardware.** All arms start from `f0` (`8b67ccef…`) and ran on Wick's RTX 4090. Cost: `$0`, with no pod.
- **Restart after the power outage.** Run 1 was cut at step 200 by a Wick power outage (`evidence/gate0-run1-interrupted.log`). Run 2 repeated it identically, and its losses match run 1's at every logged step.
- **Replay, `kv`.** The replay digest `0122cbd409b61b44864e0f210f5620981c0f55613689a31bbb38a4171315c301` is identical on two machines, and CUDA agrees with them:
  - Wick CPU at 776 decode tok/s;
  - the M1 laptop, on one thread, at **1,578 decode tok/s** with **80,904,192 B** maximum resident (`kv-replay-m1.json`, `kv-replay-m1.time.txt`);
  - CUDA, checked against the CPU path: 0 token diffs and 0 read diffs at 4,408 positions.

  The artifact is 21,806,148 B.

## Checks run at the head

- The `claude-457/butterfly-v4` unit tests: 18 passed.
- `uor-r4-native-vector` read and band-zero tests: 10 passed, run locally (non-CUDA, release).
- Kernel audit `audit-2`:
  - 0 float, divide or MMA instructions in PTX/SASS;
  - static shared memory at most 46,512 B.
- Finite parity: 32 runs, 0 diffs. The negative gates are red on the read cases only (`evidence/finite.json`, `finite-neg-*.json`).
- The GPU stop-decision negative (`f0-replay-neg-corrupt-stop.gpu.json`): 40 token diffs, as intended.

## Skills used

- `native-space-cycle` (D85: state schema, shared operator, replay oracle, gradient, serialization).
- The loop's prep sheet with a non-author FIT, reached in two rounds.

## Still open

- Section 6 of the sheet (the 15 `claude-453` baseline conversations, run beside each arm) was **not run**. The stop rule on FAIL comes first.
- Review notes, low severity, carried rather than fixed:
  - The finite-difference test runs without a mid-sequence BOS reset.
  - No test pins the two gradient stops. Reviewers read them in the code: both input gradients are discarded at `butterfly_kvread.rs` lines 409 and 417.
  - The i64 `dz*key` product could overflow at D ≥ 2048 in the worst case. It is safe at D = 1024.
  - The backward is exact only while the adjoint clamps do not saturate.
- The lab makes no proposal for a next test. Per D94, that is reserved for a pass. The read, its kernels and the file block stay merged as engineering: parity, audit and the M1 replay all passed. The question of whether it was *needed* is unresolved.

## Plain summary

The lab built the read and ran Gate 0 on the home GPU at no cost.

- The model with the read answered all 40 questions.
- The same model without the read also answered all 40, because it memorized the 20 conversations it was trained on.
- The test therefore cannot show the read mattered, and by the owner's rule it failed. Work stopped there.
- Only in the concert passage (1 of 20) was the read's weight mostly on the changed fact word. There it copied the fact token directly.
