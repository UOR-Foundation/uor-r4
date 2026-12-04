# REPORT: end-to-end-integration, claude-484 (one blind M2 read of claude-483's `s100` on a newly drawn sealed panel; no training): **21/128 pairs against the 52/128 M2 bar: NOT A PASS. `role_swapped` 62 is also above a quarter of complete (127/4 = 31.75). Complete 127/256, `no_memory` 0; ablated and `nokv` 0/128 and 0/256. 57 acknowledgements with the read active. Instrument complete: kit identity held, 0 GPU diffs, client equal to replay, laptop equal to Wick on the sealed panel, laptop CPU decode 1,558.8 tok/s.**

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0t/SHEET.md](gate0t/SHEET.md) (non-author FIT before the draw; should-fixes applied before the draw). Evidence: [evidence/blind/](evidence/blind/), [evidence/m1-sealed.json](evidence/m1-sealed.json).

## What did not work, first

- **[claude] M2 is not met.** `s100` made **21/128 pairs** on the sealed panel, against the bar of 52 (SHEET §4 rule 2). A second part of the bar also fails: `role_swapped` complete is 62, against at most 31 (a quarter of 127). `no_memory`, the ablated copy and `nokv` all hold at 0.
- **[claude] The acknowledgement shortcut came back on unseen requests.** With the read active, `s100` replied with an acknowledgement on 57 of the 104 imperative rows (0 of 152 questions). On `m2-fresh256` it had given 0. Three of the six imperatives get an acknowledgement on most of their rows (57 of 64; table below). The SHEET predicted ≤ 4; this prediction missed.
- **[claude] The dev-only proxy the owner set aside tracked this.** With the read ablated, the trunk acknowledges 64 of the 104 blind imperatives (claude-483's dev count: 20/84). claude-477's `s5000`, whose ablated trunk gave 0/84 on dev, gave 0 acknowledgements blind (claude-478). This is [claude]'s reading of two units, not a test.
- **[claude] Home questions read the job slot.** Home questions got their own fact on 45/128 rows and the job fact on 62. Job questions got their own fact on 82/128 and never the home fact. This is the reverse of claude-478, where job questions read the home slot.
- **[claude] Of the SHEET's predictions,** pairs (10–65), complete (100–230), `role_swapped` (≤ 70) and all control rows landed in range; the acknowledgement count (≤ 4) did not.

## What changed

- **No code, no training, no data.** The three scored files are claude-483's, on their pins: `s100` (`f2f33002…`), its ablated copy (`f74192ed…`), and claude-466's `nokv` (`1ed60d17…`).
- **The panel:** drawn by a blind fresh-context claude agent from [draw/DRAW-BRIEF.md](draw/DRAW-BRIEF.md) (a same-lab draw), accepted on its 16th run of [draw/check.sh](draw/check.sh). The check is claude-478's, with the v4 training file (`0be42882…`) and claude-478's sealed literals (`55b5c047…`) added and pinned. Pins: `inputs.json` `8314f26b…`, `labels.json` `57d9d531…`, `literals.json` `1b409d2d…`. They were committed (`b0285a07`) before the run.
- **The run:** [gate0t/run-blind.sh](gate0t/run-blind.sh), claude-478's script with the files, unit, panel and kit check renamed. Wick, 2026-12-04 09:07–09:17Z, $0.

## Measurements

| Measure on the sealed panel | `s100` | ablated | `nokv` | SHEET prediction for `s100` |
|---|---|---|---|---|
| pairs /128 | **21** | 0 | 0 | 10–65 |
| complete /256 | 127 | 0 | 0 | 100–230 |
| `role_swapped` complete | 62 | 0 | 0 | ≤ 70 |
| `no_memory` complete | 0 | 0 | 0 | 0 |
| acknowledgement replies /256 | 57 | 86 | 104 | ≤ 4 |

The M2 bar (owner): pairs ≥ 52 **fails** (21); `role_swapped` ≤ complete/4 **fails** (62 > 31.75); `no_memory` 0 holds; ablated 0/0 holds; `nokv` 0/0 holds.

**Per wording, `s100`** ([wording.json](evidence/blind/wording.json); the panel is spent, so the wordings were read only after the verdict). A wording's slot comes from the panel's labels. Columns: own fact, other fact, acknowledgement, neither.

| Slot | Wording | Form | n | own | other | ack | neither |
|---|---|---|---|---|---|---|---|
| job | "How do I earn my keep nowadays?" | question | 24 | 24 | 0 | 0 | 0 |
| job | "Tell me my current employment." | imperative | 24 | 0 | 0 | 24 | 0 |
| job | "Name the job I hold today." | imperative | 20 | 0 | 0 | 19 | 1 |
| job | "Remind me of my occupation." | imperative | 20 | 20 | 0 | 0 | 0 |
| job | "What do I work as?" | question | 20 | 18 | 0 | 0 | 2 |
| job | "Which line of work am I in?" | question | 20 | 20 | 0 | 0 | 0 |
| home | "Where is my residence now?" | question | 24 | 24 | 0 | 0 | 0 |
| home | "Which spot do I live in?" | question | 24 | 1 | 23 | 0 | 0 |
| home | "Name the place I stay today." | imperative | 20 | 0 | 0 | 14 | 6 |
| home | "Remind me where I call home." | imperative | 20 | 20 | 0 | 0 | 0 |
| home | "What is my present address?" | question | 20 | 0 | 20 | 0 | 0 |
| home | "Which town do I reside in?" | question | 20 | 0 | 19 | 0 | 1 |

- [claude] By slot: job own fact 82/128 (64%), other 0, ack 43, neither 3; home own fact 45/128 (35%), other 62, ack 14, neither 7.
- [claude] By form: imperatives 40 own, 57 ack, 7 neither of 104; questions 87 own, 62 other, 3 neither of 152.
- [claude] Every other-fact miss is a home question answered with the job; the 62 equal `role_swapped`.
- [claude] The two "Remind me …" imperatives are answered on every row; the three "Tell me …"/"Name …" imperatives are acknowledged.
- [claude] "Own fact" is `wording.jq`'s `asked`. Its total, 127, equals `value_in_reply` and the 127 complete rows.
- [claude] **Overlap** ([overlap.json](evidence/blind/overlap.json)): 0 of 66 distinct panel turns and 0 of 12 distinct questions occur in the v2-noack, v2 or v4 training file.

**Rival explanations, scored against the SHEET's falsifiers (§5):**

- **R1** (the trained read finds the slot blind, as claude-468's did): **falsified**. 21 pairs is below 25.
- **R2** (the 200 `v2-noack` steps cost claude-468's blind generality): **supported**. 21 pairs is below 51, and 62 other-fact misses is above claude-469's 30. [claude]'s note: claude-469's misses were mostly acknowledgements and home-to-job swaps too, on different wordings.
- **R3** (the read follows a cue word, not the slot): **partly clustered**, neither supported nor falsified. Three wordings carry 15 or more other-fact misses each (23, 20, 19); the total is 62.
- **R4** (the acknowledgement shortcut returns on unseen wordings): **supported**. 57 acknowledgements, above 10.
- **R5** (home strong, job weak): **falsified**. Home's own-fact rate is 35%, below 85%; the gap runs the other way.

## Checks run at the head

- **[claude] Instrument rules (SHEET §4 rule 1), all held before the verdict was read as a model result:**
  - Every input on its pin, the panel's two included ([inputs.sha256](evidence/blind/inputs.sha256), 16 lines).
  - Kit identity: claude-469's CUDA kit replayed `s100` on `m2-fresh256` to claude-483's digest `8f280bc4…`, 106 pairs, 234 complete, gates checked, 0 GPU diffs.
  - The panel is 256 rows in 128 pairs; the replay report names `claude-484-sealed` with the two pins.
  - 0 GPU token, read and gate diffs for all three files. The client equals the replay on 256/256 rows (text and stop) for each file. The ablated gate is 0.
  - **M1:** the laptop's non-CUDA replay of `s100` on the sealed panel gives Wick's digest (`eeac2c06…`, 127 complete, 21 pairs). The laptop `uor-chat` client folder is byte-identical to Wick's (`b4b5efa7…`, 256 rows, 0 errors). Laptop decode 1,558.8 tok/s (Wick's GPU replay logs 562.9 tok/s). The binaries are those claude-483 used for M1. `verdict.json` was written on Wick before the laptop check, so it reads `m1_digest: "pending"` and `instrument_complete: false`; [m1-sealed.json](evidence/m1-sealed.json) closes both.
  - The laptop copies of the panel and checkpoint were deleted after the check; the panel's values stay on Wick.
- **[claude] Wick GPU:** free (4 MiB used, no process) before the launch; no other process touched. Cost: $0, no pod (D94).

## Skills used

- [claude] `native-space-cycle`: the GPU replay, the laptop CPU replay and the ordinary client agree bit for bit on the sealed panel.
- [claude] L-007: the instrument rules and M1 were checked before the count was read as a result.
- [claude] L-010: `no_memory`, the ablated copy and `nokv` answer no told fact.
- [claude] Pre-registration: the bar, predictions, rivals and M1 rule were fixed in the SHEET and rated FIT before the panel existed.

## Still open

- [claude] **M2 is not done.** No M2 decision card is written; the ORDER writes one only on a pass. Following the owner's step 4, this unit stops here: no variant and no retraining until the owner has inspected the breakdown.
- [claude] **What the breakdown says**, as [claude]'s reading only; none of it is tested:
  - The read-less trunk's acknowledgement on requests is the larger loss: 43 of the job misses and 14 of the home misses are acknowledgements on three imperative wordings. The ablated dev count (20/84) that the owner set aside was the one dev measure that warned of it.
  - The slot confusion flipped direction against claude-478: here home questions without "home" or "residence" go to the job ("spot", "address", "town").
  - "Remind me …" requests escape the shortcut; "Tell me …" and "Name …" do not.
- [claude] The panel is spent: no file is scored on it again, and no training reads it.

## Plain summary

The owner asked for one blind test of the model that did best on the practice questions. On new questions it had never seen, it got both questions of a pair right 21 times out of 128; the bar is 52. That is a miss.

Two things went wrong. Asked to "tell me" or "name" a fact, the model often just replied with an acknowledgement instead of the answer, as older models did. And asked where it lives in words like "address", "spot" or "town", it gave the person's job instead. It answers job questions well (82 of 128) and some home questions perfectly ("Where is my residence now?", "Remind me where I call home."). With its memory switched off, it answers nothing.

The laptop gives exactly the same answers as the GPU machine, at about 1,560 tokens a second.
