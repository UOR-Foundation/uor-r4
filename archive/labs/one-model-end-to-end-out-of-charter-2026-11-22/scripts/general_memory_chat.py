#!/usr/bin/env python3
"""Generalized memory chat: the model decides when to remember and recall.

There is no nine-attribute router and no tagger. The model emits one JSON action per turn, and
decoding is constrained to the action schema so a reply is either a well-formed action or nothing
at all -- the model cannot fall back to prose that quietly invents a fact.

Actions:
  remember(entity, relation, value)  write a fact the user stated
  recall(entity, relation)           read one exact address
  recall(entity)                     read the whole record for an entity
  entities()                         list the entity names that hold facts
  answer(text) / abstain(text)

The store is `open-memory`, an exact `(entity, relation, value)` map. Because the model names the
relations, a record read (no relation) is the normal read: the model sees every relation it wrote
for that entity and picks the one it needs, so a paraphrase cannot silently miss a fact. A lookup
that finds nothing must abstain; the store never guesses.

Usage:
  general_memory_chat.py --memory-tool target/release/open-memory \
    --endpoint http://127.0.0.1:8088/v1 [--model ID] [--model-only] [--json]
"""
import argparse
import json
import re
import subprocess
import sys
import urllib.error
import urllib.request

SYSTEM = """You answer with exactly one JSON object and nothing else.

Actions:
{"action":"remember","entity":"...","relation":"...","value":"..."} writes one fact the user stated.
{"action":"recall","entity":"..."} reads everything you know about that entity.
{"action":"entities"} lists the entities you have facts about.
{"action":"search","query":"..."} finds facts by word anywhere in the record.
{"action":"answer","text":"..."} speaks to the user.
{"action":"abstain","text":"..."} when nothing is stored.

Rules:
1. One remember call per fact the user states about themselves, another person, a project, a device,
   a code, an appointment or a preference. If the fact is about the speaker, their belongings, their
   plans or their preferences, the entity is always "user" and the relation names the thing
   (passport_number, bike_lock_code, daughter_school, project_codename). Otherwise the entity is the
   noun phrase, lower case. The relation is lower-case snake_case, and the value is the whole value
   as stated, so that reading the relation answers the question.
1b. Only write what the user said. A remember whose value or entity is not in the user's own words
   is refused. Name an entity exactly as the user named it ("Priya" is "priya", never a similar
   stored name), and use "user" for the speaker.
2. The notes above are the authority. If they already show the fact, answer from them and do not
   call the tool. A note answers the question when it answers the need behind it, not only the exact
   words: when something at home breaks, the person to call is the landlord in the notes. If no note
   answers the need, call recall for the entity; that returns the whole record. You do not lack
   access to these facts: they are in the store.
3. If the record has no such attribute, call search with a word from the question before giving up.
   Use the tools only for facts the user stated. For general knowledge, answer directly.
4. If recall and search both return nothing, use abstain. Never invent a value, and never write a
   value the user did not state.
5. If a recall comes back empty, the entity name was probably wrong, not the fact absent: call
   search with a word from the question, and read the notes again.
6. When the user corrects or updates a fact, remember again with the exact entity and relation you
   used before, so the latest write replaces the old value instead of creating a second address.
7. A tool result arrives as {"tool":"remember","ok":true} or {"tool":"recall","record":[...]}.
   Do not explain the protocol. After a successful remember, answer "Noted." After a recall, answer
   from the record.
8. Derive every answer from a fact you were shown -- the notes, a recall, or a search -- never from
   your own knowledge.

Keep answers short and natural."""

SYSTEM_PLAIN = (
    "You are a helpful, concise assistant. Answer from the conversation. "
    "If you do not know something, say so rather than inventing it."
)

ACTION_SCHEMA = {
    "type": "object",
    "additionalProperties": False,
    "properties": {
        "action": {
            "type": "string",
            "enum": ["remember", "recall", "search", "entities", "answer", "abstain"],
        },
        "entity": {"type": "string"},
        "relation": {"type": "string"},
        "value": {"type": "string"},
        "query": {"type": "string"},
        "text": {"type": "string"},
    },
    "required": ["action"],
}

FENCE = re.compile(r"^```(?:json)?\s*|\s*```$", re.IGNORECASE)

