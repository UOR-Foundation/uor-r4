#!/usr/bin/env python3
"""A hybrid chat: the exact nine-attribute memory for facts, an open-weight model for language.

Each user turn goes to the memory first. A fact statement is written; a fact question with a stored
value is answered exactly and never sent to the model; a formed address with no value abstains; only
turns the memory cannot address go to the language model. The model sees the store's facts in its
system prompt, so open conversation can refer to them without inventing values.

Usage:
  hybrid_chat.py --artifact MODEL.uorlut --tokenizer TOKENIZER.json \
    --endpoint http://127.0.0.1:8088/v1 [--model ID] [--lm-only] [--json]
"""
import argparse
import json
import subprocess
import sys
import urllib.error
import urllib.request


class Memory:
    def __init__(self, binary, artifact, tokenizer):
        self.process = subprocess.Popen(
            [binary, "--artifact", artifact, "--tokenizer", tokenizer, "--json"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            bufsize=1,
        )

    def turn(self, line):
        assert self.process.stdin is not None and self.process.stdout is not None
        self.process.stdin.write(line + "\n")
        self.process.stdin.flush()
        reply = self.process.stdout.readline()
        if not reply:
            return {"action": "memory_error", "user": line, "facts": []}
        return json.loads(reply)

    def close(self):
        if self.process.stdin:
            self.process.stdin.close()
        self.process.wait(timeout=5)


def list_models(endpoint):
    with urllib.request.urlopen(endpoint + "/models", timeout=10) as response:
        data = json.load(response)
    return [m["id"] for m in data.get("data", [])]


def ask_model(endpoint, model, messages, max_tokens, temperature):
    body = json.dumps(
        {
            "model": model,
            "messages": messages,
            "temperature": temperature,
            "max_tokens": max_tokens,
        }
    ).encode()
    request = urllib.request.Request(
        endpoint + "/chat/completions",
        data=body,
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=300) as response:
        data = json.load(response)
    return data["choices"][0]["message"]["content"].strip()


def trim_history(history, max_chars=6000):
    """Keep the most recent turns within the model's budget. The exact facts are not in this
    history: they ride the system prompt, so they survive when the conversation does not."""
    total = 0
    kept = []
    for message in reversed(history):
        size = len(message["content"]) + 16
        if kept and total + size > max_chars:
            break
        kept.append(message)
        total += size
    return list(reversed(kept))


def facts_prompt(facts, extra):
    lines = ["You are a helpful, concise assistant."]
    if facts:
        lines.append(
            "The conversation's exact memory holds these facts. Treat them as authoritative. "
            "If a fact is not listed, say you do not know rather than inventing one."
        )
        for fact in facts:
            lines.append(f"- {fact['entity']} {fact['attribute']}: {fact['value']}")
    if extra:
        lines.append(extra)
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--memory-chat", default="target/release/memory-chat")
    parser.add_argument("--artifact")
    parser.add_argument("--tokenizer")
    parser.add_argument("--endpoint", default="http://127.0.0.1:8088/v1")
    parser.add_argument("--model")
    parser.add_argument("--system", default=None)
    parser.add_argument("--max-tokens", type=int, default=512)
    parser.add_argument("--temperature", type=float, default=0.7)
    parser.add_argument("--lm-only", action="store_true", help="no memory, for comparison")
    parser.add_argument("--json", action="store_true", help="one JSON object per turn")
    args = parser.parse_args()

    try:
        model = args.model or list_models(args.endpoint)[0]
    except (urllib.error.URLError, OSError) as error:
        parser.error(
            f"no model endpoint at {args.endpoint} ({error}); start llama-server first"
        )
    if not args.lm_only:
        if not args.artifact or not args.tokenizer:
            parser.error("--artifact and --tokenizer are required unless --lm-only")
        memory = Memory(args.memory_chat, args.artifact, args.tokenizer)
    else:
        memory = None
    history = []
    facts = []
    stdout = sys.stdout

    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        if line in ("/reset", "/clear"):
            history.clear()
            if memory:
                memory.close()
                memory = Memory(args.memory_chat, args.artifact, args.tokenizer)
            facts = []
            continue
        routed = {"user": line, "action": "miss", "facts": facts}
        if memory:
            routed = memory.turn(line)
            facts = routed.get("facts", facts)
        action = routed.get("action", "miss")
        if action == "memory_error":
            print("memory-chat failed; check the artifact and tokenizer", file=sys.stderr)
            break
        if action == "answer":
            reply = routed["value"]
        elif action == "abstain":
            reply = "I don't know that."
        elif action == "noted":
            reply = "noted."
        else:
            messages = [{"role": "system", "content": facts_prompt(facts, args.system)}]
            messages.extend(trim_history(history))
            messages.append({"role": "user", "content": line})
            reply = ask_model(
                args.endpoint, model, messages, args.max_tokens, args.temperature
            )
        history.append({"role": "user", "content": line})
        history.append({"role": "assistant", "content": reply})
        if args.json:
            print(
                json.dumps(
                    {
                        "user": line,
                        "assistant": reply,
                        "route": action,
                        "facts": facts,
                    }
                ),
                file=stdout,
                flush=True,
            )
        else:
            print(f"user: {line}", file=stdout, flush=True)
            print(f"assistant: {reply}", file=stdout, flush=True)
    if memory:
        memory.close()


if __name__ == "__main__":
    main()
