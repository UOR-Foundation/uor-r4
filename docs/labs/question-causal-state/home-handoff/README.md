# Handoff from the first winning home copy

This Wick-local serving diagnostic holds the D11, selective retry, passing
post-job key, addressed assistant opener, one assistant Next, and downstream
release policies fixed. Its three arms run under each of the fixed third-period
states `nothing` and `home`. It accepts the sealed assistant-next dispatch
schema and uses the same 48-token cap. The writer receives verified prompt
addresses, the captured ordinary reply for replay, and no reference suffix.

The writer uses the native ladder read from the active decode decision. A
winning copy carries an absolute address from the same suffix match that
provided the token. The two qualifying ladder outcomes are `copy_without_row`
and `copy_over_row`. Row agreement supplies no copy authority. The one-shot
home gate is scoped to the existing post-job home opener and its next decision.
The handoff requires the winning copy to be the realized native proposal and
its address to be the verified current-user home entry. The first emitted ID
stays the same. Its address becomes the persistent cursor, and the existing
`HomeSpan` uses native `Entry::Next` to read the remaining span and release
after the actual source period.

- `baseline` records the same decision and leaves the inherited source-less
  fallback in place.
- `handoff` attaches the authenticated current-user home address.
- `wrong` compares against the nearest different real prompt address with the
  same first ID, breaking distance ties toward the lower address. A genuine
  current-home winning copy can only be rejected at this comparison. The
  separate ownership guard also rejects a copy from the rival itself. If a
  genuine current-home winner has no rival, the event records `missing_rival`
  and leaves the predecessor behavior in place.

Each pass has `home_handoff` with its mode, configured home and rival addresses,
and a nullable `event`. The event records the zero-based decision index,
comparison and winning copy addresses, token, ladder winner, status, and
realized address. A latched event also has the nullable `period` step and
`release` observation on the enclosing `home_handoff` object. The release
carries the actual next mode, period-address cursors, lookup outcome, and the
step with raw stock and realized words or the exhaustion decision. Use
`home_span` to inspect every expected and realized copy address, including the
period. `home_gate`, `assistant_next`, all primary and retry passes, and
`home_release_lookup` retain the predecessor evidence.

## Reproduce on Wick

Use an isolated copy of the source in the sealed predecessor writer at
`/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-assistant-next/writer`.
The patch is relative to that already patched source. Stage this directory in
the source at the same repository-relative location, then run the following
from its source root.

```sh
p=docs/labs/question-causal-state/home-handoff
cp "$p/home_handoff.rs" crates/uor-r4-discrete/src/home_handoff.rs
patch --fuzz=0 -p1 < "$p/native.patch"
CARGO_TARGET_DIR="$WRITER_ROOT/test-target" cargo test --release --offline --locked -p uor-r4-reader-runtime
CARGO_TARGET_DIR="$WRITER_ROOT/target" cargo build --release --offline --locked --manifest-path "$p/Cargo.toml"
"$p/calibrate-wick.sh" "$WRITER_ROOT" "$PREDECESSOR_RUN"
"$WRITER_ROOT/target/release/home-handoff" "$D11" "$STATE" "$ARM" "$INPUT" > "$TRACE"
```

The calibration verifies predecessor seals, reruns the untouched Next writer
and compares its exact output against the predecessor's sealed bytes. Then it
compares canonical baseline and wrong outputs against those same results with
only `home_handoff` removed. The checker validates matched prefixes, winning
copy provenance, the carried period, the following proposal or exhaustion,
and the distinct same-ID address when present. Historical missing-rival cases
are reported separately from actual wrong-address challenges. The runtime
suite covers row agreement, copy wins with and without an opposing stored row,
copy priority when disabled, same-ID rival rejection, and the existing retry,
cursor and release boundaries.

Final source, binary, and calibration seals are in the writer directory at
`/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-home-handoff/writer`.
