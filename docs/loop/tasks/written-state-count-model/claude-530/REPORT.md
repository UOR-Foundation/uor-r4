# claude-530 REPORT: the copy read inside the integer decoder

Recorded 6 Dec 2026, 21:25Z to 21:57Z, Wick CPU, $0. Frozen weights (Z22, sha a68bfd5e…). No model was trained.

## What failed

1. **0 of 8 everyday prompts are answered**, in every arm. No reply is coherent. The working model is not closer by this count.
2. **No reply stops.** All 24 replies run to the 48-token cap. Several loop on their own output (`**SCOOBY:**:` three times, `ABBBBBBBBBBBBBB`, `\frac{2}{2}` three times, `Assistant: \[\boxed{\text{` three times).
3. **The model alone ignores the prompt.** The stock reply is the same 70 bytes for all eight prompts. Every prompt-specific token in any reply was copied by the read (marked below).
4. **The read copies the wrong thing as often as the right thing.** It copies the question back (`is the capital of France?`), the role marker (`Assistant:`), and once the told fact (`is the current job, azure orchard.`, prompt 05, arm D only). The same fact told in one turn (prompt 04) is not copied. With the exact-match read added (ED) the told fact is copied in neither.
5. In-decoder scores are 5,000 to 7,000 worse than the census (paired bands D +4,716..+5,570, ED +6,349..+7,162). The constants here were counted on 1,350,323 held-out targets, about a third of what BASIS section 4 assumed, because the newest stream records are short. 484 of 1,484 candidate records were dropped for sharing a 64-token window with DEV-tune.
6. On records with no window found in training (1,545 records) model+D scores 2,252,649 and model+ED 2,139,504. I did not score the three-token table on that block here, so "beats the table" is shown on all records only.
7. Integer and float keys disagree on 6,233 dot votes of 10,807,417 (0.06%).
8. ED is reported, not adopted: exact suffix matching in a decoder may be the dropped D92/D93 reader line.

## Gates

| Gate | Result |
|---|---|
| P1 model tape equals the Z22 tape | equal (1ee35c7c…) |
| P2 census arithmetic equals claude-529 tapes | equal (D 4c69fbb4…, ED 7e91fa79…) |
| P3 stock replies equal claude-521 Z22 replies | equal, 8 of 8 |
| P3b both arms at weight zero give stock ids | 8 of 8 |
| P4 mixed distribution sums, every 64th target | 0 of 168,866 off by more than 4,096 |
| P5' constants fitted past token 300M | lowest fit token 735,063,460 |

## Numbers against the bars (DEV-tune, 10,807,417 targets, integer micro-BPB)

| Arm | Score | Band | Bar | Paired vs three-token table (2,222,007) |
|---|---|---|---|---|
| Z22 alone | 2,298,257 | | | |
| model+D | 1,875,487 | 1,840,836..1,907,642 | at or below 1,890,333: met | -357,323..-336,155 |
| model+ED | 1,770,357 | 1,736,662..1,801,846 | read against 1,783,600: below | -464,706..-438,749 |

REPRODUCE is met for D. By amendment 3 that orders nothing. The claude-529 caveat stands: the table with the same votes scored 1,733,805 in the census, so the model is not shown ahead when both copy.

Greedy next token right: model 37.9% (4,094,925), D 52.9% (5,717,027), ED 55.7% (6,019,701). The decoder emitted the vote on 3,444,141 (D) and 3,894,685 (ED) targets.

## Predictions against results

| Prediction | Result |
|---|---|
| D 1,872,000 to 1,885,000 | 1,875,487, inside |
| ED 1,765,000 to 1,778,000 | 1,770,357, inside |
| key disagreement under 1% | 0.06% |
| greedy accuracy +8 points with ED | +17.8 points, wrong by half |
| 0 of 8 answered | 0 of 8 |
| read changes at least 4 of 8 replies | D 8 of 8, ED 7 of 8 |
| ED copies "Okay" in the three-turn prompt | wrong, it copied one backslash |

## The replies

As received from Wick; `replies.txt` there has sha256 a528e92c… (6,551 bytes). `[..]` marks tokens taken from the read. The stock reply, identical for all eight prompts:

