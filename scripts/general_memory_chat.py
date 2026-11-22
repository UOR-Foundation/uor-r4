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
1b. Only write what the user said. A remember whose value is not in the user's own words is refused.
2. Before answering any question about something the user told you, call recall for the entity. That
   one call returns the whole record, so do not name a relation. You do not lack access to these
   facts: they are in the store.
3. If the record has no such attribute, call search with a word from the question before giving up.
   Use the tools only for facts the user stated. For general knowledge, answer directly.
4. If recall and search both return nothing, use abstain. Never invent a value, and never write a
   value the user did not state.
5. When the user corrects or updates a fact, remember again with the exact entity and relation you
   used before, so the latest write replaces the old value instead of creating a second address.
6. A tool result arrives as {"tool":"remember","ok":true} or {"tool":"recall","record":[...]}.
   Do not explain the protocol. After a successful remember, answer "Noted." After a recall, answer
   from the record.
7. Derive every answer from the recall result, not from the conversation.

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


WORD = re.compile(r"[a-z0-9]+")


def words(text):
    """The words that carry a value, lower case, punctuation and one-letter noise dropped."""
    return {w for w in WORD.findall(text.lower()) if len(w) > 1 or w.isdigit()}


def grounded(value, said):
    """True when every word of a value appears in what the user actually typed.

    This is the memory-integrity rule: the store may only hold something the user said. It stops a
    model from answering a question by writing its own guess into memory and then reading it back as
    if it were a fact.
    """
    value_words = words(value)
    if not value_words:
        return False
    return value_words <= words(said)


class Memory:
    def __init__(self, binary):
        self.process = subprocess.Popen(
            [binary],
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


def ask_model(endpoint, model, messages, max_tokens, temperature, constrain=True):
    body = {
        "model": model,
        "messages": messages,
        "temperature": temperature,
        "max_tokens": max_tokens,
    }
    if constrain:
        body["response_format"] = {
            "type": "json_schema",
            "json_schema": {"name": "action", "strict": True, "schema": ACTION_SCHEMA},
        }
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


def notebook(memory):
    """The store as a compact note block, or an empty string when nothing is stored.

    The assistant works with its notebook open: the record is put in front of it every turn, so a
    question cannot fail because the model forgot to look. The store is still the only place a fact
    lives, exact and outside the dialogue window.
    """
    facts = memory.call({"action": "facts"}).get("facts", [])
    if not facts:
        return ""
    lines = [f"- {fact['entity']} | {fact['relation']} | {fact['value']}" for fact in facts]
    return (
        "\n\nYour notebook, everything stored so far (entity | relation | value):\n"
        + "\n".join(lines)
        + "\nAnswer personal questions from this notebook. If it does not hold the attribute, say "
        "you do not know."
    )


def run_turn(args, model, memory, history, line):
    if args.model_only:
        messages = [{"role": "system", "content": SYSTEM_PLAIN}]
        messages.extend(trim_history(history, args.trim_chars))
        messages.append({"role": "user", "content": line})
        reply = ask_model(
            args.endpoint, model, messages, args.max_tokens, args.temperature, constrain=False
        )
        return reply.strip(), "text", [], [
            {"role": "user", "content": line},
            {"role": "assistant", "content": reply.strip()},
        ]

    system = SYSTEM if args.no_notebook else SYSTEM + notebook(memory)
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
        reply = ask_model(args.endpoint, model, messages, args.max_tokens, args.temperature)
        action, fields = parse_action(reply)
        if action is None:
            transcript.append({"role": "assistant", "content": reply.strip()})
            return reply.strip(), "text", calls, transcript
        if action == "remember":
            value = str(fields.get("value", ""))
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
            result = memory.call(
                {
                    "action": "remember",
                    "entity": str(fields.get("entity", "")),
                    "relation": str(fields.get("relation", "")),
                    "value": value,
                }
            )
            calls.append(("remember", fields.get("entity"), fields.get("relation"), value))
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
            payload = {"tool": "recall", "entity": request["entity"], "record": result.get("record", [])}
            calls.append(("recall", request["entity"], "*", result.get("record", [])))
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
            return text, "answer", calls, transcript
        if action == "abstain":
            text = str(fields.get("text") or "I don't know.").strip()
            transcript.append({"role": "assistant", "content": text})
            return text, "abstain", calls, transcript
        transcript.append({"role": "assistant", "content": reply.strip()})
        return reply.strip(), "text", calls, transcript
    text = "I couldn't complete that with the memory tool."
    transcript.append({"role": "assistant", "content": text})
    return text, "limit", calls, transcript


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--memory-tool", default="target/release/open-memory")
    parser.add_argument("--endpoint", default="http://127.0.0.1:8088/v1")
    parser.add_argument("--model")
    parser.add_argument("--model-only", action="store_true")
    parser.add_argument("--no-notebook", action="store_true", help="read only through recall calls")
    parser.add_argument("--max-tool-calls", type=int, default=6)
    parser.add_argument("--max-tokens", type=int, default=256)
    parser.add_argument("--temperature", type=float, default=0.0)
    parser.add_argument("--trim-chars", type=int, default=6000)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    try:
        model = args.model or list_models(args.endpoint)[0]
    except (urllib.error.URLError, OSError) as error:
        parser.error(f"no model endpoint at {args.endpoint} ({error})")
    memory = None if args.model_only else Memory(args.memory_tool)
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
        answer, route, calls, transcript = run_turn(args, model, memory, history, line)
        history.extend(transcript)
        if args.json:
            print(
                json.dumps({"user": line, "assistant": answer, "route": route, "tool_calls": calls}),
                flush=True,
            )
        else:
            for call in calls:
                print(f"  [tool] {call}", file=sys.stderr, flush=True)
            print(f"user: {line}", flush=True)
            print(f"assistant: {answer}", flush=True)
    if memory:
        memory.close()


if __name__ == "__main__":
    main()
