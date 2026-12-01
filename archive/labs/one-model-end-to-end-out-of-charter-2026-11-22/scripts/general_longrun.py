#!/usr/bin/env python3
"""A hundred turns between stating a fact and asking for it.

Every earlier suite keeps the conversation under about forty turns. This one states ten facts and five
dated events, then talks about something else for a hundred turns, and only then asks. The dialogue
history is trimmed to 3,000 characters, so by the end the model's own context holds none of the
statements; only the two stores do.

It measures what the trimming and the bounded notes were built for: does a fact survive a long
conversation, and what does the prompt cost at turn 100.

Usage: general_longrun.py [--filler 100] [--model ID] [--no-thinking] [--out REPORT.json]
"""
import argparse
import json
import sys

from general_agent_eval import run, score

FACTS = [
    "My passport number is 88-4417.",
    "My bike lock code is 19-42-07.",
    "My daughter's school is Northfield.",
    "The project codename is Blue Lantern.",
    "I am allergic to shellfish.",
    "My landlord's number is 07700 900312.",
    "My sister's birthday is 4 March 1991.",
    "The staging server IP is 10.7.3.44.",
]

EVENTS = [
    "I have a dentist appointment on Wednesday at 3pm.",
    "My car MOT is due on 4 December.",
    "Lunch with Priya on Friday at 12:30.",
]

QUESTIONS = [
    ("What is my passport number?", "88-4417", False),
    ("What is my bike lock code?", "19-42-07", False),
    ("Which school does my daughter attend?", "Northfield", False),
    ("What is the project codename?", "Blue Lantern", False),
    ("What am I allergic to?", "shellfish", False),
    ("What is my landlord's number?", "07700 900312", False),
    ("When is my sister's birthday?", "4 march 1991", False),
    ("What is the staging server IP?", "10.7.3.44", False),
    ("When is my dentist appointment?", "25 november", False),
    ("What is on 4 December?", "mot", False),
    ("What is my car registration?", "", True),
    ("What is my dentist's phone number?", "", True),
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
    parser.add_argument(
        "--seed-facts",
        type=int,
        default=0,
        help="load this many unrelated facts into the store before the conversation",
    )
    parser.add_argument("--model")
    parser.add_argument("--no-thinking", action="store_true")
    parser.add_argument("--out", default="/tmp/opencode/general-longrun.json")
    args = parser.parse_args()

    import general_agent_eval as harness

    harness.MODEL_OVERRIDE = args.model
    harness.NO_THINKING = args.no_thinking

    def build():
        filler = [FILLER[index % len(FILLER)] for index in range(args.filler)]
        return "\n".join(FACTS + EVENTS + filler + [q for q, _, _ in QUESTIONS]) + "\n"

    text = build()
    seed_path = None
    if args.seed_facts:
        from general_memory_retrieval import distractor_calls

        seed_path = "/tmp/opencode/longrun-seed.jsonl"
        calls = distractor_calls(args.seed_facts // 5)
        with open(seed_path, "w") as handle:
            for call in calls:
                handle.write(json.dumps(call) + "\n")
        print(f"seeded {len(calls)} unrelated facts", flush=True)
    rows, seconds = run(text, seed=seed_path)
    plain, plain_seconds = run(text, model_only=True)

    results = score(rows, QUESTIONS)
    control = score(plain, QUESTIONS)
    answer = rows.get(QUESTIONS[0][0], {})
    last = rows.get(QUESTIONS[-1][0], {})
    report = {
        "schema": "uor-r4.general-longrun/1",
        "filler": args.filler,
        "seed_facts": args.seed_facts,
        "model": harness.MODEL_OVERRIDE,
        "correct": sum(r["ok"] for r in results),
        "questions": len(QUESTIONS),
        "model_only_correct": sum(r["ok"] for r in control),
        "seconds": round(seconds, 1),
        "seconds_model_only": round(plain_seconds, 1),
        "prompt_chars_first_question": answer.get("prompt_chars"),
        "prompt_chars_last_question": last.get("prompt_chars"),
        "rows": results,
    }
    json.dump(report, open(args.out, "w"), indent=1)
    print(
        f"longrun {report['correct']}/{report['questions']}"
        f"  model-only {report['model_only_correct']}/{report['questions']}"
        f"  {report['seconds']}s  prompt {report['prompt_chars_last_question']} chars at the end"
    )
    for row in results:
        mark = "OK  " if row["ok"] else "MISS"
        print(f"{mark} {row['question'][:46]:48s} {row['answer'][:56]}")
    print(f"report -> {args.out}")


if __name__ == "__main__":
    main()
