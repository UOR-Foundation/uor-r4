#!/usr/bin/env python3
"""Two tools, one conversation: exact memory and an exact calendar.

This is the second-tool test. Memory alone shows the protocol works; the question here is whether the
model can choose the right store for a turn, and whether adding a second store costs memory accuracy.

Both stores are exact and both run as JSONL processes:

  open-memory   remember / recall / search / entities
  calendar      add_event / list_events / next_event / cancel_event, with today supplied by the caller

The model extracts facts and events in one call, then answers through the action loop, which may
consult either store. Nothing the user did not say is stored: a fact's value and entity, and an
event's title, must be grounded in the user's own words. A date is the model's reading of "next
Tuesday", so it is validated by the calendar (a real ISO date) rather than matched against the text.

Usage:
  general_agent.py --endpoint http://127.0.0.1:8088/v1 --model qwen2.5-14b \
    [--today 2026-11-22] [--memory-tool PATH] [--calendar-tool PATH]
    [--model-only] [--no-calendar] [--retrieve K] [--seed FILE] [--json]
"""
import argparse
import datetime
import json
import re
import sys
import urllib.error
import urllib.request

from general_memory_chat import (
    REQUEST_EXTRA,
    ISO_DATE,
    Memory,
    ask_model,
    grounded,
    grounded_entity,
    list_models,
    notebook,
    trim_history,
    words,
)

MEMORY_ACTIONS = {"remember", "recall", "search", "entities", "forget"}
CALENDAR_ACTIONS = {"add_event", "list_events", "next_event", "span", "cancel_event", "events"}

SYSTEM = """You answer with exactly one JSON object and nothing else.

Actions:
{"action":"remember","entity":"...","relation":"...","value":"..."} stores a fact the user stated.
{"action":"recall","entity":"..."} reads everything known about that entity.
{"action":"search","query":"..."} finds facts by word.
{"action":"add_event","title":"...","date":"YYYY-MM-DD","time":"HH:MM"} adds a calendar event.
{"action":"list_events","date":"YYYY-MM-DD"} lists one day; {"from":..,"to":..} lists a range.
{"action":"next_event","after":"YYYY-MM-DD"} gives the next event.
{"action":"cancel_event","id":3} removes an event.
{"action":"answer","text":"..."} speaks to the user.
{"action":"abstain","text":"..."} when neither store holds the answer.

Rules:
1. Facts and events are written for you before you answer. Do not write again; answer the user.
2. The notes below are the authority. Answer a personal question from the facts, and a scheduling
   question from the calendar events. Answer a question about a particular thing -- an appointment, a code, a person, a place -- only
   from the note or event for that thing. A different appointment, even a similar one, is not an
   answer: abstain instead. Reasoning from the notes to the need behind an advisory question ("who do
   I call", "what should I bring") is allowed.
3a. For "how many days between" or "how long after", call span with from and to as YYYY-MM-DD. Never
   subtract dates yourself. A date without a year that has already passed this year means next year.
3. If the notes do not hold the answer, use the store that owns the question: recall for a fact,
   list_events for a day, next_event for "what is coming up". Never search memory for an event or
   the calendar for a fact. If both stores are empty on the point, abstain. Never invent a fact, an
   event or a time.
4. Derive every answer from something you were shown, never from your own knowledge.
5. Do not mention the notes, the stores or the protocol. When the user only stated a fact, reply
   "Noted." and nothing else.

Keep answers short and natural."""

