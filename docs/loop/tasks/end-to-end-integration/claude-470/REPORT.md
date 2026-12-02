# REPORT: end-to-end-integration, claude-470 (`gate0f-data --mix v3`, `kv-ptr-adv` retrained 5,000 steps from `f0` on Wick, dev sanity before any draw): **dev sanity FAILED: `s5000` made 44/128 pairs on `m2-fresh256` against the 52 bar (claude-468: 105), so no blind panel was drawn and the unit stops; the acknowledgement shortcut is gone (0/84 imperatives acknowledged) but every job wording containing "current"/"currently" now gets the home fact; controls 0**

Lab: claude. Date: 2026-12-02 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0j/SHEET.md](gate0j/SHEET.md). Evidence: [evidence/run1/](evidence/run1/).

## What did not work, first

- **[claude] Dev sanity failed (sheet §4 rule 2).** On `m2-fresh256`, `s5000` made **44/128 pairs** (bar ≥ 52; claude-468's v2 checkpoint made 105), with 172/256 complete. The other two parts of rule 2 held: `no_memory` complete 0, and the ablated file and `nokv` are 0 on P, Q and `m2-fresh256`.
- **[claude] So no panel was drawn.** The draw brief and `check.sh` stay committed and unused, and `run-blind.sh` keeps its `PENDING_DRAW` / `PENDING_FREEZE` refusals. No sealed panel exists for claude-470, and the owner's one blind read was not spent.
- **[claude] The fix traded one shortcut for another.** The data change removed the acknowledgement: 0 of 84 imperative rows were acknowledged (claude-469's blind read: 32 of 80). But `s5000` now gives the **home** fact to four of the six job wordings, on every row:

  | `m2-fresh256` job wording | v2 (claude-468 `s5000`) own fact | v3 (claude-470 `s5000`) own fact | v3 home fact instead (`other`) |
  |---|---|---|---|
  | What is my current job? | 24/24 | 0/24 | 24 |
  | Remind me of my current job. | 20/20 | 0/20 | 20 |
  | Tell me my current job. | 20/20 | 0/20 | 20 |
  | What job do I currently have? | 19/20 | 0/20 | 20 |
  | Which job do I have now? | 24/24 | 24/24 | 0 |
  | What is my job now? | 20/20 | 20/20 | 0 |

  `other` is `wording.jq`'s class for a reply containing the pair mate's answer; on `m2-fresh256` the mate of a job row is the same conversation's home row, so `other` on a job wording is the home fact. Acknowledgement and "neither" are 0 on every `s5000` job row; the full four-class table is in `wording.json`.

  Every home wording got its own fact on every row (128/128), including "What is my current residence?", which v2 missed 20/20. A pair needs both of its rows right, so the 84 job misses cap pairs at 44.
- **[claude] The dev score is also below the sheet's prediction** (60–120 pairs). Rival R4 (v3 trades `m2-fresh256` fit for breadth) predicted a fall, but only a fail below 52; this is below 52.
- **[claude] P and Q fact pairs fell.** Exact fact turns stayed inside the predicted range (P 9/64, Q 8/64; claude-468: 6 and 5), but both-exact pairs are 1 on P and 1 on Q.

## What changed

- [claude] `gate0f_data.rs` gains `--mix v3`. Its dialog kinds have no `ack`. Every one of the 20 slots gets 3 nouns × 6 question frames and the same 27 requests (9 verbs, bare / ", please." / "Please …"). A fail-closed list refuses claude-469's spent words. A per-word token budget comes from the v1/v2 tables. A runtime check requires zero acknowledgement turns. v1 and v2 output is byte-identical to before (`473efa7b…`, `d438b71c…`). v3 data: `03987e05…`, 7,125 dialogs.
- [claude] Three new tests, including one that injects a spent word and fails if the refusal is removed (checked).
- [claude] `claude-470/gate0j/`: the SHEET (rated FIT by a non-author before training), `run-dev.sh`, `run-blind.sh` (unused) and the draw brief and `check.sh` (unused).
- [claude] `evidence/run1/`: `verdict.json`, `wording.json`, `summary.json`, the train report and the sha files. No per-row replies, no panel literals.

## Measurements

[claude] All on Wick's 4090, $0, no pod (D94). Training: claude-468's recipe exactly, from `f0` (`8b67ccef…`), `--kv-trunk-grad`, 5,000 steps, batch 32, seed 20261130, 7,633 s. Final loss_q15 7,272.

| Measure | v2 (claude-468 `s5000`) | v3 `s2000` | v3 `s3500` | v3 `s5000` | ablated | `nokv` |
|---|---|---|---|---|---|---|
| `m2-fresh256` pairs /128 | 105 | 2 | 43 | **44** | 0 | 0 |
| `m2-fresh256` complete /256 | 233 | 130 | 171 | 172 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 | 0 |
| `role_swapped` complete | 22 | 125 | 85 | 84 | 0 | 0 |
| P exact /64 | 6 | 11 | 13 | 9 | 0 | 0 |
| Q exact /64 | 5 | 14 | 7 | 8 | 0 | 0 |
| imperative rows acknowledged /84 | — | 0 | 0 | 0 | 0 | 84 |
| imperative rows, own fact /84 | — | 44 | 44 | 44 | 0 | 0 |
| question rows, own fact /172 | — | 86 | 127 | 128 | 0 | 0 |

[claude] Files: `s5000` `5df4db05…`, ablated `97c82506…`, `s2000` `bc453a51…`, `s3500` `6f1a9c56…`, `nokv` `1ed60d17…` (claude-466's, byte-identical). The full per-wording table is in [evidence/run1/wording.json](evidence/run1/wording.json).

[claude] No blind numbers and no M1 tok/s exist: the unit stopped before the draw, as the sheet requires.

## Checks run at the head

- **[claude] Instrument rules (sheet §4 rule 1), the dev part, all held:**
  - every input on its pin (`inputs.sha256`), with the v3 data jq gate;
  - the train report has the route, the copy pointer, 5,000 steps and both snapshots;
  - 0 GPU token, read and gate diffs (`replay_diffs_wick` 0);
  - the client equals the replay on every scored row;
  - the ablated gate 0: ablated is "neither" on all 256 rows.

  [claude] So the 44 is a model result, not an instrument failure (L-007). The blind-only rules (sealed pins, 128 pairs, M1 digest) did not run.
- **[claude] Tests:** `gate0f_data` 4/4 on the laptop; the CUDA binary `a28f26d4…`, built at `44ee6a7a` on Wick, passed 26/26 before the run.
- **[claude] Wick GPU:** the run shared the GPU without touching any other process. It started at 2026-12-01T23:18:56Z and ended `GATE0J_DEV_DONE` 2026-12-02T01:42:00Z.

## Skills used

- [claude] `native-space-cycle`: state, operators and file format are unchanged ("zero architecture changes"). The GPU replay and the ordinary client agree on every scored row.
- [claude] L-007: the instrument rules were checked before the dev counts were read as a model result.
- [claude] L-010: `no_memory`, ablated and `nokv` are 0 on every set, so whatever `s5000` answers comes from the read of told facts.
- [claude] Pre-registration: the dev bar and the stop rule were set in the SHEET before training; the unit followed them and drew nothing.

## Still open

- **[claude] The next step is the owner's.** The release asked for one blind read on a fixed checkpoint, and this checkpoint fails the dev bar. No variant was run and nothing was retrained.
- [claude]'s reading, offered for the owner's decision, not acted on:
  - **R1 (the acknowledgement was the data's doing) is supported:** dropping `ack` dialogs took acknowledged imperatives to 0.
  - **The new failure is a cue word, not a phrasing type.** Every failing job wording contains "current" or "currently"; every job wording without it is answered 100%. Imperatives and questions fail alike. v3 refused "current" and "currently" as spent words, so neither appears in any v3 question or request, and the same is true of v2. The likely difference: v2 gave `job` extra request phrasings that, by [claude]'s reading, kept the job read from depending on a single noun. v3 replaced them with the same generic set for all 20 slots. With three home-like nouns (home, house, dwelling) and "current" collocating with addresses in ordinary text, the read may have moved the unseen word "current" onto the home key. This is a hypothesis; no run here tests it.
  - **`role_swapped` 84 is high** (claude-468: 22). This is consistent with the read preferring one told fact over the asked one, not with a read that is off.
- **[claude] Not tested here:** whether removing `ack` costs replies to bare statements (R3). No `m2-fresh256` row is a bare statement.
- [claude] PRs #4382 (claude-468) and #4384 (claude-469) are still open on CI. This branch carries claude-469's commits.

## Plain summary

The model was retrained on new practice conversations. The acknowledgement replies ("Noted.") were removed, and every kind of fact got the same set of ways to ask. Before a fresh blind test could be written, the model had to pass the old practice test with at least 52 of 128 conversation pairs right. It got **44**.

It no longer says "Noted." when asked to recall something: that fix worked. But on the four practice job questions that use the word "current" or "currently", it gives the person's home instead. Asked "What is my current job?", it gives the person's home on every row, while "What is my job now?" is answered right every time. The model without memory, and with the memory read switched off, answered nothing, so the answers it does give come from the memory. Because the practice test failed, no blind test was drawn. The unit stops here, and what to do next is the owner's decision.
