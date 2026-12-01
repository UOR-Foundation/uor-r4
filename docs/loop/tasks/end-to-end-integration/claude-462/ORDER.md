# ORDER: end-to-end-integration, claude-462 (Gate 0d: train the copy pointer on multi-token values and varied frames, on Wick)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-461](../claude-461/REPORT.md).

## Owner approval

At the end of claude-461, the [claude] top session proposed: "a Gate 0d training run on Wick at $0. It would retrain `kv-ptr` from `f0` with multi-token values and varied sentence frames, then score fresh held-out M, W and P sets the same way. It needs your approval because it is training."

It asked: "Approve a Wick training run (Gate 0d) on multi-token values and varied frames?"

Casey (owner) answered "Yes, run Gate 0d" in that chat at `2026-11-30T19:27:56Z`.

The D94 freeze otherwise stays in force:

- no rented pod;
- no full-corpus run;
- training on Wick's own GPU only, at this unit's scale.

## Goal

This unit works toward the M2 headline: complete correct replies to told facts.

claude-461 found two gaps in the Gate 0c pointer:

- It copies the first token of a multi-token value and then closes the trained frame (M 0/64, W 0/64; R1).
- In prose it never trained on, its read puts 0 weight on the value (P 0/64 exact, 3/64 copied; R3).

This unit changes the training data and nothing else, to see whether both gaps close.

## Work

The lab's readings are marked.

- **New subcommand `gate0d-train-data`** in the claude-457 tool. It writes one data file:
  - **Training rows (split A):** about 825 passage pairs, the same budget as Gate 0c.
    - **Values:** a third single-token words (from the Gate 0c Pool A words), a third multi-token dictionary words, and a third two-word values. Each word is used once.
    - **Frames:** the 16 Gate 0c templates plus 16 new training prose templates (`gate0e/train-prose.json`).
  - **New held-out set Q:** multi-token words in the 8 claude-461 held-out prose frames.
  - **Fail-closed checks:**
    - no training value word is a held-out word of any set;
    - no held-out value occurs in any training text;
    - no training prose frame repeats a held-out prose question or reply frame.
- **Training:** `gate0b-train` on Wick with the Gate 0c recipe unchanged: 2,000 steps × 32, the same learning rate, shifts and seed. There are two arms:
  - `kv-ptr`, with the read and the copy pointer;
  - `nokv`, the control.

  `kv-ptr-ablated` (the gate `g` held at 0) is made from the trained file.
- **Scoring:** through `gate0b-replay --gpu` and the ordinary client, on these sets:
  - **S:** Gate 0c Pool B, unchanged (claude-459 `data.json`).
  - **M, W and P:** unchanged (claude-461 `data.json`).
  - **Q:** new (this unit's data file).
- **[claude] Reading:** keeping the held-out sets byte-identical makes each score a before/after comparison against the claude-459 `kv-ptr`.
- **Instrument checks:**
  - GPU 0 diffs;
  - client == replay on every held-out turn;
  - the M1 digest of one `kv-ptr` replay equals Wick's.
- **Out of scope:** the `m2-fresh256` panel. The ordinary client refuses its consecutive user turns (claude-461), and fixing that is a client change.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/**`: the new subcommand, plus a split parameter in the scoring script if needed.
- `docs/loop/tasks/end-to-end-integration/claude-462/**`.
- `docs/research/notebook/m4-serving.md` (one row).

## Stop list

- Never rent a pod. Never touch another session's GPU job or files; Wick's GPU is shared.
- No GPU training before the SHEET is rated FIT by a non-author.
- No change to the operator, the trainer's arithmetic or the recipe's numbers: data only.
- The HF token never goes to Wick. Never open `dev-test.*`.
- Whatever the result, stop after the report and propose at most one next step. A low score is a measurement of this configuration, not a closed mechanism (§4.1).
