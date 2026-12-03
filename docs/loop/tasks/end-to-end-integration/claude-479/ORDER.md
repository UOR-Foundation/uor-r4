# ORDER: end-to-end-integration, claude-479 (trunk-geometry diagnostic on the 48 spent job/home wordings; no training, no blind panel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-478](../claude-478/REPORT.md).

## Owner approval

Casey (owner) sent this in the [claude] top session's chat at `2026-12-03T14:37:09Z` (transcript timestamp), as one pasted block. Quoted verbatim:

> Pause all training and blind panels. Four blind reads in a row (`51`, `15`, `22`, `7`) rule out acks, `v3` dilution, freezing, 1 vs. 4 heads, and `f0` vs. `fa` as the root cause—each checkpoint just memorizes different brittle surface cues and collapses unseen job wordings into the home slot.
> Before we write any new training spec, please run one short, $0 diagnostic unit (`claude-479`, no training, no blind panel) on Wick using the 48 already-spent job/home wordings from `claude-469`, `473`, `476`, and `478` (24 job, 24 home, across the spent contexts) to answer two questions:
>
> 1. Pretrained trunk geometry (`f0` and `fa`, before any `KvRead` fine-tuning): Dump the final-layer hidden state `h_t` at the `"Assistant:"` query position (and, for comparison, the mean-pooled hidden state over the question turn's tokens) for all 48 spent wordings. Run a simple leave-one-wording-out linear probe (logistic / ridge / centroid classifier in Python on the dumped integer vectors) predicting `job` vs. `home`. Report accuracy for `f0` and `fa` at both `"Assistant:"` and question-mean-pool.
> 2. Post-finetune collapse (`claude-468` `s5000` and `claude-477` `s5000`): Run the exact same leave-one-wording-out probe on their final-layer `h_t` AND on their projected `KvRead` query `q_t`, plus report the mean key norms `||c_job||` vs. `||c_home||` and `q · c_job` vs. `q · c_home` margins on the failing job wordings.
>
> Keep it lightweight and fast—no new model checkpoints, no blind panel. We need to know whether `f0`/`fa` actually carries linearly separable job-vs-home paraphrase semantics (and fine-tuning is destroying it), or whether the pretrained trunk itself lacks that signal at `"Assistant:"`.

[claude]'s reading:
- **The pause.** No training run and no blind panel starts in [claude]'s line until the owner lifts it. This unit trains nothing and draws nothing.
- **The probes are Rust and integer, not Python.** CHARTER §3.11 rules out ad-hoc scripts, and §3.2 rules out the sigmoid inside a logistic probe "anywhere". A ridge probe needs a matrix solve, which §3.3 does not admit. So of the three probes offered, the unit runs the third, the nearest-centroid classifier, with exact integer squared distances. It adds an averaged perceptron, which is a true linear separator built only from sign updates, with no squashing and no solve. This guards against a centroid miss that is an instrument failure (L-007): data can be linearly separable while the class means are not the best boundary.
- **"`Assistant:`" position** is the last prompt position: the step after the assistant prefix that chooses the first reply token. It is also where the read's query is formed. **`h_t`** is the trunk output there: the last layer's residual, which is the read's input before the read adds to it. **The question mean-pool** is the integer mean of that trunk output over the question turn's tokens.
- **`f0` and `fa`** are claude-448's two six-layer files, `band0` and `band1` (`8b67ccef…` and `c69d339d…`). claude-468's and claude-477's runs started from `f0`. Neither file has a read. Each therefore gets a read with zero output gain, which is an exact no-op, so the trunk output can be taken from the read's cache. Every greedy token of the prompt is checked equal to the plain file's.
- **`c_job` and `c_home`** are the keys of the read entries whose values are the first tokens of the job fact and the home fact, inside the turn that tells each fact. **`q · c`** is the read's own score, `kv_score`.
- **"Failing job wordings".** Each file's own reply on each row is classed as in claude-468's `wording.jq`: asked, other, ack or neither. The scores are reported for every job wording, split into rows the file answers correctly (`asked`) and rows it does not.
- **The 48 wordings** are the questions of the four spent sealed panels: 6 job and 6 home each, 4 × 256 = 1,024 rows. Each panel was drawn blind, scored once, and is now spent. Its literals stay on Wick; only wordings and counts are committed, as in the earlier REPORTs.

## Pre-registered readings (written before any probe ran)

Each probe is leave-one-wording-out over 48 folds, so a wording is never seen in training for its own test. A probe "separates" if it is right on at least 90% of rows and on most rows of at least 44 of the 48 wordings, and its row accuracy is above the maximum of the permuted-label control. The control shuffles the slot of whole wordings, keeping 24/24, with fixed seeds: 32 seeds for the centroid probe, 8 for the perceptron. A probe "does not separate" if both probes are at or under 70% of rows. Anything in between is "partial".

- **R-A (the trunk has it; fine-tuning destroys it):** `f0` separates at `h_last`, and claude-468's or claude-477's `h_last` drops 15 points or more from `f0` on the better probe.
- **R-B (the trunk keeps it; the read's query discards it):** `f0`, 468 and 477 all separate at `h_last`, but `q_last` does not separate. Or, on job rows the file fails, `q · c_home` exceeds `q · c_job` on most rows.
- **R-C (the trunk lacks it at the query position):** `f0` and `fa` do not separate at `h_last`. If they do separate at the question mean-pool, the signal is in the question's tokens but is not carried to the query position.
- **R-D (the query has it; the failure is after the score):** everything separates, including `q_last`, and on failing job rows `q · c_job` exceeds `q · c_home` on most rows. That points at the value, copy or gate path.

Abandon condition, per "Diagnose before compute": if both outcomes would only lead to another training variant of the same kind, the unit stops at the report. The unit itself starts no training in any case.

## Work

1. [probe/probe479.rs](probe/probe479.rs): one module and one subcommand for claude-469's kit tree (`80864529`, the tree of the `3b9f59a3` binary that scored claude-469 and claude-478). It does the dump, the probes and the controls.
2. [probe/run.sh](probe/run.sh) on Wick: pins every input, builds the tree CPU-only, and runs the four files. It then checks identity: claude-468 `s5000`'s replies on claude-469's panel and claude-477 `s5000`'s on claude-478's must equal the GPU-checked replays those units scored, 256 of 256 each.
3. REPORT: the probe table first, then the per-wording margins; one notebook row. Stop.

## Native-space contract (D85)

No training and no change to any model. All runs are integer, through the client's prepared operator. The no-op read is checked to move 0 greedy tokens. The identity check ties this CPU path to GPU-checked replays.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-479/**`
- `docs/research/notebook/m4-serving.md` (one row)
