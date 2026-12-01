# Same-boundary rival reassignment feasibility

The input is the sealed 4411 TRAIN truth and the released crossed parent's frozen original-ID vocabulary permutation. The verifier reads only the parent's 60-byte band-aware header and 8,192-byte permutation. It authenticates the 96 reference histories and finds the first unequal gold ID on the two question pairs and one changed-fact pair per article. This yields 144 directed edges and 142 distinct row/offset events. Both directions retain their actual prompt hash, target ID, answer offset, and preceding gold answer IDs.

A donor supplies the original rival ID from a different article. Its ID must differ from the actual target and every licensed rival at the recipient's row and offset, including a counterpart on the other axis. The frozen permutation determines the original and substituted decision classes. A fine rival stays in the target's 64-slot coarse group, while a coarse rival comes from a different group. The primary graph locks donor axis and offset. The sensitivity keeps the axis and lets the donor offset vary.

| Donor restriction | Maximum bipartite matching | Maximum closed subset | Full-roster bijection |
|---|---:|---:|---|
| Same axis and offset | 84/144 | 79/144 | No |
| Same axis | 104/144 | 103/144 | No |
| Same axis, offset and donor decision class | 70/144 | 69/144 | No |
| Same axis and donor decision class | 84/144 | 83/144 | No |
| Same axis and offset, with coarse substitutes outside all licensed rival coarse groups | 76/144 | 65/144 | No |
| Same axis, with coarse substitutes outside all licensed rival coarse groups | 96/144 | 85/144 | No |

The maximum bipartite matching can draw rivals from rows it leaves unmatched. The closed analysis requires the retained rows to supply exactly their own rival-ID multiset. It solves a perfect assignment with a diagonal skip for every removed row. The resulting nonidentity assignments form disjoint cycles over the retained rows. The primary axis-and-offset maxima are 46/96 question edges and 38/48 fact edges, with closed maxima of 42/96 and 37/48. Offset relaxation raises the question maxima to 66/96 in both analyses and leaves the fact maxima unchanged. The receipt separates standalone stratum bounds from the strata used by a single global witness.

The baseline maximum-cardinality witness covers both directions on 23/48 question pairs and 19/24 fact pairs and covers all six directions in 11/24 articles. The maximum-size closed witness covers 4/48 question pairs, 15/24 fact pairs and one complete article. Under offset relaxation the closed witness covers 18/48 question pairs, 15/24 fact pairs and four complete articles. These group counts describe the given witnesses. The optimization objective is edge count.

A vertex-cover checker independently verifies all admissible edges are covered and that the cover and valid matching have equal cardinality. The closed assignment verifier checks donor uniqueness, eligibility, the retained ID multiset, and primal and dual agreement. Planted tests exercise a perfect cycle, an acyclic partial match, and a Hall shortage despite every recipient having a possible donor. The verifier rejects a corrupted cover. A second run reproduced the full receipt and both certificate families byte for byte. [Aggregate receipt](receipt.json)

```sh
cargo build --locked --release --manifest-path rival-matching/Cargo.toml
v4-rival-matching-census TRAIN_TRUTH CROSSED_PARENT PREAMBLE_SHA NEW_OUTPUT
```

The preamble SHA is `6837a3c047391fabd82ec711928a223adc4887aad0ab3fb8da7e950d3a5d047d`. Wick retains the full per-stratum results, boundary identities and certificates in `rival-matching-independent.oJM02VA9/` under the 4411 run root. An initial preamble check rejected the known nonzero carry-band byte before opening the truth. The validation now binds the exact registered band-one header. All findings are combinatorial feasibility bounds on TRAIN.
