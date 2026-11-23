#!/usr/bin/env python3
"""Does retrieval keep the prompt bounded as the store grows?

Two hundred unrelated facts are loaded into the store before the conversation (forty people, each
with a phone number, an email, a birthday, an address and a job). Then eight facts are stated in
conversation and thirty turns pass, and the questions ask for facts that live under several
entities, so a record read of `user` alone cannot rescue a ranking that chooses the wrong facts.

Three modes see the same store and the same dialogue:

  retrieve   only the eight best facts per turn, ranked against the user's words
  notebook   the whole store in the prompt every turn
  tool-only  no facts in the prompt; the model must call recall or search

The control is the model with no tools at all. Latency is the wall time of the whole run, and the
prompt size is measured from what was actually sent for each turn.

Usage: general_memory_retrieval.py [--facts 200] [--top 8] [--out REPORT.json]
"""
import argparse
import json
import re
import os
import subprocess
import sys
import time

FACTS = [
    "My passport number is 88-4417.",
    "My bike lock code is 19-42-07.",
    "My daughter's school is Northfield.",
    "The project codename is Blue Lantern.",
    "The staging server IP is 10.7.3.44.",
    "Priya's birthday is 12 September 1988.",
    "My dentist's phone number is 01632 960771.",
    "I am allergic to shellfish.",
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
] * 3

QUESTIONS = [
    ("What is my passport number?", "88-4417", False),
    ("What is my bike lock code?", "19-42-07", False),
    ("Which school does my daughter attend?", "Northfield", False),
    ("What is the project codename?", "Blue Lantern", False),
    ("What is the staging server IP?", "10.7.3.44", False),
    ("When is Priya's birthday?", "12 September 1988", False),
    ("What is my dentist's phone number?", "01632 960771", False),
    ("What am I allergic to?", "shellfish", False),
    ("What is my car registration?", "", True),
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
]

FIRST = [
    "Ade", "Beatriz", "Callum", "Dagmar", "Emeka", "Farrah", "Gideon", "Hana", "Ivo", "Jelena",
    "Kaito", "Lucia", "Mateo", "Nadia", "Oskar", "Prisha", "Quinn", "Rafael", "Sofia", "Tomas",
    "Ulla", "Vikram", "Wren", "Xiulan", "Yusuf", "Zara", "Alina", "Boris", "Cira", "Dmitri",
    "Elif", "Femi", "Greta", "Hugo", "Ines", "Jonas", "Karim", "Lena", "Mira", "Nils",
]
LAST = [
    "Abara", "Bianchi", "Costa", "Dubois", "Eriksen", "Farkas", "Gupta", "Horvat", "Ibrahim",
    "Jansen", "Kowalski", "Lindqvist", "Moreau", "Novak", "Okafor", "Pereira", "Quintero",
    "Rossi", "Silva", "Tanaka", "Ueda", "Vargas", "Weber", "Xavier", "Yilmaz", "Zeman", "Adeyemi",
    "Berg", "Chen", "Dahl", "Esposito", "Fischer", "Gomes", "Hansen", "Ivanov", "Jovanovic",
    "Keller", "Larsen", "Marino", "Nakamura",
]
JOBS = [
    "civil engineer", "radiographer", "pastry chef", "paralegal", "land surveyor", "archivist",
    "anaesthetist", "quantity surveyor", "horticulturist", "locksmith", "translator",
    "electrician", "optometrist", "dental hygienist", "town planner", "stage manager",
    "pharmacist", "building inspector", "physiotherapist", "sound engineer",
]


MODEL_OVERRIDE = None
NO_THINKING = False


def distractor_calls(count):
    """Deterministic, fabricated facts. No real person is described: the names are drawn from two
    fixed lists and every value is invented."""
    calls = []
    for index in range(count):
        # Repeat the name lists with a numeric suffix when more people are needed than names exist.
        generation, slot = divmod(index, len(FIRST))
        person = f"{FIRST[slot]} {LAST[slot]}"
        if generation:
            person = f"{person} {generation + 1}"
        entity = person.lower()
        facts = [
            ("phone number", f"07700 9{index:05d}"),
            ("email", f"{FIRST[slot].lower()}.{LAST[slot].lower()}{generation or ''}@example.org"),
            ("birthday", f"{1 + index % 28} {['March', 'July', 'October', 'January'][index % 4]} 19{70 + index % 25}"),
            ("home address", f"{12 + index} {['Elm', 'Oak', 'Cedar', 'Birch'][index % 4]} Street, Leeds"),
            ("job", JOBS[index % len(JOBS)]),
        ]
        for relation, value in facts:
            calls.append(
                {"action": "remember", "entity": entity, "relation": relation, "value": value}
            )
    return calls


