# [codex] Carry retention question-pair grade

Build the standalone Rust tool from this directory with `cargo build --locked`.
The tokenizer is the pinned V4 tokenizer used by the released 4402 role
projection. Follow the unit FIT and verify the capture receipts before grading.
All work in this tool happens on saved data or synthetic test vectors.

```sh
v4-carry-question-grade prepare TOKENIZER PROJECTION PROJECTION_SHA TRUTH TRUTH_SHA OUT_DIRECTORY
v4-carry-question-grade grade TOKENIZER PROJECTION TRUTH OUT_DIRECTORY/probes.json PROBES_SHA OBSERVER_JSON ORDINARY_JSONL
```

Prepare receives the two frozen 4402-schema JSON documents and the SHA-256 of
each. It checks the role-encoded original IDs, both reciprocal answer
assignments, and their terminal EOS. It creates two files in the existing
private output directory. `boundaries.jsonl` is the only probe input needed
by the observer. Each line contains a numeric probe ID and an original-ID
prefix. `probes.json` contains the private assignment, partner and site data.
Keep truth, probe keys and raw grades private.

Each history has an opening probe and a probe at the first differing reference
ID, conditioned on the same common correct answer prefix in both histories.
That prefix can be empty. EOS competes with the next lexical ID when one
reference ends at the common prefix. Opening sites with identical target IDs
are counted separately because they cannot establish a paired preference.

The observer emits full coarse and fine Q15 scores and original-ID ranks.
The grader reconstructs the election order using the original-ID-to-slot
permutation and excludes BOS. It reports the own target, partner target, literal
space, and highest-ranked remaining token. For a strict score margin, use
the fine score in a shared cell and the coarse score across different cells.
A tie remains a tie at the comparison the native election uses, even when
the elected rank chooses a fixed slot. A strict original pair requires both
sides to favor their own target. A strict exchanged pair requires both sides
to favor the partner target. The report includes deterministic rank and
actual winner counts as separate measurements.

On ordinary capture, exactness requires every reference ID and natural EOS.
A false early EOS follows a still-correct prefix. EOS after an earlier error
and capped text are separate outcomes. When the ordinary path visits a
probed prefix, the grader requires matching carry and shift hashes and, where
an output was emitted there, matching next ID. Full ordinary-to-stock CUDA
trace parity is verified by the client tool. The grader checks ordinary
response bytes and records the first error under each assignment.

The previously opened SQuAD and unrelated D87 pair groups are reported
separately by domain and cohort. D87 compares donor wording references.
The edited-year crossover uses its own pins and grade invocation and remains
separate from both original groups.

`cargo test --locked` exercises planted strict original, exchanged and tied
pair preferences, deterministic rank under a cross-cell tie, EOS versus
content at divergence, and the ordinary EOS categories.
