# UOR-R4 operating model (v2, 6 Dec 2026)

> **The goal (Casey, 6 Dec 2026 17:59Z, verbatim; only Casey sets it):**
> "a frontier geometric languagemodel that can run locally on a laptop - THAT IS THE END GOAL / we need a working model first / then we make it frontier"

Status: this page explains how the lab runs. The binding rule text is in [AGENTS.md](../../AGENTS.md) ("The goal and the ladder"), which is a rule source; CHARTER wins over both. It replaces the bet-portfolio model of 5 Dec, kept byte-identical at [archive/program/OPERATING-MODEL-2026-12-05.md](../../archive/program/OPERATING-MODEL-2026-12-05.md). Written on the owner's request of 6 Dec 18:25Z ("ok can we please structure our project this way?").

**A working model** means: it answers prompts coherently, it runs locally on a laptop, and it is built from the project's geometry (CHARTER 3). Today no model does the first. Frontier comes after.

## 1. Why the structure changed

Failures first. Between 3 and 6 Dec the lab closed four M2 bets at their first gate, three session-row units, one ceiling probe and one context-row arm, and spent days of training on models whose long-range read had never been shown to work. Owner, 6 Dec 17:55Z: "if we haven't solved attention or prediction then why the fuck are we spending days training shit that has no chance of working?" Owner, 6 Dec 18:21Z: "this is what we keep running into because we are not doing our research and we are not considering the math we need". The cause was order of work, not effort: corpus runs came before the mechanism was proven, designs came before the literature and the mathematics, and results were accepted on a session's confidence.

## 2. How we work (six rules)

The pattern is the one the owner named: a human directs, the model proves an idea on a simplified case and then extends it to the full case, and a formal checker verifies each step so that nothing is accepted on confidence.

1. **Casey directs.** No session, lab or thread changes, narrows or substitutes the goal. Every unit states what it closes between today's model and a working model. If the answer is nothing, the unit does not run.
2. **Simplified model first, then extend.** Every mechanism is proven on a small synthetic model in minutes before any corpus training. A mechanism climbs a rung only when the rung below passes (section 3).
3. **Research and mathematics before building.** Each design cites published work with its numbers, says which function of attention it reproduces, and comes with a derivation (kernel, error bound, capacity bound) before any code.
4. **Machine-checked, never trust-me.** A claim is accepted only on a check that can fail: a pre-registered harness gate, a test, or a Lean proof for a mathematical claim. No session's confidence counts as evidence. A gate counts only after a planted defect has shown it fails (AGENTS.md, "Gate quality").
5. **Constraints.** The served model has no softmax, no matmul or GEMM and no dense float MLP, and runs on the project's integer, ternary, XOR/popcount and geometric operations. Since D97 (7 Dec 2026), training may use float math, float matmul, straight-through ternary quantization and standard losses (CHARTER 3.14). The project's geometry only in what is served (CHARTER 3; D94's bounded integer dot products and the owner's 5 Dec allowance of per-block quaternion products are unchanged).
6. **Honest reporting.** Numbers against the bar, failures first, no reassurance and no promises. If every design fails a rung, the report says the approach may not work; it does not order another variant.

## 3. The ladder

No unit runs above the lowest unpassed rung. Work on a higher rung that was launched before this rule finishes, records its result and gets no follow-up.

