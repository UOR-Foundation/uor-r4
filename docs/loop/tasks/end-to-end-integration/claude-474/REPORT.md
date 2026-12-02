# REPORT: end-to-end-integration, claude-474 (Gate 0m: the four-head `KvRead`, `kv-ptr-adv` trained from `fa` with layers 0–3 frozen on the unchanged v3 data; dev scores only): **NOT A PASS. `s5000` made 56/128 pairs on `m2-fresh256` (bar 80), and the "current" job wordings fell to 34/84 own fact (bar 60). The "now" job wordings recovered to 38/44 (bar 32; claude-471: 3/44), `role_swapped` 40 is within a quarter of complete (177), and every control is 0. The four heads did not split the two cues between them: on 11 of 12 wordings all four favour the same turn (the twelfth splits 43 to 48 on one head), and they differ mainly in how wide their gates open. No panel was drawn; the unit stops for the owner.**

Lab: claude. Date: 2026-12-02 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0m/SHEET.md](gate0m/SHEET.md). Evidence: [evidence/run1/](evidence/run1/).

## What did not work, first

- [claude] **Two of the owner's five bar lines missed** ([verdict.json](evidence/run1/verdict.json)):

  | Bar line | Needed | `kv4` `s5000` | Result |
  |---|---|---|---|
  | `m2-fresh256` pairs | ≥ 80/128 | **56** | miss |
  | "current" job own fact | ≥ 60/84 | **34** | miss |
  | "now" job own fact | ≥ 32/44 | 38 | met |
  | `role_swapped` × 4 ≤ complete | 160 ≤ 177 | 40 × 4 = 160 | met |
  | `no_memory`, ablated, `nokv` | 0 | 0, 0, 0 | met |

- [claude] **The cue failure swapped back rather than going away.** claude-471 (one head, `f0`) got "current" right and "now" wrong; this run (four heads, `fa`) gets "now" right and "current" wrong. Per job wording at `s5000` ([wording.json](evidence/run1/wording.json)):

  | Job wording | claude-471 `s5000` | claude-474 `s5000` (own / other fact / neither) |
  |---|---|---|
  | "What is my current job?" | 24/24 | **6/24** (16 / 2) |
  | "Remind me of my current job." | 18/20 | **2/20** (7 / 11) |
  | "Tell me my current job." | 18/20 | 15/20 (2 / 3) |
  | "What job do I currently have?" | 13/20 | 11/20 (6 / 3) |
  | "Which job do I have now?" | 3/24 | **20/24** (3 / 1) |
  | "What is my job now?" | 0/20 | **18/20** (2 / 0) |

  The home wordings held: "current" home 78/88, "now" home 33/40.
