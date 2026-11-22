# Running it

22 November 2026. Status: usable from a terminal, with memory that survives a restart. This is the
first state that is not a lab harness.

## One command

```bash
scripts/assistant
```

It starts the agent against the model on `127.0.0.1:8088` and keeps the conversation's facts and
events in `~/.local/state/uor-assistant/`:

| file | contents |
|---|---|
| `memory.jsonl` | one fact per line: `entity`, `relation`, `value` |
| `calendar.jsonl` | one event per line: `title`, `date`, `time`, `repeat` |

Both are plain text, so a conversation can be read, copied, backed up or edited by hand. `/reset`
clears both.

```bash
scripts/assistant --state-dir ~/notes/work      # a different conversation
scripts/assistant --no-thinking                 # for a reasoning model such as the 35B
ASSISTANT_ENDPOINT=http://127.0.0.1:8090/v1 scripts/assistant   # another server
```

## What a restart looks like

```
$ scripts/assistant
> My landlord's number is 07700 900312.
Noted.
> My car MOT is due on 4 December.
Noted.
^D
$ scripts/assistant
> What is my landlord's number?
Your landlord's number is 07700 900312.
> When is the MOT due?
Your car MOT is due on 2026-12-04, all day.
```

Verified: the second process reads both files at start, and the answers come from them with no
dialogue history at all.

## What backs it

Both stores are Rust processes started with `--state PATH`, which load the file at start and rewrite
it after every write:

```
open-memory --state DIR/memory.jsonl     remember / recall / search / retrieve / recent / entities
calendar    --state DIR/calendar.jsonl   add_event / list_events / next_event / span / cancel_event
```

`OpenMemory::to_jsonl` / `load_jsonl` and `Calendar::to_jsonl` / `load_jsonl` are covered by tests,
including a damaged line being skipped rather than losing the store, and a repeating rule surviving
the round trip (the rule, not just its first date).

## What it is not

- **One conversation per state directory, one person.** No accounts, no separation between people,
  no concurrency. Two processes on one state directory would overwrite each other.
- **Plain text.** Facts such as passport numbers, codes and addresses sit unencrypted in your home
  directory. That is a deliberate trade for being able to read it; it is not a place for a secret you
  would not keep in a text file.
- **A local model.** It needs `llama-server` running with the 14B (see the language-upgrade note for
  the command). Without it the launcher fails with "no model endpoint".
- **Not a product.** There is no installer, no service, no UI beyond the terminal.

## Reproduce

```bash
# start the model (once)
cd /home/callard/local-ai
LD_LIBRARY_PATH=src/llama.cpp/build/bin ./src/llama.cpp/build/bin/llama-server \
  -m models/qwen2.5-14b-q4/qwen2.5-14b-instruct-q4_k_m-00001-of-00003.gguf \
  --host 127.0.0.1 --port 8088 -ngl 99 --ctx-size 8192 --threads 8 --alias qwen2.5-14b

# then, from the worktree
scripts/assistant --state-dir /tmp/my-assistant
```

222 library tests pass. The full suite on the shipped default: mixed 10/10, compose 4/4, recurrence
4/4, periodic 6/6, memory 6/6 with and without the calendar, contradiction 8/8 with no stale value, a
hundred turns 12/12.
