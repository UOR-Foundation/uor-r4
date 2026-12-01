# [codex] Mixed question-switch panel

The selection rules are fixed before inspecting any 4398 model outputs.
Use only the 371 positive pairs previously admitted by 4383. Sort their 18
open component IDs ascending, alternate them between fit (even rank) and
development (odd rank), then walk ascending original pair ID within each split.
Require natural, full published single-span answers, separate first IDs,
2–8 response IDs including EOS, and all original role and source checks. A
passage and a normalized question can each be selected only once per split.
Take the first eight qualifying pairs in each split and audit every remaining
pair, counting limit exclusions separately. Reusing public TRAIN makes this
a disjoint development slice within 4383, with unknown exposure in the V4
parent. The publisher's official DEV and 4383 internal reserve remain outside
this intake. Only paragraphs and questions identified by the supported pairs
are decoded from the pinned original corpus, with all other annotation values
left opaque.

For each split construct all eight synthetic pair cells: two distances, two
fact orders, and two color assignments. Each cell asks both person names in
the same position of the otherwise byte-identical conversation. The old
assistant turn contains neither name-specific evidence nor either color.
Fit and development use disjoint person names and distinct fact, question,
distance-filler and prior-history wording. Both colors are single content IDs
followed by stock EOS. Serve the original user/assistant/user histories.

Each split alternates synthetic and published pairs. Each pair occupies two
consecutive IDs. Trainer input is `fit-roster.json` (rows 0–31).
`dev-roster.json` is for grading (rows 32–63). Use only `client/` for serving.
It contains the 4396 label-free `projection.jsonl` and the 64 role JSON files.
The separate private `truth.jsonl` records references and source identities.
`receipt.json` binds inputs, split and counts and records output digests.

Run on Wick with the production tokenizer and pinned original TRAIN files.

```sh
cargo build --release --offline --locked --manifest-path panel/Cargo.toml
v4-paired-answer-panel /mnt/plexpool/uor-r4-corpus/runs NEW_OUTPUT_DIRECTORY
```

## Wick intake receipt

The panel is sealed under
`/mnt/plexpool/uor-r4-corpus/runs/codex-4398-fit.WLhbTp7V/panel`.
A second run reproduced all 69 generated files byte for byte. The 69-member
checksum manifest verifies, and the serving projection has exactly four keys
per record with consecutive row IDs. Both rosters have distinct first IDs in
every pair and all complete references end with EOS by position 8. No model
executed during intake.

| SQuAD TRAIN decision (first matching rule) | Fit | Development |
| --- | ---: | ---: |
| Published reference exceeds eight IDs including EOS | 105 | 125 |
| First IDs coincide | 3 | 2 |
| Prompt exceeds trainer limit | 0 | 0 |
| Normalized passage already selected | 36 | 16 |
| Normalized question repeats | 0 | 0 |
| Eligible after eight-pair quota | 36 | 32 |
| Selected | 8 | 8 |
| Total verified against original sources | 188 | 183 |

Nine published components were allocated to each split. Selected pairs use
five fit components and four development components. Each split selected eight
distinct normalized passages and sixteen distinct normalized questions. Every
synthetic reference is one content ID and EOS. Each synthetic pair uses the same
prior history for both questions and for its near/far contrast, preserving only
the neutral filler length as the distance intervention.

| Member | SHA-256 |
| --- | --- |
| `members.sha256` | `f05e3ac949d62781620efee7bf36ae151f3f94ae178b7d6abfcc0f390af765e8` |
| `receipt.json` | `af7338798eacbf2653223364fa83665c8ff7af68b2e23225ef2dd8defbab9fd7` |
| `fit-roster.json` | `eb0509c17c12d4183d647070ee7da4444e66c55cddd0495fc07371e8b8389d9d` |
| `dev-roster.json` | `59ee46fbc35a6f7102876cf3f56d19348d8981f56a214c2fae78755c0e04524c` |
| `client/projection.jsonl` | `f52b53a9ab6223bb2b9442d1a8987af3379b28f5c69b0cc2a36ebfa29ae6aca4` |
| `truth.jsonl` | `31668f0d00cde23891d0344d1202e34525c1a44bb9ac07cf74187fc200c11741` |