- [claude] **The per-head table does not show specialization** ([heads.json](evidence/run1/heads.json), `s5000`). Each cell gives each head's share of its summed sparsemax weight on the asked fact's turn, on the other fact's turn, and on the rest (%), and its mean first-step gate (Q15; the cap per head is 8192):

  | Wording | head 0 | head 1 | head 2 | head 3 |
  |---|---|---|---|---|
  | "What is my current job?" | g 4040: 29 / 63 / 6 | g 1703: 27 / 66 / 5 | g 8184: 28 / 65 / 5 | g 8192: 36 / 56 / 6 |
  | "Remind me of my current job." | g 4301: 35 / 45 / 18 | g 1950: 30 / 58 / 10 | g 8192: 32 / 51 / 16 | g 8192: 35 / 50 / 13 |
  | "What job do I currently have?" | g 3568: 43 / 48 / 7 | g 1268: 48 / 47 / 3 | g 7819: 50 / 47 / 2 | g 8112: 54 / 43 / 2 |
  | "Tell me my current job." | g 4171: 67 / 24 / 7 | g 1820: 58 / 35 / 6 | g 8190: 65 / 28 / 6 | g 8192: 63 / 28 / 7 |
  | "Which job do I have now?" | g 4653: 64 / 25 / 9 | g 2299: 57 / 37 / 4 | g 8192: 63 / 29 / 7 | g 8192: 58 / 34 / 7 |
  | "What is my job now?" | g 4528: 74 / 21 / 3 | g 2053: 66 / 31 / 1 | g 8192: 66 / 31 / 2 | g 8192: 66 / 26 / 6 |
  | "Where do I currently live?" | g 3942: 81 / 12 / 6 | g 1574: 74 / 18 / 7 | g 8119: 70 / 20 / 9 | g 8147: 64 / 21 / 13 |
  | "Where do I live now?" | g 4847: 83 / 12 / 4 | g 2576: 80 / 18 / 1 | g 8192: 86 / 10 / 3 | g 8192: 69 / 21 / 8 |

  (The four other home wordings follow the same pattern; all twelve rows are in `heads.json`.)

  - [claude]'s reading: on 11 of the 12 wordings the four heads favour the same turn. The exception is "What job do I currently have?", where head 0 leans to the home turn (43 / 48) and heads 1–3 lean to the job turn by 1 to 11 points. On the two failing "current" job wordings, every head weights the home turn above the job turn. On the "now" job wordings, every head weights the job turn first.
  - The heads differ in gate width. Heads 2 and 3 open at or near the cap (8192) on every job wording and most home wordings (head 2 drops to 6562 and 6973 on the residence and home rows); head 0 opens to about half; head 1 opens to about a quarter. Nothing in the table shows one head carrying "now" and another carrying "current".
  - SHEET R3's strict test (every head within 5 percentage points of the four-head mean on every wording) is **not met**: the largest spread per wording is 5.3–10.3 points at `s5000`. So the heads are not identical. On the two "now" job wordings the heads differ by about 6 points but all four favour the job turn, so, in [claude]'s reading, R1's condition (heads differing in `p_asked` against `p_other` on the "now" wordings) is **not supported** either.
- [claude] **More training made it worse.** Pairs 75 → 63 → 56, and "current" job 53 → 51 → 34, at `s2000`, `s3500` and `s5000`; "now" job 34 → 41 → 38. Even the best snapshot (`s2000`, 75 pairs) is below 80.
- [claude] **A new failure: copying from the question.** 11/20 "Remind me of my current job." replies are "neither". Spot reads on Wick (not committed) show some of them copy the question's own words (e.g. "lurrent job."), and others give an unrelated value. This is the wording with the largest "rest" share in the table (10–18% per head).
- [claude] **Two changes, one run.** The ORDER changed the head count and the base (`f0` → `fa`) together, so this run cannot say which one moved the "now" wordings. The per-head table points away from the heads (all four moved together), so [claude]'s reading is that `fa`'s banded carry is the more likely cause, but the run does not test that.
- [claude] P 16/64 and Q 24/64 hit fact turns, with 4 and 6 exact pairs. These are inside the predicted 0–15 range for pairs; the hit counts are reported for the record.

## What changed

- [claude] **The four-head read** (CPU reference [`butterfly_kvread.rs`](../../../../../crates/uor-r4-native-vector/src/butterfly_kvread.rs), CUDA [`butterfly_kernels_v4.cu`](../claude-457/butterfly-v4/src/butterfly_kernels_v4.cu), trainer and serving client as in the SHEET §3):
  - Head h reads `q_out[64h..]` and `c_out[64h..]`, with its own causal score, top-8, exact integer sparsemax, advancing cursor and Q15 copy gate. The value is shared.
  - The three extra gates (3 × 1,025 parameters) are stored under a new `UORBFY04` flag. A one-head file is byte-for-byte as before.
  - No float, no division, no MMA, no new shared memory (PTX audit: [evidence/ptx-audit.txt](evidence/ptx-audit.txt)).
- [claude] The base is `fa` (`c69d339d…7eae`, bands on, from claude-448). Everything else is claude-471's run: `--freeze-below 4`, `--kv-trunk-grad`, seed 20261130, 5,000 steps, batch 32, the v3 data `03987e05…9561`.

## Measurements

[claude] From [verdict.json](evidence/run1/verdict.json):