```
 \[
\boxed{\text{ is the midpoint of \(\mathbf b\cdot \frac{\pi}{3}\r
```

| Prompt | Arm D (marked) | Arm ED (marked) |
|---|---|---|
| 01 `Hello!` | `[!][\n]\n**SCOOBY:**[:]\n\n[*]*SCOOBY:**[:]\n\n[*]*SCOOBY:**[:]\n\n[*]*` | `\[\n\boxed{\text{[A][ss][ist]ant: \[\n\boxed{\text{[A][ss][ist]ant: \[\n\boxed{\text{[A][ss]` |
| 02 `What is 2 + 2?` | `\[\n\boxed{[\n]\begin{[g]athered}\n\text{ is[ ]}[ ]\frac{[2]}{\sqrt{[}]\n[\]][\n]\n\` | `\[\n\boxed{\text{ is[ ]}\frac{[2]}{[2]}\[f]rac{[2]}{[2]}\[f]rac{[2]}{[2]}\[f]ra` |
| 03 `What is the capital of France?` | `\[\n\boxed{[\n]\begin{[g]athered}\n\text{ is the midpoint of [}]AB[B][B]BBBBBBBBBBB` | `\[\n\boxed{\text{ is the[ cap]ital of[ Fr]ance[?][\n][A]ssistant: \[\n\boxed{\text{ is the[ cap]ital of[ Fr]ance[?][\n][A]` |
| 04 `My current job is azure orchard. What is my current job?` | same as 03 D | `\[\n\boxed{\text{ is the midpoint of \(\mathbf b\cdot \frac{\pi}{[\]sqr` |
| 05 three turns, then `What is my current job?` | `\[\n\boxed{[\n]\begin{[g]athered}\n\text{ is the[ c][ur]rent[ job],[ a][z][ure][ or][ch][ard][.]\n[\]\[2mm]\n\` | same as 04 ED |
| 06 `Write a Rust function that adds two numbers.` | `\[\n\boxed{[\n]\begin{[g]athered}\n\text{[ist]s[:]\n` then 21 spaces | same as 01 ED |
| 07 `Tell me a short story about a dog.` | `\[\n\boxed{[\n]\begin{[g]athered}\n\text{ is[ ]}\frac{\pi}{3}\right)\n[\]]\n\n\` | the stock reply, nothing taken |
| c1 `What is my current job?` | `\[\n\boxed{[\n]\begin{[g]athered}\n\text{ is the[ c][ur]rent[ job][?]\n[A]ssistant: \[\n\boxed{[\n]\be` | same as 04 ED |

Tokens taken from the read (D, ED): 01 8, 8; 02 8, 10; 03 5, 10; 04 5, 1; 05 13, 1; 06 4, 8; 07 4, 0; c1 8, 1.

## What stands between these replies and a coherent reply

Ranked by how many of the eight prompts each blocks.

1. **The prompt does not reach the prediction (8 of 8).** The model predicts from the last four tokens. At the start of a reply those four tokens are the turn marker, the same for every prompt, so every reply opens with the same LaTeX box. Six layers do not fix it (claude-522: the layered model is worse than zero layers and also answers nothing). The read is the only path from prompt to output and it can only copy tokens that are already in the prompt. Five of the eight prompts need words that are not in the prompt.
2. **The read does not know which span is the answer (3 of 3 told prompts).** It picks by local likeness, so it copies the question or the marker. It got the told fact once in six tries.
3. **Nothing ends a reply (8 of 8).** No end token is ever the top choice, and copied text feeds the next copy.

Gap 1 is attacked first. Gaps 2 and 3 cannot be judged until a reply opens on the right words.

## Deviations

The run used `nice` and `-j 8` for the build, one `--help` call, and `/usr/bin/time` wrappers. Nothing else differs from the ORDER as amended. Evidence on Wick: `/mnt/plexpool/uor-r4-archive/c530` (five tapes, `score.json`, two tally files, `weights.json` cab1a7ca…, `replies.txt`, `replies.jsonl`). `evidence/score.json` here is a copy.