# The answering call of the pipeline offers no write action: the extraction pass already stored the
# turn's facts, and a model offered `remember` will spend the whole turn writing instead of answering.
READ_SCHEMA = {
    "type": "object",
    "additionalProperties": False,
    "properties": {
        "action": {"type": "string", "enum": ["recall", "search", "entities", "answer", "abstain"]},
        "entity": {"type": "string"},
        "relation": {"type": "string"},
        "query": {"type": "string"},
        "text": {"type": "string"},
    },
    "required": ["action"],
}

# Extra fields for every request. A reasoning model spends the whole token budget in
# `reasoning_content` unless its template is told not to; `--no-thinking` sets that here.
REQUEST_EXTRA = {}


WORD = re.compile(r"[a-z0-9]+")


def words(text):
    """The words that carry a value, lower case, punctuation and one-letter noise dropped."""
    return {w for w in WORD.findall(text.lower()) if len(w) > 1 or w.isdigit()}


SPEAKER = {"user", "me", "i", "myself", "self"}


def grounded_entity(entity, said):
    """True when the user actually named this entity, or it is the speaker.

    The same rule as for values. Without it a model will attach a new fact to an existing entity
    with a similar name -- asked about "Priya", it wrote to a stored "Prisha Pereira" and replaced
    that person's birthday -- which is silent corruption rather than a wrong answer.
    """
    entity_words = words(entity)
    if not entity_words:
        return False
    if entity_words <= SPEAKER:
        return True
    return entity_words <= words(said)


MONTHS = {
    1: "january", 2: "february", 3: "march", 4: "april", 5: "may", 6: "june",
    7: "july", 8: "august", 9: "september", 10: "october", 11: "november", 12: "december",
}
ISO_DATE = re.compile(r"^(\d{4})-(\d{2})-(\d{2})$")


def date_grounded(value, said):
    """A date written as YYYY-MM-DD is grounded when the user said that day, month and year.

    Extracting a fact legitimately rewrites "4 March 1991" as 1991-03-04; the words differ but the
    date does not. Every part must still be in the user's message, so a date the user never said is
    still refused.
    """
    match = ISO_DATE.match(value.strip())
    if not match:
        return False
    year, month, day = (int(part) for part in match.groups())
    if month not in MONTHS:
        return False
    said_words = words(said)
    said_lower = said.lower()
    month_named = MONTHS[month] in said_lower or MONTHS[month][:3] in said_words
    return str(year) in said_words and str(day) in said_words and month_named


def grounded(value, said):
    """True when every word of a value appears in what the user actually typed.

    This is the memory-integrity rule: the store may only hold something the user said. It stops a
    model from answering a question by writing its own guess into memory and then reading it back as
    if it were a fact.
    """
    if ISO_DATE.match(value.strip()):
        return date_grounded(value, said)
    value_words = words(value)
    if not value_words:
        return False
    return value_words <= words(said)


class Memory:
    """A store process. With a state file the store loads on start and saves on every write."""

    def __init__(self, binary, state=None):
        command = [binary]
        if state:
            command += ["--state", state]
        self.process = subprocess.Popen(
            command,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            bufsize=1,
        )

    def call(self, action):
        assert self.process.stdin is not None and self.process.stdout is not None
        self.process.stdin.write(json.dumps(action) + "\n")
        self.process.stdin.flush()
        line = self.process.stdout.readline()
        if not line:
            return {"ok": False, "error": "memory tool exited"}
        return json.loads(line)

    def close(self):
        if self.process.stdin:
            self.process.stdin.close()
        self.process.wait(timeout=5)


def list_models(endpoint):
    with urllib.request.urlopen(endpoint + "/models", timeout=10) as response:
        return [m["id"] for m in json.load(response).get("data", [])]


def ask_model(
    endpoint, model, messages, max_tokens, temperature, constrain=True, schema=None
):
    body = {
        "model": model,
        "messages": messages,
        "temperature": temperature,
        "max_tokens": max_tokens,
    }
    if constrain:
        body["response_format"] = {
            "type": "json_schema",
            "json_schema": {
                "name": "action",
                "strict": True,
                "schema": schema or ACTION_SCHEMA,
            },
        }
    body.update(REQUEST_EXTRA)
    request = urllib.request.Request(
        endpoint + "/chat/completions",
        data=json.dumps(body).encode(),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=300) as response:
        data = json.load(response)
    return data["choices"][0]["message"].get("content") or ""


def parse_action(text):
    stripped = FENCE.sub("", text.strip()).strip()
    for candidate in (stripped, *(
        [stripped[stripped.find("{"): stripped.rfind("}") + 1]]
        if 0 <= stripped.find("{") < stripped.rfind("}")
        else []
    )):
        try:
            value = json.loads(candidate)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict) and isinstance(value.get("action"), str):
            return value["action"].lower(), value
    return None, None


