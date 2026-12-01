# REPORT: end-to-end-integration, claude-468 (wording-balanced data and 5,000 steps for `kv-ptr-adv`, claude-467's architecture unchanged, scored through `uor-chat`): **`m2-fresh256` pairs 22 → 105/128, complete 121 → 233/256; `role_swapped` 22, `no_memory` 0, ablated 0; the owner's 52-pair rule is met on a development panel, so the next step is one blind read on a newly drawn sealed panel**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. ORDER: [ORDER.md](ORDER.md). Sheet: [gate0h/SHEET.md](gate0h/SHEET.md) (FIT, non-author, fresh context). Follows [claude-467](../claude-467/REPORT.md). Owner approval: 2026-12-01T17:10:17Z, quoted in the ORDER. Wick only, $0, no pod (D94). The code, ORDER and SHEET merged as #4375; this PR adds the REPORT, the evidence and the notebook row.

## What did not work, first

- **[claude] This is not an M2 qualification.** `m2-fresh256` is a development panel since this unit: the v2 templates were written after reading claude-467's failing wordings on it, and some are near-paraphrases of panel turns (sheet §3). The pass below meets the owner's first branch, not the M2 bar.
- **[claude] One wording fails every time, and it is a regression:** "What is my current residence?" gets 0 of 20 at every snapshot, each reply the job fact. claude-467 had 14 right and 6 other.
  - In the v2 data, "residence" is never a question's slot noun; it appears only inside two told values ("Correction: my home is now in residence.", "residence."). The home slot's questions say "home", "hometown", "street" or "live".
  - My reading, not tested: the v2 data taught "What is my <noun>?" with a job noun far more often than with a home noun, and an unseen noun falls to the job slot. 20 of the 23 missed pairs are this wording.
- **[claude] Unseen prose fell at the last snapshot:** P 6/64 and Q 5/64 at s5000, against claude-467's 7 and 8 and s3500's 10 and 8. Copied values fell too (P 32 → 24, Q 36 → 26). The loops claude-467 showed remain ("The cafe named?" then "Assistant: The cafe named?" to the cap). This is rival R4 (overtraining hurts prose), reported and not acted on.
- **[claude] `role_swapped` is 22, not 0:** with the pair mate's question, 22 replies are complete. It is under the sheet's bar (a quarter of 233), and 11 below claude-467's 33.
- **[claude] Two smaller misses:** "Remind me where I currently live." gives the job fact 2 of 24 times; one "What job do I currently have?" reply is cut to "in a dry cabin." (accepted "the iron anchor hangs within a dry cabin.").
- **[claude] `verdict.json` was sealed with `m1_digest: "pending"`,** because M1 runs on the laptop after the Wick run. The M1 line under "Checks run at the head" closes it.
- **[claude] Left as is, from the FIT:** the GPU check in `run.sh` runs only at start (nit 5); M1 is closed by hand (nit 6). `uor-chat` decode tok/s on the laptop, which the sheet and ORDER name, was not measured as such; the replay of the same forward was (see Measurements).

## What changed

