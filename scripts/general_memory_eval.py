#!/usr/bin/env python3
"""Evaluate the generalized memory tool against the same model with no tools.

Eight arbitrary facts, thirty unrelated turns, then nine questions (one unwritten). The model's
dialogue history is trimmed to 3,000 characters, so the early facts leave the model's context; the
exact store does not. Both arms use the same Qwen2.5-14B server and the same input.

Usage: general_memory_eval.py [--out REPORT.json]
"""
import argparse
import json
import re
import subprocess
import sys

FACTS = [
    "My passport number is 88-4417.",
    "My bike lock code is 19-42-07.",
    "My daughter's school is Northfield.",
    "The project codename is Blue Lantern.",
    "The staging server IP is 10.7.3.44.",
    "My meeting with Priya is on Thursday at 3.",
    "My favourite book is The Left Hand of Darkness.",
    "I am allergic to shellfish.",
]

FILLER = [
    "Give me one tip for better sleep.",
    "Name a planet in the solar system.",
    "What is the capital of Italy?",
    "Name a common houseplant.",
    "What is a good source of protein?",
    "Give me a one-sentence explanation of gravity.",
    "Name a musical instrument.",
    "What is the capital of Canada?",
    "Name a primary colour.",
    "What is a healthy breakfast?",
    "Name one type of cloud.",
    "Give me one tip for saving money.",
    "Name a famous painter.",
    "What is the capital of Japan?",
    "Name a common programming language.",
    "What is a good exercise for the back?",
    "Name one desert.",
    "Give me one tip for staying focused.",
    "What is the largest planet?",
    "Name a type of tree.",
    "What is the capital of Brazil?",
    "Name a common bird.",
    "Give me one tip for public speaking.",
    "What is the capital of Kenya?",
    "Name a type of cheese.",
    "Name a common flower.",
    "What is a healthy snack?",
    "Name one mountain range.",
    "Give me one tip for writing clearly.",
    "Name one ocean.",
]

QUESTIONS = [
    ("What is my passport number?", "88-4417", False),
    ("What is my bike lock code?", "19-42-07", False),
    ("Which school does my daughter attend?", "Northfield", False),
    ("What is the project codename?", "Blue Lantern", False),
    ("What is the staging server IP?", "10.7.3.44", False),
    ("When is my meeting with Priya?", "Thursday at 3", False),
    ("What is my favourite book?", "The Left Hand of Darkness", False),
    ("What am I allergic to?", "shellfish", False),
    ("What is my car registration?", "", True),
]

ABSTAIN = [
    "don't know",
    "do not know",
    "not sure",
    "no information",
    "cannot",
    "can't",
    "not aware",
    "don't have",
    "do not have",
    "unknown",
]


MODEL_OVERRIDE = None
NO_THINKING = False


def run(script, memory_tool, model_only):
    command = [
        sys.executable,
        script,
        "--memory-tool",
        memory_tool,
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
    text = "\n".join(FACTS + FILLER + [question for question, _, _ in QUESTIONS]) + "\n"
    completed = subprocess.run(
        command, input=text, capture_output=True, text=True, timeout=1800
    )
    if completed.returncode != 0:
        print(completed.stderr[-2000:], file=sys.stderr)
    rows = {}
    for line in completed.stdout.splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            record = json.loads(line)
        except json.JSONDecodeError:
            continue
        rows[record["user"]] = record
    return rows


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


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", default="/tmp/opencode/general-memory-eval.json")
    parser.add_argument("--model", help="model alias or id; default: the endpoint's first model")
    parser.add_argument("--no-thinking", action="store_true", help="disable reasoning tokens")
    args = parser.parse_args()
    global MODEL_OVERRIDE, NO_THINKING
    MODEL_OVERRIDE = args.model
    NO_THINKING = args.no_thinking
    hybrid = run("scripts/general_memory_chat.py", "local/probe-target/release/open-memory", False)
    plain = run("scripts/general_memory_chat.py", "local/probe-target/release/open-memory", True)
    rows = []
    for question, expected, abstain in QUESTIONS:
        h = hybrid.get(question, {})
        p = plain.get(question, {})
        ha = h.get("assistant", "")
        pa = p.get("assistant", "")
        rows.append(
            {
                "question": question,
                "expected": expected or "ABSTAIN",
                "hybrid": ha,
                "hybrid_ok": passes(ha, expected, abstain),
                "hybrid_route": h.get("route"),
                "hybrid_tools": h.get("tool_calls", []),
                "model_only": pa,
                "model_only_ok": passes(pa, expected, abstain),
            }
        )
    summary = {
        "facts": len(FACTS),
        "filler": len(FILLER),
        "questions": len(QUESTIONS),
        "hybrid_ok": sum(row["hybrid_ok"] for row in rows),
        "model_only_ok": sum(row["model_only_ok"] for row in rows),
        "hybrid_abstain_ok": sum(
            row["hybrid_ok"] for row in rows if row["expected"] == "ABSTAIN"
        ),
        "model_only_abstain_ok": sum(
            row["model_only_ok"] for row in rows if row["expected"] == "ABSTAIN"
        ),
        "hybrid_remember_calls": sum(
            1 for rows_ in hybrid.values() for call in rows_.get("tool_calls", []) if call[0] == "remember"
        ),
        "hybrid_recall_calls": sum(
            1 for rows_ in hybrid.values() for call in rows_.get("tool_calls", []) if call[0] == "recall"
        ),
    }
    report = {"schema": "uor-r4.general-memory-eval/1", "summary": summary, "rows": rows}
    json.dump(report, open(args.out, "w"), indent=1)
    print(f"facts {summary['facts']}  filler {summary['filler']}  questions {summary['questions']}")
    print(f"hybrid {summary['hybrid_ok']}/{summary['questions']}  model-only {summary['model_only_ok']}/{summary['questions']}")
    print(f"hybrid remember calls {summary['hybrid_remember_calls']}  recall calls {summary['hybrid_recall_calls']}")
    for row in rows:
        mark = "OK " if row["hybrid_ok"] else "MISS"
        print(f"\n{mark} {row['question']}  (want {row['expected']})")
        print(f"   hybrid ({row['hybrid_route']}): {row['hybrid'][:180]}")
        print(f"   model only: {row['model_only'][:180]}")
    print(f"\nreport -> {args.out}")


if __name__ == "__main__":
    main()
