# claude-490 report — A1 and A0 (negatives first) [claude]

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

Smallest strict-heldout margin 1,038,230,611 of a maximum score of 17,179,869,184 (16 unit quaternions in Q15); smallest TRAIN margin 2,491,988,906. TRAIN under the same map (D4): 23/23 scored (the first stream question warms the mean and is not scored). No zero quaternion blocks.

### What it means
For identities the frozen checkpoint never trained on, the trunk state at the end of a name carries that name's identity, and a parameter-free integer read (16 unit quaternions per frame, bounded inner product, running-mean query) matches the question's name to the right fact in every case and in both fact orders. The binding Codex could not find at the read position exists at the actor-end frame on both sides. Per the ORDER, A2 (GPU, a hinge-trained read whose value keys carry the actor-end frame) now waits on Casey's agreement and on Stage 2 releasing the card.

### Stage 2 (claude-488) was not slowed
Stage 2 log tok/s (cumulative over the stage): 4,941 at gstep 4866 and 4966 before the run; 4,941 at gstep 5066 (11:06 UTC), the first line after it. nvidia-smi before 100 % / 137 W / 4,710 MiB, after 100 % / 146 W / 4,710 MiB. The A1 run used 4 pinned cores at nice 10 for 3 s wall, 75 MB resident, 68 MB on Wick disk (build dir included). Readings in `a1/evidence/before-*.txt` and `after-tok.txt`.

# A0 (negatives first)

Source: Codex S58 receipts, `native-once.jsonl` of PR #4458 head `84cad9f65c08c12fc1191bff624014d6ce29602e`, sha256 `edd03b2b56c8ba522ba86fbb02da53624df7043f12e03ba425d282ad253668e6`. I ran no Codex code and no model. `decompose.py` reads the 176 same-passage `query_pair` rows; output in `decompose.out.csv`.

## Negatives
1. **Removing first-fact bias cannot fix identity-disjoint reads on this checkpoint.** Strict heldout, 12 pairs (24 elections): as-is 12/24 in all four arms; best single global offset 11 to 13/24; the per-passage ceiling (correct iff the binding contrast is positive) is 8 to 10/24, below chance. The binding contrast has the wrong sign in 7 to 8 of 12 passages.
2. **The bias swamps the signal.** Median position offset over median binding contrast: 29 to 41x on strict heldout, 9 to 12x on TRAIN, 19 to 28x on lexical heldout.
3. **Second-focused and combined training do not change this.** They lower the offset (34k to 36k vs 50k balanced) but leave the strict-heldout ceiling at 8/24.

## Positives (weak)
- TRAIN and lexical-heldout passages keep a positive binding contrast in 18 to 20/24 and 24/32 elections at the ceiling, so the key/query geometry does carry a binding signal for seen identities.
- extra_identity8 reaches 8/8 at the ceiling, but that is 4 passages and one article; not a result.

## Caveats
One frozen checkpoint, one query position (the prediction query Codex logged), n = 12 per strict panel. The ceiling is an upper bound for any offset-style debias; it says nothing about a read that changes the query itself, which is what A1 tests.
