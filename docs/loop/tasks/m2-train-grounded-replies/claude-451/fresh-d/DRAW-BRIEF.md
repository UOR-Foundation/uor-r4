# Brief for the author of panel `m2-fresh256d` (29 Nov 2026)

This is the whole task of a fresh-context agent that draws a test panel. It is committed before the draw, so that anyone can check what the author was and was not told. Lab: claude. The author is told nothing about the model that will be tested, and must not look for it.

## What you make

One file, `literals.json`, in the folder `~/work/claude/c451/fresh-d/` on the machine `wick`. You reach it with `ssh wick`. The folder exists and holds one script, `check.sh`. You make nothing else, on wick or on this machine.

A panel generator builds 256 short test conversations from your file. In each, a user states their job and where they live, each followed by one of your values, and then asks for one of the two. The values are nonsense noun phrases, for instance `azure orchard` (do not use that one); they are not real jobs or towns.

## Rules of the seal

- Every command you run has the form `ssh wick '...'`, and works only inside `~/work/claude/c451/fresh-d/`.
- On this machine open nothing: no file of the repository, no git log, no notes, no memory files.
- On wick open no file but your own `literals.json`. Do not read `check.sh`, and do not list or open any other folder.
- No network beyond `ssh wick`.
- Your last message must hold no literal and no word of yours: only what "Report" below asks for.
- Use at most 30 tool calls. No Python: a heredoc to write the file, `jq`, `sha256sum` and `./check.sh` are enough.

## `literals.json`

Shape:

```json
{"len2": ["word word", "..."], "len4": ["..."], "len8": ["..."], "update_init": ["..."]}
```

- `len2`: 10 literals of two words. `len4`: 10 of four words. `len8`: 10 of eight words. `update_init`: 4 of two words.
- Lower-case English words, letters only, one space between words.
- No word may appear twice anywhere in the 34 literals: that is 148 different words. Use no function words such as `the`, `of`, `and`.
- Choose the words yourself, as varied as you can. Do not make them hard on purpose and do not make them easy on purpose: you know nothing about what will read them, and that is intended.

Write the file with one command, for instance:

```sh
ssh wick 'cat > ~/work/claude/c451/fresh-d/literals.json' <<'EOF'
{"len2": ["..."], "len4": ["..."], "len8": ["..."], "update_init": ["..."]}
EOF
```

Then check it:

```sh
ssh wick 'cd ~/work/claude/c451/fresh-d && ./check.sh'
```

The script prints what to change, in words of your own file only, and then runs the generator. What it may say:

- A wrong shape, a wrong number of words, a word used twice: fix what it names.
- Words an older panel already holds: replace each word it names with a new one.
- `token budget exceeded`: a conversation is too long in tokens. The script prints your longest literals in tokens; shorten those. Plainer, more common words usually take fewer tokens.
- `overlap exclusion failed` with counts: one of your literals is the same as, or too like, a phrase of an older panel. Where `min_edit` is under 8, the script names your three literals nearest to an older phrase by a rough count; change those more.

Run it again after each change. When it prints `generator: exit 0, the panel is accepted. Stop here.`, stop: change nothing more. The script keeps each refusal's reason in `attempts.txt`.

## Report

Your last message, and nothing more:

- The output of `ssh wick 'cd ~/work/claude/c451/fresh-d && sha256sum literals.json audit.json && jq -c "{literals_sha256, cases_outside_reader_grammar, audit: .fresh256_audit}" audit.json ; cat attempts.txt 2>/dev/null | wc -l'`. These are hashes and numbers; they hold no word of yours.
- How many times the script refused the file before the generator ran, and the kinds of reason (for instance "repeated word", "old word", "token budget"), without the words.
- Anything in this brief you could not follow, and what you did instead.