| Measure | `s2000` | `s3500` | `s5000` | ablated | `nokv` |
|---|---|---|---|---|---|
| `m2-fresh256` pairs | 75 | 63 | **56**/128 | 0 | 0 |
| `m2-fresh256` complete | 201 | 186 | 177/256 | 0 | 0 |
| "current" job own fact | 53 | 51 | **34**/84 | 0 | 0 |
| "now" job own fact | 34 | 41 | **38**/44 | 0 | 0 |
| "current" home own fact | 82 | 71 | 78/88 | 0 | 0 |
| "now" home own fact | 34 | 27 | 33/40 | 0 | 0 |
| P / Q fact hits (of 64) | 16 / 20 | 16 / 20 | 16 / 24 | 0 / 0 | 0 / 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 |
| `role_swapped` complete | 35 | 33 | 40 | 0 | 0 |

- [claude] Checkpoints: `s2000` `41fedee0…fa94`, `s3500` `04c2ac71…15cf`, `s5000` `bf462fab…3208`. Train report: 4 heads, three extra gates (`extra_b_q14` 2514, 3311, 3307; head 0 3134), 5,000 steps, both snapshots, `freeze_below` 4, 165 frozen slices (5,784,576 parameters).
- [claude] Freeze checks against `fa`, all pass on all three files: 165 frozen slices, 0 moved; 91 unfrozen slices moved.
- [claude] Training 14:10Z to about 16:19Z (about 2 h 9 min) on Wick's 4090; scoring to 16:34Z. $0, no pod.
- [claude] **M1 (laptop, [evidence/m1-laptop.txt](evidence/m1-laptop.txt)):** the ordinary client, built on the laptop from the same tree (`uor-chat` `560d1453…b2fd`), gave replies equal to Wick's on all 256 `m2-fresh256` rows (text and stop; the replies file sha `f9d391c2…602b` is the one Wick recorded in `run1/reports.sha256`). The laptop CPU replay (`butterfly-v4` `f8bc8a8d…d647`, non-CUDA) gave the same replay digest as Wick (`f213b099…165b`). **Decode 1,439.4 tok/s on the laptop CPU** (`fresh256-replay`, `decode_tok_per_s`); 762.3 tok/s for the Wick GPU replay with its CPU cross-check.

## Checks run at the head

- [claude] Every input on its pin ([inputs.sha256](evidence/run1/inputs.sha256)).
- [claude] GPU replay: 0 token, read and gate diffs on all four heads, every arm (45,714 positions on `kv4` `m2-fresh256`). The client equals the replay on every scored row. The ablated gate is 0.
- [claude] Gate 2 finite parity before the run: 0 diffs on all 64 configurations ([evidence/finite.log](evidence/finite.log)). Smoke run kept under [evidence/smoke/](evidence/smoke/).
- [claude] `heads.json` passed its fail-closed shape check (3 files × 12 wordings × 4 heads).

## Skills used

- [claude] `native-space-cycle`: the four heads use one integer state and one operator path for training, the GPU replay and the client; the saved file serializes the extra gates losslessly, and the replay compares every head's reads and gates, not just the tokens.

## Still open

- [claude] **The owner's next step.** The dev bar is missed, so no blind read is proposed. Per the ORDER's hard stop, nothing else runs here: no second arm, no variant, no extra steps, no data change.
- [claude] [claude]'s reading of what the run separates, for the owner's decision: across claude-470, claude-471 and claude-474, each change fixed one cue word and broke another, and four heads did not divide the cues between them. A test of which change moved "now" would need the two changes apart (one head on `fa`, or four heads on `f0`); that is the owner's call.
- [claude] `main` does not build the integer crate (#4139 removed `validate_prefix`), so this unit's binaries use the integer crate from `6f670c82`.

## Plain summary

Four read heads and the banded base fixed the "now" job questions (38 of 44 right, up from 3) but broke the "current" job questions (34 of 84, down from 73). The total was 56 of 128 pairs, short of the 80 needed, so no blind test was drawn. The four heads looked at the same places as each other on every question; they did not take one cue word each. The laptop gives the same replies as the GPU machine, at about 1,440 tokens a second.
