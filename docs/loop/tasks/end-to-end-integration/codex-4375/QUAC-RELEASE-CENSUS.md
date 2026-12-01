# QuAC TRAIN complete-sentence release census

The official QuAC v0.2 TRAIN file contains 11,567 dialogue records and 83,568 turns. This census reads TRAIN, the pinned native role tokenizer, the 178-row fitted acceptance roster and the prior QuAC TRAIN side of the reservation. The official validation split and the previous held pair roster stayed sealed. The aggregate binds all four input hashes. [QuAC source and license](https://quac.ai/)

Within one original paragraph and start offset, the screen looks for two different original human questions with exact, source-verified answers. The terminal answer must start with an uppercase ASCII letter, have at least 15 preceding characters before its period and contain no other sentence punctuation or newline. The longer original answer must begin with exactly those bytes, one space and an uppercase letter, and itself end in sentence punctuation. The left edge must begin the section or follow punctuation, ignoring whitespace and closing quote or bracket characters. These conservative punctuation tests screen for complete sentences mechanically. They admit neither all grammatical sentences nor an exhaustive language-level judgment. The answer extent supplies the release action. The corpus does not label a controlled pair of explicit stop and continue commands, and the actions in this census are inferred from the annotated excerpts.

The Rust instrument reuses the V2 role encoder for each original causal history, including earlier annotated turns and their EOS. It encodes both answers with the native leading-space policy, requires that the short answer’s token IDs are an exact prefix of the long answer’s IDs, and verifies both through the long answer as a direct token interval at the annotated source occurrence in the original first user message. EOS 1 is the terminal target. The continuing target is the next original content ID. It matches question length using the isolated literal question with the V2 leading-space policy and separately reports the actual complete causal prefix lengths. A question from the first turn shares its user message with the source. Equal question token counts do not equalize those histories. All discovered pairs differ in turn ordinal and prior role history.

| Gate | Pairs |
|---|---:|
| Exact same-occurrence text, before the left sentence edge | 25 |
| Same-occurrence native answer-prefix IDs | 25 |
| Direct source-copy interval | 18 |
| Direct source, left sentence edge, native release and valid causal roles | 17 |
| Equal native question token length, with the preceding gates | 2 |
| Equal question length after observed prior-TRAIN overlap screening | 1 |
| Equal question length and original role history | 0 |
| Compatible with the historical 1,088-ID document limit and the 257-ID chunk condition | 0 |

The exact-length pair with no observed prior-TRAIN overlap has question lengths 10/10 and actual causal prefix lengths 3,745/3,629. The other has question lengths 13/13 and prefix lengths 1,666/1,969, with an observed earlier TRAIN wording-family collision. Neither fits, even before adding the newly generated answer. Unit 4372’s 98 terminal/interior punctuation-ID controls provide a separate diagnostic. Sharing raw period ID 16 does not establish an identical copied sentence and source occurrence. [Unit 4372 measurement](../codex-4372/REPORT.md)

## Candidate balance with original targets

The source graph joins normalized article titles and normalized entire section bodies transitively over all raw TRAIN records. The prior-TRAIN overlap screen excludes components represented in the fitted acceptance record IDs or prior TRAIN article titles, and excludes any candidate whose target or earlier question matches a normalized question in the prior QuAC TRAIN histories. Normalization folds lowercase letters, punctuation and whitespace. This observes overlap against named TRAIN material. A blind custodian must still confirm disjointness against previously sealed custody and any further historical rosters before reserving a new panel.

For each declared budget the census exhausts nonempty subsets of eligible pairs, preserving original record and source component uniqueness. Across packs it also requires disjoint source components and disjoint normalized wording across all target questions and histories. Sign balance requires an equal count of strictly shorter and strictly longer continuing questions. Exact balance requires identical sorted terminal and continuing question-length multisets. Both require at least one nonzero contrast in each direction. Ties may be included. Each partition is counted once. Selection maximizes the smaller pack, then total pairs. The larger pack ranks first, with equal sizes ordered by descending sorted stable record SHA-256 identifiers. Among tied candidates, the resulting ordered pack tuple is minimized lexicographically. The first pack becomes TRAIN.

| Complete-document budget | Shorter / equal / longer continuation question | Disjoint sign-balanced partitions | Disjoint exact-length-multiset partitions |
|---|---:|---:|---:|
| 1,088 IDs and single 257-ID target chunk | 0 / 0 / 0 | 0 | 0 |
| 4,096 IDs and single 257-ID target chunk | 7 / 1 / 1 | 0 | 0 |
| 4,096 IDs allowing a target to cross chunks | 8 / 1 / 3 | 1,890 | 3 |

The selected exact-balanced split is 3+3. TRAIN uses lengths 10→11, 11→10, 10→10. The public-TRAIN-derived reservation uses the 9→8, 8→15, 15→9 cycle. One record in each pack crosses the historical chunk boundary. The longest actual document in the selected split is 3,770 IDs including EOS. Manual readback confirmed all six released periods end actual sentences, including the two shortest reserved first spans, and all six original long answers continue into a second complete sentence. The longest full answer is 68 IDs including EOS. The 4,096-ID column describes an analytical envelope. These are exploratory source partitions, without an independent validation score or a demonstrated longer runtime/gradient capability. They retain original causal history differences, so even exact length balancing cannot isolate wording alone.

## Wick replay

Reuse the release dependencies from the pinned [QuAC source gate replay](../codex-4363/evidence/quac/REPLAY.md). Run in a fresh private Wick directory after copying in [the Rust census](quac-release-census.rs). The Wick build used rustc 1.93.1. The result has no raw corpus text, only digests, token counts, action IDs and position metadata.

```sh
R=/mnt/plexpool/uor-r4-corpus/runs
P="$R/20261128-codex-grounded-margin/pairs/quac-train"
DEPS="$P/gate/graph-first/target/release/deps"
rustc --edition 2024 -O -L "dependency=$DEPS" \
  --extern "serde_json=$(ls "$DEPS"/libserde_json-*.rlib)" \
  --extern "sha2=$(ls "$DEPS"/libsha2-*.rlib)" \
  --extern "uor_r4_tokenizer=$(ls "$DEPS"/libuor_r4_tokenizer-*.rlib)" \
  quac-release-census.rs -o census
./census "$P/train_v0.2.json" "$R/20261128-codex-grounded-reset/inputs/tokenizer.json" \
  "$R/20261128-codex-v3-source-train.8ZFNo31n/acceptance.jsonl" \
  "$P/gate/graph-first/reserved/train-pairs.jsonl" > census.json
sha256sum census.json
```

The [aggregate and pair digests](quac-release-census.json) reproduce at SHA-256 `e579ad56aea2ec4b0d3df96ec04375fe3b97e725dc74cf6b07b8ad63ed7e4d66`. Wick retained the compiled instrument and output at `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4375-census.4cNcNWJR`.

### Private split and readback

Pass a fifth argument pointing to a fresh private directory, with `umask 077`, to materialize the original dialogue records and native replay inputs. The original pair JSONL contains original messages, question token length, source span address, authentic full answer and expected IDs through EOS on each side. The flat native JSONL binds numerical pair and row IDs, source range, copied IDs, complete prompt/reference IDs, next-ID label and little-endian u16 release-prefix digest. The cases directory contains each whole original role history, the authenticated source claim, the row manifest and the device replay pairs. The model-free materializer confirms the source interval is exact in each causal prompt and both expected ID streams start with the supplied span.

| Private artifact | SHA-256 |
|---|---|
| `train.jsonl` | `d1f77c0486a5921032e654745738248396c733d6a203749008b037662efc7b73` |
| `provisional-reserved.jsonl` | `3f3e71a536c329c1f95505bff9a188c58d17fb57c6942e34620d13b8103ec9ed` |
| `native-train.jsonl` | `57b9cd92403fe1387a46b42bde5309c9447d5d69a4cdaa857aaf62c5a2747415` |
| `native-provisional-reserved.jsonl` | `26054c72de06d393d4643c26f11a7971a69e18da4ea6efaad605b459adb236a9` |
| `cases/members.sha256` | `f1a154477a36a093e185ef5a46353f400e1a4769a97feb07a548fbaa8a78396f` |

The frozen zero-arm checkpoint at `20261128-codex-matched-human-weights/zero/progress/0089/train/steps/0089/model.uorbfy03` rehashed to `16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add`. It was not run during data selection.
