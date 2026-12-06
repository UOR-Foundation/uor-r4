# claude-509 order — session-row census: can exact repeats locate the asked name and reach the told value, with no labels and no model? [claude]

Parent: `docs/program/TRUNK-SPEC.md` criteria C5, C6, C7; plan unit P1 of `docs/program/TRUNK-PLAN.md`. Asked for by Casey in the project thread, 6 Dec 02:51Z ("create an implementation plan and execute it"); the unit's design is the chief architect's, not Casey's words. Headline served: M2 blind complete correct replies, 21/128 today, bar 52/128. This unit cannot move it; it decides whether the unit that could (P2, session rows in the model) is built.

## Plain statement
Five units showed that a read works when the name's position is given (slot 92 to 98%, value 94.5 to 97%) and fails when the model must learn to find it (claude-501 to 504). The asked name is, by construction, a repeat: its tokens occur in the question and in the passage. This unit counts, on token streams only, how often a fixed rule over exact repeats finds that earlier mention and puts the told value inside a small candidate set. No model, no frames, no training, no GPU, no sealed panel.

It is an instrument, not a reader: nothing here answers a question, and no result of it is a claim about M2. Token matching outside the model is the reader line the owner dropped (D92/D93); the mechanism under test would live inside the model (spec section 2 item 3) and this census only says whether that mechanism has anything to find.

