#!/usr/bin/env python3
"""A short objective quiz, asked with no tools, to compare two models on knowledge alone.

The memory and calendar suites score a protocol; they would score the same if the model knew nothing.
This asks ten questions with one verifiable answer each, so the difference a larger model makes is
visible, and the failures are readable rather than a score.

It is indicative, not a benchmark: ten items cannot rank models. It is here to answer one question --
does the larger model know more, enough to be worth 2.3x the latency for a conversation that is not
about the stores?

Usage: model_knowledge.py [--model ID] [--no-thinking] [--out REPORT.json]
"""
import argparse
import json
import re
import time
import urllib.error
import urllib.request

ITEMS = [
    # Anchors: the 14B answered all of these, so a miss here is a mistake, not a knowledge gap.
    ("What is the capital of Australia?", ["canberra"]),
    ("In which year did the Berlin Wall fall?", ["1989"]),
    # Harder facts, still one verifiable answer each.
    ("Who painted The Garden of Earthly Delights?", ["bosch"]),
    ("What is the capital of Burkina Faso?", ["ouagadougou"]),
    ("What is the SI unit of electrical conductance?", ["siemens"]),
    ("Which country has the ISO 3166-1 alpha-2 code NZ?", ["new zealand"]),
    ("What is the 100th prime number?", ["541"]),
    # Arithmetic and exact values, where a language model's slip is visible.
    ("What is 97 multiplied by 89?", ["8633"]),
    ("What is the square root of 5929?", ["77"]),
    ("What is the hexadecimal representation of 255?", ["ff"]),
    ("How many degrees are in each interior angle of a regular hexagon?", ["120"]),
    ("If a train travels 240 kilometres in 2.5 hours, what is its average speed in km/h?", ["96"]),
]

WORD = re.compile(r"[a-z0-9]+")


def ask(endpoint, model, question, thinking, max_tokens=160):
    body = {
        "model": model,
        "messages": [
            {"role": "system", "content": "Answer with the answer only, as briefly as possible."},
            {"role": "user", "content": question},
        ],
        "temperature": 0.0,
        "max_tokens": max_tokens,
    }
    if not thinking:
        body["chat_template_kwargs"] = {"enable_thinking": False}
    request = urllib.request.Request(
        endpoint + "/chat/completions",
        data=json.dumps(body).encode(),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=300) as response:
        data = json.load(response)
    message = data["choices"][0]["message"]
    return (message.get("content") or "").strip(), data.get("usage", {})


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--endpoint", default="http://127.0.0.1:8088/v1")
    parser.add_argument("--model", help="default: the endpoint's first model")
    parser.add_argument("--no-thinking", action="store_true")
    parser.add_argument("--out", default="/tmp/opencode/model-knowledge.json")
    args = parser.parse_args()

    try:
        model = args.model
        if not model:
            with urllib.request.urlopen(args.endpoint + "/models", timeout=10) as response:
                model = json.load(response)["data"][0]["id"]
    except (urllib.error.URLError, OSError) as error:
        parser.error(f"no model endpoint at {args.endpoint} ({error})")

    rows = []
    started = time.time()
    for question, expected in ITEMS:
        answer, usage = ask(args.endpoint, model, question, not args.no_thinking)
        lowered = answer.lower()
        ok = any(word in lowered for word in expected)
        rows.append(
            {
                "question": question,
                "expected": expected,
                "answer": answer[:200],
                "ok": ok,
                "tokens": usage.get("completion_tokens"),
            }
        )
        print(f"{'OK  ' if ok else 'MISS'} {question[:50]:52s} {answer[:48]!r}")
    elapsed = time.time() - started
    correct = sum(1 for row in rows if row["ok"])
    report = {
        "schema": "uor-r4.model-knowledge/1",
        "model": model,
        "thinking": not args.no_thinking,
        "correct": correct,
        "questions": len(ITEMS),
        "seconds": round(elapsed, 1),
        "rows": rows,
    }
    json.dump(report, open(args.out, "w"), indent=1)
    print(f"\n{model}: {correct}/{len(ITEMS)}  {elapsed:.1f}s  report -> {args.out}")


if __name__ == "__main__":
    main()
