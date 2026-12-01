# Wording and fact panel

The two source passages are previously opened TRAIN material from 4404. Rank uses source IDs 30 and 31. Dates use source IDs 26 and 27, with the chronology neutralized in both fact assignments before the dates are exchanged. The construction reuses genuine facts and writes matched questions for this comparison. The held editor writes two new wording families independently of the training editor. Its private JSON is opened only after the builder verifies the sealed training packet.

```text
v4-wording-fact-panel train TOKENIZER TRAIN_EDITORIAL NEW_TRAIN
v4-wording-fact-panel eval TOKENIZER TRAIN_EDITORIAL TRAIN_PANEL HELD_EDITORIAL HELD_SHA PREVIOUS_4406_EVAL NEW_EVAL
v4-wording-fact-panel grade EVAL CAP FROZEN_ORDINARY REPEATED_ORDINARY DIVERSE_ORDINARY NEW_GRADE
```

The private training editorial file supplies original `passages.rank` and `passages.date` strings and a `questions` object. Its four slot names in evaluation order are `city_rank`, `education_rank`, `founding_year`, and `degree_year`. Each slot has three training questions in canonical, alternate 1, and alternate 2 order. The independently sealed held editorial file uses the same question keys with two questions per slot and passages structured as `passages.{rank,date}.{original,swapped}`. The builder verifies that the held original passages exactly equal the training originals and that the reversed passages change the two nominated value spans only.

Training `blind.jsonl` has 54 unique `{id,prefix}` teacher prefixes, spanning three wording rounds over the same four answers. Both label files contain 54 `{id,target}` events ordered by round, slot, and answer offset, including four EOS events per round. `repeated.jsonl` assigns the canonical requests in all rounds. `diverse.jsonl` assigns the canonical requests, then the two alternate rounds. Together, the arms have the same target order and exposure budget. The two training alternates and canonical wording come from the training editor. The two withheld wording families come from the independent held editor.

The evaluation projection uses the stock literal-role v2 encoder and the ordinary carry client schema. The fact rows contain eight cases per family of wording sources when grouped by original/swapped facts. The ordinary roster has four canonical fit baselines, eight held-wording originals, twelve fact reversals, eight fit-only alternates, and 32 previously opened unrelated guard rows. The 144 teacher requests cover all 32 fact rows through EOS. `joins.jsonl` joins request ID to ordinary row ID, zero-based answer offset, and target. Pass `labels.jsonl` and `empty.jsonl` to the existing election audit. All held teacher prefixes are distinct from the training tape. The shared training prefixes retain their byte-identical targets. The grade CLI consumes ordinary captures under all three model conditions.

The source tool produces checksummed packets on Wick. Keep private editorial text, literal projections, labels, and capture text in that custody. This preparation performs no model forward or training.