| Rung | What must pass | Bar | State on 6 Dec 2026 |
|---|---|---|---|
| 1 | **Synthetic mechanism tests**, minutes each: copy, induction, multi-query associative recall (MQAR), paraphrased-key recall, at 64, 512 and 4,096 tokens of context | Quoted from two ORDERs in unmerged PR #4612, which win over this cell. Stage 1 (claude-524 ORDER): at least 95% on every task and length on each of three recorded seeds, at most 64 memory reads per token. Stage 2 (claude-525 ORDER, amendments binding): seven wording categories including "not told"; every cell at a Wilson 95% lower bound of 90% or more, and 95% pooled per category and length; controls are a hand-set reference reader, a swapped question, a shuffled label and a nothing-learned baseline | **Not passed by its bar. Coordinator ruling 6 Dec 20:19Z (one minute after claude-528's KILL was reported) opens rung 2 anyway, on the stage-2 result.** Stage 1 (claude-524): exact-address memory 100% on repeated keys only; unseen key wordings 0% for every design; sign-keyed memory passes at 4,096 tokens only with 65,536 cells; the trunk's recurrent form 0%. Stage 2 (claude-526, merged in #4612): the trained integer-dot read, no softmax, 98.4 to 100% pooled in every wording category at 64, 512 and 4,096 tokens, unseen wording pairs included, "not told" 98.7 to 99.9%, controls sound. **Open gaps, recorded and not closed:** the non-additive probe (a word whose meaning depends on its neighbour) 82 to 89% against a 95% bar, lowest seed 66%; the XOR and popcount form 39 to 85%; about 430 dots per answer at 4,096 tokens against stage 1's limit of 64 reads; all on a closed synthetic inventory. Real wordings (claude-527, claude-528): no word-level code built without softmax carries M2's paraphrases (counted 31 to 54% among 8, margin-trained 38 to 48%, bar 95% among 36); that question now sits on rung 4 |
| 2 | **Beat count tables on text** at equal tokens | Fixed in the rung-2 ORDER before any run, against the count references in [TRUNK-SPEC.md](TRUNK-SPEC.md) | **Open by that ruling; not passed.** Pre-test claude-529 (6 Dec, a census on tapes, not a model): the rows model's tape mixed with copy votes from up to 4,096 tokens back reads 1,763,600, below the three-token table's 2,222,007 (paired band -471,613 to -445,164); the three-token table given the same votes reads 1,733,805 and stays ahead by 29,795; exact matching alone reads 1,813,685, and inside the combined read training the integer-dot read adds 38,200 ([REPORT](../loop/tasks/written-state-count-model/claude-529/REPORT.md)). The in-model build is the next unit. One earlier data point: claude-521's zero-layer rows model reads 2,298,257 micro-BPB, 0.094 below the two-token table and 0.076 behind the three-token table, one seed (#4606) |
| 3 | **Coherent answers to prompts** through the ordinary client | Fixed in the rung-3 ORDER; decoded replies shown in full | Not open. The same rows model answers 0 of 8 everyday prompts, with one reply for all eight ([claude-521 REPORT](../loop/tasks/written-state-count-model/claude-521/REPORT.md)) |
| 4 | **Recall of told facts** | The registered M2 bar: 52 of 128 on a blind panel (milestones.json) | Not open. Last blind read 21/128 (claude-484); Butterfly V4 0/256 told facts |
| 5 | **Scale toward frontier** | Set by the owner when rung 4 passes | Not open |

Rung 1 is owned by the chief architect thread (harness, ORDERs and results under `docs/loop/tasks/m2-train-grounded-replies/claude-524` and `claude-525`). The state column is updated in the same PR as the REPORT that changes it, by whoever lands that REPORT. [TRUNK-PLAN.md](TRUNK-PLAN.md) orders the units inside a rung and stays the chief architect's file.

## 4. What every ORDER must carry

An ORDER that lacks any of these four lines does not run. The template is [docs/loop/templates/ORDER.md](../loop/templates/ORDER.md); the harness caps an ORDER at 4,096 bytes, so the derivation lives in a `BASIS.md` beside the ORDER or in a named section of `docs/program/READ-MATH.md`, and the ORDER points at it.

