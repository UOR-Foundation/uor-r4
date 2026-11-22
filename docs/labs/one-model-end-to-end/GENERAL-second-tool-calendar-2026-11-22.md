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

## A residual, measured

Asked on its own, "when is my car service?" with only a car MOT in the calendar abstains, three runs
of three. Asked after several scheduling questions, the same conversation answers **"Your car MOT is
on December 4"** — a different event substituted for the one asked about. The identity rule in the
prompt reduces it but does not remove it, and the effect is context: the model stays in the mode the
last few turns set.

That is recorded rather than smoothed over: the suite does not contain such a run, so its 10/10 does
not cover this case. The durable fix is the same shape as the date fix — let the store decide whether
a question names an event, and abstain when no event title carries the words the question used —
rather than asking the prompt to be careful.

## Reproduce

```bash
cd .worktrees/codex-read-binding
CARGO_TARGET_DIR=local/probe-target cargo build --release --locked \
  -p uor-r4-integer --bin calendar --bin open-memory
CARGO_TARGET_DIR=local/probe-target cargo test --release --locked -p uor-r4-integer --lib calendar

# the two suites; each needs the 14B on 127.0.0.1:8088 and a fixed today
python3 scripts/general_agent_eval.py --suite mixed  --out /tmp/opencode/agent-mixed.json
python3 scripts/general_agent_eval.py --suite memory --out /tmp/opencode/agent-memory.json

# one conversation, both tools, printed plainly
python3 scripts/general_agent.py --today 2026-11-22 --json < example-agent.txt
```

Eight `calendar` tests cover impossible dates and times, weekday resolution and the round trip
through the day count, ordering within a day, the next event after a time, inclusive ranges, and
stable ids under cancelling. 212 library tests pass.