## Definitions (fixed here)
- **Stream.** For an item, the token ids of `literal_roles_v2` `encode_assistant_prefix` of the single user message, as `claude-501/extract2` builds them (pinned tokenizer `a9fb13f7…ee377`). The read time T is the last position of that stream.
- **Repeat event.** At position t, the longest run of tokens ending at t, of length 1 to 8, that also ends at an earlier position of the same stream; p is the latest such earlier end. One event per t at most.
- **Surprisal of an event.** The sum over its matched tokens of `floor(2^20 * -log2(count(token)/total))`, read from a table of 4,096 integers built once from a TRAIN token stream (S250's unigram counts; a token never seen gets the value for count 1). The table is built with integer arithmetic (a 2^20-scaled log2 by bit length and squaring, tested against known values); no float in the tool.
- **Anchors at T.** The K = 4 events with the greatest surprisal among all events at positions up to T whose surprisal is at least θ; ties to the later event; two events with the same p count once.
- **Candidate set.** For each anchor, the W = 8 positions p+1 … p+8 (inside the stream). At most 32 positions. The existing look-back continuation (`ConversationLookback`, orders 4 to 2) is counted beside it, not inside it.
- **θ.** The largest value on the grid 4, 6, 8, … 40 bits (times 2^20) for which anchor recall on A3 TRAIN real items is at least 98%. Fixed from A3 TRAIN alone, written to `frozen.json`, before any other set is read by the tool.

## Sets
| set | what | role |
|---|---|---|
| A3 TRAIN (5,000 real, 625 no-source) | `claude-502/slot3 gen`, hashes in `claude-502/evidence/a3-SHA256SUMS` | fixes θ |
| A3 validation (1,200 real, 150 no-source) | same generator, disjoint identities | decision |
| A3J joined wordings (1,200 real, 150 no-source if the generator emits them) | `claude-504/slot4 gen joined 1 200`, hash in `claude-504/evidence/a3j-SHA256SUMS` | decision |
| told-fact fine-tune slice of `c0` (TRAIN conversations with gold replies), first 5,000 conversations | Wick, the slice claude-454 trained on | reported only |
| DEV-tune token stream | Wick, as claude-500 | reported only |

Every generated file's hash is checked against the committed sums before it is read. A set that cannot be found or does not match its hash is "not run", not a pass.

## Rows
- **R1 anchor recall.** Real items: the end position of the asked name's mention in the passage is the p of one of the anchors at T. Split by which actor was asked (first-written or later) and by whether the name shares its final token with another actor in the passage.
- **R2 value coverage.** Real items: the passage position of the gold value's token is in the candidate set at T. Also the median and maximum size of the set, and the count of items where another actor's value is in the set too.
- **R3 silence.** No-source items: no event reaches θ at T. Reported beside it: the same rate on real items (must be low; it is 1 minus an upper bound on R1).
- **R4 (reported only) told-fact slice.** For each gold reply token that also occurs in an earlier user message of its conversation and is not in the reply before it: covered by the look-back continuation, by the candidate set at that reply position (anchors over the whole conversation so far, the stream extended by the gold reply up to that token), by either, by neither.
- **R5 (reported only) base rates on DEV-tune.** Per matched length 2, 3, 4: how often the look-back fires, and how often its token equals the next token.

## Decision rule (recorded now)
On A3 validation and A3J separately, with exact Wilson 95% lower bounds:
- **CLEARS:** R1 lower bound at least 95%, R2 lower bound at least 90%, R3 lower bound at least 95%, on both sets. P2 may be put to the owner.
- **FAILS:** R1 point value under 90% or R2 point value under 70% on either set. Session rows as specified cannot carry M2; the plan's "P1 fails" branch applies and no retuned rule (other K, W, θ, lengths) is run in this unit.
- **Anything else: PARTIAL.** Reported with the split that shows where it is lost. P2 is not built as specified; a narrower P2 needs its own ORDER.
R4 and R5 enter no decision.

## Rivals, stated now
- **The generators make it easy.** A3 names are rare multi-token words and each is written once; real conversations repeat common words and write names several times. R4 is the only row on non-generator text and it is reported, not decided on. A CLEAR here is necessary for P2, not evidence that P2 works.
- **A leading-space split.** A name at the start of the message is tokenised without the leading space that the question's copy has. The split by actor in R1 shows it; it is a property of the mechanism, not an instrument fault, and is not patched here.
- **θ fitted on one generator.** It is fixed on A3 TRAIN and A3J uses other wordings; its value and the recall on each side of it are printed.

## Checks before the count (each a stop)
1. Unit tests on planted streams: a repeat of known length and position is found with the right p; ties go to the later event; the cap of 8 holds; a stream with no repeat gives no event; the surprisal table matches hand values for counts 1, 2, total/2 and total.
2. The tool's stream for the first 20 A3 validation items equals the extractor's token ids for them (run `claude-501/extract2`'s tokenisation path, not a copy of it, or compare with ids it wrote).
3. The answer span the tool uses for "the asked name's end" and "the value's token" equals the items' own `facts` fields on all items; any item where the name is not found exactly once in the passage is counted and listed, not dropped silently.
4. One fresh-context review of this ORDER and of the tool before the decision sets are read.

## Scope
`docs/loop/tasks/m2-train-grounded-replies/claude-509/**` only (ORDER, a standalone Rust tool `census/` with its own `[workspace]`, evidence JSON, REPORT). No crate under `crates/` changes. Rust, integer only, no new Python. No binaries, token streams or corpora in git. DEV-test and every sealed panel (H2 block 1, strict panel c, blind128) stay sealed and are not inputs. Runs on Wick CPU, cores not used by other sessions' timed runs.

## Stop list
A check fails and the fix would change a definition above; the A3 hashes do not reproduce; the told-fact slice cannot be identified with certainty (then R4 is "not run"). No second rule, no second θ grid.

## Amendment 1 (6 Dec 2026, after the fresh-context code review, before any real set was read)
1. **Role-protocol tokens form no events.** The reviewer noted that the assistant header after the question may repeat the user header's tokens as a run; if those tokens are rare in TRAIN the run would be an anchor on every item, real or not, and R3 would measure the chat framing instead of the name. So for R1 to R3 events are formed only at positions inside the user content: from position 4 (the extractor's content start, as `data.rs` uses) to the question mark `qm` inclusive, and a run may not extend left of position 4. The read time stays the last position of the stream. For R4 the same holds per message: a run may not include a position outside `user_spans` and `reply_spans`. This changes a definition, so it is made here, in writing, before θ is fitted or any decision set is read.
2. **Hash check is the operator's recorded step.** The committed sums are of the generator items, not of the extractor's `rows.jsonl`, so the tool cannot check them. Before any `rows` run the operator runs `sha256sum -c` on the generator items against `claude-502/evidence/a3-SHA256SUMS` and `claude-504/evidence/a3j-SHA256SUMS`, confirms the extractor manifest names those items, and commits the output as `evidence/hash-check.txt`. A mismatch is "not run".
3. **Stops and extra counts from the review.** `rows` refuses real items with fewer than two facts (an asked-only extraction), exits with an error on a value-token mismatch, uses the row's `order` field for first-written against later, reports the count of items whose asked name does not occur exactly once in the question segment, reports for R1 whether the hitting anchor's own position is in the question segment (reported, not the decision row), and reports "another actor's value in the set" both overall and where gold is in the set too. `fit-theta` prints, per grid value, how many anchors fall in the passage and how many in the question on A3 TRAIN.
4. **Leading-space rival withdrawn for A3.** The extractor tokenises a space before the passage, so a name at the start of the message carries the leading space; the rival stands only for R4's real conversations.

## Amendment 2 (6 Dec, written before theta is fitted and before any R1 to R3 count exists)

Two facts from the operator's stop at step 4 (evidence/stream-format-stop.txt, commit 616c0a46), neither a result:

1. **Token streams carry a 64-byte `UORT` header.** The tool reads headerless u16. The operator strips the header with `tail -c +65` to scratch files outside git and checks each against the payload sha256 recorded in stream-format-stop.txt (`2f95f28a…` for S250, `27099bbe…` for DEV-tune). No source or definition changes.
2. **A3J has no no-source items** (1,200 real, 0 no-source), so R3 on A3J has n = 0 and the rule as written could never read CLEARS. The rule is amended: **R3 is judged on A3 validation alone** (150 no-source items; the 95% Wilson lower bound needs at least 148/150). R1 and R2 are still required on both sets. The `decide` tool is not changed; its line is reported verbatim and will read PARTIAL at best, and the REPORT applies this amended rule beside it. A CLEARS under this amendment is labelled "CLEARS (R3 on A3 validation only; no fresh-wording no-source support)", and P2's pre-registration must add a no-source check on fresh wording before any sealed read.
