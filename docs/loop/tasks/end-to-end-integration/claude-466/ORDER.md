# ORDER: end-to-end-integration, claude-466 (the ordinary client takes consecutive user turns; `kv-ptr-adv` trained from `f0` on varied-wording recall, scored through `uor-chat` on P, Q and `m2-fresh256`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-465](../claude-465/REPORT.md).

## Owner approval

At the end of claude-465 the [claude] top session proposed a cursor-aware gate design unit. Casey (owner) answered "Not now", then gave this sequence in that chat at `2026-12-01T04:06:06Z`. Quoted verbatim:

> Not now — stop the cursor-aware gate tangent.
>
> `kv-ptr-adv` already proved the copy mechanism and advancing cursor work (Gate 0c 59/64, Gate 0e M 33/64 and S 52/64, and claude-465 proved the cursor is on the right next token 17/17 times). I do not want 3 more PRs micro-tuning synthetic 2-word templates while unseen prose (`P`/`Q`) is still 0/64 and `m2-fresh256` still can't even run through the ordinary client.
>
> Do this one focused sequence on Wick ($0 rental, D94 pod freeze stays in force):
>
> 1. **Fix the `uor-chat --butterfly-v4` client refusal from claude-461** so the ordinary client accepts consecutive `User:` turns (`per-turn/v1`) and matches the replay bit-for-bit on `m2-fresh256`.
> 2. **Test whether `kv-ptr-adv` solves real M2 and unseen prose when trained on varied wording** (not 10 rigid templates):
>    - Fine-tune `kv-ptr-adv` (from `f0`, unchanged architecture) on a broad mix of varied-wording factual Q&A + multi-turn recall conversations (covering both single-word and multi-word answers, plus natural prose paraphrasing, strictly disjoint from held-out eval values and `m2-fresh256`).
>    - Compare `kv-ptr-adv` vs. `nokv` vs. `kv-ptr-adv-ablated` (`g = 0` at inference) through the **ordinary `uor-chat` client** on:
>      (a) **held-out unseen prose (`P` and `Q`)**, and
>      (b) **`m2-fresh256`** (or `m2-reply512` first if `m2-fresh256` is sealed/one-shot — check `milestones.json` before touching any sealed panel).
> 3. **Hard stop:** Report verbatim replies, exact scores, ablation drop, and M1 decode tok/s. Do not start any new architecture design unit before showing me those numbers.

The D94 freeze otherwise stays: no rented pod and no full-corpus run. Training and scoring run on Wick's own GPU.

## The panel check (done before this ORDER)

[claude] I read [`docs/harness/milestones.json`](../../../../harness/milestones.json) and [`docs/harness/panels/m2-fresh256.json`](../../../../harness/panels/m2-fresh256.json):

- `m2-fresh256` is `frozen`, and its labels are sealed. No rule in either file makes it one-shot.
- claude-454 and claude-461 have already read it on this Butterfly V4 line, through the per-turn replay, as diagnostics.
- The milestone note marks it "spent" only for the D11 reader line.

So this unit scores `m2-fresh256`, not `m2-reply512`. It reads the panel's labels only to exclude its literals from the training data and to grade.

## Goal

The M2 headline: complete correct replies to told facts, through the product's own client, on unseen wording.

## Work

1. **Client.** `uor-chat --butterfly-v4` accepts histories in which user turns follow one another (`per-turn/v1`). The prompt still starts and ends with a user turn and never has two assistant turns in a row.
   - The Butterfly V3 and P4 clients keep their strict alternation.
   - The client's prompt ids must equal the replay's `encode_prompt` ids for the same turns.
   - On `m2-fresh256`, the client's replies must equal the per-turn replay's on every case.
2. **Trainer input.** `gate0b-train` takes general multi-turn dialogs (any user/assistant sequence that ends with an assistant reply). It is supervised on every assistant reply and its EOS. It checks fail closed that every reply's prefix equals the client's own prompt ids.
3. **Data** (`gate0f-data`, Rust, deterministic). Varied-wording conversations:
   - Kinds: single-turn passage Q&A in many prose wordings; multi-turn recall, with a fact in an earlier user turn and the question later; two attributes with one asked; updates, where the later value wins; reasserts; and distractor turns.
   - Answers of one to eight words, both bare (`value.`) and in a sentence.
   - It fails closed if any training word is a held-out value word (S, M, W, P, Q), a word of an `m2-fresh256` literal, or part of a training sentence that equals a panel turn.
4. **SHEET** (predictions, bars, controls, an abandon condition) with a non-author FIT before any GPU run.
5. **Wick:**
   - Train `kv-ptr-adv` and `nokv` from `f0` (sha pinned) on the same data, with the same recipe and seed.
   - Ablate `kv-ptr-adv` (`g = 0`).
   - Score all three through `uor-chat --butterfly-v4` on P, Q and `m2-fresh256`, with the replay `--gpu` as the oracle (0 diffs; client == replay).
6. **M1:** the laptop's non-CUDA build gives the same replay digests, and `uor-chat` decode tok/s is measured on the laptop.
7. **REPORT** with verbatim replies, exact scores, the ablation drop and the M1 tok/s. One notebook row. Then a hard stop.

## Native-space contract (D85)

- **State, operator, update, file:** unchanged (`UORBFY04`, claude-463/464). Only the data and the client's turn check change.
- **Replay oracle:** the CUDA replay has 0 token, read and gate diffs. The client equals the replay on every scored row. The M1 digests equal Wick's.

## Scope

- `crates/uor-r4-integer/src/ordinary_p4.rs`, `crates/uor-r4-integer/src/bin/uor-chat-butterfly-common.rs`, `crates/uor-r4-integer/src/bin/uor-chat-butterfly-v4.rs` (the turn check only)
- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/**`
- `docs/loop/tasks/end-to-end-integration/claude-466/**`
- `docs/research/notebook/m4-serving.md` (one row)

## Stop list

- No architecture change, no new mechanism and no design unit (owner: hard stop after the numbers).
- Never rent a pod, and never touch another session's GPU job or files. Wick's GPU is shared.
- No GPU run before the SHEET is rated FIT by a non-author.
- The HF token never goes to Wick. Never open `dev-test.*`.
- No training text may contain a held-out or panel literal word (fail closed).
