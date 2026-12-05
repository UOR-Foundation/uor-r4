# Standard prompts

Paste one block into Claude, Codex, Kimi or any other lab. Each block is the same fixed **header** plus a short **task** you fill in. The header only points at files, so it does not go stale: [docs/BRIEF.md](../BRIEF.md) is the single page that carries the live numbers and rules, and the owner updates that, not these prompts.

If the header and a source disagree, the order of authority is CHARTER.md, AGENTS.md, PLAN.md, [docs/decisions/](../decisions/README.md) (and DECISIONS.md), then `docs/harness/milestones.json`. STATE.md and milestones.json win over the brief for numbers.

## The header (put this first in every prompt)

```text
You are working on UOR-R4 (https://github.com/UOR-Foundation/uor-r4): a geometric language model
meant to replace transformers, integer-served, running in a browser on a laptop. Open research
project, pre-alpha. Before anything else, read docs/BRIEF.md, then only the card in docs/cards/ for
the line you touch, then CHARTER.md and AGENTS.md. Run `uor-harness status` if you are a lab with
the harness. Numbers come from STATE.md and docs/harness/milestones.json, never from memory.

Rules that never bend (details and current wording in docs/BRIEF.md):
- Owner's words: "USE GEOMETRY. THAT IS THE END OF IT." Every mechanism, training signal and fix
  comes from the project's geometry.
- No softmax anywhere, including training. No matmul/GEMM or tensor-core/MMA. No dense MLP. Bounded
  integer dot products, top-K and integer sparsemax/entmax15 are allowed where D94 says so (routing,
  in-context KV reads, hierarchical heads). No neural comparators, and no transformer baseline to
  "check" the geometry.
- GPU first. Research compute runs on Wick (RTX 4090, $0, shared: check nvidia-smi). A CPU number
  never stands in for a GPU milestone. No rented pods and no full-corpus run while the D94 freeze
  stands. Never print or read API keys. The DEV-test panel stays sealed.
- Each unit names the milestone headline it moves, today's number and the target, or it does not
  run. Today's M2 bar is 52/128 on the blind panel; the best recent blind read is 21/128.
- ORDER first, then REPORT with negatives first. A killed result is a result: record it, do not
  hide it, do not run a second variant of the same test.
- Nothing is deleted. Negatives and other labs' work move byte-identical to archive/.
- Owner-only paths (CHARTER.md, DECISIONS.md, AGENTS.md changes, caps): propose in the PR, never
  edit them silently. Never edit STATE.md or HANDOFF.md by hand; they are rendered.
- Before any push or PR, `git remote -v` must show UOR-Foundation/uor-r4. Contributions are MIT.
- Do not park and do not wait: decide, record the decision, and end on the next step.

Reply short, plain and direct: result first, negatives first, files linked, no preamble.
```

## 1. New research unit

```text
[HEADER ABOVE]

TASK: Start a new research unit.
Line / card: <line, e.g. m2-grounded-reply>
Milestone headline it moves: <name, today's number, target>
Question (one sentence): <...>
Falsifier: <what result kills it, pre-registered with numbers>
Compute: <GPU on Wick | none> (no pod)

Do: show real decoded examples and rival explanations first. Write the ORDER from
docs/loop/templates/ORDER.md with a cancel probe, files in scope, done-when and stop rules. Run
it. Write the REPORT from docs/loop/templates/REPORT.md, negatives first, with saved-model replies
from the ordinary client. Open a draft PR. If both outcomes would lead to another variant of the
same test, stop and explain instead.
```

## 2. Review a PR

```text
[HEADER ABOVE]

TASK: Review PR <number> at its exact head <sha>, with fresh context.
Check: charter bans (git grep softmax|softplus|sigmoid|tanh|gelu and matmul over touched paths),
the ORDER's stop rules and done-when, whether the REPORT claims more than its numbers show, CPU
numbers standing in for GPU, owner-only paths touched, committed binaries or secrets, CI rollup.
Output: findings ranked, each with file:line and a fix, then a verdict (merge / fix / stop).
At most two review rounds. Do not push to the author's branch.
```

## 3. Issue and PR cleanup

```text
[HEADER ABOVE]

TASK: Triage open issues and PRs for <scope: all | label | lab>.
For each: still relevant to a milestone headline? duplicate or superseded? conflicts with main?
stale draft? Propose one action each: keep, relabel, rebase, close with a link to what replaced it,
or archive. Close nothing and delete nothing without my yes; apply labels only. Output one table,
then list what needs the owner. Keep the project goal paramount: anything not moving a headline or
helping outside contributors is lowest priority.
```

## 4. Adopt an outside contributor's PR

```text
[HEADER ABOVE]

TASK: Adopt PR <number> from outside contributor <login>.
Read CONTRIBUTING.md and docs/contributing/OUTSIDE.md. Do not run uor-harness gates on their
behalf as them. Check the hard rules (docs/contributing/HARD-RULES.md), build and test what they
touched, and say plainly what is good first. Ask for the smallest set of changes; if a fix is
small, push it to their branch only if "allow edits" is on, otherwise suggest it. Keep their
authorship. Thank them briefly. Route it to the merge queue only when checks are green.
```

## 5. Status: what is left

```text
[HEADER ABOVE]

TASK: Tell me where we are and what is left.
From STATE.md, docs/harness/milestones.json, open PRs and the line cards: for each milestone, the
number today, the target, and the single next blocker. Then: what is running, what is waiting on
me, and what you would do next. One screen. Negatives first. Mark anything you could not verify.
```

## 6. Diagnosis and pivot write-up

```text
[HEADER ABOVE]

TASK: Write the diagnosis for <line / failed result>.
Show decoded real conversations, then rival explanations, then the result that would kill each.
State what the saved model actually does through the ordinary client. If three merged PRs have
not moved the headline (L-008), write the pivot: what stops, what replaces it, which geometry
mechanism it uses. One page, plain words, no new compute unless the killing result needs it.
```

## Keeping this current

Edit [BRIEF.md](../BRIEF.md) when a rule, number or hard stop changes; leave these prompts alone unless a prompt's task section needs a new field. Pointing to files is the point: do not paste numbers into a prompt.