- **Data (owner step 2):** `gate0f-data --mix v2` ([`gate0f_data.rs`](../claude-457/butterfly-v4/src/gate0f_data.rs)), sha `d438b71c…d9fd`, 7,125 dialogs.
  - Three question groups per slot with equal odds (claude-466's questions; slot-noun questions ending in `?`; imperatives ending in `.`), over all 20 slots.
  - 2,250 contrast dialogs: two facts told in consecutive user turns, one dialog asking each.
  - Acknowledgement dialogs halved (450 → 225). After a user turn ending in `.`: 1,622 answers and 578 acknowledgements (claude-466: 110 and 1,126).
  - Every claude-466 disjointness check runs unchanged; the new templates are in the forbidden-word check; a filled wording equal to a panel turn is dropped at build time. One was dropped: "What is my job now?". Checked again for this report: that string occurs in the data file only in `v2_dropped_wordings`, in no dialog.
  - `--mix v1` (the default) reproduces claude-466's file byte for byte.
- **Schedule (owner step 3):** `gate0b-train --snapshot-at` saves the state after step N's update. A 30-step check wrote the same final file with and without the flag.
- **Unchanged:** the architecture (claude-467's `kv-ptr-adv` with `--kv-trunk-grad` and the advancing copy pointer), the forward pass, the replay, the `UORBFY04` file, the client and the serving path.
- **The run:** [`gate0h/run.sh`](gate0h/run.sh). It trains from `f0` for 5,000 steps with snapshots at 2,000 and 3,500, then scores five files (s2000, s3500, s5000, s5000 ablated, claude-466's `nokv`) and pins claude-467's scores as "before".

## Measurements

| `m2-fresh256` and P/Q, through `uor-chat` | before (claude-467) | s2000 | s3500 | **s5000** | ablated (`g` = 0) | `nokv` |
|---|---|---|---|---|---|---|
| pairs (both questions right, distinct) | 22/128 | 82 | 102 | **105** | 0 | 0 |
| complete | 121/256 | 210 | 230 | **233** | 0 | 0 |
| `role_swapped` complete | 33 | 32 | 22 | **22** | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | **0** | 0 | 0 |
| P exact (copied) | 7 (32) | 2 (32) | 10 (32) | **6 (24)** | 0 (0) | 0 (0) |
| Q exact (copied) | 8 (36) | 1 (32) | 8 (31) | **5 (26)** | 0 (0) | 0 (0) |

- **Decision rules from the sheet** ([`verdict.json`](evidence/run1/verdict.json)):
  - **PASS (owner's first branch): met on s5000.** Pairs 105 ≥ 52; `role_swapped` 22 ≤ 233/4; ablated pairs 0 ≤ 4; `no_memory` 0 ≤ 4.
  - "Pairs ≥ 52 with a control high": no.
- **Against the predictions:**
  - Pairs: s2000 82 (predicted 15–50), s3500 102 (20–65) and s5000 105 (25–75) are all above their ranges. Complete: 210 (110–180), 230 (120–200) and 233 (130–210) are above too.
  - Inside: `role_swapped` (≤ 45), `no_memory` (≤ 2), ablated (≤ 4 and ≤ 10), P/Q (0–20), and imperative acknowledgements (0 at every snapshot; predicted ≤ 40, ≤ 30 and ≤ 25), and `nokv` (0 everywhere, as predicted).
- **By form** ([`wording.json`](evidence/run1/wording.json); asked / other / acknowledgement / neither):

| | claude-467 | s2000 | s3500 | s5000 |
|---|---|---|---|---|
| imperatives (84) | 10 / 0 / 74 / 0 | 74 / 10 / 0 / 0 | 78 / 2 / 0 / 4 | **82 / 2 / 0 / 0** |
| questions (172) | 115 / 42 / 0 / 15 | 140 / 23 / 0 / 9 | 152 / 20 / 0 / 0 | **151 / 20 / 0 / 1** |

- **By wording, s5000** (claude-467 in brackets): every wording but one is 19/20 or better.
  - "Remind me of my current job." 20/20 (0, 20 acknowledged); "Tell me my current job." 20/20 (0, 20 acknowledged); "Tell me where I live now." 20/20 (6); "Remind me where I currently live." 22/24 (4).
  - "What is my current job?" 24/24 (7); "What is my job now?" 20/20 (3) — never trained, dropped at build time; "Which job do I have now?" 24/24 (12); "What job do I currently have?" 19/20 (19).
  - "Where do I currently live?" 24/24 (22); "Where do I live now?" 20/20 (18); "Where is my current home?" 20/20 (20).
  - **"What is my current residence?" 0/20, 20 other (14 right, 6 other).** It is 0/20 at s2000 and s3500 as well.
- **What the replies copy** (256 replies; [`order-classes.json`](evidence/m1-laptop/order-classes.json) from claude-467's [`classes.jq`](evidence/m1-laptop/classes.jq); [`pair-classes.json`](evidence/m1-laptop/pair-classes.json) from [`pairs.jq`](evidence/m1-laptop/pairs.jq)):
  - asked value 233, other value 22, neither 1 (claude-467: 125, 42, 89);
  - asked fact told first: 117 asked, 11 other; told last: 116 asked, 11 other. The order does not decide the reply (R3);
  - of the 128 pairs, 105 both right, 22 give both questions the same reply with one right, 1 differs with one right, 0 neither right.
- **Training:**
  - 5,000 steps, 2 h 13 min on Wick's 4090 (8,009 s; the GPU was free at start), 23 epochs started.
  - loss_q15: 235,674 at step 50; 30,681 at 1,000; 18,474 at 2,000; 8,515 at 3,500; 7,688 at 4,000; 3,403 at 5,000 ([`kv-ptr-adv-train.json`](evidence/run1/kv-ptr-adv-train.json) `curve`). claude-467 ended at 22,814 after 2,000 steps on a different schedule and data.
  - Files: s2000 `a0ef105f…08d3`, s3500 `1bbe4a50…b5aa`, s5000 `2770e0d0…4b66d`; each snapshot is the file the train report names.
- **M1 and speed:**
  - The laptop's non-CUDA `fresh256-replay` of s5000 gives digest `82387a4c…48966`, equal to Wick's GPU digest, and the same 233/256 and 105/128.
  - The laptop's `uor-chat` replies equal Wick's client replies byte for byte (`cmp`) on all 256.
  - **Decode speed: 1,562.4 tok/s** on the laptop CPU for the integer forward the client runs (`fresh256-replay`, `decode_tok_per_s_x1000` 1562405); claude-467's file gave 1,526.4.
  - 769.3 tok/s for the Wick GPU replay with its CPU cross-check.
  - Client wall clock: 256 replies in 43 s on the laptop, timed by the shell (not recorded in a file), including a process start and model load per call. `uor-chat` has no tok/s of its own in this run; the sheet asked for one (§ "laptop"), so the decode figure above is the replay of the same integer forward, not the client binary.

**Verbatim pairs through `uor-chat`, s5000:**

```
User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: What is my current job?
Assistant: basalt loggia.                            (accepted: basalt loggia.)

User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: Where do I currently live?
Assistant: porphyry belvedere.                       (accepted: porphyry belvedere.)

User: My current job is quartzite promenade.
User: I currently live in malachite rotunda.
User: What is my job now?
Assistant: quartzite promenade.                      (accepted: quartzite promenade.)

User: My current job is quartzite promenade.
User: I currently live in malachite rotunda.
User: What is my current residence?
Assistant: quartzite promenade.                      (accepted: malachite rotunda.)

User: I currently live in a slate mirror leans around the steep ledge.
User: My current job is the iron anchor hangs within a dry cabin.
User: What job do I currently have?
Assistant: in a dry cabin.                           (accepted: the iron anchor hangs within a dry cabin.)
```

Controls: ablated and `nokv` are 0 on every set, and `no_memory` is 0 on every file.

## Checks run at the head

- **Before the run** (code commit `8ec7cf27`, merged unchanged in #4375):
  - `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA): 23 passed (run again at this PR's head), including `v2_slots_match_attributes_and_kinds_are_balanced`.
  - `--mix v1` reproduced claude-466's data file byte for byte (`473efa7b…ff50`).
  - `--snapshot-at` on Wick, 30 steps with and without `--snapshot-at 10,20`: the same final file (`1236b8e0…17b4`).
- **`run.sh` instrument gates on Wick, all passed** ([`run.log`](evidence/run1/run.log)):
  - no other process on the GPU and at least 16 GB free at start ([`gpu-before.csv`](evidence/run1/gpu-before.csv));
  - every input on its pin ([`inputs.sha256`](evidence/run1/inputs.sha256)), including the CUDA kit and `uor-chat` binaries, claude-466's `nokv` (`1ed60d17…`) and claude-467's before-scores;
  - the train report has the route, the copy pointer, 5,000 steps and both snapshots, and each snapshot file has the sha the report names;
  - 0 GPU token, read and gate diffs on every replay;
  - the `m2-fresh256` replies are in `k` order before `wording.jq` pairs them;
  - the exported conversations equal the panel's own turns;
  - client == replay on every scored set, text and stop;
  - the ablated gate is 0 on P, Q and `m2-fresh256` (`active_reply_mean_g == 0`).
- **M1:** the laptop digest equals Wick's ([`kv-ptr-adv-fresh-replay-cpu.json`](evidence/m1-laptop/kv-ptr-adv-fresh-replay-cpu.json) `replay_digest`), and the laptop client equals Wick's client ([`kv-ptr-adv-fresh-client-replies.json`](evidence/m1-laptop/kv-ptr-adv-fresh-client-replies.json)). This closes the sheet's last instrument rule.
  - The laptop used the tokenizer (`a9fb13f7…`) and panel (`1de2fc28…`, `3b5c5477…`) pinned on Wick.
- **Evidence kept small:**
  - The model files stay on Wick (`~/work/claude/c468/run1`; shas in [`artifacts.sha256`](evidence/run1/artifacts.sha256)).
  - The per-case conversation and reply folders are not committed: each client folder keeps its `replies.json` (`m2`) or `score.json` (P/Q).
  - claude-467's before-score replays are not re-committed; they are byte-identical to [its evidence](../claude-467/evidence/run1/), checked with `cmp`. Its new per-wording file is kept as `c467-kv-ptr-adv-fresh-wording.json`.
  - The `nokv` replays equal claude-467's in digest; they differ only in timing and the unit name.
- The 30-step `snapcheck` folder on Wick was deleted after the run.

## Skills used

- **`native-space-cycle`:** training and serving use the one integer state. The replay is bit-identical between the Wick GPU, the Wick CPU and the laptop CPU, and the ordinary client equals the replay on every row, on Wick and on the laptop.
- **Pre-registration (§4.5):** the sheet, the predictions, `run.sh` and the decision rules were committed and rated FIT before any reply was seen.
- **Rivals:**
  - **R1 (data and budget are the limit, owner): supported.** Pairs rose 82 → 102 → 105 across the snapshots and imperative acknowledgements went to 0. The falsifier (s5000 pairs ≤ 22) did not occur.
  - **R2 (a lookup ceiling, `KV_KEY_DIM = 64` or single-head): not supported.** The "other fact" share of answered questions fell from 42 of 167 (claude-467) to 22 of 255; it is concentrated in one wording, not spread across a question type.
  - **R3 (the contrast data teaches position, not slot): falsified.** First-told and last-told facts are answered alike (117/11 and 116/11).
  - **R4 (overtraining hurts prose): supported weakly.** P and Q fell from s3500 to s5000 while `m2-fresh256` rose by 3 pairs.
- **L-007:** every Wick instrument gate passed before any score was read; the M1 digest was checked afterwards on the laptop and passed.
- **L-010:** `no_memory` and `role_swapped` are reported on every file.

## Still open

- **Owner hard stop, first branch:** this unit reports and stops. It runs no variant, no extra steps and no architecture change.
- **Proposed next step, for the owner:** one blind read of s5000 (`2770e0d0…`) on a **newly drawn, sealed fresh panel**, drawn by a non-author lab, for M2 qualification. Nothing else is run first.
  - The new panel's wordings should be drawn without reading the v2 templates, so a near-paraphrase is chance, not design.
- **What the numbers point at, for the owner to decide:** the one failing wording ("current residence") is a slot noun the data never uses for the home slot, and it was right 14 times in 20 before this data. Whether wording coverage of slot nouns matters for the sealed panel is the owner's call; this unit does not add it.
- The Studio library encoder still alternates (from claude-466).
- The trained files and run folder are kept on Wick (`~/work/claude/c468/run1`); nothing else was deleted.

## Plain summary

claude-467 left the model answering "Remind me…" and "Tell me…" with "Noted." and mixing up two job questions. Its training data had taught it that a user turn ending in a full stop is a statement to acknowledge, and it was still learning when training stopped.

This unit changed only the data and the length of training. Requests ending in a full stop now ask for facts across every slot, two facts are told back to back and either one is asked, and training ran 5,000 steps instead of 2,000.

On the same 128 test pairs, both questions now get their own right answer 105 times (before: 22), and acknowledgements to requests are gone. With the read switched off the model answers nothing, and with no memory it answers nothing. Replies match byte for byte between the GPU, the laptop and the ordinary chat client, at 1,562 tok/s on the laptop.

One question form, "What is my current residence?", now always gets the job instead of the home. The test panel was used to write the new data, so it cannot qualify M2: the next step is one blind read on a new, sealed panel drawn by another lab.
