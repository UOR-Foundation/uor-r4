# Governing source training pairs

The source-only Rust fixture stages 256 opposed TRAIN pairs. Each of the eight independently authored writing families contributes four constructions crossed with two governing-mention orders, two positions for the unrelated observation, and two ways of attaching nearby descriptive mentions. Each pair keeps the facts, the order of the two named sources, the quoted request, and its heading. It reverses which governing clause makes the source named in the heading operative. The source also occurs in a nearby descriptive clause, which creates a real same-word competitor. The fixture retains the byte and token addresses of the two neutral mentions, both governors, and the heading. The staged packet contains each ordered native candidate tuple, including aliases and wrong-address rivals.

The teacher addresses are half-open byte spans into the authored user text. The signed literal-role v2 frame contributes one leading space, so the staged byte spans advance by one. The absolute token spans refer to the complete framed prompt, including the fixed authored first exchange. The teacher uses authored placeholders at explicit positions before opening a model or obtaining any candidate output. The stage uses `Query::new` and `Query::scope_triples` from the serving reader and the signed artifact's roots and declaration signatures. It performs source projection and address checks. The CUDA fit and all model scoring are separate.

## Wick reproduction

Build from a repository tree containing this directory with the locked manifest. The starting artifact, codec and baseline words are the signed predecessors. The program independently checks the hashes of those three inputs.

```bash
set -eu
R=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs
P=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
B="$R/train-build-v3"
M=docs/loop/tasks/m2-train-grounded-replies/codex-4283/train
cd "$B/source"
sha256sum -c "$B/source.sha256"
CARGO_TARGET_DIR="$B/target" "$HOME/.cargo/bin/cargo" build --locked --offline --release --manifest-path "$M/Cargo.toml"
replay="$(mktemp -d "$R/train-replay.XXXXXXXX")"
"$B/target/release/governing-source-train" stage \
  "$P/fit-physical-v1/models/fold-8/ordered-all.d11" \
  "$P/custody-v1/signed/tokenizer.json" \
  "$P/fit-physical-v1/primary.words" "$replay/train"
(cd "$replay/train" && sha256sum -c SHA256SUMS)
cmp "$replay/train/SHA256SUMS" "$R/train-v1/SHA256SUMS"
```

Each stage writes to a new directory. A source projection or corpus consistency failure preserves the authored teacher, every row's diagnostic, and the census in a separately named partial directory. The tool publishes the training packet only when every gold and authored lookalike tuple is uniquely representable at its exact addresses, every family has its full census, the device limits hold, and more than 64 paired native geometries remain after exact deduplication.

## Frozen outputs

| File | Contents |
| --- | --- |
| `teacher.jsonl` | Authored row ID, direction, writing family, complete authored text, and independent byte spans |
| `annotations.jsonl` | Staging status, native order, framed token IDs and range, gold tuple ordinal and original addresses, same-surface wrong addresses, and geometry digests |
| `scope-pairs.bin` | Unchanged little-endian v2 CUDA pair format, with each family integer followed by TAKE and DEFER records |
| `baseline.words` | Exact copy of the earlier version 1 fit state, checked against the signed baseline |
| `stage.json` | Corpus, ABI, digest, family, and per-fold geometry census |
| `SHA256SUMS` | Digests covering all five files |

The geometry census applies the device fitter's exact compaction and keeps ordered candidate indices and gold ordinals. It excludes byte offsets from the compact signature, so unique offsets alone cannot inflate geometric support. The receipt separately counts distinct gold point tuples, the number of same-surface rivals, and exact feature aliases of gold. Absence of a feature alias is a structural check and does not establish a learned margin or fit outcome.

The first source-stage attempt rejected 40 weather-archive rows at the native query bounds. The complete 512-row diagnostic remains on Wick under `train-v1.partial.1582406`. The revision shortened that family's weather observations and instructions before any model score was read. The final packet includes all 256 pairs, and all 512 rows contain both the gold tuple and an exact same-word neutral competitor at different addresses. The 92,524 tuples include 45,750 same-polarity rivals and 1,280 same-surface rivals. None has the same ordered feature points as its row's gold tuple.

The final set contains 240 distinct paired device geometries and 119 distinct pairs of gold point tuples. The eight excluded-family fits would receive 208 to 214 distinct paired geometries each. A second Wick stage produced six byte-identical files, including the manifest. The canonical inputs under `train-v1` are read-only. [Frozen stage census](measured-stage.json) · [Frozen file digests](measured-files.sha256)
