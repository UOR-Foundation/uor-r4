# A hundred turns: does a fact survive the conversation?

22 November 2026. Status: measured. Every earlier suite kept the dialogue under about forty turns. This
one states eight facts and three dated events, talks about something else for a hundred turns, and only
then asks.

The dialogue is trimmed to 3,000 characters, so by the end the model's own context holds none of the
statements. Whatever answers the questions is the store.

## Result

| run | hybrid | model alone | wall time | prompt at the last question |
|---|---|---|---|---|
| 123 turns | **12/12** | 2/12 | 64 s | 4,643 characters |
| repeat | **12/12** | 2/12 | 63 s | 4,643 characters |

The two control passes are the abstentions on things never stated. Ten of the twelve questions are
answered from a fact or an event stated a hundred turns earlier, and the prompt did not grow: it is the
same size at turn 123 as it was at turn 10, because the notes are ranked and capped and the history is
trimmed.

The one "miss" in the first run was my checker, not the model: it answered "1991-03-04" for a birthday
stated as "4 March 1991", and the check wanted the month name. The check now accepts a date in either
form, and it still rejects a wrong month.

## What this closes, and what it does not

It closes the question the bounded notes were built for: facts survive a conversation far longer than
the context window, the prompt stays flat, and the abstentions hold.

It does not test a conversation that changes its mind. Nothing here contradicts an earlier statement, so
the overwrite path (latest write wins) is only covered by the shorter stress suite. Nor does it test many
hundreds of stored facts *and* many turns together; the scaling suite covers two thousand facts over
thirty turns, and this covers a hundred turns with eleven facts. The combination is the next honest test.

## Reproduce

```bash
python3 scripts/general_longrun.py --filler 100 --out /tmp/opencode/longrun.json
```

The script reuses the agent's runner, so `--model` and `--no-thinking` work here too. Filler turns are
drawn from a fixed pool of twenty generic requests repeated five times; nothing is scored on them.