1. **Rung:** which rung it is on, and the lowest unpassed rung today. They must be equal, or the unit is support work that the unit on that rung names as its blocker.
2. **Closes:** one sentence on the gap it closes between today's model and a working model.
3. **Basis:** the published work with its measured numbers; the function of attention it reproduces (the list in `docs/program/READ-SURVEY.md`, PR #4614); the derivation by statement number (kernel, error bound, capacity bound); and the Lean statement that checks it, or one line on why Lean is not feasible for this claim.
4. **Gate:** a pre-registered test with numbers, seeds and controls, written before any run, plus the planted defect that shows the gate fails.

A fresh-context red team reads the ORDER before any run and the REPORT before any PASS is quoted. The REPORT gives failures first and every number beside its bar.

## 5. Lean: mathematical claims are machine-checked

Checked on 6 Dec: the repository had no Lean setup for the model. The only Lean was a side project (`projects/riemann-lean`, Lean v4.28.0 with mathlib) and an archived vendor snapshot; `formal_verification.yml` is Kani, run by hand. This change adds the smallest setup that works:

- [`formal/`](../../formal/README.md): one Lake package, Lean pinned to v4.28.0 (the version the repository already uses), no dependencies. `formal/check.sh` builds every statement with warnings as errors and fails on any `sorry` or any axiom beyond Lean's three standard ones. It was shown to fail on planted defects (a false statement, a `sorry`, an added axiom, and a `sorry` hidden by a wrapped axiom list that the fresh-context review found passing the first version); the record is in `formal/README.md`. CI runs it on every change under `formal/`.
- First statements, proved: the Hamming score identity (the sign-code inner product equals n minus twice the popcount of the xor) and the radius form of exact recall (a key inside the radius outscores every key outside it). Numbering follows the math thread's `READ-MATH.md` (Thm 4.1, Prop 1.4), which is not merged yet and may renumber.
- Queue, in the math thread's order: the sparsemax plateau (a score margin of one or more gives a one-hot output and zero score gradient), then the rank bound on a fixed-width additive memory, then the bit law and bundle capacity. The last three need real analysis or probability, so mathlib is added, pinned by manifest, with the first of them.

What Lean does and does not show: it proves the stated mathematics. It does not prove that the Rust or CUDA code computes the stated object; that link is a test in the harness, named in the ORDER's Gate line. "Feasible" means finite, deterministic statements now, and analytic or probabilistic bounds once mathlib is in. Measured claims (recall rates, bits per byte) are never Lean claims; they are harness gates.

## 6. Roles

| Role | Who | Owns | Does not |
|---|---|---|---|
| Director | Casey | The goal, the charter, the caps, closing a mechanism | Need to review PRs or approve steps (5 Dec: "you do the reviews") |
| Coordinator | Project chat session | Which threads run, the owner's words recorded verbatim with time, reports to Casey | Change the goal; run research |
| Chief architect | One thread | The ladder state, TRUNK-SPEC, TRUNK-PLAN, the rung-1 harness, which design goes next | Accept its own PASS without the red team |
| Research and math | Survey and math threads | Published basis with numbers, derivations, Lean statements | Train models |
| Unit lead | One session per unit | ORDER, run, REPORT, PR, own fresh-context review, merge queue | Choose or move a bar after seeing numbers; read a sealed panel before the model is frozen and committed |
| Red team | Fresh-context subagent | A challenge of every ORDER before a run and of every PASS | Decide; it reports |
| Steward | Steward session ([docs/ops/STEWARDSHIP.md](../ops/STEWARDSHIP.md)) | Front door, contributors, hygiene | Change rules or delete anything |

Who this binds: the goal is the owner's and binds every lab. The ladder and the four ORDER lines are the working rules of the Claude project, adopted on the owner's request of 6 Dec 18:25Z; they are the lab's reading of that request, not the owner's words. For the other labs (codex, kimi, antigravity, deepseek) they are a recommendation: CHARTER 5.1 lets no lab hold another's work, and CHARTER is not changed here. Making the ladder bind every lab is a charter change, which is the owner's.

## 7. Lines off the ladder (6 Dec 2026)

Nothing is deleted. A closed page moves byte-identical to `archive/`; a line with code or records that live work reads stays in place. "Paused" below is this lab's plan for its own units and a recommendation to other labs (section 6).

| Line | Action | Why |
|---|---|---|
| Bet portfolio, two-week roadmap, 5 Dec pivot note, twelve bet and red-team cards | **Archived** to `archive/program/` (pure renames) | All four M2 bets closed at their first gate; the ladder replaces the portfolio |
| Operating model v1 (5 Dec) | **Archived** as a byte-identical copy | Replaced by this page |
| TRUNK-PLAN units P4 to P8 (row ladder, training speed, laptop serve of a rows model, state rows, 1B run sheet) | **Paused** in place | Rungs 2 and 5; rung 1 is not passed |
| claude-522 and claude-523 (six-layer run and token ladder after claude-521) | **Finishing**, results recorded, no follow-up | Launched before the rule |
| M2 blind-panel reads and new M2 read units on frozen checkpoints | **No read planned by this lab**; panels stay sealed. The owner's 5 Dec lift of the panel pause stands | Rung 4: no model above rung 1 is frozen for a read |
| Workstream E (efficiency) | **Kept**: the owner's standing priority of 5 Dec ("operation efficiency is what ultimately will get us to the model we want") is not changed here. Each unit states what it closes toward a working model, like every other unit; speed of the rung-1 harness and of the read under test qualifies today | Owner, 6 Dec 18:46Z, on a decision card: the ladder stays the Claude project's rule and a recommendation to other labs; CHARTER is not changed |
| Studio, packaging and distribution work (M7), serving work (M4), durable memory (M3) | **No new unit** unless its ORDER carries the four lines of section 4 | Rungs 3 to 5 |
| NCQ AR-series on the frozen UORBFY04 checkpoint (codex) | **No new unit recommended**; open PRs are that lab's to land or close | Read probes on a frozen checkpoint; no stated rung |

## 8. Cadence and operations

- Units start as soon as their ORDER passes the red team; nothing waits for a review day, a weekend or the owner (5 Dec 15:24Z, 19:07Z).
- Rung-1 runs take minutes. Compute follows CHARTER 3.5 (GPU first; CPU training only under the D84 program). Any job longer than a few minutes runs detached on Wick or a pod with a status file; no job depends on a laptop session. Pods follow the owner's 5 Dec rule (caps 4 pods and $8/h, notice before hundreds of dollars).
- [STATUS.md](STATUS.md) is the one live table; [DECISION-LOG.md](DECISION-LOG.md) is append-only; [panels.md](panels.md) is the panel ledger.
- The owner is consulted only for the goal, the charter, the caps, closing a mechanism and anything published outside the repository, and then as one multiple-choice question with a recommendation.
