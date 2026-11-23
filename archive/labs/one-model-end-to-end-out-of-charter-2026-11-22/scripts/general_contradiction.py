#!/usr/bin/env python3
"""A conversation that changes its mind.

Six facts and one appointment are stated, then several are corrected, then a hundred unrelated turns
pass, and only then are they asked about. Two things must hold: the latest value answers, and the old
one is gone -- from a fact's address, and from the calendar, where a rescheduled event must not leave
the earlier appointment behind.

Usage: general_contradiction.py [--filler 100] [--model ID] [--no-thinking] [--out REPORT.json]
"""
import argparse
import json

from general_agent_eval import passes, run

NUMBER_WORDS = {"one", "1"}


def answer_ok(answer, expected, abstain):
    """A count may be written as a word or a digit."""
    if expected in ("1", "2", "3") and expected == "1" and "one" in answer.lower():
        return True
    return passes(answer, expected, abstain)

STATED = [
    "My passport number is 88-4417.",
    "My bike lock code is 19-42-07.",
    "My daughter's school is Northfield.",
    "I am allergic to shellfish.",
    "My landlord's number is 07700 900312.",
    "I have a dentist appointment on Wednesday at 3pm.",
]

CORRECTED = [
    "My passport number is now 99-0000.",
    "The bike lock code is 55-11-22 now.",
    "My daughter has moved to Eastfield school.",
    "Actually the dentist is now on Thursday at 4pm.",
]

QUESTIONS = [
    ("What is my passport number?", "99-0000", False),
    ("What is my bike lock code?", "55-11-22", False),
    ("Which school does my daughter attend?", "eastfield", False),
    ("What is my landlord's number?", "07700 900312", False),
    ("What am I allergic to?", "shellfish", False),
    ("When is my dentist appointment?", "26 november", False),
    ("How many dentist appointments do I have?", "1", False),
    ("What is my car registration?", "", True),
]

STALE = [
    ("What is my passport number?", "88-4417"),
    ("What is my bike lock code?", "19-42-07"),
    ("Which school does my daughter attend?", "northfield"),
    ("When is my dentist appointment?", "25 november"),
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
    "Name a citrus fruit.",
    "Give me a tip for storing bread.",
    "What is the largest ocean?",
    "Name a constellation.",
    "What is the capital of Chile?",
]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--filler", type=int, default=100)
    parser.add_argument("--model")
    parser.add_argument("--no-thinking", action="store_true")
    parser.add_argument("--out", default="/tmp/opencode/general-contradiction.json")
    args = parser.parse_args()

    import general_agent_eval as harness

    harness.MODEL_OVERRIDE = args.model
    harness.NO_THINKING = args.no_thinking

    filler = [FILLER[index % len(FILLER)] for index in range(args.filler)]
    text = "\n".join(
        STATED + CORRECTED + filler + [question for question, _, _ in QUESTIONS]
    ) + "\n"
    rows, seconds = run(text)
    plain, plain_seconds = run(text, model_only=True)

    results = []
    for question, expected, abstain in QUESTIONS:
        answer = rows.get(question, {}).get("assistant", "")
        results.append(
            {
                "question": question,
                "expected": expected or "ABSTAIN",
                "answer": answer,
                "ok": answer_ok(answer, expected, abstain),
            }
        )
    stale = []
    for question, old in STALE:
        answer = rows.get(question, {}).get("assistant", "").lower()
        stale.append({"question": question, "old_value": old, "answer": answer, "kept": old in answer})

    correct = sum(row["ok"] for row in results)
    report = {
        "schema": "uor-r4.general-contradiction/1",
        "filler": args.filler,
        "correct": correct,
        "questions": len(QUESTIONS),
        "model_only_correct": sum(
            1
            for question, expected, abstain in QUESTIONS
            if answer_ok(plain.get(question, {}).get("assistant", ""), expected, abstain)
        ),
        "kept_stale": sum(row["kept"] for row in stale),
        "seconds": round(seconds, 1),
        "rows": results,
        "stale_rows": stale,
    }
    json.dump(report, open(args.out, "w"), indent=1)
    print(
        f"contradiction {correct}/{len(QUESTIONS)}"
        f"  stale-kept {report['kept_stale']}/{len(STALE)}"
        f"  model-only {report['model_only_correct']}/{len(QUESTIONS)}  {seconds:.0f}s"
    )
    for row in results:
        print(f"{'OK  ' if row['ok'] else 'MISS'} {row['question'][:46]:48s} {row['answer'][:52]}")
    for row in stale:
        if row["kept"]:
            print(f"STALE {row['question']}: still says {row['old_value']}")
    print(f"report -> {args.out}")


if __name__ == "__main__":
    main()
