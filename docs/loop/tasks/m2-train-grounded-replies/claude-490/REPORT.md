# claude-490 report — A1b, A1 and A0 (negatives first) [claude]

## A1b — frame ring read with no position given (CPU, Wick, 5 Dec 2026): KILL

I pushed the protocol `A1B-PROTOCOL.md` (commit `360b38bf3`) and the scorer `a1b/` (commit `5d5c60244`) before the one run. Binary sha256 `4d91e4b21e86d1d5e9eb4c07c2c71bd54cb955b65972fa73c263fd215427c46c`. Evidence is in `a1b/evidence/`: every election's winning (t, j), the controls, stderr, timing, and the Stage 2 readings.

### Negatives
1. **KILL on the alignment clause.** The winning alignment is the name end (the last BPE of the name on both sides) in only **4/24** elections; the bar was ≥ 13. Without a position, the max over (t, j) does not find the name-end match A1 was handed.
2. **19/24 gold elections** would have been unresolved anyway (bar 20). **7/12** order pairs were gold in both fact orders (bar 10).
3. **All 5 wrong elections have the same cause.** The exchanged entry's best pair is a passage frame inside the 12-frame window (t = `?` − 10 or − 11) matched to the frame one step before its writer (j = 1, the position one step before the writer step; token not decoded). With W = 12, the window reaches back into the end of the passage, and those frames match the other fact's template tokens. In 15 of the 19 gold wins, the exchanged entry's best pair is also a passage frame inside the window (t ≤ `?` − 7). Gold won those on margin.
4. **A1's 24/24 does not survive removing the supplied positions.** The binding signal is there (controls below), but a parameter-free max over a 12 × 6 grid is not a read that finds it.

### Counts (strict heldout, n = 24)
| | gold | exchanged | ties |
|---|---|---|---|
| **Gate read** (J = 6, W = 12, max over (t, j), self-pairs excluded) | **19** | 5 | 0 |
| C1 fixed lag 3, last name token (A1 positions) | 24 | 0 | 0 |
| C2 shuffled name (window from article σ(a)) | 9 | 15 | 0 |
| D-q, window restricted to question frames (diagnostic; supplies a position) | 24 | 0 | 0 |
| TRAIN, gate read | 20 | 3 | 0 |

- Winning alignment at the name end: **4/24**. Order pairs gold in both orders: **7/12**. **Verdict: KILL.**
- C1 reproduces A1 as the protocol expected: in all 94 scored entries, value step − 3 is the actor end. C2 is near chance, as expected. The instrument gate matched Codex's S26 archive byte-for-byte in 48/48 cases: frames at the name ends, the writer step and the final position, the `?` step and the native scores.

### What the winners show (post hoc, not credited)
In 15 of the 19 gold wins, the winning pair sits at the same offset from the end on both sides: t = `?` − k and key = writer − k, k = 2..5. Of these, k = 2 is the name end (the 4 aligned wins); k = 3..5 pairs the frames 1 to 3 tokens before both name ends (earlier name subtokens, or " did" and the sentence start). I did not decode the token at each offset, so I cannot say how many lie inside the name span. The read tends to line up equal offsets from the end of the two spans, not the name ends. When the window is restricted to the question (D-q) every election is gold with a smallest margin of 703,657,015. So the evidence matches the frames being right and the window being wrong. D-q supplies a position, so it cannot pass the gate, and the restriction was not pre-registered as the read.

### What follows (per WRITE-PATH.md)
A1b failed, so no A2 on this design, and no second variant of the same test (ORDER stop rule). The finding for Stage 2 / the fresh trunk is this:
- The identity sits at the name end on both sides (A1, C1: 24/24).
- The model's own read (12/24) and an unpositioned geometric max (19/24, 4/24 aligned) both miss it.
- The open problem is finding the question's name position without a rule, not storing the identity.

A KILL closes this configuration, not the mechanism.

### Stage 2 (claude-488) was not slowed
Stage 2 log tok/s: 4,941 at gstep 5066 before the run (11:11 UTC) and 4,941 at gstep 5166 after it (11:17 UTC). nvidia-smi 100 % / 145 W / 4,710 MiB before, 100 % / 154 W / 4,710 MiB after. The A1b run took 3.4 s wall on 4 pinned cores at nice 10, 74 MB resident; Wick work dir 69 MB.


## A1 — actor-end frame read on the frozen checkpoint (CPU, Wick, 5 Dec 2026)

Protocol `A1-PROTOCOL.md` (commit `44cb9f2f2`) and scorer `a1/` (commit `5c637b7c0`) were pushed before the one run, 10:57:33–10:57:36 UTC. Binary sha256 `512425ab1e89f1c2b4d91fe257c14643887de324bf13ebe883904b6174f8af56`, built on Wick from `5c637b7c0`. Evidence: `a1/evidence/` (per-row scores `a1.jsonl`, stderr, timing, Stage 2 readings).

