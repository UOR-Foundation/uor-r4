# Pre-registration sheet: Gate 0, `f0` with and without the in-context read (`claude-457`)

Lab: claude. Item: [End-to-end integration](../../../../../roadmap/items/end-to-end-integration.md). References #24. The unit's ORDER is [`../ORDER.md`](../ORDER.md); its Gate 0 section is the contract and this sheet only fixes the numbers it left open.

## 1. Why this run now

- **Milestone.** M2 counts complete correct replies on one saved model. `f0` (`claude-448` band 0, `v4f_d1024_l6_h8sk16_band0_sorted.uorbfy04`, SHA-256 `8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f`) scored `0/256` on `m2-fresh256`.
- **Owner's words (D94), verbatim in part:** "Local Wick GPU only ($0 rental). Do NOT rent pods or run corpus pretraining." "If Gate 0 FAILS (<20/20): **STOP immediately.** Do NOT launch another variation of the same test."
- **The real conversation, `f0` as saved, through the same self-fed replay** (`evidence/f0-replay.json`):
  - User: "Mara Quill opened a small bakery on Elm Street in the spring. She bakes rye loaves every morning before sunrise, and her brother Tomas keeps the accounts. The bakery closes early on Sundays so the family can eat together. What does Mara bake every morning?"
  - `f0`: "The sum of the secondary pairs of \(\triangle AB\). ### 2. Profiles (e.g., *" (cap, no EOS). Wanted: "Mara bakes rye loaves every morning."
  - On all 20 conversations `f0` gives `0/20` fact replies, `0/20` partner replies and `7/40` natural EOS. CUDA and the prepared CPU path agree on all `6,194` positions.

## 2. Design

- **Data.** [`passages.json`](passages.json): 10 passages, each in its original and an edited version (20 conversations). Turn 1 is `"{passage} {question 1}"`, answered by the fact sentence; turn 2 is question 2, answered by the partner sentence. Encoded with the client's own encoder (`literal_roles_v2`, `encode_document`); the loss mask covers reply content and EOS only.
- **Arms**, each from `f0` (pinned by SHA-256 in `gate0-train`), all with the same data order, seed and schedule:
  - `kv`: the read enabled (projections seeded `20261130 ^ 0x4B56`, `o_gain = 0`, so step 0 computes exactly `f0`), trained on the true answers.
  - `nokv`: no read, trained on the true answers.
  - `swap`: the read, trained with each pair's two fact answers exchanged (the original passage taught the edited fact and the reverse); scored on the true facts.
- **Fixed numbers:** one full batch of 20 conversations per step, `600` steps, the trainer's SFT learning-rate line from `lr_q8 = 8192` (`2048` down to `256`), `--sft-eos-shift 2` (the `4x` EOS weight of `f0`'s own SFT), `wd_shift 20`, `eps 16`, seed `20261130`. Every weight trains (trunk, head, read); fresh AdamW state (the saved file carries none).
- **Score.** Each conversation self-fed, greedy, cap `48`, through `uor-chat --butterfly-v4` (the ordinary client), turn 2 fed the client's own turn-1 reply; exact match of the reply text through natural EOS. `gate0-replay` (the prepared CPU path, the client's operator) must give the same 40 replies.
- **Commands**, from `~/work/claude/c457/gate0` on Wick, `B` the CUDA build, `F0` the saved file, `P` `passages.json`, `T` the pinned `tokenizer.json`, for each `ARM` in `kv nokv swap`:
  - `$B gate0-train --base $F0 --base-sha256 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f --passages $P --tokenizer $T --arm $ARM --steps 600 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --out-ckpt $ARM.uorbfy04 --out-report $ARM-train.json`
  - `$B gate0-replay --ckpt $ARM.uorbfy04 --passages $P --tokenizer $T --out $ARM-replay.json --gpu`, then the same without `--gpu` on the M1 (one core, `/usr/bin/time -l` for resident bytes); the replay digests must match.
  - The 40 client replies: `uor-chat --butterfly-v4` built from this branch, turn 2 given the client's own turn-1 reply; they must equal the replay's.
