<!-- freshness: sources=CHARTER.md,PLAN.md,docs/research/JOURNAL.md checked=779cafc7741e36b456739db354a63a43a55c0ca2 -->
# Documentation style

Rules for pages in `docs/` and for the repository front page. They exist so a reader arriving from
outside can tell what is measured, what is proposed and what failed, without knowing the project's
history. The charter's evidence rules ([CHARTER.md](../CHARTER.md) §4) override anything here.

## Voice

- **Plain and specific.** Say what happened, on what data, with what number. "The dense core scored
  5.4984 bits against 5.6238" — not "the new architecture shows strong results".
- **No marketing.** Avoid *revolutionary*, *breakthrough*, *state of the art*, *solves*, *proves*.
  A result is a measurement at a named scope.
- **Lead with the limit.** If a result has a scope or a caveat, put it in the same section, not in a
  footnote. The pages that age best are the ones that state what they do not show.
- **Active, present tense** for what exists; past tense for what ran.
- **Second person** for instructions ("open **Models**", "run the command").

## Claims and numbers

- Label claims **proof**, **measurement** or **hypothesis** ([formal_vocabulary.md](formal_vocabulary.md)).
- Every number names its source, by relative link to the record or page that holds it. A number with
  no record does not belong on the page.
- Report the **bar and the controls** beside the result, not in another file.
- Give **negatives first** in reports, and keep them. A negative closes a configuration, never a
  mechanism.
- Never restate a result as stronger than its record. If the record says a question is open, the page
  says it is open.
- `NOT_RUN` is not a pass. `UNAVAILABLE` is not a negative.

## Page template

```md
<!-- freshness: sources=<paths that invalidate this page> checked=<40-hex commit> -->
# Title

**In one paragraph.** What the page is for and what the reader will learn.

## <Sections that answer the question in order>

## Sources

- The record at `../path/to/record.md`
```

- The first paragraph states the page's purpose; no "Welcome" and no history before the point.
- One `#` heading per page. `##` for sections, `###` only when a section really has parts.
- End with sources or "Go deeper" when the page cites records.
- Tables for measurements; prose for reasoning. Do not bury a number in a sentence when a table fits.

## Status vocabulary

| Term | Use for |
|---|---|
| **COMPLETE / CURRENT / POSITIVE / MIXED / NEGATIVE / OPEN / BUILT** | Research-line status, as defined in the [journal](research/JOURNAL.md) |
| **ACTIVE / READY / PARKED** | Mechanism status only, from the [mechanism board](mechanisms/README.md) |
| **proof / measurement / hypothesis** | The kind of claim, per the formal vocabulary |

Do not invent a fourth mechanism status; there is no "retired".

## Links and paths

- Use **relative** links inside `docs/` so the book and GitHub both resolve them.
- Link to the **record**, not to a summary of the record, when citing a measurement.
- Do not rewrite a dated record or a decision to match a newer view. Add a new page or a note that
  points at it; the archive is evidence.

## Figures

- Prefer **SVG** for diagrams, with explicit `viewBox`, a `<title>`, a `<desc>`, and the existing
  palette (`--bg`, `--panel`, `--ink`, `--body`, `--muted`, `--rule`) including a
  `prefers-color-scheme: dark` block.
- Every figure has **alt text** that describes what it shows, and a caption that says what it does
  not claim, when relevant.
- Screenshots are dated in the caption; do not present an old capture as current.

## Freshness markers

Pages that summarise changing sources open with:

```md
<!-- freshness: sources=PLAN.md,docs/labs/path/to/record.md checked=<40-hex commit> -->
```

`sources` are files or globs whose change should make a reader re-check the page. `checked` is the
commit at which they were verified. Do not list the page itself or other prose pages as sources.
`cargo run -p xtask -- book-fresh` reports stale and unrecorded pages (advisory).

## Lab tags

Work done by an AI research lab names the lab in the claim, PR, review and comment (`[lab <name>]`).
In docs, tag a paragraph when it reports that lab's result and attribution matters; do not tag every
sentence.

## Before opening a docs pull request

```sh
cargo run -q --locked -p uor-r4-claim-wording -- .
cargo run -q --locked -p xtask -- links
cargo run -q --locked -p xtask -- book-fresh
```

- No broken relative link in the files you changed.
- No unlinked "proves" / "exact equivalence" wording (the claim-wording gate).
- The figure parses and renders in both colour schemes.
- The page says what is true now, and points at the record for every number.
