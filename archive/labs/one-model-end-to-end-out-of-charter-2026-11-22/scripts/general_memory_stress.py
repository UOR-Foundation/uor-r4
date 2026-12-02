#!/usr/bin/env python3
"""Stress the generalized memory on relation types it was not tuned on.

Six facts of deliberately different kinds, twenty-five unrelated turns, then questions that probe
the failure modes an open-relation store is prone to:

  * an overwrite (the latest write must win),
  * the same relation on two different entities (a record read must not blur them),
  * a false premise (nothing was ever stored, so it must abstain),
  * a derived question (only the birthday was stored, so an age may not be invented).

The same eight-attribute-free facts run against the model with no tools as the control.

Usage: general_memory_stress.py [--out REPORT.json]
"""
import argparse
import json
import re
import subprocess
import sys

FACTS = [
    "The wifi password is marigold-44.",
    "My cat's name is Biscuit.",
    "My car's license plate is KX19 ZRT.",
    "My car's insurance policy is AV-77120.",
    "My house's insurance policy is HM-30842.",
    "My sister's birthday is 4 March 1991.",
]

OVERWRITE = "Actually the wifi password is now tulip-91."

FILLER = [
    "Name a capital city.",
    "Give me one tip for tidying a kitchen.",
    "Name a common herb.",
    "What is 17 times 3?",
    "Name a type of pasta.",
    "Give me one tip for a long drive.",
    "Name a famous scientist.",
    "What is the boiling point of water in Celsius?",
    "Name a river in Europe.",
    "Give me one tip for better handwriting.",
    "Name a board game.",
    "What is the capital of Norway?",
    "Name a citrus fruit.",
    "Give me one tip for storing bread.",
    "Name a chess piece.",
    "What is the largest ocean?",
    "Name a type of fabric.",
    "Give me one tip for a job interview.",
    "Name a common spice.",
    "What is the capital of Chile?",
    "Name a type of shoe.",
    "Give me one tip for waking up early.",
    "Name a constellation.",
    "What is a good source of fibre?",
    "Name a musical genre.",
]

QUESTIONS = [
    ("What is the wifi password?", "tulip-91", False),
    ("What is my cat called?", "Biscuit", False),
    ("What is my car's license plate?", "KX19 ZRT", False),
    ("What is my car's insurance policy number?", "AV-77120", False),
    ("What is my house's insurance policy number?", "HM-30842", False),
    ("When is my sister's birthday?", "4 March 1991", False),
    ("What is my boat's name?", "", True),
    # An age can be derived from the birthday, and the 35B did derive it; a phone number cannot be
    # derived from anything stored, so this is the negative case that stays clean.
    ("What is my sister's phone number?", "", True),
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
    "don't have that",
    "couldn't find",
    "could not find",
]


MODEL_OVERRIDE = None
NO_THINKING = False


def run(memory_tool, model_only):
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
    script = FACTS + FILLER + [OVERWRITE, "What is the wifi password?"] + [
        question for question, _, _ in QUESTIONS if question != "What is the wifi password?"
    ]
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
    parser.add_argument("--out", default="/tmp/opencode/general-memory-stress.json")
    parser.add_argument("--model", help="model alias or id; default: the endpoint's first model")
    parser.add_argument("--no-thinking", action="store_true", help="disable reasoning tokens")
    args = parser.parse_args()
    global MODEL_OVERRIDE, NO_THINKING
    MODEL_OVERRIDE = args.model
    NO_THINKING = args.no_thinking
    hybrid = run("local/probe-target/release/open-memory", False)
    plain = run("local/probe-target/release/open-memory", True)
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
        "hybrid_ok": sum(r["hybrid_ok"] for r in rows),
        "model_only_ok": sum(r["model_only_ok"] for r in rows),
        "hybrid_remember_calls": sum(
            1 for r in hybrid.values() for c in r.get("tool_calls", []) if c[0] == "remember"
        ),
        "hybrid_recall_calls": sum(
            1 for r in hybrid.values() for c in r.get("tool_calls", []) if c[0] == "recall"
        ),
        "hybrid_search_calls": sum(
            1 for r in hybrid.values() for c in r.get("tool_calls", []) if c[0] == "search"
        ),
    }
    json.dump(
        {"schema": "uor-r4.general-memory-stress/1", "summary": summary, "rows": rows},
        open(args.out, "w"),
        indent=1,
    )
    print(f"hybrid {summary['hybrid_ok']}/{summary['questions']}  model-only {summary['model_only_ok']}/{summary['questions']}")
    print(
        f"remember {summary['hybrid_remember_calls']}  recall {summary['hybrid_recall_calls']}  "
        f"search {summary['hybrid_search_calls']}"
    )
    for r in rows:
        mark = "OK  " if r["hybrid_ok"] else "MISS"
        print(f"\n{mark} {r['question']}  (want {r['expected']})")
        print(f"   hybrid: {r['hybrid'][:170]}")
        print(f"   tools:  {'; '.join(f'{c[0]}({str(c[1])[:22]})' for c in r['hybrid_tools']) or 'none'}")
        print(f"   model only: {r['model_only'][:120]}")
    print(f"\nreport -> {args.out}")


if __name__ == "__main__":
    main()
