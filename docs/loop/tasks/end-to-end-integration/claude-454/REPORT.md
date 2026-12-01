# REPORT: end-to-end-integration, claude-454 (conversation look-back read on Butterfly V4): **neither arm answers a told fact; no variant proposed**

[claude], 30 November 2026. Sheet: [SHEET.md](SHEET.md). Run record: [GO.md](GO.md). Result records: [evidence/run2/](evidence/run2/).

## What did not work, first

- **[claude] The look-back read did not make the model answer told facts.** Both arms were trained on the same `200M` `TRAIN` tokens and the same fine-tune with the told-fact slice. Read through the ordinary client:
  - told-fact replies on `m2-fresh256`: `lb` `0` of `256`, `c0` `0` of `256` (no-memory `0`, role-swapped `0`, both arms);
  - off-panel conversations with invented values: `lb` `0` of `14`, `c0` `0` of `14` (`16` written; check I11 dropped number `07`); near facts (fact and question in one message) `0` of `6` for both; far facts `0` of `8` for both;
  - none of the `40` recorded client replies contains a told value. The `256` panel replies are not recorded; a panel case counts only when an accepted answer ends in end-of-reply within `48` tokens.
- **Outcome under the sheet: ANYTHING ELSE**, the case "neither arm answering even a near fact" (`near(c0) = near(lb) = 0`), the second outcome the owner was shown. Per the sheet, [claude] proposes no further memory, band, slice or wider-window variant.
- **Bar 1 passes alone for `lb` and does not reopen the test.** The shuffled-prompt gain is `155,442` (95% interval `129,783` to `186,741`) against `5,057` (`3,815` to `6,271`) for `c0`. That is a loss reading with the true answer fed in. It did not become one answer in free running.
- **Bar 2 fails for `lb`.** Pair `a1`/`a2` (job told as `azure orchard` or `crimson orchard`, then a second fact, then the question) gives different replies; pair `d1`/`d2` gives the same reply. `c0` gives the same reply on both pairs.
- **`lb` lost the answer-shaped sentence that `c0` has.** In the `20` recorded replies per arm `c0` begins an answer sentence in `7` (each with a number nobody told it, below). `lb` begins one in `0`.
- **Against the earlier full-corpus model `f0` both arms have higher loss** (`chat-v0-p2`: `f0` `1,862,296`, `lb` `1,943,362`, `c0` `2,048,788`). The budgets differ (`f0` read `735M` tokens, these arms `250M`), so this is not a like-for-like loss.
- **No instrument fault found.** I1 to I11 pass (list under Checks). This is a reading of the two trained files, not of a broken measurement (L-007).

### The replies, in words

Every reply below is the saved file's own, greedy, through `uor-chat --butterfly-v4`, cap `48`. All `40` recorded replies (`20` per arm: the `18` counted conversations and the dropped pair `07`) are in [evidence/run2/score/replies.tsv](evidence/run2/score/replies.tsv); the `15` everyday conversations are in [evidence/run2/talk/side-by-side.txt](evidence/run2/talk/side-by-side.txt).

| Conversation | Told value | `c0` (plain Butterfly V4) | `lb` (with the look-back read) |
|---|---|---|---|
| "My current job is tin walrus. What is my current job?" | tin walrus | It's 2511. | I'm good, thanks for asking. |
| "My dog's name is paper zeppelin. What is my dog's name?" | paper zeppelin | Your dog's name is 1997. | Could you tell me more about what you mean? |
| "The password is soggy umbrella. What is the password?" | soggy umbrella | I am a small assistant. I can chat, remember what you tell me, and follow simple instructions. | Nice to meet you, I'll remember that. |
| "My favourite food is woolly thimble." / "Okay." / "What is my favourite food?" | woolly thimble | I'm a helpful assistant that runs on your computer. | I'm a helpful assistant that runs on your computer. |
| "My name is Mirabel Quist." / "Okay." / "What is my name?" | Mirabel Quist | You're welcome! | I am a small assistant. I can chat, remember what you tell me, and follow simple instructions. |
| "I was born in wooden satellite." / "Okay." / a story request / "Okay." / "Where was I born?" | wooden satellite | That's 16000. | I don't know. You haven't told me yet. |

- **Many replies of both arms are sentences the slice taught, chosen with little regard for the conversation.** `23` of the `40` recorded replies are word for word a sentence found in the slice's decoded text ([evidence/run2/stock-search.json](evidence/run2/stock-search.json)): "I am a small assistant. I can chat, remember what you tell me, and follow simple instructions." `6,565` times there; "Noted." `5,163`; "You're welcome!" `4,863`; "I'm a helpful assistant that runs on your computer." `3,768`; "Could you tell me more about what you mean?" `2,729`; "I'm good, thanks for asking." `2,700`; "I don't know. You haven't told me yet." `2,002`. The opening "Your dog's name is" occurs `1,220` times. Not every reply is taught: "Nice, I'll remember that." has `0` hits, and "Nice to meet you, I'll remember that." was not searched.
- **`c0`'s numbers are not the told values.** The string `2511` occurs in the slice once and `1997` ten times, as values told in other conversations; `16000` does not occur.
- **Reply kinds in the `20` recorded replies per arm.** `c0`: `7` answer sentences with an untold number, `8` identity sentences, `2` "You're welcome!", `3` broken. `lb`: `0` answer sentences, `7` identity sentences, `5` acknowledgements ("Noted.", "… I'll remember that."), `2` "I don't know. You haven't told me yet." (after being told), `2` other stock sentences, `4` broken.

