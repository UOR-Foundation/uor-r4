# At scale: two thousand facts and a hundred turns together

22 November 2026. Status: measured. Two earlier tests were run separately — two thousand facts over
thirty turns, and a hundred turns over eleven facts. This runs both at once, which is where the
interaction lives.

## Result

Two thousand unrelated facts are loaded before the conversation. Then eight facts and three dated
events are stated, a hundred unrelated turns pass, and twelve questions are asked. Dialogue is trimmed
to 3,000 characters.

| run | hybrid | model alone | time | prompt at the last question |
|---|---|---|---|---|
| 1 | **12/12** | 2/12 | 63 s | 4,673 chars |
| 2 | **12/12** | 2/12 | 63 s | 4,673 chars |
| 3 | **12/12** | 2/12 | 63 s | 4,673 chars |

The prompt is the same size at turn 123 with two thousand facts in the store as it was with eleven, so
the ranking plus the eight-fact cap is doing what it was built to do.

## Three defects this test found

The first reading was **10/12**, and the two misses were a real bug in the store:

- **Retrieval compared substrings, not words.** The question "what is my landlord's number?" contains
  `landlord's` with an apostrophe, which never matched the stored word `landlord`. What did match was
  `is`, as a substring of `anaesthetist` — so the eight-fact budget filled with eight anaesthetists and
  the landlord's number was never in front of the model. Words are now split on punctuation and
  compared whole, and a word in most of the store carries no weight. A regression test stores forty
  anaesthetists and one landlord, and requires the landlord to come first.
- **A tool loop could fail the turn.** In one run the model asked for the same thing four times, spent
  the budget, and the turn ended with "I couldn't complete that with the stores" — for six questions.
  Exhaustion now answers once from the notes instead of failing, which is what the loop was trying to
  do.
- **A correct tool result was ignored.** Asked "what is on 4 December?", the model called
  `list_events`, was handed the car MOT on that date, and answered "no events scheduled" — in two runs
  of three, after four identical calls. A question that names a date is exact, so the agent now states
  that day's events in the notes ("On 2026-12-04 the calendar holds: car MOT at all day"). Three runs
  of three then passed.

The second and third are the same lesson as the calendar substitution: when the model and the data
disagree, the data should be put in front of it as a statement, not left to be read out of a list.

## Regression check

| suite | before | after |
|---|---|---|
| mixed / compose / recurrence | 10/10, 4/4, 4/4 | 10/10, 4/4, 4/4 |
| memory with/without calendar | 6/6, 6/6 | 6/6, 6/6 |
| memory eval / stress / paraphrase | 9/9, 8/8, 7/7 | 9/9, 8/8, 7/7 |
| 2 000 facts, bounded notes | 9/9 | 9/9 (whole store still 0/9) |

## Still not covered

- **Contradiction at length.** The overwrite path is only exercised by the short stress suite; nothing
  here changes its mind after a hundred turns.
- **Monthly and yearly rules** in the calendar, and per-occurrence exceptions.
- **Semantic retrieval.** Ranking is lexical, so a question sharing no word with a stored fact depends
  on the recency buffer and the model's inference. The boiler-to-landlord case works; that is one case.

## Reproduce

```bash
python3 scripts/general_longrun.py --filler 100 --seed-facts 2000 --out /tmp/opencode/at-scale.json
```

Thirteen `open_memory` tests now cover the store, including the whole-word/apostrophe case; 217
library tests pass.
