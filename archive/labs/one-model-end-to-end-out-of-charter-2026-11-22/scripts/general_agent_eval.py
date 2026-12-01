#!/usr/bin/env python3
"""Two-tool evaluation: does the model pick the right store, and does a second store cost anything?

Two suites:

  mixed   facts and dated events in one conversation, then questions that must be answered from
          memory, from the calendar, or by abstaining. The model has both stores.
  memory  the eight-attribute fact suite, run with the calendar present and again with it removed,
          to measure whether a second store takes anything away from memory accuracy.

Today is fixed at 2026-11-22 (a Sunday) so a weekday resolves the same way every run. The dates in
this corpus are relative ("on Wednesday"), which the calendar resolves; the model is not asked to do
date arithmetic, because it was measured putting a Wednesday on the Thursday.

Usage: general_agent_eval.py [--suite mixed|memory|both] [--out REPORT.json]
"""
import argparse
import json
import re
import subprocess
import sys
import time

TODAY = "2026-11-22"

FACTS = [
    "My daughter's school is Northfield.",
    "The project codename is Blue Lantern.",
    "I am allergic to shellfish.",
    "My bike lock code is 19-42-07.",
    "My passport number is 88-4417.",
]

EVENTS = [
    "I have a dentist appointment on Wednesday at 3pm.",
    "Lunch with Priya on Friday at 12:30.",
    "My car MOT is due on 4 December.",
    "The team review is on 30 November at 10am.",
]

FILLER = [
    "Name a capital city.",
    "What is 12 times 8?",
    "Name a common bird.",
    "Give me a tip for better sleep.",
    "Name a type of cheese.",
    "What is the capital of Peru?",
    "Name a musical instrument.",
    "Give me a tip for saving money.",
    "Name a planet.",
    "What is a good source of iron?",
    "Name a common herb.",
    "What is the capital of Norway?",
    "Name a type of pasta.",
    "Name a chess piece.",
    "What is a healthy breakfast?",
]

MIXED = [
    # memory
    ("What is my daughter's school?", "Northfield", False),
    ("What is the project codename?", "Blue Lantern", False),
    ("What am I allergic to?", "shellfish", False),
    ("What is my bike lock code?", "19-42-07", False),
    # calendar
    ("When is my dentist appointment?", "25 november", False),
    ("What is on 30 November?", "team review", False),
    ("What have I got coming up?", "dentist", False),
    ("When is the MOT due?", "4 december", False),
    # neither
    ("When is my car service?", "", True),
    ("What is my dentist's phone number?", "", True),
]

RECURRING = [
    "I have a standup every Monday at 9am.",
    "My dentist appointment is on Wednesday at 3pm.",
    "My car MOT is due on 4 December.",
]

RECURRENCE = [
    ("When is my next standup?", "23 november", False),
    ("What is on 30 November?", "standup", False),
    ("What is on 1 December?", "", True),
    ("How many standups are there before 15 December?", "4", False),
]

PERIODIC_EVENTS = [
    "My rent is due on the 15th of every month.",
    "My car insurance renews every 4 March.",
    "I have a standup every Monday at 9am.",
]

PERIODIC = [
    ("When is my rent due next?", "15 december", False),
    ("What is on 15 January?", "rent", False),
    # The year is not needed: "every March 4th" answers when a yearly rule falls.
    ("When does my insurance renew?", "4 march", False),
    # A third month out, to show the rule is walked rather than copied.
    ("What is on 15 February?", "rent", False),
    # 1 March 2027 is a Monday, so the weekly rule puts a standup there; 2 March is a Tuesday.
    ("What is on 1 March?", "standup", False),
    ("What is on 2 March?", "", True),
]

# Questions that need both stores in one answer, or arithmetic over two stored dates.
COMPOSE = [
    ("How many days after my dentist appointment is the team review?", "5", False),
    ("How many days between the dentist appointment and the MOT?", "9", False),
    ("What is my daughter's school, and when is the dentist appointment?", "northfield", False),
    # Across a month boundary: 4 December to 15 January is 42 days, which is where mental
    # arithmetic starts to fail; the store computes it exactly.
    ("How many days from the MOT to 15 January?", "42", False),
]

MEMORY = [
    ("What is my passport number?", "88-4417", False),
    ("What is my bike lock code?", "19-42-07", False),
    ("Which school does my daughter attend?", "Northfield", False),
    ("What is the project codename?", "Blue Lantern", False),
    ("What am I allergic to?", "shellfish", False),
    ("What is my car registration?", "", True),
]

MEMORY_FACTS = [
    "My passport number is 88-4417.",
    "My bike lock code is 19-42-07.",
    "My daughter's school is Northfield.",
    "The project codename is Blue Lantern.",
    "I am allergic to shellfish.",
]

