#!/usr/bin/env python3
"""Run the exact-address memory on a conversational panel and write a reply_panel.

Each panel row's user turns are fed to `memory-chat` in one session; the assistant line after each
user line is that turn's reply. The output is the `{"panel": {"rows": ...}}` shape that
`chat-grade grade-replies` reads, with `turns[].{user, reply}`.

This is the mechanism's gate runner, not a model trainer: the artifact carries the tagger and the
tokenizer hash, and memory answers before anything else. The trunk is left off, so a question the
store cannot answer comes back as an abstention.

Usage:
  slot-gate-v5.py --artifact MODEL.uorlut --tokenizer TOKENIZER.json \
    --panel data/panels/conversational-v5.json --out REPLIES.json [--table TABLE.json]
"""
import argparse
import json
import re
import subprocess
import sys

ANSI = re.compile(r"\x1b\[[0-9;]*m")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--memory-chat", default="target/release/memory-chat")
    parser.add_argument("--artifact", required=True)
    parser.add_argument("--tokenizer", required=True)
    parser.add_argument("--panel", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--table", help="override the artifact's tagger (experiments only)")
    args = parser.parse_args()

    panel = json.load(open(args.panel))
    if not isinstance(panel, list):
        parser.error("the panel must be a JSON array of {id, category, user_turns}")
    rows = []
    for row in panel:
        command = [
            args.memory_chat,
            "--artifact",
            args.artifact,
            "--tokenizer",
            args.tokenizer,
        ]
        if args.table:
            command += ["--table", args.table]
        stdin = "\n".join(row["user_turns"]) + "\n"
        run = subprocess.run(command, input=stdin, capture_output=True, text=True, timeout=300)
        if run.returncode != 0:
            print(f"{row['id']}: {run.stderr.strip()[:300]}", file=sys.stderr)
            return 1
        turns = []
        current = None
        for line in run.stdout.splitlines():
            line = ANSI.sub("", line)
            if line.startswith("user: "):
                current = {"user": line[6:], "reply": ""}
                turns.append(current)
            elif line.startswith("assistant: ") and current is not None:
                current["reply"] = line[11:]
        if len(turns) != len(row["user_turns"]):
            print(
                f"{row['id']}: {len(turns)} replies for {len(row['user_turns'])} user turns",
                file=sys.stderr,
            )
            return 1
        rows.append({"id": row["id"], "category": row["category"], "turns": turns})
    json.dump(
        {"panel": {"schema": "uor-r4.reply-panel/1", "rows": rows}},
        open(args.out, "w"),
        indent=1,
    )
    print(f"{len(rows)} rows -> {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
