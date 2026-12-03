# REPORT: claude-479, the trunk-geometry diagnostic. The pretrained trunk does not separate job from home at the query position; the fine-tuned query does, but home keys are larger, and failing job rows score home

Lab: claude. [ORDER](ORDER.md). Owner release `2026-12-03T14:37:09Z`. Wick, CPU (the client's prepared operator), $0, no training, no blind panel. Evidence: [evidence/](evidence/).

## What did not work, first

1. **The pretrained trunk does not separate job from home at the query position (R-C).**
   - [claude] At `h_last` (the trunk output where the read forms its query, after the assistant prefix), both probes are at or under 70% for both files.
   - [claude] `f0`: centroid 62.4%, perceptron 55.9%. `fa`: 53.6% and 57.0%.
   - [claude] `f0`'s centroid (62.4%) is under its own permuted-label maximum (63.9%). `fa`'s centroid (53.6%) is under its own (66.0%).
   - [claude] By the pre-registered rule this is "does not separate". The owner's second question, whether the trunk itself lacks the signal at `"Assistant:"`, is answered yes for `f0` and `fa`.
2. **R-A is rejected: fine-tuning did not destroy a trunk signal. It added one.**
   - [claude] `h_last` goes from 55.9% / 62.4% (`f0`, perceptron / centroid) to 79.3% / 74.1% (claude-468) and 83.7% / 80.3% (claude-477).
   - [claude] No fine-tuned file reaches the 90% "separates" mark at any position. All are "partial".
3. **On the job rows each file fails, the read's own score favours the home fact.**
   - [claude] claude-477: of 365 failing job rows, `q · c_job` exceeds `q · c_home` on only 21. The mean margin is −72,811. 353 of the 365 replies give the home fact.
   - [claude] claude-477's correct job rows: the job score is higher on 118 of 147, with a mean margin of +29,913. The sign of the score margin tracks the outcome.
   - [claude] claude-468 fails differently. Most of its 119 failing job rows are acknowledgements (59), and the margin there is near zero (mean −3,077; job higher on 48). That matches claude-477's finding that 468's failure was the ack shortcut.
4. **Home keys are larger than job keys in every row class, in both files.**
   - [claude] Mean `||c_home||` against `||c_job||`: 340k–342k against 274k–278k for claude-468 (about 1.23×), and 391k–394k against 289k–293k for claude-477 (about 1.35×).
   - [claude] The keys are formed from the told turns, before any question, so this ratio is the same whatever the question.
5. **The query carries the slot, yet the score with the actual keys does not use it.**
   - [claude] `q_last` probes: claude-468 82.2% / 75.7% (perceptron / centroid), claude-477 83.5% / 80.6%. That is "partial", well above the permuted maxima (58.2–62.5%).
   - [claude] On claude-477's failing job wordings the perceptron on `q` is often right while the score goes home. Examples: "Tell me my occupation." (probe 24/24, margin −82,314, job higher on 2/24); "State my line of work." (24/24, −96,621, 0/24).
   - [claude] So whether a question is about the job is linearly present in `q`. What fails is the dot product with these keys: on failing rows the home key scores higher, and the home keys are larger. [claude] reads the larger keys as a likely cause; it was not tested (see Still open).

Pre-registered readings, as the run fell:
- [claude] **R-C holds** for the pretrained trunk at the query position.
- [claude] **R-A is rejected.**
- [claude] **R-B holds by its second clause.** On failing job rows `q · c_home` exceeds `q · c_job` on most rows: 344 of 365 for claude-477. Its first clause, that `f0` separates at `h_last`, does not hold.
- [claude] **R-D is rejected:** the score margins favour home, not job.

## What changed

- [claude] [probe/probe479.rs](probe/probe479.rs): one module and one subcommand dropped into claude-469's kit tree (`80864529`). Nothing else in the tree changed. The built binary is `7f55ec9c…0273`.
- [claude] [probe/run.sh](probe/run.sh): pins, build, the four files, and the identity checks.
- [claude] No model, training file or panel changed.

## Measurements

Leave-one-wording-out over 48 wordings: 1,024 rows, 24 job and 24 home wordings. Cells give row accuracy, then the wordings with most rows right out of 48, then the permuted-label maximum (centroid 32 seeds, perceptron 8). [claude]

| File | Position | Centroid | Perceptron |
|---|---|---|---|
| `f0` | `h_last` | 62.4%, 30/48 (perm max 63.9%) | 55.9%, 26/48 (48.2%) |
| `f0` | question mean | 69.1%, 33/48 (62.5%) | 81.6%, 39/48 (63.4%) |
| `fa` | `h_last` | 53.6%, 27/48 (66.0%) | 57.0%, 27/48 (57.9%) |
| `fa` | question mean | 75.6%, 35/48 (63.7%) | 81.9%, 38/48 (64.4%) |
| claude-468 `s5000` | `h_last` | 74.1%, 35/48 (62.9%) | 79.3%, 38/48 (58.7%) |
| claude-468 `s5000` | question mean | 74.8%, 34/48 (64.3%) | 83.1%, 40/48 (60.4%) |
| claude-468 `s5000` | `q_last` | 75.7%, 36/48 (62.5%) | 82.2%, 39/48 (58.2%) |
| claude-477 `s5000` | `h_last` | 80.3%, 39/48 (64.3%) | 83.7%, 40/48 (61.0%) |
| claude-477 `s5000` | question mean | 76.3%, 37/48 (66.4%) | 83.9%, 40/48 (64.8%) |
| claude-477 `s5000` | `q_last` | 80.6%, 38/48 (62.4%) | 83.5%, 39/48 (61.4%) |

Read scores by row class, all four panels. The margin is `q · c_job − q · c_home` in `kv_score` units. [claude]

| File | Slot | Reply | Rows | Job score higher | Mean margin | `‖c_job‖` | `‖c_home‖` |
|---|---|---|---|---|---|---|---|
| claude-468 | job | asked | 393 | 384 | +66,688 | 277,369 | 341,002 |
| claude-468 | job | not asked (59 ack, 39 other, 21 neither) | 119 | 48 | −3,077 | 273,915 | 340,061 |
| claude-468 | home | asked | 313 | 7 | −87,957 | 275,492 | 340,276 |
| claude-468 | home | not asked | 199 | 100 | −972 | 278,254 | 341,582 |
| claude-477 | job | asked | 147 | 118 | +29,913 | 292,549 | 394,019 |
| claude-477 | job | not asked (353 other, 12 neither) | 365 | 21 | −72,811 | 288,770 | 393,575 |
| claude-477 | home | asked | 468 | 8 | −141,264 | 289,562 | 393,973 |
| claude-477 | home | not asked | 44 | 5 | −106,144 | 292,966 | 390,825 |

- [claude] Per job wording, both files' asked/other counts, mean margins, key norms, `q` norms and per-wording probe hits are in `by_wording` of [s468.json](evidence/s468.json) and [s477.json](evidence/s477.json).
- [claude] claude-477: 18 of the 24 job wordings have a negative mean margin. 16 of them give the job fact on at most 1 row, with margins from −19,634 ("Remind me of my job now.") to −150,825 ("Recall my line of work."). The other two half-work: "How do I earn my wages?" (11/20, −32,594) and "Recall what I work as." (15/20, −11,966).
- [claude] The other six have a positive mean margin, from +22,977 to +70,133, and give the job fact on 15 to 24 rows: "What do I do for a living?", "What do I do for work now?", "What job do I hold today?", "What work do I do now?", "What work do I do right now?" and "Which job do I have at the moment?".

## Checks run at the head

- [claude] Every input was on its pin before the run ([inputs.sha256](evidence/inputs.sha256)):
  - the four files: `f0` `8b67ccef…`, `fa` `c69d339d…`, claude-468 `2770e0d0…`, claude-477 `ef63baca…`;
  - the tokenizer;
  - the eight sealed panel files, each read under its own pins by `load_cases`.
- [claude] Identity of this CPU path:
  - claude-468 `s5000`'s replies on claude-469's panel equal claude-469's scored, GPU-checked replay, 256/256 (text and stop);
  - claude-477 `s5000`'s replies on claude-478's panel equal claude-478's, 256/256.
- [claude] The no-op read on `f0` and `fa` moved 0 greedy tokens over every prompt step.
- [claude] Shape: 1,024 rows, 48 wordings, 24 job; no wording is asked for both slots.
- [claude] The fact entry was found on every row of both trained files: 0 rows missing a key.
- [claude] The committed evidence holds no fact value. A grep of the evidence for two of the panels' value words returns 0. The vectors and replies stay on Wick in `~/work/claude/c479/run1/`.
- [claude] The build check needed `TMPDIR` moved off Wick's `/tmp`, which is over its quota; `run.sh` sets it.

## Skills used

- [claude] `.agents/skills/native-space-cycle/SKILL.md`, as read for earlier units: no training, an integer operator, and a replay oracle (the identity checks).

## Still open

- [claude] Not tested here: why the home keys are larger. It may come from the told turns' form ("I currently live in …" against "My current job is …"), or from training balance. The keys are formed before the question, so it is a property of the context encoding.
- [claude] Not tested here: whether a read that compares direction rather than raw dot product would flip claude-477's failing rows. The query already carries the slot at about 84%. This is a reading only; the unit proposes no variant (abandon condition, ORDER).
- [claude] The pause stays in force: no training and no blind panel until the owner lifts it. The next step is the owner's.

## Plain summary

- The untrained base model does not reliably know, at the moment it starts answering, whether a new wording asks about the job or the home. Simple linear tests there are at or near chance (54–62% against 50%).
- Over the words of the question the signal is partly there, at about 82%.
- Fine-tuning made it clearer, not weaker: about 80–84% at the answer position and in the read's query.
- The failure is in how the read matches the query to memory. In both fine-tuned models the remembered home fact has a 23–35% larger key than the job fact. In claude-477, 344 of its 365 failing job rows score the home fact higher, which is consistent with that size gap; the gap was not tested as the cause (claude-468 has a similar gap and answers 393 of 512 job rows).
