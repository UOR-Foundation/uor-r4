# Retired: the transformer path (owner decision, 22 November 2026)

The owner's words: "kill it — no new product, archive and return to r4."

This folder holds, byte-identical, everything built on the out-of-charter path: an assistant whose
language layer was an external 14B transformer, with two exact stores around it. It is kept for the
record and is not part of UOR-R4.

## Why it was out of charter

- **CHARTER.md, first line:** "a fast language model that **is not a transformer**."
- **§3.3 No matmul:** "No dense matrix multiplication or GEMM anywhere: training, evaluation,
  instruments, **serving and tooling, including wrappers** and hand loops."
- **§2.10 No neural comparisons:** no comparators, controls, teachers or graders "until the owner says
  the model works end to end"; and the one exception, D41's `distill-d1`, requires that "the donor
  never executes in student preparation, training, evaluation, **serving**, grading or any panel".
- **D11** supersedes D10's interim open-weight backbone: "Every lab serves under one native,
  multiplier-free, transformerless integer contract."

The path began as a scaling probe's control (a matched transformer, itself a neural comparator) and
was then recorded as a "product path" without an owner decision. §5.1 makes scope the owner's call.
The owner has now closed it.

## What is here

| path | what it was |
|---|---|
| `crates/uor-r4-integer/src/open_memory.rs` | exact `(entity, relation, value)` store, no matmul |
| `crates/uor-r4-integer/src/calendar.rs` | exact calendar with recurrence, no matmul |
| `crates/uor-r4-integer/src/bin/open-memory.rs` | the store as a JSONL tool, with `--state` |
| `crates/uor-r4-integer/src/bin/calendar.rs` | the calendar as a JSONL tool, with `--state` |
| `scripts/general_agent.py` | orchestration: extraction call, then an action loop over both stores |
| `scripts/general_memory_chat.py` | the memory-only variant of the same loop |
| `scripts/general_*.py` | the suites: eval, stress, paraphrase, retrieval, agent, longrun, contradiction |
| `scripts/model_knowledge.py` | twelve-question quiz comparing two models |
| `scripts/assistant`, `scripts/hybrid_chat.py` | launchers for the transformer-backed assistant |
| `docs/GENERAL-*.md`, `docs/HYBRID-*.md` | the measurements and notes of that path |

Every number in those notes measures a transformer wrapper. None of them is an R4 result, and none
should be quoted as one.

## What was lawful and stays in the tree

- `slot_memory` and the nine-attribute `/18` artifact with its v5 gate (45/64, 24/24 abstentions).
- The lawful records in `docs/labs/one-model-end-to-end/`: `SCOPE-nine-attributes`, `GATE-v5-*`,
  `PROBE-scaling`, `MECHANISM-exact-address`, `SERVING-PARITY`, `USE-memory-chat`.
- The probe's *negative*: at 6.3 M parameters the no-matmul stack was 2.80 bits worse and ~31× slower
  than a matched transformer. That closes a configuration; it is not a licence for a transformer.

The two stores contain no matmul, no softmax and no floating point. They are archived rather than left
in the live tree because they were built for this path and no R4 milestone uses them; if a lawful
geometric line wants open-relation exact memory, they can be restored from here unchanged.

## Provenance

Commits on `codex/read-binding-hinge`, from `02e9e3f57` (open-relation store) through `bcd2e08b2`
(durable state and launcher). The branch is not merged.