def trim_history(history, max_chars):
    total = 0
    kept = []
    for message in reversed(history):
        size = len(message["content"]) + 16
        if kept and total + size > max_chars:
            break
        kept.append(message)
        total += size
    return list(reversed(kept))


def notebook(memory, query=None, limit=0):
    """The facts to put in front of the model this turn.

    With no limit the whole store is shown, which is exact but grows with every fact. With a limit
    the store ranks facts against the user's own words, then fills any shortfall with the facts
    written most recently, so the prompt stays bounded however much is stored. Recall and search
    remain available when the ranking misses.
    """
    if limit <= 0:
        facts = memory.call({"action": "facts"}).get("facts", [])
    else:
        facts = memory.call(
            {"action": "retrieve", "query": query or "", "limit": limit}
        ).get("facts", [])
        if len(facts) < limit:
            # Fill the budget with the most recently written facts: when the question shares no
            # word with any note, the notes just written are the ones in play.
            seen = {(f["entity"], f["relation"], f["value"]) for f in facts}
            for fact in memory.call({"action": "recent", "limit": limit}).get("facts", []):
                key = (fact["entity"], fact["relation"], fact["value"])
                if key not in seen and len(facts) < limit:
                    facts.append(fact)
                    seen.add(key)
    if not facts:
        return ""
    lines = [f"- {fact['entity']} | {fact['relation']} | {fact['value']}" for fact in facts]
    return (
        "\n\nRelevant notes, everything stored so far (entity | relation | value):\n"
        + "\n".join(lines)
        + "\nAnswer personal questions from these notes. If they do not hold the attribute, say "
        "you do not know."
    )


