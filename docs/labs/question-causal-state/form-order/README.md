# Physical entry order after the released Your

The diagnostic replays verified ordinary replies and uses the frozen D11 reader,
verified selective retry, passing post-job key, addressed assistant opener,
single assistant Next, authenticated home handoff, and existing release
operators. It accepts the same unlabeled dispatch schema as the preceding
home-handoff writer and uses the same 48-token ceiling. The two CLI states
select the existing populated third-period `nothing` and `home` policies.

The intervention is eligible at the first active form-1223 carry lookup after
the actual home-span period release emits the served job anchor `Your` (2997).
The period must have come through the authenticated home-span path. Both a
native verified rebase and the prior authenticated fallback handoff qualify
under that policy. The selector looks for its exact pointer `[2,7,0,0,0]`
and literal `[1,0,0,0,1541]`, each readable and at or above the existing
right-count threshold, in the actual rows as they are consulted. The native
arm observes their stored order. The reversed arm makes a one-lookup copy of
the first qualifying row, exchanging the two physical slots together with
their right and wrong counts. Other entries keep their slots and counts.
The existing selector ranks the effective row with the artifact's policy
and carries the addresses from its selected read. The substitution is scoped
independently for the primary and any genuine retry pass.

The precise ranker prefers a pointer to a literal when their precision ties.
With the frozen artifact, a physical swap can change the winning physical slot
while preserving the winning original entry, emitted ID, and copy address.
If a row or its two readable competitors are absent, the trace retains that
attempt and selection can fall through on its existing path.

Each pass adds `form_order` with the mode and a nullable `event`. The event has
the actual decision with its incoming and lookup cursors, whether a swap
touched it, the natural selection outcome, the selected effective slot and its
original slot if a form won, and the realized emitted token and source.
The `rows` entries identify every consulted form-1223 answer row by tier,
history, tail and retry key. Their `prior` and `effective` arrays record the
physical slot, origin slot, rank, entry words, counts, and candidate token and
address. Use `pair` and `swapped` to distinguish prior eligibility from physical
substitution, and `job_carry.decisions[0].lookup` to inspect the same row in the
actual selector trace. Exhaustion retains the event with a null emitted token
and address. A null event means the pass never reached the eligible decision.

## Reproduce on Wick

Use an isolated copy of the source in the sealed predecessor writer under
`/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-home-handoff/writer`.
The patch is relative to that source. Stage this directory at the same
repository-relative location inside your copy, then run from the source root.

```sh
p=docs/labs/question-causal-state/form-order
cp "$p/form_order.rs" crates/uor-r4-discrete/src/form_order.rs
patch --fuzz=0 -p1 < "$p/native.patch"
CARGO_TARGET_DIR="$WRITER_ROOT/test-target" cargo test --release --offline --locked -p uor-r4-reader-runtime
CARGO_TARGET_DIR="$WRITER_ROOT/target" cargo build --release --offline --locked --manifest-path "$p/Cargo.toml"
"$p/calibrate-wick.sh" "$WRITER_ROOT" "$PREDECESSOR_RUN"
"$WRITER_ROOT/target/release/form-order" "$D11" "$STATE" "$ARM" "$INPUT" > "$TRACE"
```

Calibration validates the predecessor seals, replays its historical handoff
output byte-for-byte in both third-period states, then verifies the new native
output byte-for-byte after dropping the single added trace field. It checks
that the observed reversed candidate permutation reaches the real selector,
with changes confined to the targeted row's slot observations on this
historical input. Finite tests exercise both empty-key families, prove physical
order can change the answer under count-only ranking, and isolate class
priority and same-class ties under precise ranking. Missing rows and
unreadable pointers exercise the nonhit trace. This is frozen serving
calibration. Fresh evaluation is a separate run.

The source, binary and calibration manifests are retained under
`/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-form-order/writer`.