EXTRACT_SYSTEM = """You extract facts and events from one message. Reply with one JSON object only.

{"facts":[{"entity":"...","relation":"...","value":"..."}],
 "events":[{"title":"...","date":"YYYY-MM-DD","weekday":"","time":"HH:MM"}]}

Rules:
- A fact is something the message states about the speaker, another person, a project, a device, a
  code, an appointment or a preference. entity "user" when it is about the speaker; otherwise the
  exact name used. relation is lower-case snake_case. value is the whole value as stated.
- An event is a dated appointment, meeting or deadline. title is the thing in the user's words;
  time is a 24-hour HH:MM time, or "" when the message gives none. Write the conversion out: "10am"
  is "10:00", "3pm" is "15:00", "half past nine" is "09:30". Never leave the event out because the
  time is written with am or pm.
- If the message names a weekday ("on Wednesday", "Friday"), put that day in weekday and leave date
  empty. The calendar works the date out.
- If the message gives a date without a weekday ("30 November", "4 December"), put it in date as
  YYYY-MM-DD and leave weekday empty.
- If the message says it repeats, put the rule in repeat and leave date empty; the calendar works the
  first date out. "every Monday" is weekly with weekday monday; "every day" is daily; "the 15th of
  every month" is monthly with day_of_month 15; "every 4 March" is yearly with month_day 03-04.
  Otherwise leave repeat empty and give the date.
- Do not extract questions, requests or general knowledge. A message with nothing to store gives
  {"facts":[],"events":[]}.
- Never invent a value, an entity, a date or a time."""

ACTION_SCHEMA = {
    "type": "object",
    "additionalProperties": False,
    "properties": {
        "action": {
            "type": "string",
            "enum": [
                "remember",
                "recall",
                "search",
                "entities",
                "add_event",
                "list_events",
                "next_event",
                "span",
                "cancel_event",
                "answer",
                "abstain",
            ],
        },
        "entity": {"type": "string"},
        "relation": {"type": "string"},
        "value": {"type": "string"},
        "query": {"type": "string"},
        "title": {"type": "string"},
        "date": {"type": "string"},
        "weekday": {"type": "string"},
        "time": {"type": "string"},
        "repeat": {"type": "string"},
        "day_of_month": {"type": "string"},
        "month_day": {"type": "string"},
        "from": {"type": "string"},
        "to": {"type": "string"},
        "after": {"type": "string"},
        "id": {"type": "integer"},
        "text": {"type": "string"},
    },
    "required": ["action"],
}

EXTRACT_SCHEMA = {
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
        },
        "events": {
            "type": "array",
            "items": {
                "type": "object",
                "additionalProperties": False,
                "properties": {
                    "title": {"type": "string"},
                    "date": {"type": "string"},
                    "weekday": {"type": "string"},
                    "time": {"type": "string"},
                    "repeat": {"type": "string"},
                    "day_of_month": {"type": "string"},
                    "month_day": {"type": "string"},
                },
                "required": [
                    "title",
                    "date",
                    "weekday",
                    "time",
                    "repeat",
                    "day_of_month",
                    "month_day",
                ],
            },
        },
    },
    "required": ["facts", "events"],
}


ANSWER_SCHEMA = {
    "type": "object",
    "additionalProperties": False,
    "properties": {
        # Reads and a reply. There is no write action here: this turn's facts and events were
        # extracted before the call, and a model offered `remember` will spend the turn writing.
        "action": {
            "type": "string",
            "enum": [
                "recall",
                "search",
                "entities",
                "list_events",
                "next_event",
                "span",
                "answer",
                "abstain",
            ],
        },
        "entity": {"type": "string"},
        "relation": {"type": "string"},
        "query": {"type": "string"},
        "date": {"type": "string"},
        "from": {"type": "string"},
        "to": {"type": "string"},
        "after": {"type": "string"},
        "id": {"type": "integer"},
        "text": {"type": "string"},
    },
    "required": ["action"],
}