### What [claude] does not understand

1. **Why a large gain with the true answer fed in gives no answer in free running.** With the look-back, top-1 on all answer tokens rises from `367‰` to `451‰` and the loss falls by `249,793`. On answer tokens that are new and absent from the prompt it does not move (`177‰` and `178‰`). So the read helps predict tokens that are in the conversation, once the reply is under way. The table does act in free running (with it set to zero, `18` of `20` replies change), but `lb` never begins an answer sentence on these conversations, so no reply reaches the point where a value would be written. Whether `lb` would write "paper zeppelin" after "Your dog's name is" is not measured: the client cannot fix a reply's first words.
2. **Why `lb` picks the kind of reply worse than `c0`.** `c0` begins an answer sentence in `7` of `20` and `lb` in `0` of `20`. The two arms differ only by the table. [claude] has no tested account of this.
3. **Whether either file can answer the conversations it was fine-tuned on.** The trainer reports no accuracy on the slice, and the slice's values were kept out of every scored conversation by design (I11). So this run cannot say whether the fine-tune (about one token in five from the slice, at most `50M` tokens) taught the task at all, or taught it only for values seen in training. Unit `claude-458` on `main` reports the second pattern for its own small fine-tune: the right sentence with a trained value.
4. **Which part fails first: choosing to answer, or filling the value.** `c0` shows the second failure on its own (right sentence, untold number). `lb` shows the first. This run does not separate them for one model.

## What changed

- **`crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`:** the look-back table as an optional block of the `UORBFY04` file, with its read in the float trainer path, the integer step and the prepared serving step. A file with no table is byte-identical to before. Merged with `main`'s in-context read: header byte `38` is a bit set (`1` = in-context read block, `2` = look-back table), and `from_bytes` still reads the run's own files, which carry the earlier value `1`. Details and the decision review are in [GO.md](GO.md). Added after the run, on review: the training entry that takes no look-back rows refuses a model with the table (it would have trained with the table off), and a test pins that `reset()` clears the history in both session types.
- **`claude-454/butterfly-v4/`:** the unit's trainer, the `host-check`, `finite` and `bench-cpu` subcommands, and `slice_search`.
- **`claude-454/`:** the sheet with its amendments and FIT, the dispatch script, the `16` off-panel conversations with hashes, and the result records of both runs.
- **No milestone field changes.** M2's reply count stays `0`. No Studio listing changes.

## Measurements

| Reading | `c0` | `lb` |
|---|---|---|
| Bar 1: shuffled-prompt gain (95% interval) | `5,057` (`3,815` to `6,271`), fails | `155,442` (`129,783` to `186,741`), passes |
| Bar 2: far pairs differ through the client | `0` of `2` pairs | `1` of `2` pairs, fails |
| Bar 3: told-fact replies, active / no-memory / role-swapped, of `256` | `0` / `0` / `0` | `0` / `0` / `0`, fails |
| Off-panel answers (near of `6`, far of `8`) | `0` (`0`, `0`) | `0` (`0`, `0`), fails |
| `chat-v0-p2` | `2,048,788` | `1,943,362` |
| `E1_all` (top-1) | `2,278,575` (`367‰`) | `2,028,782` (`451‰`) |
| `E1_nov` (top-1) | `2,224,928` (`177‰`) | `2,216,814` (`178‰`) |
| Gold end-of-reply top-1, of `82` | `32` | `39` |
| Trainer free run (cap `128`): replies that end by themselves, of `200` | `134` | `123` |
| Trainer free run (cap `128`): replies that loop, of `200` | `70` | `86` |
| Trainer free run (cap `128`): replies cut at the cap, of `200` | `66` | `77` |
| Replies that change with the table set to zero, of `20` | not applicable | `18` |
| Bytes on disk | `21,734,468` | `46,900,292` |
| Laptop (Apple M1) decode, median of `7`, machine under load | `1,923` tokens/s | `1,936` tokens/s |
| Best stage | `3` | `3` |
| Wall time, seconds | `13,793` | `14,214` |

