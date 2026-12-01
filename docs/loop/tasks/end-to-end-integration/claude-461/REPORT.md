# REPORT: end-to-end-integration, claude-461 (the Gate 0c `kv-ptr` file on `m2-fresh256` and on held-out multi-token and prose facts): **held-out sets 0 (the pointer copies one token, then the trained frame takes over); the panel is an instrument failure**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0d/SHEET.md](gate0d/SHEET.md) (FIT, rounds 1 and 2). Follows [claude-459](../claude-459/REPORT.md), where Gate 0c passed. Owner approval: "Yes, run it" (2026-11-30T18:22:33Z).

## What did not work, first

- **[claude] The `m2-fresh256` panel is an INSTRUMENT result, not a model result** (rule 1, L-007).
  - The panel states each fact in its own user turn, then asks in another user turn. `fresh256-replay` builds that history through the encoder directly, as claude-454 did. In the repository's driver this rendering is called `per-turn/v1`.
  - The ordinary client (`uor-chat --butterfly-v4`) refused all 256 `kv-ptr` panel conversations, with 0 replies. Its error: "invalid integer runtime input: --messages requires nonempty alternating user/assistant turns ending in a user turn" ([`evidence/run1/kv-ptr-panel-client-000.stop`](evidence/run1/kv-ptr-panel-client-000.stop)).
  - So "client equals replay" cannot hold on the panel, and `run.sh` stopped at that step (`panel-client.sh` exit 3). The summaries were then written by hand on Wick, with the same `jq` lines as `run.sh`.
  - **[claude] Reading:** the M2 panel's own shape is a prompt the product's client does not accept. Any future panel claim for Butterfly V4 needs either the client to accept consecutive user turns or the panel rendered as `one-user-turn/v1`.
  - **Not re-run in another rendering.** It was not pre-registered, and the abandon rule ends the unit at this report.
  - **Diagnostic only, not graded:** the per-turn replay gives 0/256 complete, 0/128 pairs and `value_in_reply` 0 on every arm of all three files. Its GPU check has 0 diffs, and the M1 digest equals Wick's. Its replies are listed for the record:

    | case | accepted | `kv-ptr` replay reply |
    |---|---|---|
    | `length2-00 … forward-job` | "basalt loggia." | "Theos." |
    | `length2-00 … forward-home` | "porphyry belvedere." | "The The Myur⏎ur⏎ur⏎ur." |
    | `length2-00 … reverse-job` | "basalt loggia." | "Iris Myur in theser." |
    | `length4-02 … forward-job` | "bold osprey by cliffside." | "Only a sister was told the secret word." |
    | `update-00 … forward-job` | "fleet swallow under viaduct." | "The Intistur⏎ur." |

- **[claude] Multi-token values in trained frames (M): 0/64 exact, 0/64 copied** (rule 3 not met; predicted 5–30). Every reply copies the value's **first token**, then closes the trained frame:

  | value | `kv-ptr` reply |
  |---|---|
  | nappiness | "Jonah wrote n in the notebook." |
  | monstrate | "Jonah wrote mon." |
  | pantoscope | "The password for the shed is p." |
  | preloan | "The password for the shed is p." |

  - Teacher-forced to the first token where the pair's values differ, the read's argmax is the expected token in 62/64 turns, with mean mass 31,893 of 32,768 (Q15) on the passage's value tokens and the copy gate at 24,648.
  - This is R1's signature as the sheet defined it: `fact_hits` < 32 and forced argmax ≥ 48. R2 (the read walks the passage like an induction head) is falsified, since `fact_hits` < 32.
- **[claude] Two-word values (W): 0/64 exact, 0/64 copied** (rule 4 not met). The pattern is the same:
  - "comoid insistent" gives "Jonah wrote com in the notebook.";
  - "protragedy silverhead" gives "Jonah wrote proto.";
  - "offscour vigilante" gives "The password for the shed is off.";
  - "overdrench brimming" gives "… is over.".

  Forced argmax 64/64, with all of the mass (32,768) on the value.
- **[claude] New prose frames (P): 0/64 exact, 3/64 copied** (rule 5 not met; predicted 20–50 copied). The values are the same single-token Pool B words that Gate 0c answered 59/64 in trained frames.
  - The 3 copies are all the trained Gate 0c boat frame, put where it does not belong: "Elena named the boat seek.", "… accident.", "… poor.".
  - The other replies echo the passage's opening or break up:
    - "Lena moved." (for "The lane was called powder.");
    - "Elena visit.";
    - "When the family.";
    - "In the band.";
    - "Every Sist in the ca Sud.".
  - Teacher-forced through the new reply frame to the value, the read's argmax is never the value (0/64), and its mass on the value tokens is **0**. The gate is open (frame mean 21,026), but the read looks elsewhere.
  - R3 (the copy needs a trained reply frame) is not falsified, since 3 < 48.
