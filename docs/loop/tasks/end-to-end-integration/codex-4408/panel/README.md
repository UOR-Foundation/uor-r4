# Crossed fact training panel

The training contexts reuse the two 4407 passages, source 4404 histories 30/31 and 26/27, and the three sealed 4407 TRAIN question forms for each of the four slots. The single arm trains on the original facts. The crossed arm sees all 24 training question/fact combinations. Each training slot and wording receives two complete answer exposures per arm. The crossed arm gets one in each fact assignment. The answer from the other question in the same fact type supplies the same complete target in the reversed passage. Both tapes have exactly the same 108 ordered original IDs per sweep, including 24 EOS.

Within each wording and fact type, a fixed schedule interleaves four complete responses. The schedule uses the known answer lengths and keeps each logical question's summed answer-block ordinal equal across arms over the three wordings. The fixed target tapes have unequal rank answer lengths, so the per-question count of supervised rank tokens moves from 12 and 24 in the single arm to 18 and 18 in the crossed arm. Summed token-start positions differ by two in opposite directions at the two rank slots. Both date slots retain all token events and summed token-start positions. `order.json` records the schedule and balance, including the complete answer-block joins. Associations between question, passage facts, and answer are the intervention.

```text
v4-crossed-facts-panel train TOKENIZER 4407_TRAIN_EDITORIAL NEW_TRAIN
v4-crossed-facts-panel eval TOKENIZER 4407_TRAIN_EDITORIAL SEALED_TRAIN 4407_EVAL 4407_HELD_EDITORIAL 4408_HELD_EDITORIAL HELD_SHA NEW_EVAL
```

The training packet contains `blind.jsonl` and two `{id,target}` streams, `single.jsonl` and `crossed.jsonl`. The blind packet holds all 108 unique training-prefix requests, mixed across fact assignments. The evaluation builder re-creates the training packet and verifies its seal before opening the independently authored held input.

The held source contains `known_questions` with two new questions for each of the four prior slots and `fresh.{rank,date}` containing `original`, `swapped`, and a two-by-two `questions` array indexed by semantic slot and wording family. The fresh passages are independently authored synthetic contexts in new settings. Their ordinal and date values match the experiment's fixed target vocabulary. Each altered passage differs only in its two nominated factual spans. The builder checks all 36 normalized questions against each other, including the prior editor's wording. Exact original-ID prefix overlap between a new held request and 4407 ordinary/conditional requests or 4408 train requests aborts assembly.

The ordinary projection has 24 training-wording cases, 16 new-wording cases in the known passages, 16 cases in the fresh passages, and 32 previously opened unrelated guards from 4407. IDs are contiguous across the groups in that order. `truth.json` binds the encoded projection plus per-row assignment, family, source slot, full target, and opposite assignment's target. The tokenizer and literal-role v2 codec verify every original-ID response through EOS. The evaluation `blind.jsonl` and `labels.jsonl` have 252 rows over the 56 fact prompts. `joins.jsonl` binds each request to the ordinary row ID, zero-based answer offset, and target. Guards run in ordinary generation only.

Private editorial material, literal prompts, and answer tapes remain in Wick custody. The builder runs no model.
