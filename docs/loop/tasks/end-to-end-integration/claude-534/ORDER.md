# claude-534 ORDER: float trainer and integer XOR/popcount server for a published matmul-free language model

Written 7 Dec 2026. The first code of this unit was written before this file (about 04:40Z); the file records the order as it was given then, and says so here.

## Goal

Owner, 7 Dec 04:31Z: "ok so keep going and lets get it finished". D97 (CHARTER 3.14) allows float training when the served model keeps every serving rule. This unit builds the path from a float-trained model to an integer server and shows decoded text from the integer server.

## Ladder

- **Rung:** 3 (coherent text from the served model).
- **Closes:** no model on any earlier line wrote a coherent story or answered an everyday prompt (claude-530, claude-531, claude-532 runs). This unit asks whether a published softmax-free, matmul-free design (MatMul-free LM, arXiv 2406.02528), trained in float and served in integers, does.
- **Basis:** D97. Reference: the research thread's port of that design (`mmf_port.py`, sha a71ec3ba...), whose run wrote stories that hold a thread on 4 of 8 greedy decodes.
- **Gate:** decoded text from the integer server, beside the float model's text, failures first.

## What is built

1. `crates/uor-r4-ste-train`: the training-only module named under D97. Its own workspace, excluded from the root workspace, float arithmetic through candle. Model, loss (entmax15) and optimizer follow the port. Subcommands train, decode, parity, port-loss, export, logits, compare, profile.
2. `crates/uor-r4-ternary-serve`: the server. No dependencies, no float, no unsafe code. Ternary rows are two bit masks; an activation is eight bit planes; a row sum is popcounts of AND. Norms use an integer square root; gates are the rational z^2/(1+z^2) in fixed point.
3. `crates/uor-r4-harness/src/ratchet.rs`: the D97 scan change. The training-only crate is named in `D97_TRAINING_ONLY_CRATES`, skipped by the D23, D25 and D32 scans, and a test fails if any manifest under crates, tools, xtask or src-tauri names it.

## Gates before any text is read

- Gate G: finite-difference checks of the trainer's gradients and an overfit check, on CPU.
- Gate F: the Rust forward pass on the port's trained weights reproduces the port's loss and next-token picks.
- Server parity: the integer server's next-token picks against the float model's on the same weights and inputs.

## Runs

Each at most 42 minutes on Wick's 4090, nothing beside a timed run. TinyStories with the project tokenizer first, then the chat corpus (proto2 TRAIN, read-only), then the eight everyday prompts of codex-4427 through the integer server.

## Reading

Text is shown verbatim and read by eye. No bar is set on a score. A reply counts as an answer only if it answers the prompt.
