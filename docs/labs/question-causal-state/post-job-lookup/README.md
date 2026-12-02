# First post-job lookup diagnostic

The diagnostic uses the native integer reader and fixed D11 from the
`20261121-codex-fourth-home` Wick run. It instruments both opening offsets
1 and 2 and the first decision after the actual job opener and first
emitted period. Each first pass and retry is traced independently. The
input uses the same strict schema as the frozen writer. The patch applies
to the predecessor's patched source.

From a separate copy of the predecessor source on Wick, with this package
under `docs/labs/question-causal-state/post-job-lookup`:

```sh
p=docs/labs/question-causal-state/post-job-lookup
patch --fuzz=0 -p1 < "$p/native.patch"
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
"$CARGO_TARGET_DIR/release/post-job-trace" "$D11" "$STATE" both "$INPUT" > "$TRACE"
jq -e -f "$p/verify-observations.jq" "$TRACE"
jq -S -f "$p/verify-parity.jq" "$TRACE" > "$STRIPPED"
jq -S . "$FROZEN_OUTPUT" > "$FROZEN_NORMALIZED"
cmp "$STRIPPED" "$FROZEN_NORMALIZED"
```

`STATE` is `nothing` or `home`. Use the same state, arm and strict input
for the frozen writer.

Each `.baseline.passes[]` adds `opening_reads` and, when the boundary is
queried, `post_job`. The `selector` records native row traversal and the
winning form, tier, key and token. The `inventory.rows` lists the applicable
own, tail and shared tiers even when selection stopped before reaching
them. An absent row has `present: false` and no entries. Each live slot
records integer right and wrong counts, readable token and source address,
and eligibility. `selector.reads` supplies the ranking and agreement modes.
The precise score compares `right / (right + wrong + 1)` with integer
cross-products. Earlier forms keep across-form ties after the native
read-before-token comparison. Temporary rows are marked separately from
stored rows. Inventory is observational and does not assign winners.

When the form reader does not win, `ladder` records the actual fallback
output, all suffix keys and pair key, occupied slots as
`[slot, token, count]`, copy candidate, the row-output rung and the
trust-decision rung where copy and row output disagree. A 128-bit word
is serialized as four high-to-low 32-bit words.

`proposal_source_witness` identifies the selected-row or agreement read that
can explain a native proposal's source. The witness uses the native
source-read ranking and the actual proposed source. Cursor diagnostics can
change the proposal's source during emission, so inspect `emitted_step`
and its action separately. `period_step` records the actual preceding
period, and an exhausted decision has a proposal and emitted token of null.

After the raw output manifest is checked, the independent grade rows can
join both traced runs by ID for source and fallback interpretation:

```sh
jq --slurpfile nothing "$TRACED_NOTHING" --slurpfile home "$TRACED_HOME" \
    -f "$p/interpret.jq" "$GRADES" > "$INTERPRET_ROWS"
jq -f "$p/interpret-summary.jq" "$INTERPRET_ROWS" > "$INTERPRET_SUMMARY"
```

The join derives source roles from tokenized turn markers, checks that
each carried or fallback-copy address names the expected token, and keeps
discarded and retained passes separately. It reconstructs the ladder copy
address from the latest prior occurrence of the actual suffix pair.