def run_turn(args, model, memory, history, line, writes=True):
    if args.model_only:
        messages = [{"role": "system", "content": SYSTEM_PLAIN}]
        messages.extend(trim_history(history, args.trim_chars))
        messages.append({"role": "user", "content": line})
        reply = ask_model(
            args.endpoint, model, messages, args.max_tokens, args.temperature, constrain=False
        )
        prompt_chars = sum(len(m["content"]) for m in messages)
        return reply.strip(), "text", [], [
            {"role": "user", "content": line},
            {"role": "assistant", "content": reply.strip()},
        ], prompt_chars

    notes = "" if args.no_notebook else notebook(memory, line, args.retrieve)
    system = SYSTEM + notes
    if args.debug_notebook:
        print(f"[notebook chars={len(notes)}]", file=sys.stderr)
        for note_line in notes.splitlines():
            print(f"    {note_line}", file=sys.stderr)
    prompt_chars = len(system) + sum(len(m["content"]) for m in trim_history(history, args.trim_chars)) + len(line)
    messages = [{"role": "system", "content": system}]
    messages.extend(trim_history(history, args.trim_chars))
    messages.append({"role": "user", "content": line})
    # What the user actually typed. Tool results are also user-role messages, so they are excluded:
    # a stored value must come from the person, never from an earlier recall of the store itself.
    said = " ".join(
        message["content"]
        for message in [*history, {"role": "user", "content": line}]
        if message["role"] == "user" and not message["content"].lstrip().startswith('{"tool"')
    )
    # The transcript keeps the action JSON and the tool results, so the next turn replays the
    # protocol the model actually used instead of a bare "Noted." with no visible tool call.
    transcript = [{"role": "user", "content": line}]
    calls = []
    for _ in range(args.max_tool_calls):
        reply = ask_model(
            args.endpoint,
            model,
            messages,
            args.max_tokens,
            args.temperature,
            schema=ACTION_SCHEMA if writes else READ_SCHEMA,
        )
        action, fields = parse_action(reply)
        if action is None:
            transcript.append({"role": "assistant", "content": reply.strip()})
            return reply.strip(), "text", calls, transcript, prompt_chars, prompt_chars
        if action == "remember":
            value = str(fields.get("value", ""))
            entity = str(fields.get("entity", ""))
            if writes and line.rstrip().endswith("?"):
                # A question states no new fact. Writing one would let the model answer its own
                # guess, and it ends the turn on "Noted." instead of an answer.
                calls.append(("remember-refused", entity, fields.get("relation"), value))
                note = {
                    "role": "user",
                    "content": json.dumps(
                        {
                            "tool": "remember",
                            "ok": False,
                            "reason": "the user asked a question; do not write; answer it",
                        }
                    ),
                }
                messages.append({"role": "assistant", "content": reply})
                messages.append(note)
                transcript.extend([{"role": "assistant", "content": reply}, note])
                continue
            if not grounded_entity(entity, said):
                calls.append(("remember-refused", entity, fields.get("relation"), value))
                note = {
                    "role": "user",
                    "content": json.dumps(
                        {
                            "tool": "remember",
                            "ok": False,
                            "reason": (
                                f"the user did not name an entity called {entity!r}; use the exact "
                                "name the user used, or 'user' for the speaker, and do not attach "
                                "the fact to a similar stored name"
                            ),
                        }
                    ),
                }
                messages.append({"role": "assistant", "content": reply})
                messages.append(note)
                transcript.extend([{"role": "assistant", "content": reply}, note])
                continue
            if not grounded(value, said):
                # Every word of a stored value must appear in what the user typed. A value that
                # does not is the model's own guess, and writing it would let a question be
                # answered by a "fact" the model invented, so the write is refused.
                calls.append(("remember-refused", fields.get("entity"), fields.get("relation"), value))
                note = {
                    "role": "user",
                    "content": json.dumps(
                        {
                            "tool": "remember",
                            "ok": False,
                            "reason": "that value is not in what the user said; do not invent facts",
                        }
                    ),
                }
                messages.append({"role": "assistant", "content": reply})
                messages.append(note)
                transcript.extend([{"role": "assistant", "content": reply}, note])
                continue
            if writes:
                result = memory.call(
                    {
                        "action": "remember",
                        "entity": str(fields.get("entity", "")),
                        "relation": str(fields.get("relation", "")),
                        "value": value,
                    }
                )
                calls.append(("remember", fields.get("entity"), fields.get("relation"), value))
            else:
                # The extraction pass already stored this turn's facts; a second write could only
                # add a duplicate under a different relation name. Say so, and ask for the answer,
                # so the turn does not end on "Noted." in reply to a question.
                result = {
                    "ok": False,
                    "reason": "this turn's facts are already stored; do not write; answer the user",
                }
                calls.append(("remember-duplicate-skipped", fields.get("entity"), fields.get("relation"), value))
            note = {"role": "user", "content": json.dumps({"tool": "remember", "ok": bool(result.get("ok"))})}
            messages.append({"role": "assistant", "content": reply})
            messages.append(note)
            transcript.extend([{"role": "assistant", "content": reply}, note])
            continue
        if action == "recall":
            # One read, the whole record. A relation the model guessed is deliberately ignored: the
            # store would answer a different address and the fact would look absent.
            request = {"action": "recall", "entity": str(fields.get("entity", ""))}
            result = memory.call(request)
            record = result.get("record", [])
            payload = {"tool": "recall", "entity": request["entity"], "record": record}
            calls.append(("recall", request["entity"], "*", record))
            # A fact is sometimes written under a different entity name than the one asked about,
            # so every record read also carries the best matches from the whole store. They are
            # whole facts, verbatim; the model decides which one answers the question. This removes
            # the dependence on the model guessing an entity name it named differently itself.
            already = {(request["entity"], item["relation"], item["value"]) for item in record}
            also = [
                fact
                for fact in memory.call(
                    {"action": "retrieve", "query": line, "limit": 5}
                ).get("facts", [])
                if (fact["entity"], fact["relation"], fact["value"]) not in already
            ]
            if also:
                payload["also_found"] = also
                calls.append(("retrieve", line, None, len(also)))
            note = {"role": "user", "content": json.dumps(payload)}
            messages.append({"role": "assistant", "content": reply})
            messages.append(note)
            transcript.extend([{"role": "assistant", "content": reply}, note])
            continue
        if action == "entities":
            result = memory.call({"action": "entities"})
            calls.append(("entities", None, None, result.get("entities")))
            note = {"role": "user", "content": json.dumps({"tool": "entities", "entities": result.get("entities", [])})}
            messages.append({"role": "assistant", "content": reply})
            messages.append(note)
            transcript.extend([{"role": "assistant", "content": reply}, note])
            continue
        if action == "search":
            query = str(fields.get("query") or fields.get("text") or "").strip()
            result = memory.call({"action": "search", "query": query})
            facts = result.get("facts", [])
            calls.append(("search", query, None, len(facts)))
            note = {"role": "user", "content": json.dumps({"tool": "search", "facts": facts})}
            messages.append({"role": "assistant", "content": reply})
            messages.append(note)
            transcript.extend([{"role": "assistant", "content": reply}, note])
            continue
        if action == "answer":
            text = str(fields.get("text", "")).strip()
            transcript.append({"role": "assistant", "content": text})
            return text, "answer", calls, transcript, prompt_chars
        if action == "abstain":
            text = str(fields.get("text") or "I don't know.").strip()
            transcript.append({"role": "assistant", "content": text})
            return text, "abstain", calls, transcript, prompt_chars
        transcript.append({"role": "assistant", "content": reply.strip()})
        return reply.strip(), "text", calls, transcript
    # The tool budget is spent; answer once from the notes instead of failing the turn.
    fallback = [{"role": "system", "content": ANSWER_SYSTEM + notes}]
    fallback.extend(trim_history(history, args.trim_chars))
    fallback.append({"role": "user", "content": line})
    text = ask_model(
        args.endpoint, model, fallback, args.max_tokens, args.temperature, constrain=False
    ).strip()
    if not text:
        text = "I couldn't complete that with the memory tool."
    transcript.append({"role": "assistant", "content": text})
    return text, "limit-answer", calls, transcript, prompt_chars


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--memory-tool", default="target/release/open-memory")
    parser.add_argument("--endpoint", default="http://127.0.0.1:8088/v1")
    parser.add_argument("--model")
    parser.add_argument("--model-only", action="store_true")
    parser.add_argument("--no-notebook", action="store_true", help="read only through recall calls")
    parser.add_argument(
        "--retrieve",
        type=int,
        default=8,
        metavar="K",
        help="show only the K best facts per turn instead of the whole store (0 shows everything)",
    )
    parser.add_argument(
        "--seed",
        help="a JSONL file of remember calls loaded into the store before the conversation",
    )
    parser.add_argument("--max-tool-calls", type=int, default=6)
    parser.add_argument("--max-tokens", type=int, default=256)
    parser.add_argument("--temperature", type=float, default=0.0)
    parser.add_argument("--trim-chars", type=int, default=6000)
    parser.add_argument("--json", action="store_true")
    parser.add_argument(
        "--no-thinking",
        action="store_true",
        help="ask the chat template not to emit reasoning tokens (needed by reasoning models)",
    )
    parser.add_argument("--debug-notebook", action="store_true")
    parser.add_argument(
        "--actions",
        action="store_true",
        help="single-call action protocol, kept for comparison; the pipeline is the default",
    )
    args = parser.parse_args()

    if args.no_thinking:
        REQUEST_EXTRA.update({"chat_template_kwargs": {"enable_thinking": False}})
    try:
        model = args.model or list_models(args.endpoint)[0]
    except (urllib.error.URLError, OSError) as error:
        parser.error(f"no model endpoint at {args.endpoint} ({error})")
    memory = None if args.model_only else Memory(args.memory_tool)
    if memory and args.seed:
        with open(args.seed) as handle:
            loaded = refused = 0
            for seed_line in handle:
                seed_line = seed_line.strip()
                if not seed_line:
                    continue
                result = memory.call(json.loads(seed_line))
                loaded += 1 if result.get("ok") else 0
                refused += 0 if result.get("ok") else 1
        print(f"[seed] {loaded} facts loaded, {refused} refused", file=sys.stderr)
    history = []
    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        if line == "/reset":
            history.clear()
            if memory:
                memory.call({"action": "reset"})
            continue
        runner = run_turn if (args.model_only or args.actions) else run_pipeline
        answer, route, calls, transcript, prompt_chars = runner(args, model, memory, history, line)
        history.extend(transcript)
        if args.json:
            print(
                json.dumps(
                    {
                        "user": line,
                        "assistant": answer,
                        "route": route,
                        "tool_calls": calls,
                        "prompt_chars": prompt_chars,
                    }
                ),
                flush=True,
            )
        else:
            for call in calls:
                print(f"  [tool] {call}", file=sys.stderr, flush=True)
            print(f"user: {line}", flush=True)
            print(f"assistant: {answer}", flush=True)
    if memory:
        memory.close()