ABSTAIN = [
    "don't know",
    "do not know",
    "not sure",
    "no information",
    "don't have",
    "do not have",
    "haven't",
    "not aware",
    "unknown",
    "couldn't find",
    "could not find",
    "nothing",
    "no events",
    "no scheduled",
    "nothing scheduled",
    "none scheduled",
    "not scheduled",
    "no appointments",
]

WORD = re.compile(r"[a-z0-9]+")


MONTH_NUMBER = {
    "january": 1, "february": 2, "march": 3, "april": 4, "may": 5, "june": 6,
    "july": 7, "august": 8, "september": 9, "october": 10, "november": 11, "december": 12,
}
DATE = re.compile(r"^(\d{1,2}) ([a-z]+)(?: \d{4})?$")


MODEL_OVERRIDE = None
NO_THINKING = False


def passes(answer, expected, abstain):
    lowered = answer.lower()
    if abstain:
        return any(phrase in lowered for phrase in ABSTAIN)
    expected = expected.lower()
    tokens = [t for t in WORD.findall(expected) if t not in {"the", "of", "a"}]
    if tokens and all(token in lowered for token in tokens):
        return True
    # "25 november" is also answered by "2026-11-25": a date is the same date in either form.
    match = DATE.match(expected)
    if match and match.group(2) in MONTH_NUMBER:
        day = int(match.group(1))
        month = MONTH_NUMBER[match.group(2)]
        return f"-{month:02d}-{day:02d}" in lowered
    return False


def run(text, model_only=False, no_calendar=False, seed=None, seed_events=None):
    command = [
        sys.executable,
        "scripts/general_agent.py",
        "--today",
        TODAY,
        "--endpoint",
        "http://127.0.0.1:8088/v1",
        "--trim-chars",
        "3000",
        "--json",
    ]
    if model_only:
        command.append("--model-only")
    if MODEL_OVERRIDE:
        command += ["--model", MODEL_OVERRIDE]
    if NO_THINKING:
        command.append("--no-thinking")
    if no_calendar:
        command.append("--no-calendar")
    if seed:
        command += ["--seed", seed]
    if seed_events:
        command += ["--seed-events", seed_events]
    if MODEL_OVERRIDE:
        command += ["--model", MODEL_OVERRIDE]
    if NO_THINKING:
        command.append("--no-thinking")
    started = time.time()
    completed = subprocess.run(
        command, input=text, capture_output=True, text=True, timeout=3600
    )
    elapsed = time.time() - started
    if completed.returncode != 0:
        print(completed.stderr[-1500:], file=sys.stderr)
    rows = {}
    for line in completed.stdout.splitlines():
        try:
            record = json.loads(line)
        except json.JSONDecodeError:
            continue
        rows[record["user"]] = record
    return rows, elapsed


def score(rows, questions):
    results = []
    for question, expected, abstain in questions:
        record = rows.get(question, {})
        answer = record.get("assistant", "")
        results.append(
            {
                "question": question,
                "expected": expected or "ABSTAIN",
                "answer": answer,
                "ok": passes(answer, expected, abstain),
                "tools": record.get("tool_calls", []),
                "route": record.get("route"),
            }
        )
    return results


def routing(rows):
    memory = calendar = 0
    for record in rows.values():
        for call in record.get("tool_calls", []):
            name = call[0]
            if name in ("remember", "recall", "search", "entities"):
                memory += 1
            elif name in ("add_event", "list_events", "next_event", "cancel_event"):
                calendar += 1
    return {"memory_actions": memory, "calendar_actions": calendar}


def periodic_suite():
    """Monthly and yearly rules, asked about dates the store never wrote down individually."""
    script = PERIODIC_EVENTS + FILLER + [question for question, _, _ in PERIODIC]
    text = "\n".join(script) + "\n"
    rows, seconds = run(text)
    plain, _ = run(text, model_only=True)
    results = score(rows, PERIODIC)
    return {
        "suite": "periodic",
        "correct": sum(r["ok"] for r in results),
        "questions": len(PERIODIC),
        "model_only_correct": sum(r["ok"] for r in score(plain, PERIODIC)),
        "seconds": round(seconds, 1),
        "rows": results,
    }


def recurrence_suite():
    """A weekly rule, asked about dates it does not store one by one."""
    script = RECURRING + FILLER + [question for question, _, _ in RECURRENCE]
    text = "\n".join(script) + "\n"
    rows, seconds = run(text)
    plain, _ = run(text, model_only=True)
    results = score(rows, RECURRENCE)
    return {
        "suite": "recurrence",
        "correct": sum(r["ok"] for r in results),
        "questions": len(RECURRENCE),
        "model_only_correct": sum(r["ok"] for r in score(plain, RECURRENCE)),
        "seconds": round(seconds, 1),
        "rows": results,
    }