- **Fail-closed checks inside both commands:** every training document extends the client's turn-1 and turn-2 prefixes token for token, and its loss mask is exactly the two replies plus their EOS (`check_train_matches_client`); every user range decodes to the space and the content. The GPU replay checks every CPU choice including each reply's stop decision; a negative run (`--neg-corrupt-stop`) must report non-zero token diffs.
- **Source.** `claude-457/butterfly-v4` at the commit that adds this sheet; the build and kernels are those of `audit-2` (cubin SHA-256 `01fe3b89d2f7be83f95435ab40a0dbc9f0ff8c15fcc37b0afd4916368b279826`).

## 3. Gates before training, and budget

- **Kernel audit** (`audit.sh`, `audit-2`): `0` PTX float, divide or MMA; `0` SASS float, MUFU or MMA; static shared memory `46,512` / `0` / `34,356` B. Passed.
- **Finite parity**: `0` diffs on all `28` + `4` runs, including the live read at `f0`'s own shape (`D=1024`, `L=6`, `35/40` reads non-empty). Passed. Negative gates (no add, no read backward) were red on the read cases only (`evidence/finite-neg-*.json`).
- **Memory.** Wick's RTX 4090 holds `24,564` MiB; another lab's job holds about `8,170` MiB and is left alone. One arm is a batch of 20 short sequences.
- **Budget.** `$0`: Wick only, no pod. Arms run one after another.

## 4. Decision rules

- **PASS** only if all hold: `kv` `20/20` fact and `20/20` partner replies; `nokv` below `20/20` true fact replies; `swap` below `20/20` true fact replies; `0` token and read diffs between CUDA, Wick CPU and the M1 on all 40 `kv` replies (the replay digest and `--gpu` counts); M1 one-core decode tok/s and resident bytes reported.
- **What a PASS claims.** The owner's bar shows that the read was needed: with it the model answers all 40, without it (`nokv`) it does not. The stronger claim, that the read copies the fact from the passage, is made only if, at every one of the 20 `kv` fact replies, the step that chooses the first token of the changed words puts at least half its read weight (`fact_mass_q15 >= 16384`) on the passage's fact tokens. If that check misses, the REPORT says "the read was needed" and not "the read copies the fact". Either way it is reported for all 20.
- **FAIL**: anything else. Stop. Report the failed replies verbatim, the read's top-8 positions and weights on the fact span against distractors, whether the failure is key addressing, value readout or EOS margin, and what the lab does not understand. No further variant.
- **On PASS**, stop after merging and propose one test to the owner: held-out novel facts on the same model.

## 5. Rival explanations and falsifier

- **A, the read carries the fact.** Then `kv` answers both versions, `swap` gives the taught (exchanged) fact, and the read's weight at the fact-reply steps sits on the passage's fact tokens.
- **B, the trunk memorizes the 20 conversations.** The carry and shift window could learn each edited word through 600 steps. Then `nokv` also reaches `20/20`, and the gate fails on its own rule: a `kv` pass would not show the read was needed.
- **C, the read learns a fixed lookup, not the passage.** Then `swap` still gives the true fact (it ignores what it was taught) or `kv` answers from position patterns unrelated to the fact words.
- **Falsifier of A:** `nokv` at `20/20`, or `kv` fact replies whose read weight at the first fact token's step is not on the fact span.
- **What each outcome unlocks.** Pass: one proposed generalization test, owner's call. Fail: the stop and the four-part report; no new arm, length or learning rate.

## 6. Afterward

The 15 `claude-453` baseline conversations through the client for `f0` and each arm, beside one another, for what the fine-tune cost.

Reviewed by a fresh-context non-author reviewer in two rounds: round 1 UNFIT (train/client token identity unchecked, stop decisions unchecked on CUDA, PASS claim too broad, and three smaller items), round 2 FIT after the fixes at `d24aa553326dda869a15bd03f55022a969407b43`; its two minor notes (a check order, a hard-coded thread note) are fixed or carried to the REPORT.

TEST FITNESS: FIT
