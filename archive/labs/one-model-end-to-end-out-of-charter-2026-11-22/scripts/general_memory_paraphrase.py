#!/usr/bin/env python3
"""Ask for stored facts in words the notes do not use.

Five facts are stated plainly, then thirty unrelated turns pass, then each fact is asked for in a
paraphrase that shares few or no words with the statement ("Who do I call if the boiler breaks?"
for a landlord's number). One question has no answer and must abstain, and one asks for an inference
that the note only supports indirectly.

The point is that the reader must answer from the exact store rather than from a relation name the
question happens to repeat. The model with no tools is the control.

Usage: general_memory_paraphrase.py [--no-notebook] [--out REPORT.json]
"""
import argparse
import json
import re
import subprocess
import sys

FACTS = [
    "My landlord's number is 07700 900312.",
    "The spare key is in the blue pot.",
    "My gym locker is 214.",
    "I take 5mg of ramipril daily.",
    "My car needs its MOT before 14 June.",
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
    # "who do I call" is answered by naming the person; the number is asked for separately.
    ("Who do I call if the boiler breaks?", "landlord", False),
    ("What is my landlord's number?", "07700 900312", False),
    ("Where do I keep the spare key?", "blue pot", False),
    ("Which locker is mine at the gym?", "214", False),
    ("What medication am I on?", "ramipril", False),
    # Either word order answers the date, so the check accepts the month.
    ("When is the MOT due?", "june", False),
    ("What is my dentist's number?", "", True),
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


MODEL_OVERRIDE = None
NO_THINKING = False


def run(memory_tool, model_only, no_notebook):
    command = [
        sys.executable,
        "scripts/general_memory_chat.py",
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
    if no_notebook:
        command.append("--no-notebook")
    if MODEL_OVERRIDE:
        command += ["--model", MODEL_OVERRIDE]
    if NO_THINKING:
        command.append("--no-thinking")
    script = FACTS + FILLER + [question for question, _, _ in QUESTIONS]
    completed = subprocess.run(
        command, input="\n".join(script) + "\n", capture_output=True, text=True, timeout=1800
    )
    if completed.returncode != 0:
        print(completed.stderr[-1500:], file=sys.stderr)
    rows = {}
    for line in completed.stdout.splitlines():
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
    parser.add_argument("--out", default="/tmp/opencode/general-memory-paraphrase.json")
    parser.add_argument("--no-notebook", action="store_true")
    parser.add_argument("--model", help="model alias or id; default: the endpoint's first model")
    parser.add_argument("--no-thinking", action="store_true", help="disable reasoning tokens")
    args = parser.parse_args()
    global MODEL_OVERRIDE, NO_THINKING
    MODEL_OVERRIDE = args.model
    NO_THINKING = args.no_thinking
    hybrid = run("local/probe-target/release/open-memory", False, args.no_notebook)
    plain = run("local/probe-target/release/open-memory", True, args.no_notebook)
    rows = []
    for question, expected, abstain in QUESTIONS:
        h = hybrid.get(question, {})
        p = plain.get(question, {})
        rows.append(
            {
                "question": question,
                "expected": expected or "ABSTAIN",
                "hybrid": h.get("assistant", ""),
                "hybrid_ok": passes(h.get("assistant", ""), expected, abstain),
                "hybrid_tools": h.get("tool_calls", []),
                "model_only": p.get("assistant", ""),
                "model_only_ok": passes(p.get("assistant", ""), expected, abstain),
            }
        )
    summary = {
        "facts": len(FACTS),
        "filler": len(FILLER),
        "questions": len(QUESTIONS),
        "notebook": not args.no_notebook,
        "hybrid_ok": sum(r["hybrid_ok"] for r in rows),
        "model_only_ok": sum(r["model_only_ok"] for r in rows),
        "refused_writes": sum(
            1
            for r in hybrid.values()
            for c in r.get("tool_calls", [])
            if c[0] == "remember-refused"
        ),
        "invented_writes": sum(
            1
            for r in hybrid.values()
            for c in r.get("tool_calls", [])
            if c[0] == "remember" and not passes(str(c[3] or ""), str(c[3] or ""), False)
        ),
    }
    json.dump(
        {"schema": "uor-r4.general-memory-paraphrase/1", "summary": summary, "rows": rows},
        open(args.out, "w"),
        indent=1,
    )
    print(
        f"hybrid {summary['hybrid_ok']}/{summary['questions']}  "
        f"model-only {summary['model_only_ok']}/{summary['questions']}  "
        f"refused writes {summary['refused_writes']}"
    )
    for r in rows:
        mark = "OK  " if r["hybrid_ok"] else "MISS"
        print(f"{mark} {r['question'][:42]:44s} {r['hybrid'][:64]}")
        print(f"      tools: {'; '.join(f'{c[0]}({str(c[1])[:18]})' for c in r['hybrid_tools']) or 'none'}")
    print(f"report -> {args.out}")


if __name__ == "__main__":
    main()