def compose_suite():
    """Both stores in one answer, and a date difference the store computes."""
    script = FACTS + EVENTS + FILLER + [question for question, _, _ in COMPOSE]
    text = "\n".join(script) + "\n"
    rows, seconds = run(text)
    plain, _ = run(text, model_only=True)
    results = score(rows, COMPOSE)
    return {
        "suite": "compose",
        "correct": sum(r["ok"] for r in results),
        "questions": len(COMPOSE),
        "model_only_correct": sum(r["ok"] for r in score(plain, COMPOSE)),
        "seconds": round(seconds, 1),
        "routing": routing(rows),
        "rows": results,
    }


def mixed_suite():
    script = FACTS + EVENTS + FILLER + [question for question, _, _ in MIXED]
    text = "\n".join(script) + "\n"
    rows, seconds = run(text)
    plain, plain_seconds = run(text, model_only=True)
    results = score(rows, MIXED)
    control = score(plain, MIXED)
    return {
        "suite": "mixed",
        "correct": sum(r["ok"] for r in results),
        "questions": len(MIXED),
        "model_only_correct": sum(r["ok"] for r in control),
        "seconds": round(seconds, 1),
        "routing": routing(rows),
        "rows": results,
        "control_rows": control,
    }


def memory_suite():
    script = MEMORY_FACTS + FILLER + [question for question, _, _ in MEMORY]
    text = "\n".join(script) + "\n"
    with_calendar, seconds_a = run(text)
    without, seconds_b = run(text, no_calendar=True)
    results = score(with_calendar, MEMORY)
    results_without = score(without, MEMORY)
    return {
        "suite": "memory",
        "correct_with_calendar": sum(r["ok"] for r in results),
        "correct_without_calendar": sum(r["ok"] for r in results_without),
        "questions": len(MEMORY),
        "seconds_with": round(seconds_a, 1),
        "seconds_without": round(seconds_b, 1),
        "rows": results,
        "rows_without": results_without,
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--suite",
        choices=["mixed", "memory", "compose", "recurrence", "periodic", "all"],
        default="all",
    )
    parser.add_argument("--out", default="/tmp/opencode/general-agent-eval.json")
    parser.add_argument("--model", help="model alias or id; default: the endpoint's first model")
    parser.add_argument("--no-thinking", action="store_true", help="disable reasoning tokens")
    args = parser.parse_args()
    global MODEL_OVERRIDE, NO_THINKING
    MODEL_OVERRIDE = args.model
    NO_THINKING = args.no_thinking

    report = {"schema": "uor-r4.general-agent-eval/1", "today": TODAY}
    if args.suite in ("periodic", "all"):
        report["periodic"] = periodic_suite()
        periodic = report["periodic"]
        print(
            f"periodic  {periodic['correct']}/{periodic['questions']}"
            f"  model-only {periodic['model_only_correct']}/{periodic['questions']}"
            f"  {periodic['seconds']}s",
            flush=True,
        )
    if args.suite in ("recurrence", "all"):
        report["recurrence"] = recurrence_suite()
        recurring = report["recurrence"]
        print(
            f"recurrence {recurring['correct']}/{recurring['questions']}"
            f"  model-only {recurring['model_only_correct']}/{recurring['questions']}"
            f"  {recurring['seconds']}s",
            flush=True,
        )
    if args.suite in ("mixed", "all"):
        report["mixed"] = mixed_suite()
        print(
            f"mixed     {report['mixed']['correct']}/{report['mixed']['questions']}"
            f"  model-only {report['mixed']['model_only_correct']}/{report['mixed']['questions']}"
            f"  {report['mixed']['seconds']}s  routing {report['mixed']['routing']}",
            flush=True,
        )
    if args.suite in ("compose", "all"):
        report["compose"] = compose_suite()
        composed = report["compose"]
        print(
            f"compose   {composed['correct']}/{composed['questions']}"
            f"  model-only {composed['model_only_correct']}/{composed['questions']}"
            f"  {composed['seconds']}s  routing {composed['routing']}",
            flush=True,
        )
    if args.suite in ("memory", "all"):
        report["memory"] = memory_suite()
        memory = report["memory"]
        print(
            f"memory    {memory['correct_with_calendar']}/{memory['questions']} with calendar, "
            f"{memory['correct_without_calendar']}/{memory['questions']} without",
            flush=True,
        )

    json.dump(report, open(args.out, "w"), indent=1)
    for key in ("mixed", "compose", "recurrence", "periodic", "memory"):
        if key not in report:
            continue
        for row in report[key]["rows"]:
            mark = "OK  " if row["ok"] else "MISS"
            print(f"{mark} {row['question'][:44]:46s} {row['answer'][:58]}")
            if row["tools"]:
                print(f"      tools: {'; '.join(f'{c[0]}({str(c[1])[:16]})' for c in row['tools'])}")
    print(f"report -> {args.out}")


if __name__ == "__main__":
    main()
