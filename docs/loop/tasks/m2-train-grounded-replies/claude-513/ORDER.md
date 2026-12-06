# claude-513 order — census: a value-side address for told facts (no model, $0) [claude]

Parent: `docs/program/TRUNK-SPEC.md` C3 (compute every address), `TRUNK-PLAN.md` P2 result. Predecessor: claude-512, stopped at G0d: the question-side address (exact repeats) holds the first value token on 34% of told replies. Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128.** This unit moves no headline; it decides whether a build is worth ordering. Owner state: no card is open; this is a $0 measurement on Wick CPU under the standing direction to decide such calls.

## Plain statement
claude-512 looked for the value by starting from the question. This census starts from the other side: **what the user stated**. Candidate positions are the rare-token spans of the user's earlier messages, found by per-token surprisal alone. The question plays no part in the address; it would only rank the candidates (the trained part, not measured here).

Why it could matter for the headline: the trained all-position read reached 51/128 blind (claude-469) and then failed on unseen wordings (claude-468 "current residence" 0/20). If the candidate set is only the few stated values, then a session with one stated fact needs no wording match at all.

## The rule (computable while streaming; constants are swept, not tuned to a result)
- A token is **rare** if its unigram surprisal (the claude-509 table, 2^20-scaled) is at least τ bits, τ ∈ {8, 10, 12, 14, 16, 18}.
- A **run** is a maximal stretch inside one user message whose rare tokens are at most G non-rare tokens apart, G ∈ {0, 2}. Role markers are never in a run.
- The **last sentence of the latest user message** (the question) is excluded.
- The set is the positions of the most recent runs, whole runs only, up to 32 positions.

## What is counted, per kind and overall, for each (τ, G)
Gold span of a reply: the longest contiguous run of reply tokens that also occurs in the user messages before the reply (latest occurrence). Replies with no such run of at least one rare-at-τ=8 token are counted as "no gold" and reported.
- `start`: the gold span's first position is in the set. `whole`: every gold position is.
- `sole`: the set has exactly one run and it holds the gold start (no ranking needed).
- runs per reply (mean, and the share with 1, 2, 3, 4+), set size before the cap (mean, max), share of replies where the cap dropped a run.

Files: the claude-468 `v2` and claude-477 `v2-noack` TRAIN dialog files on Wick, pinned by the hashes in the claude-512 REPORT.

## Decision rule (recorded now)
- **Pass:** some single (τ, G) has `start` ≥ 95% overall and ≥ 90% on every kind, on both files, with the cap dropping a run on under 1% of replies. Then a build ORDER is written for the filtered read fed by this rule, with the claude-512 revision's data and gate items, and with `sole` and the runs table deciding what the ranking must learn.
- **Fail:** no (τ, G) does. The surprisal address is closed with the table as its record. No further candidate rule is tried on these files; the told-fact question goes to the coordinator and the owner as an M2 rescope.

## Known limit, stated before the numbers
These files use invented words as values, so surprisal finds them by construction. A pass here says the address works on this generator and on any panel built the same way. It does not say it works for ordinary values ("Paris", "blue"). A build ORDER after a pass must carry a second census on dialogs with ordinary-word values before any training.

## Scope
One subcommand `value-census` beside `rows-coverage` in `claude-511/trainer`, its test, the REPORT. No model, no GPU, no training.