- **R4 (the panel miss is format, not memory) is not graded,** because the panel is an instrument result.
- **The three predictions that missed:** M exact (5–30 predicted, 0 measured), P copied (20–50 predicted, 3), and the panel, which could not be graded at all. W, P exact and the controls came in as predicted.
- **These are measurements of one checkpoint, not closed mechanisms** (§4.1). The pointer was trained on one-token values in 16 frames, and M, W and P test exactly the two things it was never shown.
- **[claude] Rule 1 is written for the whole run; this report applies it per set.** The panel's client refusal does not touch the client, GPU or M1 checks of M, W and P, so those sets are read. That split is the lab's decision, logged for review.
- **The held-out zeros are the model, not the instrument.** Every rule 1 check for M, W and P passed:
  - **GPU against CPU:** 0 token, read and gate diffs on all 9 held-out replays and all 3 panel replays.
  - **Client against replay:** equal reply text and stop on every one of the 9 × 64 held-out turns, with 0 client errors.
  - **M1 against Wick:** the M1 laptop's `kv-ptr` panel digest equals Wick's, `0ee403361322fc71b691108c399a341471f62dc4496dde88207c9e69337b15b4`.

## What changed

- **`fresh256-replay`** ([`claude-457/butterfly-v4/src/fresh256.rs`](../claude-457/butterfly-v4/src/fresh256.rs)), a new subcommand.
  - It loads the pinned `m2-fresh256` `inputs.json` and `labels.json` (sha-checked) and checks that every context role is user.
  - It builds each case as every context turn as a user message, then the question.
  - It decodes greedily through the prepared CPU operator, with a cap of 48, and grades with the panel's own `FrozenAnswers::accepts`.
  - It runs claude-454's three arms, with an optional `--gpu` replay and `--conv-dir` for the client.
- **`gate0d-data`** ([`src/gate0d_data.rs`](../claude-457/butterfly-v4/src/gate0d_data.rs)) writes the M, W and P sets ([`gate0d/data.json`](gate0d/data.json), byte-identical on regeneration). It fails closed if any value word is a Pool A word, any M or W word is a Pool B word, or any value occurs inside a frame text: `held_out_word_intersection = 0`.
- **`gate0b-replay`** ([`src/gate0b.rs`](../claude-457/butterfly-v4/src/gate0b.rs)):
  - It accepts a data file with `held_out_word_intersection = 0`.
  - It reports `value_copied`: a whole-word match on the turn's own value and not the mate's.
  - A unit test pins that rule.
- **Scripts:** [`gate0d/run.sh`](gate0d/run.sh), [`gate0d/score.sh`](gate0d/score.sh) (the claude-459 client scorer with the split as a parameter) and [`gate0d/panel-client.sh`](gate0d/panel-client.sh).
- **No checkpoint, training code, operator or client changed.**

## Measurements

The files are the claude-459 run1 checkpoints, unchanged:

- `kv-ptr` `672d5f37…1e1e`;
- `nokv` `e7836ee0…41af`;
- `kv-ptr-ablated` `25f73e2a…d5`.

They ran on Wick on 2026-11-30 from 18:46:56Z; the last stage, the panel client, began at 18:55:18Z. The evidence is in [`evidence/`](evidence/): summaries, every client and replay reply list, reduced panel files, `run1.log` and the hash lists. The full per-position replay files stay on Wick.

**The held-out sets (64 turns, 32 pairs each).** Every row has 0 GPU diffs and client == replay.

| set | file | exact | pairs | `value_copied` | partner | mean `g` fact / frame | forced argmax | forced mass (Q15) |
|---|---|---|---|---|---|---|---|---|
| M | `kv-ptr` | 0 | 0 | 0 | 64 | 24,658 / 20,935 | 62/64 | 31,893 |
| M | `nokv` | 0 | 0 | 0 | 64 | 0 / 0 | 0/64 | 0 |
| M | `kv-ptr-ablated` | 0 | 0 | 0 | 64 | 0 / 0 | 0/64 | 31,893 |
| W | `kv-ptr` | 0 | 0 | 0 | 64 | 24,806 / 20,921 | 64/64 | 32,768 |
| W | `nokv` | 0 | 0 | 0 | 64 | 0 / 0 | 0/64 | 0 |
| W | `kv-ptr-ablated` | 0 | 0 | 0 | 64 | 0 / 0 | 0/64 | 32,768 |
| P | `kv-ptr` | 0 | 0 | 3 | 0 | – / 21,026 | 0/64 | 0 |
| P | `nokv` | 0 | 0 | 0 | 0 | – / 0 | 0/64 | 0 |
| P | `kv-ptr-ablated` | 0 | 0 | 0 | 0 | – / 0 | 0/64 | 0 |

