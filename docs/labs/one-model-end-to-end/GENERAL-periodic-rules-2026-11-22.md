# Periodic rules: monthly and yearly

22 November 2026. Status: measured. A weekly rule was added earlier; this adds the two that cannot be
counted in days.

## What the store does

`Repeat` is now `Once`, `Daily`, `Weekly`, `Monthly`, `Yearly`. Daily and weekly step by a fixed number
of days; monthly and yearly are walked by month and by year, because a month is 28 to 31 days and a
year 365 or 366.

- A monthly rule **keeps the day it was given**: the 31st happens in January, March, May and not in
  February. It does not slide to the 28th, which would silently change the rent date.
- A yearly rule keeps month and day, so 29 February happens only in leap years.
- The **store** resolves the first occurrence, not the model: `day_of_month` ("the 15th of every
  month", asked on 22 November, is 15 December) and `month_day` ("every 4 March" is 4 March 2027).
  This is the same decision as weekdays, and for the same reason: asked to do the arithmetic, the
  model put a Wednesday on the Thursday.

| question | answer |
|---|---|
| when is my rent due next? (15th monthly, today 22 Nov) | 15 December |
| what is on 15 January? | rent |
| what is on 15 February? | rent, and the weekly standup |
| when does my insurance renew? (4 March yearly) | 4 March |
| what is on 1 March 2027? | the standup (a Monday) |
| what is on 2 March 2027? | nothing |

**6/6, three runs of three; the model alone 0/6.**

## Four defects found on the way

- **Title grounding was too literal.** The extractor wrote "car insurance renewal" for "insurance
  renews"; the word `renewal` is not in the message, so the write was refused and the event lost.
  Titles (and the scheduling guard's vocabulary) now compare **stems**, so `renew`/`renews`/`renewal`
  are one word. A title still has to come from the message.
- **An empty field looked present.** The tool treated `"day_of_month": ""` as a supplied day and
  refused the yearly event. Empty strings are now absent.
- **The extractor filled both date fields.** It sent `day_of_month` and `month_day` together; the
  agent now passes only the field the chosen rule uses.
- **A reschedule titled slightly differently left the old event.** "Actually the dentist is now on
  Thursday" came back as `dentist` instead of `dentist appointment`, so the title match failed and the
  old appointment answered. During a correction, one existing event sharing a word is now the event
  being moved.

## What is not implemented

- **Rules relative to the month** ("the last Friday", "the first Monday"), which need a different walk
  than "same day of the month".
- **Per-occurrence exceptions** ("not this week", "skip December").
- A rule that starts in the past and asks for a date before its first occurrence still returns nothing,
  which is correct but worth stating.

## Reproduce

```bash
python3 scripts/general_agent_eval.py --suite periodic --out /tmp/opencode/periodic.json
python3 scripts/general_contradiction.py --filler 100
```

Regression: mixed 10/10, compose 4/4, recurrence 4/4, periodic 6/6, memory 6/6 both ways, eval 9/9,
paraphrase 7/7, contradiction 8/8 with no stale value. 220 library tests pass, fifteen for the
calendar.