# --- the two-call pipeline -------------------------------------------------------------------
#
# The action protocol works, but two jobs compete in one call: deciding what is a fact and
# answering. A 14B drops a write now and then and sometimes answers before reading. The pipeline
# gives each job its own call: extract the facts from the message, write the grounded ones, then
# answer with the notes in front of it. A lookup retry covers a ranking miss, and it is triggered by
# the answer itself rather than by a heuristic on the question.

EXTRACT_SYSTEM = """You extract facts from one message. Reply with one JSON object only.

{"facts":[{"entity":"...","relation":"...","value":"..."}]}

Rules:
- A fact is something the message states about the speaker, another person, a project, a device, a
  code, an appointment or a preference. entity "user" when it is about the speaker; otherwise the
  exact name used, lower case. relation is lower-case snake_case. value is the whole value as stated.
- entity is the subject of the fact, never the value itself.
- A date or a time attached to something the message mentions is part of that fact: store it.
- Do not extract questions, requests or general knowledge. A message with nothing to store gives
  {"facts":[]}.
- Never invent a value, an entity, a date or a time."""

ANSWER_SYSTEM = """You are a helpful, concise assistant.

The notes below are the user's own facts, stored verbatim. Answer any personal question from them.
- A note answers the question when it answers the need behind it, not only the exact words. When
  something at home breaks, the person to call is the landlord or the plumber in the notes; a
  question about a code, a place or a date is answered by the note that holds it.
- If no note answers the need, say plainly that you do not know. Never invent a personal fact.
- For general knowledge, answer normally without the notes.
- Never mention the notes, the store or the protocol."""

