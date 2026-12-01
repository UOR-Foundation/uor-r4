# ORDER: end-to-end-integration, claude-461 (score the Gate 0c `kv-ptr` file on `m2-fresh256` and on held-out multi-token and prose facts)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-459](../claude-459/REPORT.md), where Gate 0c passed.

## Owner approval

At the end of claude-459, Casey (owner) had said, verbatim: "If Gate 0c PASSES: Merge the PR, keep the D94 pod freeze until I review, and propose the single smallest next step (scoring on `m2-fresh256` and multi-token / natural prose facts) for my approval."

The [claude] top session proposed:

- "score the same `kv-ptr` checkpoint, unchanged, on `m2-fresh256` and on a small held-out set of multi-token and natural-prose facts. It would run on Wick at $0, with no new training."
- It asked: "Score the same kv-ptr checkpoint on m2-fresh256 and multi-token facts?"

Casey answered "Yes, run it" in that chat at `2026-11-30T18:22:33Z`.

The D94 freeze stays in force: no rented pod, no full-corpus run, no new training in this unit.

## Goal

The M2 headline: complete correct replies on `m2-fresh256`. Gate 0c showed that the integer pointer copies one unseen single-token word from a passage into a trained sentence frame. This unit measures how far that copy carries with nothing changed:

- to the frozen M2 panel, which uses other prompt shapes and other answer forms;
- to values of more than one token;
- to prose the model was never trained on.

## Work

The lab's readings are marked.

- **`fresh256-replay`**, a new subcommand in the claude-457 tool.
  - It loads the panel's pinned `inputs.json` and `labels.json`.
  - It builds each case through the same literal-roles prompt encoder the client uses: every context turn as a user message, then the question.
  - It answers greedily through the prepared CPU operator, with a cap of 48 tokens.
  - It grades with the panel's own `FrozenAnswers::accepts` on the reply text, which needs a natural EOS.
  - It runs three arms, as claude-454 did: `active`, `no_memory` (the question alone), and `role_swapped` (this case's context with its pair mate's question).
  - **The lab's reading.** It also reports a diagnostic that is not the grader: whether the reply contains the accepted value. That separates "copied the right words in the wrong frame" from "did not copy".
  - The active arm's conversations are also scored through the ordinary client (`uor-chat --butterfly-v4`), and the client and the replay must agree on every reply.
- **`gate0d-data`**, held-out fact sets in the Gate 0b/0c row format, scored by the existing `gate0b-replay`.
  - Set M: multi-token single dictionary words, in the 16 trained frames.
  - Set W: two-word values, in the trained frames.
  - Set P: new natural-prose passages, questions and reply frames, not in the trained frames.
  - Each set is 32 pairs (64 rows).
  - **The lab's reading.** M and W values are disjoint by word from Pool A and Pool B, checked fail-closed. P reuses the 64 Pool B words: they are single tokens never seen in training, so P changes the frame and nothing else.
  - **The lab's reading.** For M and W the metric is the exact reply through EOS. For P, where no reply frame was trained, it is the value-copied diagnostic, reported beside the exact count.
- **Arms on the held-out sets:** `kv-ptr`, with `nokv` and `kv-ptr-ablated` from claude-459 as the controls.
- **Instrument checks:** a GPU replay of every scored sequence with 0 diffs, and the M1 laptop's digest on the `kv-ptr` panel run.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/**`: the `fresh256-replay` and `gate0d-data` subcommands, and the loader tweak `gate0b-replay` needs.
- `docs/loop/tasks/end-to-end-integration/claude-461/**`.
- `docs/research/notebook/m4-serving.md` (one row).

## Stop list

- Never rent a pod. Never touch another session's GPU job or files; Wick's GPU is shared.
- No training and no change to any checkpoint.
- No scoring run before the SHEET is rated FIT by a non-author.
- The HF token never goes to Wick: panel files are copied from the laptop.
- Whatever the result, stop after the report and propose at most one next step. A low score is a measurement of this checkpoint, not a closed mechanism (§4.1).