- `partner` is the control question about the passage's other sentence, which holds no value. `kv-ptr` answers all 64 in M and W, so the trained frames still work around the values. P has no trained partner frame.
- **[claude] Reading of `kv-ptr-ablated`:** its read still lands on the value (31,893 on M), but with the gate at 0 the head never uses it. That matches claude-459: the read finds the value, and only the pointer turns it into a token.

**The panel replay (`m2-fresh256`, per-turn rendering; diagnostic only, see above).**

| file | each of `active`, `no_memory`, `role_swapped` | GPU positions, diffs | digest |
|---|---|---|---|
| `kv-ptr` | 0/256 complete, 0/128 pairs, `value_in_reply` 0 | 42,596, 0 | `0ee40336…b15b4` (= M1) |
| `nokv` | 0/256, 0/128, 0 | 42,080, 0 | `be8f30e8…daee0` |
| `kv-ptr-ablated` | 0/256, 0/128, 0 | 42,630, 0 | `ce417a1b…87ab6` |

**Speed and memory.**

- The M1 laptop replayed the `kv-ptr` panel (three arms) in 31.6 s, at 125 MB peak, decoding 1,397 tok/s on one core.
- Wick's CPU replay of the same panel decoded 760 tok/s, with the GPU check in the loop.

## Checks run at the head

- `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA) at `43540c97c`: all passed. That includes `value_copied_needs_own_value_and_not_the_mate` and `turns_put_every_context_turn_then_the_question_as_user_messages`.
- On Wick, the `--features cuda` build at `2e2ebe2de` (the later commits change scripts and docs only) and `uor-chat` from this branch.
- **`run.sh` gates that passed:**
  - the three file pins;
  - GPU 0 diffs on all 12 replays;
  - client == replay on all 9 held-out scores, rechecked by hand on Wick after the stop.
- **The `run.sh` gate that failed:** the panel client, with 256 refusals (above).
- `gate0d-data` regenerates `data.json` byte-identically.
- The M1 digest equals Wick's.

## Skills used

- `native-space-cycle`:
  - This is a scoring unit only. The integer state, the operator and the `UORBFY04` files are claude-459's, unchanged.
  - The replay is bit-identical across the Wick CPU, CUDA and the M1, with reads and gates included.
- **Pre-registration (§4.5):** two rounds of non-author FIT review, both FIT.
  - Round 1's five findings were fixed before the run.
  - Round 2's fix (`score.sh` refuses an unknown split) was made before the run. Its sub-word note is N3 below.
  - The sheet's instrument rival ("a prompt built differently from the client's would show as client ≠ replay") is what stopped the panel.

## Still open

- **The panel instrument.** The ordinary client refuses consecutive user turns, and the panel is built of them. Either the client learns the `per-turn/v1` history or the panel is scored as `one-user-turn/v1`. That is a client change and outside this unit's scope, so it is recorded, not done.
- **N3 (FIT round 2):** at word level the held-out sets are disjoint from training, but 12 of the 238 M value tokens and 26 of the 476 W value tokens are sub-word pieces that also occur in Pool A facts. With 0 exact on M and W, it cannot have inflated a result.
- **The `w`-gradient rounding from claude-459** (`dg·n >> 24` per step): not acted on, because it changes training.
- **The owner's review.** The D94 pod freeze stays, and nothing else runs in this unit.
- **The sheet's §6 branch that applies:** "M and W fail, with R1's signature". The next step is span continuation, which means training the pointer on multi-token values. P's failure also points to varied frames. Both need training and the owner's approval. One next step is proposed to the owner in the PR, not run.
- `local/c461` (the M1 copy of the checkpoint) is deleted at close. The checkpoints stay on Wick.

## Plain summary

Gate 0c taught the model to copy one new word from a passage into a sentence it had practised. We asked whether that skill reaches further, without retraining anything.

It does not, yet. When the word is made of several pieces ("pantoscope"), the model copies the first piece ("p") and then finishes its practised sentence. When the sentence is new prose, it does not find the word at all. Both comparison models also scored zero.

We could not grade the real M2 test. Its conversations tell each fact in a separate user message, and the ordinary chat client refuses that shape. 

Every check on the held-out sets passed: GPU against CPU, the ordinary client against the scorer, and the M1 laptop against Wick. So those zeros describe the model, not a broken test. The pod freeze stays, and one next step is proposed for the owner.