def constrained(endpoint, model, messages, schema, name, max_tokens=400):
    body = {
        "model": model,
        "messages": messages,
        "temperature": 0.0,
        "max_tokens": max_tokens,
        "response_format": {
            "type": "json_schema",
            "json_schema": {"name": name, "strict": True, "schema": schema},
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


def extract(args, model, line, today):
    text = constrained(
        args.endpoint,
        model,
        [
            {
                "role": "system",
                "content": f"{EXTRACT_SYSTEM}\n\nToday is {today}.",
            },
            {"role": "user", "content": line},
        ],
        EXTRACT_SCHEMA,
        "facts_and_events",
    )
    try:
        value = json.loads(text)
    except json.JSONDecodeError:
        return [], []
    return value.get("facts", []), value.get("events", [])


def calendar_notes(calendar, today, limit=8, days=30):
    """The next occurrences, so a repeating event shows every date it falls on.

    Listing defined events would show a weekly standup once, on its first date; a question about a
    later Monday then looked empty. The window is bounded at thirty days.
    """
    start = datetime.date.fromisoformat(today)
    end = start + datetime.timedelta(days=days)
    events = calendar.call(
        {"action": "list_events", "from": today, "to": end.isoformat()}
    ).get("events", [])
    if not events:
        return ""
    lines = [
        f"- {event['date']} {event['weekday']} {event['time'] or 'all day'} | {event['title']}"
        + (f" (repeats {event['repeat']})" if event.get("repeat") not in (None, "", "once") else "")
        for event in events[:limit]
    ]
    return f"\n\nToday is {today}.\nCalendar:\n" + "\n".join(lines) + "\nAnswer scheduling questions from these events."


WEEKDAYS = (
    "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday",
)


CORRECTION_CUES = (" now ", "actually", "moved", "changed", "instead", "no longer", "update", "correct")


def is_correction(text):
    lowered = f" {text.lower()} "
    return any(cue in lowered for cue in CORRECTION_CUES)


def existing_relation(memory, entity, relation):
    """The stored relation this one is a correction of, when exactly one matches.

    A correction is often worded with a different relation ("daughter_school" becomes
    "daughter_attends"), which leaves two facts about one thing and lets the stale one resurface. On a
    correction turn the write is moved onto the existing address when one relation shares a word.
    """
    wanted = set(words(relation))
    candidates = [
        item["relation"]
        for item in memory.call({"action": "recall", "entity": entity}).get("record", [])
        if set(words(item["relation"])) & wanted
        and item["relation"].strip().lower() != relation.strip().lower()
    ]
    return candidates[0] if len(candidates) == 1 else None


def stem(word):
    """A crude stem, enough to see "renews" and "renewal" as the same word.

    Title grounding compares words to the user's message; a model writing "insurance renewal" for
    "insurance renews" is naming the same thing, and refusing it lost the event.
    """
    for suffix in ("ation", "ment", "ing", "ed", "es", "s", "al", "ly"):
        if len(word) > len(suffix) + 3 and word.endswith(suffix):
            return word[: -len(suffix)]
    return word


def title_grounded(title, said):
    said_stems = {stem(word) for word in words(said)}
    return all(stem(word) in said_stems for word in words(title))


def weekday_in(text):
    """The one weekday named in a message, if exactly one is.

    The weekday is a fixed vocabulary, so it is read from the user's words rather than taken from
    the model's arithmetic: asked for "every Monday", the extractor answered 24 November, a Tuesday.
    """
    found = [day for day in WEEKDAYS if day in text.lower()]
    return found[0] if len(found) == 1 else ""


def store_facts_and_events(args, model, memory, calendar, history, line, today):
    said = " ".join(
        message["content"]
        for message in [*history, {"role": "user", "content": line}]
        if message["role"] == "user"
        and not message["content"].lstrip().startswith('{"tool"')
    )
    calls = []
    facts, events = ([], []) if line.rstrip().endswith("?") else extract(
        args, model, line, today
    )
    for fact in facts:
        entity = str(fact.get("entity", ""))
        relation = str(fact.get("relation", ""))
        value = str(fact.get("value", ""))
        if not grounded_entity(entity, said) or not grounded(value, said):
            calls.append(("fact-refused", entity, relation, value))
            continue
        if is_correction(line):
            target = existing_relation(memory, entity, relation)
            if target:
                calls.append(("relation-corrected", entity, relation, target))
                relation = target
        result = memory.call(
            {"action": "remember", "entity": entity, "relation": relation, "value": value}
        )
        calls.append(
            ("remember", entity, relation, value)
            if result.get("ok")
            else ("remember-failed", entity, relation, value)
        )
    for event in events:
        title = str(event.get("title", ""))
        if not title_grounded(title, said):
            calls.append(("event-refused", title, event.get("date"), event.get("time")))
            continue
        said_weekday = weekday_in(line)
        repeat = str(event.get("repeat", "")).strip().lower()
        # A rescheduled event is the same event at a new time, so the latest statement replaces the
        # earlier one. Without this a reschedule leaves two dentist appointments in the calendar.
        canonical_title = " ".join(title.lower().split())
        existing_events = calendar.call({"action": "events"}).get("events", [])
        same = [
            event
            for event in existing_events
            if " ".join(str(event["title"]).lower().split()) == canonical_title
        ]
        if not same and is_correction(line):
            # A reschedule may be titled a little differently ("dentist" for "dentist appointment");
            # during a correction, one event sharing a word is the event being moved.
            new_words = set(words(title))
            shared = [
                event
                for event in existing_events
                if new_words & set(words(str(event["title"])))
            ]
            same = shared if len(shared) == 1 else []
        for existing in same:
            calendar.call({"action": "cancel_event", "id": existing["id"]})
            calls.append(("event-replaced", title, None, existing["date"]))
        result = calendar.call(
            {
                "action": "add_event",
                "title": title,
                "date": "" if said_weekday else str(event.get("date", "")),
                "weekday": said_weekday or str(event.get("weekday", "")),
                "time": str(event.get("time", "")),
                "repeat": repeat,
                # Only the field the rule uses is passed: the extractor fills both.
                "day_of_month": str(event.get("day_of_month", "")) if repeat == "monthly" else "",
                "month_day": str(event.get("month_day", "")) if repeat == "yearly" else "",
            }
        )
        calls.append(
            ("add_event", title, event.get("date"), event.get("time"))
            if result.get("ok")
            else ("add_event-failed", title, event.get("date"), result.get("error"))
        )
    return calls


def dispatch(action, fields, memory, calendar, line):
    """Run one action against the store that owns it."""
    if action == "remember":
        return memory.call(
            {
                "action": "remember",
                "entity": str(fields.get("entity", "")),
                "relation": str(fields.get("relation", "")),
                "value": str(fields.get("value", "")),
            }
        ), {"tool": "remember"}
    if action == "recall":
        record = memory.call(
            {"action": "recall", "entity": str(fields.get("entity", ""))}
        ).get("record", [])
        payload = {"tool": "recall", "entity": fields.get("entity"), "record": record}
        also = memory.call({"action": "retrieve", "query": line, "limit": 5}).get("facts", [])
        already = {(fields.get("entity"), item["relation"], item["value"]) for item in record}
        extra = [
            fact
            for fact in also
            if (fact["entity"], fact["relation"], fact["value"]) not in already
        ]
        if extra:
            payload["also_found"] = extra
        return {"ok": True}, payload
    if action == "search":
        query = str(fields.get("query") or fields.get("text") or "")
        facts = memory.call({"action": "search", "query": query}).get("facts", [])
        return {"ok": True}, {"tool": "search", "facts": facts}
    if action == "entities":
        return {"ok": True}, {"tool": "entities", **memory.call({"action": "entities"})}
    if action == "add_event":
        request = {
            "action": "add_event",
            "title": str(fields.get("title", "")),
            "date": str(fields.get("date", "")),
            "weekday": str(fields.get("weekday", "")),
            "time": str(fields.get("time", "")),
            "repeat": str(fields.get("repeat", "")),
            "day_of_month": str(fields.get("day_of_month", "")),
            "month_day": str(fields.get("month_day", "")),
        }
        result = calendar.call(request)
        return result, {"tool": "add_event", "ok": bool(result.get("ok")), "event": result.get("event")}
    if action == "list_events":
        request = {"action": "list_events"}
        for key in ("date", "from", "to"):
            if fields.get(key):
                request[key] = str(fields[key])
        result = calendar.call(request)
        return result, {"tool": "list_events", "events": result.get("events", [])}
    if action == "span":
        request = {"action": "span"}
        for key in ("from", "to"):
            if fields.get(key):
                request[key] = str(fields[key])
        result = calendar.call(request)
        return result, {"tool": "span", "days": result.get("days"), "from": fields.get("from"), "to": fields.get("to")}
    if action == "next_event":
        request = {"action": "next_event"}
        for key in ("after", "after_time"):
            if fields.get(key):
                request[key] = str(fields[key])
        result = calendar.call(request)
        return result, {"tool": "next_event", "event": result.get("event")}
    if action == "cancel_event":
        result = calendar.call(
            {"action": "cancel_event", "id": int(fields.get("id", 0) or 0)}
        )
        return result, {"tool": "cancel_event", "ok": bool(result.get("ok"))}
    return {"ok": False, "error": "no such action"}, {"tool": action}


# Words that carry no identity: an answer never depends on them, so a question built only from them
# names nothing in particular. Calendar questions ("when", "coming up") use this vocabulary heavily.
FILLER_WORDS = {
    "when", "what", "whats", "which", "who", "where", "why", "how", "is", "are", "was", "were",
    "am", "be", "been", "do", "does", "did", "have", "has", "had", "got", "get", "i", "me", "my",
    "mine", "the", "a", "an", "and", "or", "of", "for", "to", "at", "in", "on", "with", "about",
    "it", "its", "this", "that", "these", "those", "there", "here", "any", "some", "all", "up",
    "coming", "next", "last", "due", "again", "now", "then", "today", "tomorrow", "yesterday",
    "day", "days", "date", "time", "week", "weekend", "month", "year", "schedule", "calendar",
    "appointment", "between", "long", "after", "before",
    "remember", "know", "tell", "give", "show", "please", "again", "still", "just", "also", "so",
}

CALENDAR_TRIGGERS = {
    "when", "day", "date", "time", "schedule", "calendar", "coming", "next", "tomorrow", "today",
    "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "week", "month",
    "january", "february", "march", "april", "may", "june", "july", "august", "september",
    "october", "november", "december", "due", "booked",
}


def known_vocabulary(memory, calendar):
    """Every word the stores can speak to: entities, relations, values and event titles."""
    known = set()
    for fact in memory.call({"action": "facts"}).get("facts", []):
        known |= words(fact["entity"]) | words(fact["relation"]) | words(fact["value"])
    if calendar:
        for event in calendar.call({"action": "events"}).get("events", []):
            known |= words(event["title"]) | words(event["date"]) | words(event["weekday"])
    # Compare stems, so "renew" matches the stored "renewal".
    return {stem(word) for word in known}


def names_something_unknown(question, known):
    """True when a scheduling question names a thing neither store holds.

    Asked "when is my car service?" with only a car MOT stored, the model answered with the MOT. The
    fix is not a better prompt: a question about a thing there is no record of cannot be answered
    from the records, so it abstains. Only questions with a scheduling word are checked, because an
    advisory question ("who do I call when the boiler breaks?") may legitimately reason across notes.
    """
    question_words = words(question)
    if not question_words & CALENDAR_TRIGGERS:
        return False
    if ISO_DATE.match(question) or any(character.isdigit() for character in question):
        # A question about a date is answered by listing that date, whatever else it says.
        return False
    for word in question_words - FILLER_WORDS - CALENDAR_TRIGGERS:
        if stem(word) not in known:
            return True
    return False


MONTH_NAMES = {
    name: index
    for index, name in enumerate(
        ["january", "february", "march", "april", "may", "june", "july", "august",
         "september", "october", "november", "december"],
        start=1,
    )
}
DATE_IN_QUESTION = re.compile(
    r"\b(\d{1,2})\s+(january|february|march|april|may|june|july|august|september|october|november|december)\b",
    re.IGNORECASE,
)


def date_named_in(question, today):
    """The date a question names, resolved to the next year it can mean."""
    match = DATE_IN_QUESTION.search(question)
    if not match:
        return None
    day = int(match.group(1))
    month = MONTH_NAMES[match.group(2).lower()]
    start = datetime.date.fromisoformat(today)
    for year in (start.year, start.year + 1):
        try:
            candidate = datetime.date(year, month, day)
        except ValueError:
            return None
        if candidate >= start:
            return candidate
    return None


def event_note(calendar, question, today):
    """State the event a question names, and when it next falls.

    Asked "when is the MOT due?", the model sometimes read a list of upcoming events and answered
    that it had no date for the car MOT. An event whose title shares a word with the question is put
    in the notes as a sentence.
    """
    asked = {stem(word) for word in words(question)} - {stem(word) for word in FILLER_WORDS}
    if not asked:
        return ""
    start = datetime.date.fromisoformat(today)
    events = calendar.call(
        {
            "action": "list_events",
            "from": today,
            "to": (start + datetime.timedelta(days=366)).isoformat(),
        }
    ).get("events", [])
    matched = [
        event
        for event in events
        if {stem(word) for word in words(event["title"])} & asked
    ]
    if not matched:
        return ""
    lines = [
        f"- {event['title']} is next on {event['date']} ({event['weekday']}), "
        f"{event['time'] or 'all day'}."
        for event in matched[:3]
    ]
    return "\nEvents named in the question:\n" + "\n".join(lines)


def day_note(calendar, question, today):
    """The events on a date the question names, stated plainly.

    Asked "what is on 4 December?", the model called list_events, was handed the car MOT on that day,
    and answered that nothing was scheduled -- twice in three long runs. A named date is exact, so the
    events for it are put in the notes as a statement rather than left to be read out of a list.
    """
    date = date_named_in(question, today)
    if not date or not calendar:
        return ""
    events = calendar.call(
        {"action": "list_events", "date": date.isoformat()}
    ).get("events", [])
    if not events:
        return f"\nOn {date.isoformat()} the calendar holds nothing."
    listed = "; ".join(
        f"{event['title']} at {event['time'] or 'all day'}" for event in events
    )
    return f"\nOn {date.isoformat()} the calendar holds: {listed}."


FALLBACK_SYSTEM = """Answer the user from the notes below, in one or two sentences.
If the notes do not hold the answer, say plainly that you do not know. Never invent a fact, an event,
a time or a person."""

SPAN_PHRASES = ("how many days", "how long between", "how long after", "days between", "days after")


def is_span_question(line):
    lowered = line.lower()
    return any(phrase in lowered for phrase in SPAN_PHRASES)


def run_turn(args, model, memory, calendar, history, line, today):
    calls = store_facts_and_events(args, model, memory, calendar, history, line, today)
    if calendar and names_something_unknown(line, known_vocabulary(memory, calendar)):
        text = "I don't have anything about that."
        calls.append(("abstain-guard", line, None, None))
        return text, "abstain", calls, [
            {"role": "user", "content": line},
            {"role": "assistant", "content": text},
        ], 0
    notes = notebook(memory, line, args.retrieve)
    if calendar:
        notes += calendar_notes(calendar, today)
    if calendar:
        notes += event_note(calendar, line, today)
        notes += day_note(calendar, line, today)
    if calendar and is_span_question(line):
        # The model gets two-digit arithmetic wrong often enough to matter: measured once at 10 days
        # for a 9-day gap. The rule in the system prompt is not always followed, so the requirement
        # is put in front of this turn specifically.
        notes += "\nThis question asks for a difference between two dates. Call span with from and to before answering."
    system = SYSTEM + notes
    messages = [{"role": "system", "content": system}]
    messages.extend(trim_history(history, args.trim_chars))
    messages.append({"role": "user", "content": line})
    prompt_chars = len(system) + sum(len(m["content"]) for m in messages[1:-1]) + len(line)
    transcript = [{"role": "user", "content": line}]
    for _ in range(args.max_tool_calls):
        reply = ask_model(
            args.endpoint,
            model,
            messages,
            args.max_tokens,
            args.temperature,
            schema=ANSWER_SCHEMA,
        )
        try:
            fields = json.loads(reply.strip())
        except json.JSONDecodeError:
            transcript.append({"role": "assistant", "content": reply.strip()})
            return reply.strip(), "text", calls, transcript, prompt_chars
        action = str(fields.get("action", "")).lower()
        if action in ("answer", "abstain"):
            text = str(fields.get("text") or "I don't know.").strip()
            transcript.append({"role": "assistant", "content": text})
            return text, action, calls, transcript, prompt_chars
        if action in MEMORY_ACTIONS or action in CALENDAR_ACTIONS:
            _, payload = dispatch(action, fields, memory, calendar, line)
            calls.append(
                (
                    action,
                    fields.get("entity") or fields.get("title") or fields.get("query"),
                    fields.get("relation"),
                    payload,
                )
            )
            messages.append({"role": "assistant", "content": reply})
            note = {"role": "user", "content": json.dumps(payload)}
            messages.append(note)
            transcript.extend([{"role": "assistant", "content": reply}, note])
            continue
        transcript.append({"role": "assistant", "content": reply.strip()})
        return reply.strip(), "text", calls, transcript, prompt_chars
    # The tool budget is spent, usually because the model kept asking the same question in different
    # words. Rather than fail the turn, answer once from the notes with no tools available, which is
    # what the loop was trying to do anyway.
    fallback = [{"role": "system", "content": FALLBACK_SYSTEM + notes}]
    fallback.extend(trim_history(history, args.trim_chars))
    fallback.append({"role": "user", "content": line})
    text = ask_model(
        args.endpoint,
        model,
        fallback,
        args.max_tokens,
        args.temperature,
        constrain=False,
    ).strip()
    if not text:
        text = "I couldn't complete that with the stores."
    transcript.append({"role": "assistant", "content": text})
    return text, "limit-answer", calls, transcript, prompt_chars


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--memory-tool", default="local/probe-target/release/open-memory")
    parser.add_argument("--calendar-tool", default="local/probe-target/release/calendar")
    parser.add_argument("--endpoint", default="http://127.0.0.1:8088/v1")
    parser.add_argument("--model")
    parser.add_argument("--model-only", action="store_true")
    parser.add_argument("--no-calendar", action="store_true")
    parser.add_argument("--today", default=datetime.date.today().isoformat())
    parser.add_argument("--max-tool-calls", type=int, default=4)
    parser.add_argument("--max-tokens", type=int, default=256)
    parser.add_argument("--temperature", type=float, default=0.0)
    parser.add_argument("--trim-chars", type=int, default=3000)
    parser.add_argument("--retrieve", type=int, default=8)
    parser.add_argument(
        "--state-dir",
        help="keep the stores in this directory, so a restart continues the same conversation",
    )
    parser.add_argument("--seed", help="a JSONL file of remember calls loaded before the conversation")
    parser.add_argument("--seed-events", help="a JSONL file of add_event calls loaded before the conversation")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--no-thinking", action="store_true")
    args = parser.parse_args()

    if args.no_thinking:
        REQUEST_EXTRA.update({"chat_template_kwargs": {"enable_thinking": False}})
    args.memory_state = None
    args.calendar_state = None
    if args.state_dir:
        import pathlib

        directory = pathlib.Path(args.state_dir).expanduser()
        directory.mkdir(parents=True, exist_ok=True)
        args.memory_state = str(directory / "memory.jsonl")
        args.calendar_state = str(directory / "calendar.jsonl")
    try:
        model = args.model or list_models(args.endpoint)[0]
    except (urllib.error.URLError, OSError) as error:
        parser.error(f"no model endpoint at {args.endpoint} ({error})")
    memory = None if args.model_only else Memory(args.memory_tool, args.memory_state)
    calendar = None
    if memory and not args.no_calendar:
        calendar = Memory(args.calendar_tool, args.calendar_state)
        calendar.call({"today": args.today})
    for tool, path in ((memory, args.seed), (calendar, args.seed_events)):
        if tool and path:
            with open(path) as handle:
                for seed_line in handle:
                    seed_line = seed_line.strip()
                    if seed_line:
                        tool.call(json.loads(seed_line))
    history = []
    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        if line == "/reset":
            history.clear()
            if memory:
                memory.call({"action": "reset"})
            if calendar:
                calendar.call({"action": "reset"})
            continue
        if args.model_only:
            from general_memory_chat import SYSTEM_PLAIN

            messages = [{"role": "system", "content": SYSTEM_PLAIN}]
            messages.extend(trim_history(history, args.trim_chars))
            messages.append({"role": "user", "content": line})
            answer = ask_model(
                args.endpoint, model, messages, args.max_tokens, args.temperature, constrain=False
            ).strip()
            route, calls, prompt_chars = "text", [], 0
            transcript = [
                {"role": "user", "content": line},
                {"role": "assistant", "content": answer},
            ]
        else:
            answer, route, calls, transcript, prompt_chars = run_turn(
                args, model, memory, calendar, history, line, args.today
            )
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
            print(f"user: {line}", flush=True)
            print(f"assistant: {answer}", flush=True)
    for tool in (memory, calendar):
        if tool:
            tool.close()


if __name__ == "__main__":
    main()
