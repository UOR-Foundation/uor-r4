# claude509-census: literal readings of ambiguous points in ../ORDER.md

1. **Passage** (check 3) = `ids[..qstart]`, `qstart` = one after the last `dot_id` before `qm`
   (default 4), exactly as `claude-502/slot3/src/data.rs`; so `manifest.json` (`dot_id`) is read
   beside `rows.jsonl`. `frames.i32le` is never read.
2. **R3 "no event reaches θ at T"** = the anchor set at T is empty (no event at any position <= T
   has surprisal >= θ), not only the event at T. This makes the real-item rate <= 1 - R1, as stated.
3. **Same p counted once**: events ranked by (surprisal desc, t desc); an event whose p is already
   held by a higher-ranked anchor is skipped and the next one taken, until K = 4.
4. **Candidate clip "inside the stream"** = positions <= the read time T (for R1-R3 T = last
   position, so <= len - 1; for R4 T = the position before the reply token).
5. **θ when no grid value reaches 98%**: frozen.json is still written (grid table, `theta: null`),
   fit-theta exits non-zero, and rows/told refuse it. Recall uses the point value (k*100 >= 98*n).
6. **Wilson 95%** uses z = 1.96 exactly; bounds are floored parts per million; the square root is
   rounded up so a bound is never overstated. An empty set (n = 0) has bound 0 and cannot clear;
   n = 0 for R1 or R2 counts as FAILS, n = 0 for R3 (no no-source items) can at best be PARTIAL.
7. **R4 eligibility**: reply token at r is counted if it occurs in a user span ending at or before
   its reply's start, and not in `ids[reply_start..r]`. Look-back covers it if the read after
   `ids[..r]` names that token; the candidate set covers it if a candidate position (<= r - 1)
   holds that token (the token, not the position, since r is new). Anchors: conversation so far.
8. **R5**: every position with a next token is counted (also when the next token is BOS); per
   order 2/3/4, "fires" = reads of that order / positions, "equals next" = correct / fires.
9. **Unigram counts** include every token of the stream, BOS 0 included; a count of 0 takes the
   count-1 surprisal. Token ids >= 4,096 are an error.
10. **R1/R2 splits**: "first-written" = `asked_fact == 0` (facts are in written order); "shares
    its final token" = the token at the asked name's end equals another fact's name-end token.
    Median set size is the lower median.
11. Every output is written with create-new: no output, frozen.json included, is ever overwritten.
12. ORDER check 2 holds by construction (the tool reads the extractor's own `ids`); the A3/A3J
    hash checks against the committed SHA256SUMS are the operator's step before running the tool.
13. **Amendment 1, events**: R1-R3 events (`rows`, `fit-theta`) exist only at t in [4, qm]; a run and its
    earlier occurrence lie wholly in [4, qm] (`item_events`). R4 (`told`): both lie wholly inside one
    user or reply span each (`repeat_events_seg`). Read time stays the last position.
14. **Amendment 1, `rows`**: errors on a real item with fewer than two facts and on a `value_tok`
    mismatch (no longer listed). First-written = the row's `order` == 0; `asked_fact == 0` is used only
    if `order` is absent. New fields: `asked_name_not_exactly_once_in_question_segment` (count, ids; the
    segment is ids[qstart..=qm]), `r1.hits` and `hits_whose_anchor_t_ge_qstart`,
    `items_with_another_actors_value_in_set` (overall) and `..._and_gold_in_set` (+ `items_with_gold_in_set`).
15. **Amendment 1, `fit-theta`**: per grid value `anchors_in_passage_t_lt_qstart` and
    `anchors_in_question_t_ge_qstart`, counted over the anchors at T of the real items.
16. Test fixtures were shifted by 3 tokens so names start at position 4, as real extractor rows do.
