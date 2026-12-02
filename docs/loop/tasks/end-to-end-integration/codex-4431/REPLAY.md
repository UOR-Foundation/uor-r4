# [codex] Native replay

The registered diagnostic source is commit `f482cc256`. Its external reference is the original NCQ-001S.25 receipt at PR #4413 head `d0c4986a562f6c2ec6d3395f2982aa0002057f48`. That receipt is now also committed on main. The runner reads only an explicitly named original checkpoint, tokenizer, public receipt, and a new output directory. It rejects different bytes, repeated rows, missing controls, disagreement with the original reader or an inexact native no-op.

```sh
set -eu
unit=docs/loop/tasks/end-to-end-integration/codex-4431
ref=docs/loop/tasks/end-to-end-integration/ncq-001s/s25/evidence/native56.jsonl
scratch=$(mktemp -d)
export CARGO_TARGET_DIR="$scratch/build"
cargo build --release --offline --locked --manifest-path "$unit/transport/Cargo.toml"
"$CARGO_TARGET_DIR/release/ncq-causal-transport" "$HOME/uor-r4-ncq-inputs/tokenizer.json" "$HOME/uor-r4-ncq-inputs/kv-ptr.uorbfy04" "$ref" "$scratch/result"
cmp "$scratch/result/transport.jsonl" "$unit/evidence/transport.jsonl"
jq -es --slurpfile ref "$ref" -f "$unit/verify.jq" "$scratch/result/transport.jsonl" > "$scratch/verified.json"
cmp "$scratch/verified.json" "$unit/evidence/verified.json"
jq -es -f "$unit/score-bias.jq" "$scratch/result/transport.jsonl" > "$scratch/bias.json"
cmp "$scratch/bias.json" "$unit/evidence/score-bias.json"
```

| File | SHA-256 |
|---|---|
| Original UORBFY04 | `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` |
| Tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |
| Public S25 receipt | `bab471e1f418bdd527956573b61d6991c08b5c3108482e417634e0d437e27af9` |
| 3,209 raw transport records | `372b4eadafd667b4df703c056fdeac236f53b06bfcb7b34fec913df39d9ec134` |

The two-question contrasts and the matching donor controls use supplied research labels. They cannot be used to answer an unannotated prompt. Published storage includes raw score and distance receipts. The 1,024-coordinate distances and native recurrent states are reproduced by running the pinned artifact; the S25 archive exposes only the first 64 normalized/projection coordinates for its own vector comparisons.

The [pinned research archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/378403bdbe7d533526e0857e5dfe40ef7638c7f2/results/codex/causal-actor-transport-4431-20261202) preserves the raw records and SHA256SUMS. A fresh download matched both files. Manifest SHA-256 is `ddb19c060d93e5f9e4669fe0b63534255b2620cb9f9fdf2c1a92b507723ada32`.