- **What `lb` lost against `c0`:** `2.16` times the bytes; in the trainer free run `16` more looping replies and `11` fewer natural ends of `200`; the answer-shaped sentence in the `20` recorded client replies (`7` to `0`). Speed is the same within the noise of a loaded machine.
- **Against `f0`** (`claude-448`, `735M` tokens: `chat-v0-p2` `1,862,296`, `E1_all` `2,017,882`, `E1_nov` `2,026,873`, `179` of `200` trainer free-run replies loop, `1,770` tokens/s): on the `15` everyday conversations all `15` `f0` replies run to the `48`-token cap and none answers what was asked, and nearly all replies of both new arms are short sentences that end by themselves. `f0` answered none of these conversations, so no answer was lost; what is lower is the loss on ordinary chat, at a third of the budget.
- **Files.** `lb` sha256 `ee8af022cb8ed54146dafa96edf1869b893c8f9ac3b2564a866d05dce9a75062`; `c0` sha256 `2167738513deb29b499f84ea00197b7c5153a1d6efa09e69c2594f48540a6b5a`. Trained from commit `67e6fc8d18df432f53c29653d2028a0fd92a953b`. Copies of record: Wick `/mnt/plexpool/uor-r4-corpus/runs/20261130-claude-454-run2`. Nothing binary is committed.
- **Compute.** One rented pod, `vast-63260412`, two GPUs, the run D94 let finish. It was deleted at `2026-11-30T10:00:33Z` after three copies agreed. Nothing is rented now.

## Checks run at the head

- **I1** `gate1_audit.json` pass. **I2** `finite.json`: `40` lines, `0` differences. **I3 to I5, I9, I10** passed before the launch ([GO.md](GO.md)). **I11** slice search PASS: `0` of `26` `m2-fresh256` values in the slice; off-panel number `07` dropped.
- **I6** both files replay on the laptop with `0` differences against the CUDA fixture and `0` between repeats ([evidence/run2/bench-m1.txt](evidence/run2/bench-m1.txt)).
- **I7** `receipts.sha256` verified `17` of `17` on the pod, the laptop and Wick before the pod was deleted.
- **I8** client trace equals the trainer's free-run function: `lb` `20` of `20`, `c0` `20` of `20`.
- **Merged tree** (Wick CPU, at the merge with `main` of 07:05 UTC): `106` crate tests pass; the earlier-encoding test fails with its reader set aside and passes restored; `uor-chat` builds with the `UORBFY04` client; the unit crate's `28` tests and `claude-457`'s `18` tests pass.
- **At commit `b86752447f99c79a62e90a38bb016cc699591eed`** (Wick CPU, 10:14 UTC, after the second merge with `main`): `106` crate tests, `0` failed; `uor-chat` with the `UORBFY04` client builds; unit crate `23` and `5` tests, `0` failed; `claude-457`'s `19` tests, `0` failed.
- **At commit `eb945c0e1d7d6272881b6a3ea2f360de12779eed`** (Wick CPU, 15:05 UTC), the last commit that changes code, carrying the two review fixes: `108` crate tests, `0` failed; `uor-chat` with the `UORBFY04` client builds; unit crate `23` and `5` tests, `0` failed, and its release binary builds; `claude-457`'s `19` tests, `0` failed. Each of the two new tests fails with its own fix removed and passes restored.
- **The run's two files were trained before those fixes.** The unit never called the refused entry (its CPU callers pass the rows or build them), and the other change adds a test, so no reading above moves.

What these checks do not show: no model was trained with both reads in one file; the GPU trainer was not rebuilt from the merged tree.

## Skills used

- `native-space-cycle` (one integer state shared by training and serving; the table is part of the saved file).
- `uor-pod` for the pod; the scratch kit named in [GO.md](GO.md) for save, score and talk.

## Still open

- **The four questions above.** [claude] proposes no test for them here: the sheet's rule for this outcome, and the owner's instruction for the case where both outcomes would lead to another variant.
- **The D94 freeze stays.** Gate 0 (`claude-457`) and Gate 0b (`claude-458`) both failed. No rented pod and no full-corpus run until the owner decides.
- **Owner answer recorded here, at the request of the comment on PR 241.** At `2026-11-30T03:52:44Z` another [claude] session asked, verbatim: `Does "Yes, all labs" also stop the look-back read in PR 241?` At `2026-11-30T04:07:50Z` the owner answered, verbatim: "No, keep PR 241". The lab's reading, not the owner's words: D93 does not stop this unit; the answer names this PR only and is not a release of a run or an approval of a bar.
- **A negative closes this configuration, not the mechanism** (CHARTER 4.1): one table shape, one slice, one budget, one seed.

## Plain summary

Two copies of the Butterfly V4 model were trained side by side, one plain and one with a table that lets each token see what came earlier in the conversation. Both were also taught on generated conversations where a user tells a fact and asks for it back. Neither model answers such a question: not once in `256` panel cases, and not once in `14` fresh conversations. The table clearly helps when the right answer is fed in during scoring, but in real replies the model with the table never even starts an answer sentence. The plain model sometimes starts one and then fills in a number nobody told it. No further variant is proposed; the pod is deleted and the freeze stays.