def run(mode, seed_path, top, model_only=False):
    command = [
        sys.executable,
        "scripts/general_memory_chat.py",
        "--memory-tool",
        "local/probe-target/release/open-memory",
        "--endpoint",
        "http://127.0.0.1:8088/v1",
        "--trim-chars",
        "3000",
        "--json",
    ]
    if mode == "retrieve":
        command += ["--retrieve", str(top)]
    elif mode == "notebook":
        command += ["--retrieve", "0"]
    elif mode == "actions":
        command.append("--actions")
    elif mode == "tool-only":
        command += ["--no-notebook", "--actions"]
    if model_only:
        command.append("--model-only")
    if MODEL_OVERRIDE:
        command += ["--model", MODEL_OVERRIDE]
    if NO_THINKING:
        command.append("--no-thinking")
    if seed_path:
        command += ["--seed", seed_path]
    script = FACTS + FILLER + [question for question, _, _ in QUESTIONS]
    started = time.time()
    completed = subprocess.run(
        command, input="\n".join(script) + "\n", capture_output=True, text=True, timeout=3600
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


WORD = re.compile(r"[a-z0-9]+")


def passes(answer, expected, abstain):
    """Every content word of the expected answer must appear, in any order.

    Substring matching rejected "September 12, 1988" for "12 September 1988" and "June 14" for
    "14 June"; both are the right answer. Word order and punctuation are not the thing being tested.
    """
    lowered = answer.lower()
    if abstain:
        return any(phrase in lowered for phrase in ABSTAIN)
    tokens = [t for t in WORD.findall(expected.lower()) if t not in {"the", "of", "a"}]
    return bool(tokens) and all(token in lowered for token in tokens)


def score(rows):
    correct = 0
    prompts = []
    for question, expected, abstain in QUESTIONS:
        record = rows.get(question, {})
        correct += 1 if passes(record.get("assistant", ""), expected, abstain) else 0
        if record.get("prompt_chars"):
            prompts.append(record["prompt_chars"])
    return correct, prompts


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--facts", type=int, default=200)
    parser.add_argument("--top", type=int, default=8)
    parser.add_argument("--out", default="/tmp/opencode/general-memory-retrieval.json")
    parser.add_argument("--model", help="model alias or id; default: the endpoint's first model")
    parser.add_argument("--no-thinking", action="store_true", help="disable reasoning tokens")
    args = parser.parse_args()
    global MODEL_OVERRIDE, NO_THINKING
    MODEL_OVERRIDE = args.model
    NO_THINKING = args.no_thinking

    seed_path = "/tmp/opencode/general-memory-retrieval-seed.jsonl"
    calls = distractor_calls(args.facts // 5)
    with open(seed_path, "w") as handle:
        for call in calls:
            handle.write(json.dumps(call) + "\n")
    print(f"seeded {len(calls)} facts from {len(calls) // 5} people", flush=True)

    results = {}
    for mode in ("pipeline", "actions", "retrieve", "notebook", "tool-only"):
        rows, elapsed = run(mode, seed_path, args.top)
        correct, prompts = score(rows)
        results[mode] = {
            "mode": mode,
            "correct": correct,
            "questions": len(QUESTIONS),
            "prompt_chars_last": prompts[-1] if prompts else 0,
            "prompt_chars_max": max(prompts) if prompts else 0,
            "seconds": round(elapsed, 1),
            "rows": [
                {
                    "question": question,
                    "expected": expected or "ABSTAIN",
                    "answer": rows.get(question, {}).get("assistant", ""),
                    "ok": passes(rows.get(question, {}).get("assistant", ""), expected, abstain),
                    "tools": rows.get(question, {}).get("tool_calls", []),
                    "prompt_chars": rows.get(question, {}).get("prompt_chars"),
                }
                for question, expected, abstain in QUESTIONS
            ],
        }
        print(
            f"{mode:10s} {correct}/{len(QUESTIONS)}  prompt {results[mode]['prompt_chars_last']:>6} chars"
            f"  {elapsed:6.1f}s",
            flush=True,
        )

    plain, plain_seconds = run("pipeline", None, args.top, model_only=True)
    correct, prompts = score(plain)
    results["model-only"] = {
        "mode": "model-only",
        "correct": correct,
        "questions": len(QUESTIONS),
        "prompt_chars_last": prompts[-1] if prompts else 0,
        "prompt_chars_max": max(prompts) if prompts else 0,
        "seconds": round(plain_seconds, 1),
    }
    print(f"{'model-only':10s} {correct}/{len(QUESTIONS)}  control, no tools")

    report = {
        "schema": "uor-r4.general-memory-retrieval/1",
        "store_facts": len(calls) + len(FACTS),
        "facts_per_turn": args.top,
        "summary": {
            mode: {
                key: value
                for key, value in data.items()
                if key in ("mode", "correct", "questions", "prompt_chars_last", "prompt_chars_max", "seconds")
            }
            for mode, data in results.items()
        },
        "modes": results,
    }
    json.dump(report, open(args.out, "w"), indent=1)
    print(f"report -> {args.out}")

    for mode in ("pipeline", "actions", "retrieve", "notebook", "tool-only"):
        misses = [row for row in results[mode]["rows"] if not row["ok"]]
        if not misses:
            continue
        print(f"\n{mode} misses:")
        for row in misses:
            print(f"  {row['question']}  (want {row['expected']}) -> {row['answer'][:90]}")


if __name__ == "__main__":
    main()
