# NCQ-001S.1: independent native representation audit

Base ed6d901b89ee99d08987f278b884547b660ced6c. CPU-only owner Mac diagnostic.
No training, production changes, checkpoint changes or promotion.

Input: Wick codex-4403-question-source.6zad0XS4/data-v2, recovered locally
under ~/uor-r4-ncq-inputs/001s. Three consumed JSONL members verified against
manifest.json. Historically exposed SQuAD rows, not prospective generalization.

Run:
```sh
cargo test -p uor-r4-native-vector --example ncq001s_audit
cargo run -q -p uor-r4-native-vector --example ncq001s_audit -- ~/uor-r4-ncq-inputs/001s
```

Results: fit/development 32/32 rows; 30/26 admitted; 8/5 earlier entry
collisions; individual collision ceilings 22/21; complete pair ceilings 8/8
of 16. Eligible same-source question pairs 15/12, zero identical entry arrays.
Oracle-start terminal coordinates 30/26 admitted, zero exact collisions:
length is an explicit coordinate, so this is structural and not evidence of
learned boundary accuracy. Terminal coordinate reconstruction is diagnostic
and duplicates the private native constructor; parity is not independently
tested. Pair sensitivity uses naturally paired questions, not a new
intervention on recurrent state. D87 controls excluded from this audit.
Two planted tests passed. Original source-reader tests previously passed 4/4.

Next: inspect native recurrent state and compare paired questions at identical
causal boundaries; distinguish source occurrence identity, rank and lexical
election. Add actual terminal metric rank with oracle start and frozen weights.
No fit on exposed panels. Preserve all retained facts before promotion.
