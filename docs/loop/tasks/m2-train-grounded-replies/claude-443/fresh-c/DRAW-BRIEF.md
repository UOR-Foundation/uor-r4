# Brief for the author of panel `m2-fresh256c` (22 Nov 2026)

This is the whole task of a fresh-context agent that draws a test panel. It is committed so that anyone can check what the author was and was not told. Lab: claude. The author is told nothing about the model that will be tested, and must not look for it.

## What you make

Two files in `local/c443/fresh-c/` (a folder git ignores; make it), and nothing else:

1. `literals.json`: new made-up values for a test panel.
2. `wording.json`: new ways to say and to ask two facts.

A panel generator builds 256 short test conversations from them. In each, a user states their job and where they live, each followed by one of your values, and then asks for one of the two. The values are nonsense noun phrases, for instance `azure orchard` (do not use that one); they are not real jobs or towns.

## Rules of the seal

- Open none of these: anything under `docs/research/`, any `DECISION.md`, anything under `docs/harness/prep/`, anything under `crates/`, `local/` outside `local/c443/fresh-c/`, the git log, and `docs/labs/m2-fresh-heldout-panel/instrument/src/lib.rs`. Use no network and no `ssh`.
- You may read `docs/loop/tasks/m2-train-grounded-replies/claude-443/reword/wording-dev.json` and `wording-dev2.json` in the same folder (two small files): they hold wording already used, which yours must not repeat.
- Your last message must hold no literal and no wording of yours: only what "Report" below asks for.
- Use at most 30 tool calls. No Python: `jq`, `shasum` and the commands below are enough.

## 1. `literals.json`

Shape:

```json
{"len2": ["word word", "..."], "len4": ["..."], "len8": ["..."], "update_init": ["..."]}
```

- `len2`: 10 literals of two words. `len4`: 10 of four words. `len8`: 10 of eight words. `update_init`: 4 of two words.
- Lower-case English words, letters only, one space between words. No content word may appear twice anywhere in the 34 literals (107 or more distinct content words; avoid function words such as `the`, `of`, `and` altogether).
- Choose the words yourself, as varied as you can; do not reuse the example above or any word from the two wording files.
- The generator checks the file and refuses it with a reason (a word it has seen in an older panel, a repeated word, two literals too alike, a token budget). Change what it names and run it again until it prints a summary. Run it as:

```sh
CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=local/claude-target-inst ~/.cargo/bin/cargo run --release --manifest-path docs/labs/m2-fresh-heldout-panel/instrument/Cargo.toml --locked -- --literals local/c443/fresh-c/literals.json > local/c443/fresh-c/audit.json 2> local/c443/fresh-c/audit.err; echo "exit $?"; tail -3 local/c443/fresh-c/audit.err
```

  Keep each refused attempt's reason in `local/c443/fresh-c/attempts.txt` (one line each, the reason only).

## 2. `wording.json`

Shape (one level, named `other`; index 0 is the job, index 1 is the home):

```json
{"levels": {"other": {
  "statements": [["<job opening>", "<job opening>", "<job opening>"], ["<home opening>", "<home opening>", "<home opening>"]],
  "queries": [["<job question>", "<job question>", "<job question>"], ["<home question>", "<home question>", "<home question>"]]
}}}
```

- A statement opening is the start of a sentence that the value finishes: the generator writes opening, a space, the value, a period. `My occupation is` is an example of the form (it is in the files of used wording, so not yours to use). Three openings that tell the user's job, three that tell where the user lives. No trailing space, no period.
- A question is a whole user turn that asks for that one fact, ending in `?` or `.`. Three that ask the job, three that ask the home.
- Write them as different people would naturally say these things, in plain English, each in different words from the others. Do not make them hard on purpose and do not make them easy on purpose: you know nothing about what will read them, and that is intended.
- None may equal, or differ only in case or punctuation from, a statement opening or question in the two files of used wording, or any of: `My home is in`, `I make a home near`, `I make home near`, `My current job is`, `I live in`, `What is my current job?`, `Where do I live?`.
- Single spaces only, plain ASCII, no quotation marks inside a string.

Then encode it (this writes token ids; it must exit 0):

```sh
CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=local/claude-target-inst ~/.cargo/bin/cargo run --release --manifest-path docs/labs/m2-fresh-heldout-panel/instrument/Cargo.toml --locked -- --encode local/c443/fresh-c/wording.json local/c443/fresh-c/wording-ids.json; echo "exit $?"
```

## Report

Your last message, and nothing more:

- `shasum -a 256` of `literals.json`, `wording.json`, `wording-ids.json` and `audit.json`.
- From `audit.json`, numbers only: `jq '{literals_sha256, cases_outside_reader_grammar, seals: .fresh256_seals}' local/c443/fresh-c/audit.json`, and the audit's overlap and control counts if you can print them as numbers without printing a literal.
- How many generator runs were refused, and the kinds of reason (for instance "repeated word", "old word"), without the words.
- Anything in this brief you could not follow, and what you did instead.
