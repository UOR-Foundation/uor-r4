# Order: a reader with every key read from the trunk's transport, taken to the gate `claude-447` closed before (`claude-451`)

Lab: claude. Item: [m2-train-grounded-replies](../../../../roadmap/items/m2-train-grounded-replies.md) (M2). Base: `origin/main` at `b78ef180fcd48ce53d16973105eec0d85b262491`.

- **Prior unit:** `claude-447` closed before its gate G1 ([REPORT.md](../claude-447/REPORT.md), "Still open"). Its candidate `hwarq` kept three kinds of key that are token ids under another name (the trunk address), and it never had a fresh draw. Its decision card is a draft ([DECISION.md](../claude-447/DECISION.md)).
- **Owner direction, in the [claude] chat, 29 November 2026:** Studio first (`claude-450`, merged), this unified-model unit next. This order came from the [claude] top session.
- **Milestone:** M2 headline, "complete correct replies on one accepted saved model", today `512` of `512` on `m2-reply512` and `96` percent of fresh pairs for reader A (`44574adb…972c3c`), a reader keyed by token ids of which `milestones.json` says "the trunk takes no part in the read". This unit reads one model, not two.
- **Charter:** §3.1 to §3.3, §3.5, §3.7, D85, §4.1 to §4.5, §5.1. No softmax or squashing, no dense multiplication, integer state only. `dev-test.*` is not opened.

## What is true today

- No reader without a token-id key has been built into a D11 artifact, read from one, or read on a fresh draw. [claude]
- The source of `claude-447` is on `main`: key marks `h t w a s r p q` (`conjunction.rs`), the trunk tables as device tables, and CUDA TRAIN and read kernels that take every mark. Each key has been read from the transported frame alone on `m2-reply512`: reply so far `512`, pointer's word `512`, pointer's stand `512`, pair rows `512`, tail `400`. All six together have not been read. [claude]
- The tail by the frame of one token loses `112` of `512`, all traced to one stop row whose frame code `27` tokens share ([KEYS.md](../claude-447/KEYS.md), "The early ends traced"). [claude]
- The turned-tables control gives the end mark alone. The frame control (step table alone turned) left `hwarq` `34` of `512`. No control with memory off has been made to train. [claude]

## Scope

- `crates/uor-r4-discrete/**`
- `docs/loop/tasks/m2-train-grounded-replies/claude-451/**`
- `docs/harness/prep/m2-train-grounded-replies*`
- `docs/research/notebook/m2-grounded-reply.md`

`crates/uor-r4-integer` is read and run (the `question-reader-d11` command) and not changed.

## Native space (D85)

The five items are those of [`claude-447/NATIVE-SPACE.md`](../claude-447/NATIVE-SPACE.md); what this candidate fixes in them:

- **State schema.** Integer words only. Keys, all from the three trunk tables of the parent D11 artifact (`roots`, `steps`, `compose`): question form and reply so far by the frame transported over their tokens (24 bits, six a block); tail, a pointer's word, a pointer's stand and the pair rows by the frame of one token (its four step frames, `287` classes). Key marks `h t w s p`, value `87`. No key by token id; none by trunk address. A slot's token stays a token id: it is the output.
- **Shared operators.** One source, `conjunction.rs` with `conjunction/trunk_key.rs`, compiled by the trainer crate and by `uor-r4-reader-runtime`, which the D11 carrier serves through. The CUDA TRAIN and read kernels are the second implementation, held to the host byte for byte and word for word.
- **Replay oracle.** `reader-gpu`: the kernel's raw `u32` step words against the host replay's on every prompt (`equal`), and `question-reader-d11 words`: the served words from the artifact against the same reference, compared as SHA-256 of the word stream. Never decimals.
- **Update rule.** Unchanged: counted forms, then each TRAIN reply token written under the held rows after reading what the reader answers there. No gradient, no float master, no export step.
- **Lossless format.** `UORRDR05`, bound by SHA-256 to the trunk tables and the key marks; `pack` puts it in front of the unchanged M1 seed-1 D11 bytes. The carrier refuses another trunk.

## Plan

