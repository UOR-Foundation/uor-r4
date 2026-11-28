# Authenticated span-release serving panel

This finite panel uses three fresh authored fact families, each with 7, 8 or 9
actual bound tokenizer IDs in the first value. Within each family two fact orders,
two wording families and the two reply requests are fully crossed. Each of the 12
matched pairs shares all facts and source tokens. Its question alone requests
termination after the first fact or continuation into a second original fact.
A different original fact in every passage has the same first token ID. Three
additional rows request unspecified, denied or expressly excluded information.
The author file, raw prompts, independent grade key, exact authority, perturbed
claims and scheduled arms were sealed on Wick before decoding.

The grader rebuilds protocol-2 IDs and the legal user range from the raw authored
prompt with the artifact-bound tokenizer. It aligns the authored value surfaces
to original byte boundaries and assigns absolute prompt addresses. It tokenizes
the separately assembled human response and appends the actual protocol EOS to
check exact replies and the first different committed token. The grader checks
the unchanged historical and current-base ordinary client records, and compares
trace-on and trace-off emission on bounded anchors. It reads the audit trace to
check claimed and copied addresses, self-fed input length and previous tokens,
the requested next action, whether EOS occurred, and whether a cap, delimiter,
rejection or authenticated endpoint preceded it.

Historical, current-base and new ordinary authenticated runs cover all rows.
Stock defaults and quiet authenticated runs cover one paired anchor per length
and all three unsupported rows. The explicit diagnostic runs supplied correct,
native and swapped next actions throughout the supported grid. Anchor runs
exercise a same-first-ID address from the competing fact, a claim ending one
token early or late, missing claim, missing proof, and authority tied to the wrong
prompt. Two anchors exercise a second claim with the wrong address. The
delimiter control deliberately binds matching claim and authority through the
period after a true 7-token value, exposing delimiter release independently of a
claim/authority mismatch. Three unsupported examples receive an original
lexical claim without fact authority. The quiet correct-action control covers
the six supported anchors. All runs use balanced D11, protocol 2, greedy
temperature zero, seed zero and a 16-token decode limit.

Use a private fresh output directory on Wick with the pinned tokenizer, clients
and balanced D11 from the study restore instructions. The program builds against
the repository tokenizer and has no dependencies on the diagnostic transition.

```sh
cargo build --offline --locked --release --manifest-path "$PANEL_SOURCE/Cargo.toml" \
    --target-dir "$TARGET"
"$TARGET/release/span-panel" freeze "$TOKENIZER" "$AUTHOR" "$PANEL"
"$TARGET/release/span-panel" run "$TOKENIZER" "$PANEL" "$HISTORICAL" "$BASE" \
    "$DIAGNOSTIC" "$BALANCED" "$CAPTURE"
```

The capture wrapper can collect the `historical`, `new` and `diagnostic` job
groups independently. The `grade` command accepts those tapes and rewrites the
full record in the original frozen job order.

```sh
"$TARGET/release/span-panel" capture "$TOKENIZER" "$PANEL" "$HISTORICAL" "$BASE" \
    "$DIAGNOSTIC" "$BALANCED" "$OUT_HISTORICAL" historical
"$TARGET/release/span-panel" capture "$TOKENIZER" "$PANEL" "$HISTORICAL" "$BASE" \
    "$DIAGNOSTIC" "$BALANCED" "$OUT_NEW" new
"$TARGET/release/span-panel" capture "$TOKENIZER" "$PANEL" "$HISTORICAL" "$BASE" \
    "$DIAGNOSTIC" "$BALANCED" "$OUT_DIAGNOSTIC" diagnostic
"$TARGET/release/span-panel" grade "$TOKENIZER" "$PANEL" "$CAPTURE" \
    "$OUT_HISTORICAL/records.jsonl" "$OUT_NEW/records.jsonl" "$OUT_DIAGNOSTIC/records.jsonl"
```

The deterministic outputs are `records.jsonl`, `scores.jsonl` and `summary.json`.
The raw decoder records retain every JSON field except the relocated absolute
artifact path, together with the subprocess stderr. Full prompts, keys and
per-case data remain in private custody. A word sequence through EOS and a
correct original-address sequence have separate scores. Supplied actions
establish a serving ceiling for the frozen panel and do not grade learned action
selection or source admission.