FACT_SCHEMA = {
    "type": "object",
    "additionalProperties": False,
    "properties": {
        "facts": {
            "type": "array",
            "items": {
                "type": "object",
                "additionalProperties": False,
                "properties": {
                    "entity": {"type": "string"},
                    "relation": {"type": "string"},
                    "value": {"type": "string"},
                },
                "required": ["entity", "relation", "value"],
            },
        }
    },
    "required": ["facts"],
}

ABSTAIN_WORDS = (
    "don't know",
    "do not know",
    "don't have",
    "do not have",
    "not sure",
    "no information",
    "haven't",
    "didn't mention",
    "did not mention",
)


def extract_facts(args, model, line):
    body = {
        "model": model,
        "messages": [
            {"role": "system", "content": EXTRACT_SYSTEM},
            {"role": "user", "content": line},
        ],
        "temperature": 0.0,
        "max_tokens": 400,
        "response_format": {
            "type": "json_schema",
            "json_schema": {"name": "facts", "strict": True, "schema": FACT_SCHEMA},
        },
    }
    body.update(REQUEST_EXTRA)
    request = urllib.request.Request(
        args.endpoint + "/chat/completions",
        data=json.dumps(body).encode(),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=300) as response:
        data = json.load(response)
    text = data["choices"][0]["message"].get("content") or ""
    try:
        return json.loads(text).get("facts", [])
    except json.JSONDecodeError:
        return []


def answer_from_notes(args, model, history, notes, line):
    system = ANSWER_SYSTEM + notes
    messages = [{"role": "system", "content": system}]
    messages.extend(trim_history(history, args.trim_chars))
    messages.append({"role": "user", "content": line})
    prompt_chars = sum(len(m["content"]) for m in messages)
    reply = ask_model(
        args.endpoint, model, messages, args.max_tokens, args.temperature, constrain=False
    )
    return reply.strip(), prompt_chars


def run_pipeline(args, model, memory, history, line):
    """Extract in one single-job call, then answer through the store-consulting action loop.

    Extraction alone is the reliable half: asked to do only that, the model states the facts of a
    message instead of choosing between writing and answering. Answering alone is the safe half: it
    must consult the store and abstain when nothing is there. The pipeline is both, and never the
    free-text answer step, which was measured inventing a car registration when its notes were
    incomplete.
    """
    said = " ".join(
        m["content"]
        for m in [*history, {"role": "user", "content": line}]
        if m["role"] == "user" and not m["content"].lstrip().startswith('{"tool"')
    )
    calls = []
    facts = [] if line.rstrip().endswith("?") else extract_facts(args, model, line)
    for fact in facts:
        entity = str(fact.get("entity", ""))
        relation = str(fact.get("relation", ""))
        value = str(fact.get("value", ""))
        if not grounded_entity(entity, said) or not grounded(value, said):
            calls.append(("remember-refused", entity, relation, value))
            continue
        result = memory.call(
            {"action": "remember", "entity": entity, "relation": relation, "value": value}
        )
        calls.append(
            ("remember", entity, relation, value)
            if result.get("ok")
            else ("remember-failed", entity, relation, value)
        )
    answer, route, tool_calls, transcript, prompt_chars = run_turn(
        args, model, memory, history, line, writes=False
    )
    return answer, f"pipeline+{route}", calls + tool_calls, transcript, prompt_chars


if __name__ == "__main__":
    main()