1. **Cancel probe (host CPU on Wick, no GPU).** Save the candidate with `reader-save … frame+frame/htwsp` on M2's TRAIN stream and read `m2-reply512` on the host. Then `pack` it behind the M1 seed-1 artifact and read the served words with `question-reader-d11 words`. Committed as [PROBE.md](PROBE.md) with what I expect written first.
2. **No-memory control (host first).** The same recipe on the same stream with the window cut below the asked turn, so no read in TRAIN or serving reaches a told turn. It must train: held rows written. If it cannot, another is designed before any sheet; with none there is no draw (the draft card's rule).
3. **Sheet 1, development (GPU).** Pre-registration with a non-author FIT and my pre-run review, then on Wick's RTX 4090: CUDA TRAIN of the candidate and of the no-memory control (GPU bytes equal to the host file), CUDA read of `m2-reply512` from the reader carried in the D11 artifact, the table control, the frame control, the no-memory control, and the same on the development panels of `claude-447` (`reword-blind` and `reword-third`, same wording). Development panels, no milestone number.
4. **Fix the candidate.** Reader, artifact, trunk-table and binary SHA-256 committed before any draw.
5. **Draw `m2-fresh256d`.** The registered construction of `m2-fresh256` with new literals, by a fresh-context agent under a committed brief that tells it nothing of the reader. Sealed parts stay on Wick and are not read by me.
6. **Sheet 2, the gate read (GPU), once.** With FIT and pre-run review: the candidate from its artifact on `m2-fresh256d`, graded by the registered instrument, with the instrument's four heuristic replies, the table control, the frame control, the no-memory control and the swapped-pair check.
7. **Decision card.** Final text of the `claude-447` draft with this unit's numbers, a fresh-context decision review, then the top session's approval. Until it is approved no field of `milestones.json` changes.
8. **REPORT** with what did not work first, one notebook row a result, the result stated against the M2 headline.

## Gates

- **G1 (milestone), unchanged from `claude-447`.** A reader with no token-id key, written by the CUDA TRAIN kernels and read by the CUDA kernel on Wick's 4090 from a D11 artifact behind its own trunk: at least `256` of `512` on `m2-reply512`; on `m2-fresh256d` at least `52` of `128` pairs and `104` of `256` rows; each control under `13` of `128` pairs; the card approved by the top session after its own decision review. Not PASS is a result.
- **G2.** Replay compares raw words: served equals trained, kernel equals host.
- **G3.** `uor-harness check --only harness.native_space_contract` passes.
- **G4.** If any file of `crates/uor-r4-discrete` changes: the discrete suite on Wick, and the token-keyed readers' files and counts unchanged.

## Done-Check

- PROBE.md, two sheets with FIT, the fixed hashes and the draw brief are each committed before the step they gate.
- One read of `m2-fresh256d`, its grade files' SHA-256 and counts in the REPORT, every control beside it.
- REPORT with negatives first; one notebook row; `uor-harness loop pr-check` passes; fresh-context exact-head review; merged through the queue and verified on fresh `main`.

## Cancel Probe & Stop List

- **Cancel probe:** step 1. This configuration (all six keys by one frame or one token's frame) is cancelled if the host read gives fewer than `256` of `512`, or if the artifact's served words are not the host's. One fallback configuration is then allowed in this unit: the tail by the frame transported over two tokens, probed the same way. If that misses too the unit reports and closes. A cancel closes a configuration, never the mechanism (§4.1).
- **Stop list:**
  - No GPU run before its sheet has a non-author FIT and my pre-run review.
  - `m2-fresh256`, `m2-fresh256b` and `m2-fresh256c` are spent and are not read. `m2-fresh256d` is read once; a second read of it is no result.
  - No count is taken as the trunk taking part unless the frame control holds.
  - No memory claim without the no-memory control of the same recipe (L-010).
  - No field of `milestones.json` changes without the approved card.
  - Wick only, under `~/work/claude/`; never beside another lab's GPU job; no process stopped but by its own pid. No pod unless Wick cannot run it.
  - No committed model file, panel literal or corpus. `dev-test.*` stays sealed.

## Not claimed

Reading statements or questions in other wording is no part of this unit. A reply's tokens are still emitted as token ids.
