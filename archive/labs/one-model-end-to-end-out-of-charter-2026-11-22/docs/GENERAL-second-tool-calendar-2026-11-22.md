# The second tool: an exact calendar, and whether the model picks the right store

22 November 2026. Status: working, measured. This is the generalization test the memory alone could
not give: with two stores, does the model choose correctly, and does a second store cost the first?

## What was added

| part | file | role |
|---|---|---|
| the store | `crates/uor-r4-integer/src/calendar.rs` | dated events, exact day / range / next queries |
| the tool | `crates/uor-r4-integer/src/bin/calendar.rs` | JSONL `add_event` / `list_events` / `next_event` / `cancel_event` |
| the agent | `scripts/general_agent.py` | one extraction call, then an action loop over both stores |
| the suite | `scripts/general_agent_eval.py` | mixed questions, and memory with and without the calendar |

Today is supplied by the caller (`--today`, and a `{"today":...}` line to the tool), never read from
the clock, so a run is reproducible. Dates are integer day counts from 1970, so ordering, ranges and
weekdays need no calendar library.

## The defect that shaped the design

Asked to turn "on Wednesday at 3pm" into a date on 22 November 2026, the model wrote **2026-11-26**.
The 26th is a Thursday; Wednesday is the 25th. The event was stored, and every later answer repeated
the wrong day with full confidence — a wrong date is worse than no date, because it looks
authoritative.

Date arithmetic is therefore not the model's job. The extractor now returns a **weekday name** when
the user named a day, and `Date::next_weekday` resolves it against today in the store. An absolute
date ("4 December") is a direct reading with no arithmetic and stays as `YYYY-MM-DD`. The tool
returns the resolved date with its weekday, so an error of this kind would be visible rather than
buried.

Facts got the same treatment in a smaller way: `4 March 1991` was being normalized to `1991-03-04`
and then refused by the word-level grounding guard. The guard now compares a date by its parts (day,
month, year) instead of its spelling, so a legitimate rewrite passes and a date the user never said
still fails.

## Results

Mixed suite: five facts, four dated events, fifteen unrelated turns, then ten questions — four for
memory, four for the calendar, two that neither store can answer.

| run | hybrid | model alone | routing (memory / calendar actions) |
|---|---|---|---|
| mixed | **10/10** | 2/10 | 5 / 4 |
| mixed, repeat | **10/10** | 2/10 | 5 / 4 |
| memory, calendar present | **6/6** | — | — |
| memory, calendar removed | **6/6** | — | — |

The control's two passes are the abstentions. The calendar answers were checked by date, so
"November 25, 2026, at 3:00 PM" and `2026-11-25` both count; the question asked for the day, not a
format.

The memory suite is identical with and without the calendar, so the second store takes nothing away
from the first. Before the routing rule was sharpened, the model asked "what have I got coming up?"
and searched memory four times instead of calling `next_event`; the rule now says which store owns
which question, and the run above is after that change.

## What this does and does not show

It shows the protocol generalizes past memory: two exact stores, one extraction call, one action
loop, and correct routing on ten questions without a router in front of the model. The model chooses
the store from the question; nothing maps "when" to the calendar.

It does not show the model can plan, or that the stores compose. There is no question yet whose
answer needs both stores together ("how long after the dentist is my review?"), and the calendar has
no recurrence: "every Monday" is one event, not a rule.

## A residual, and the guard that closed it

Asked on its own, "when is my car service?" with only a car MOT in the calendar abstained, three runs
of three. Asked after several scheduling questions, the same conversation answered **"Your car MOT is
on December 4"** -- a different event substituted for the one asked about. The prompt rule against
substitution reduced it but did not remove it; the effect is context, and a prompt cannot be relied on
against it.

The fix is in code. A question that contains a scheduling word ("when", "day", "coming", a weekday, a
month, "due") is checked against the vocabulary the stores actually hold -- every word of every
entity, relation, value and event title. If it names a thing no store has, the turn abstains before
the model is asked. Questions without a scheduling word are left alone, because an advisory question
("who do I call when the boiler breaks?") may legitimately reason across notes, and that case still
passes.

The exact failing conversation now abstains, and the suites are unchanged: mixed 10/10, memory 6/6
with and without the calendar.

## Composition: one answer that needs both stores

A question can need a fact and a date together, or arithmetic over two stored dates. The calendar now
computes a **span** exactly (`Calendar::span`, a signed day count between two dates), because the
model's own arithmetic is not reliable: asked the gap from the dentist to the MOT it said ten days,
and the true answer is nine.

| question | answer | needs |
|---|---|---|
| how many days after my dentist appointment is the team review? | 5 | both events, difference |
| how many days between the dentist appointment and the MOT? | 9 | both events, difference |
| what is my daughter's school, and when is the dentist appointment? | Northfield, 25 November | both stores |
| how many days from the MOT to 15 January? | 42 | a stored date, a stated date, difference |

**4/4, three runs of three; the model alone 0/4.** The cross-month question is the one that matters:
the model read "15 January" as 2026-12-15 until the year rule was stated, and once it called `span`
the answer was exact. Without the store it answered 41, then "the number of days..." — arithmetic in
prose is where this model fails.

Two schema defects of my own were behind the first bad readings, both worth recording because they
looked like model failures:

- `span` was added to the *write* schema and to the dispatch list only after the answer schema and
  the action set had been fixed separately — so for two runs the model could not emit it, and one run
  returned the raw JSON action as the answer.
- The per-turn instruction ("call span before answering") is needed because the general rule is
  followed about half the time; with it, three runs of three are exact.

## Recurrence

A weekly or daily rule is stored as a rule, not as a series of dated copies. `Repeat` is `Once`,
`Daily` or `Weekly`; the event keeps its first date and an occurrence is `(date - first) % period == 0`.
Every query expands inside the window it was asked about, so a daily rule that began in 2020 answers a
one-week question with seven entries and nothing more.

| question | answer |
|---|---|
| when is my next standup? ("every Monday at 9am", today Sunday 22 November) | Monday 23 November |
| what is on 30 November? | the standup (a Monday) |
| what is on 1 December? | no events (a Tuesday) |
| how many standups before 15 December? | 4 |

**4/4, three runs of three; the model alone 2/4** (its two passes are the "no events" answers).

Three defects were found and fixed on the way, and all three would have looked like model failures:

- **The extractor did the date arithmetic.** Told "every Monday", it answered **24 November**, a
  Tuesday. A weekday is a fixed vocabulary, so the agent now reads the weekday from the user's own
  words and ignores the model's computed date. The store resolves it against today.
- **The notes listed a repeating event once.** A weekly standup appeared only on its first date, so
  "what is on 30 November?" answered that nothing was scheduled. The notes now expand a thirty-day
  window.
- **Two store bugs the tests caught before any model saw them**: a one-off event repeated every day
  inside `range`, and a one-off whose time had passed today moved to tomorrow instead of dropping out
  of `next`.

Not supported: monthly and yearly rules, and exceptions ("not this week"). A monthly rule needs
month-length arithmetic, which is a different piece of code from a fixed day count.

216 library tests pass, twelve of them for the calendar.
