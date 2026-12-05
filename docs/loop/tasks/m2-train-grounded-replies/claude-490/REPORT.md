# claude-490 report — A0 (negatives first)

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
