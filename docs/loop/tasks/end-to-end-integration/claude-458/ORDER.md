# ORDER: end-to-end-integration, claude-458 (Gate 0b: novel-fact generalization of the merged `UORBFY04` read)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-457](../claude-457/REPORT.md), where Gate 0 failed.

## Owner approval

Casey (owner) gave this directive in the chat of the [claude] top session, at about `2026-11-30T07:19Z`, titled "OWNER DIRECTIVE — GATE 0b (NOVEL-FACT GENERALIZATION ON MERGED UORBFY04 KV READ)". Verbatim in part:

- "I am authorizing **Gate 0b** on Wick ($0 rental, local RTX 4090 only) using the **already-merged** `KvRead` operator … Do NOT redesign the architecture or run another train=test overfit."
- "Initialize `o_gain` to a small nonzero Q12 constant (`256`, ≈ `0.0625`, instead of `0`)"
- "`kv` scores **≥ 32/64** exact held-out fact replies through natural EOS and **≥ 16/32** complete switched held-out pairs"
- "`nokv` fails held-out novel-fact generalization (strictly below `kv` by ≥ 20 replies; expected near 0/64)"
- "`kv-ablated` (`o_gain = 0` at inference) drops back down to `nokv`'s level"
- "**0** GPU ↔ CPU ↔ M1 replay diffs on the held-out eval replies"
- "If Gate 0b FAILS: **STOP immediately.** Do not run another variant."
- "If Gate 0b PASSES: Merge the PR, keep the D94 pod freeze until I review, and propose the single smallest next step"

The D94 freeze stays in force: no rented pod, no full-corpus run.

## Goal

The M2 headline: complete correct replies. Gate 0b asks whether the merged causal read lets a fine-tuned `f0` answer from the passage on facts it never saw as answers, where the same model without the read cannot.

## Work

- **Data.** The lab's reading: "the same natural style as Gate 0" is met by templated prose.
  - `gate0b-data` (Rust, in `claude-457/butterfly-v4`) expands `claude-458/gate0b/templates.json` into conversations: 16 passage templates over 5 value categories, 16 names.
  - **Pool A (train):** 512 passages × 2 versions (32 per template), widened from 256 so a trunk cannot fit training by choosing among a few known answers.
  - **Pool B (held-out):** 32 passages × 2 versions, giving 64 fact turns and 32 partner pairs.
  - Every value is one whole-word token. The generator fails closed unless the Pool A and Pool B fact-value token sets are disjoint. It also reports Pool B fact tokens found anywhere in a Pool A reply. At generation both counts are `0`.
- **Fine-tune.** `gate0b-train`: minibatches in a seeded epoch order, the same batches for both arms.
  - `kv`: the merged read, with `o_gain` starting at `256` Q12.
  - `nokv`: no read.
- **Ablation.** `gate0b-ablate` writes the trained `kv` file with every `o_gain` entry set to `0`, giving `kv-ablated`.
- **Score.** `gate0b-replay` and the ordinary client (`uor-chat --butterfly-v4`) on Pool B, self-fed, greedy, cap 48, exact through natural EOS. The replay also records `fact_mass_q15` (read weight on the passage's value token) at the first token where the two expected facts diverge.
- **Unchanged from claude-457:** the read's math, the kernels, the audit rules and D85 serialization. The only model-side change is the starting value of `o_gain`.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/{gate0.rs,gate0b.rs,main.rs}` (subcommands only).
- `docs/loop/tasks/end-to-end-integration/claude-458/**` (data, sheet, scripts, evidence, REPORT).
- `docs/research/notebook/m4-serving.md` (one row).

## Stop list

- Never rent a pod; never touch another session's GPU job or files.
- On FAIL, stop with no variant and write the four-part report the owner asked for.
- On PASS, merge, keep the freeze, and propose one next step.