### Negatives and limits
1. **This is a read of frozen states by an outside scorer, not a model that answers.** The model's own native read on the same 24 elections still scores **12/24** (D3; reproduces S58). No reply changed; R1 is still 21/128.
2. **The key is the actor-end frame, not the stored value key.** The trunk writes the value entry 3 tokens after the actor ends (" Name carried the value"); this scorer picks the fact whose actor-end frame matches and takes that fact's value. A served read needs the value entry to carry its actor-end frame as its key. That write path does not exist yet; it is A2's job.
3. **The final position has no identity.** Same map on the assistant-end frame: **13/24** (D1). Codex's S28 0/8 at the read position is confirmed in this form too.
4. **The running-mean subtraction matters.** Without it: **19/24** (D2), which would have been unresolved. The mean uses only earlier question frames, no labels, and was fixed in the protocol before the run.
5. **The exchanged-answer control as pre-registered is weak.** It counts elections the other actor's value wins (0/24); it is the complement of the real count here, so it adds little beyond the 16/24 rule.
6. **Instrument gate covered 48 cases, not the 56 the protocol text names.** The binary checks every case it computes (articles 0–5); article 6 (the extra panel) was not opened. All 48 matched Codex's S26 archive byte-for-byte (write frames, read frames, final frames, native scores).
7. n = 24 elections from 3 heldout articles, 6 names; one checkpoint; one template ("X carried the Y. What did X carry?"). Lexical rephrasings and the S21 TEST panel were not opened.

### Result
| Gate (pre-registered) | Bar | A1 |
|---|---|---|
| Strict heldout gold elections | PASS ≥ 20/24, KILL ≤ 16/24 | **24/24** (0 exchanged, 0 ties) |
| Order pairs gold in both fact orders | ≥ 10/12 | **12/12** |
| Exchanged-answer control within 2 of real | KILL if yes | no (0 vs 24) |
| **Verdict** | | **PASS** |

Smallest strict-heldout margin 1,038,230,611 of a maximum score of 17,179,869,184 (16 unit quaternions in Q15); smallest TRAIN margin 2,361,278,536. TRAIN under the same map (D4): 23/23 scored (the first stream question warms the mean and is not scored). No zero quaternion blocks.

### What it means
For identities the frozen checkpoint never trained on, the trunk state at the end of a name carries that name's identity, and a parameter-free integer read (16 unit quaternions per frame, bounded inner product, running-mean query) matches the question's name to the right fact in every case when given the name-end positions (superseded by A1b: without positions it does not hold) and in both fact orders. The binding Codex could not find at the read position exists at the actor-end frame on both sides. Per the ORDER, A2 is not run on this design: A1b was a KILL (see above); the L-008 pivot is that the identity is stored in frames but the name cannot be found in the question without a rule.

### Stage 2 (claude-488) was not slowed
Stage 2 log tok/s (cumulative over the stage): 4,941 at gstep 4966 and 4966 before the run; 4,941 at gstep 5066 (11:06 UTC), the first line after it. nvidia-smi before 100 % / 137 W / 4,710 MiB, after 100 % / 146 W / 4,710 MiB. The A1 run used 4 pinned cores at nice 10 for 3 s wall, 75 MB resident, 68 MB on Wick disk (build dir included). Readings in `a1/evidence/before-*.txt` and `after-tok.txt`.

# A0 (negatives first)

Source: Codex S58 receipts, `native-once.jsonl` of PR #4458 head `84cad9f65c08c12fc1191bff624014d6ce29602e`, sha256 `edd03b2b56c8ba522ba86fbb02da53624df7043f12e03ba425d282ad253668e6`. I ran no Codex code and no model. `decompose.py` reads the 176 same-passage `query_pair` rows; output in `decompose.out.csv`.

## Negatives
1. **Removing first-fact bias cannot fix identity-disjoint reads on this checkpoint.** Strict heldout, 12 pairs (24 elections): as-is 12/24 in all four arms; best single global offset 11 to 13/24; the per-passage ceiling (correct iff the binding contrast is positive) is 8 to 10/24, below chance. The binding contrast has the wrong sign in 7 to 8 of 12 passages.
2. **The bias swamps the signal.** Median position offset over median binding contrast: 29 to 41x on strict heldout, 9 to 12x on TRAIN, 19 to 28x on lexical heldout.
3. **Second-focused and combined training do not change this.** They lower the offset (36k vs 50k balanced; the zero arm is 34k with a ceiling of 10/24) and leave the strict-heldout ceiling at 8/24. The second_source and second_plus_readout_ordinary rows are identical in the receipt, so they may be one underlying result.

## Positives (weak)
- TRAIN and lexical-heldout passages keep a positive binding contrast in 18 to 20/24 and 24/32 elections at the ceiling, so the key/query geometry does carry a binding signal for seen identities.
- extra_identity8 reaches 8/8 at the ceiling, but that is 4 passages and one article; not a result.

## Caveats
One frozen checkpoint, one query position (the prediction query Codex logged), n = 12 per strict panel. The ceiling is an upper bound for any offset-style debias; it says nothing about a read that changes the query itself, which is what A1 tests.
