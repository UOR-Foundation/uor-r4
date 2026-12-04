# Draw brief: claude-484's sealed blind panel

Lab: claude. Committed before the draw; the drawer receives this text as its whole instruction.

## Who draws, and what they never see

- **The drawer is a fresh-context agent of the claude lab, started for this draw only.** It is a same-lab draw, recorded as such, and open to a later cross-lab audit (§5.5). The owner asked for it on 2026-12-04 at 08:53:31Z ("Draw one fresh sealed blind panel").
- The drawer works only on Wick, through `ssh wick`, inside `~/work/claude/c484/draw/`.
- It opens no other file, on Wick or in the repository. In particular it never reads:
  - claude-468's to claude-483's work, this unit's other files, or any checkpoint;
  - `gate0f_data.rs` or the training files;
  - the `m2-fresh256` panel or its generator's source;
  - any earlier panel or literal file, claude-469's, claude-473's, claude-476's and claude-478's sealed panels included.
- `check.sh` compares the draw against those files and prints only the drawer's own words that collide, never theirs.
- The top session never sees the drawer's words. The drawer reports only SHA-256 values and counts. The top session first reads the panel after the verdict.

## What the drawer writes: `~/work/claude/c484/draw/literals.json`

```json
{
  "len2": ["10 values of 2 words"],
  "len4": ["10 values of 4 words"],
  "len8": ["10 values of 8 words"],
  "update_init": ["4 values of 2 words"],
  "queries": {
    "job": ["6 ways to ask what my current job is"],
    "home": ["6 ways to ask where I currently live"]
  }
}
```

- **Values** are told to the model as a person's job or home ("My current job is …", "I currently live in …"). Every value is used as a job in one conversation and as a home in its pair mate. So each value is a neutral phrase that reads acceptably as either: a short noun phrase or a small scene, not a real job title or a real place name.
  - Lower-case letters and single spaces only.
  - No word used twice across all 34 values.
  - Plain, real English words that are uncommon enough not to occur in the project's training data or older panels.
  - Keep words short: an 8-word value must fit in 31 tokens.
- **Wordings** are the drawer's own natural English, written from scratch:
  - six ways a person might ask for their current job, and six for where they currently live;
  - questions and requests mixed in whatever proportion the drawer thinks natural;
  - each wording asks for that one fact only, names no value, and is one line of plain ASCII that starts with a capital and ends in `?` or `.`;
  - keep each under about 12 words, because a whole conversation must fit in 128 tokens.

## The loop

1. Write `literals.json`.
2. Run `bash check.sh` from that folder.
3. Change only what it names, and run it again. Repeat until it prints `the panel is accepted and sealed`.
4. Stop at that point. Write no other file. Never edit `check.sh`. Never open `sealed/`.

`check.sh` (committed beside this brief) refuses, fail-closed:

- a value word found in `gate0f_data.rs` (it holds the v1, v2, v3 and v4 tables), the `m2-fresh256` generator, the historical curriculum files, claude-451's drawn sets, or claude-469's, claude-473's, claude-476's or claude-478's sealed panel;
- a value found as a whole phrase in the v1, v2, v2-noack, v3 or v4 training file;
- a wording that names a word of a value;
- a wording found inside `gate0f_data.rs`, the training files (v1, v2, v2-noack, v3 and v4), the `m2-fresh256` generator or claude-469's, claude-473's, claude-476's or claude-478's sealed panel (lower-cased, without its final mark);
- a wording equal to an `m2-fresh256` question;
- anything the panel generator refuses: shape, balance, tokenizer, the token budget, and exact, n-gram and edit-distance closeness to the 74 historical and 34 `m2-fresh256` literals.

On acceptance it writes `sealed/inputs.json` and `sealed/labels.json` (256 rows, 128 pairs, the five strata of `m2-fresh256`, tokenizer encoding identical to `a9fb13f7…`), makes them and `literals.json` read-only, and prints their SHA-256 values.

## What the drawer reports, and nothing else

- the three `sha256sum` lines and the row count that `check.sh` printed on acceptance;
- how many times it ran `check.sh`, and the number of lines in `attempts.txt`.

It never quotes a value or a wording, in its report or anywhere else.
