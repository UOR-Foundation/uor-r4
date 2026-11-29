# TRAIN source layout and exact single-row reader bound

This readback uses the ordinary V4 punctuation splitter and the existing native `source_sites` implementation with the 4411 TRAIN source, ordinary projection, truth and tokenizer pinned by SHA-256. It independently rebuilds both the ordinary opening and target, then walks the decoded original user-token bytes to project the annotated half-open fact interval. EOS is outside the lexical target and outside the source span. The source-native interval includes any leading space already fused into its first original token. The canonical reply interval can also start one token earlier when the exact target includes a separate adjacent source space.

The parser provides input within the reader's 512-source/64-question bounds on all 96 rows and retains every requested semantic interval. The split agrees with the literal passage/question cut on 90 rows. All six deviations extend the source into the question. The two parenthesized source rows have a source-native interval but no contiguous canonical lexical target in the parsed source, even after searching every position.

| Requested interval or output | Represented | Earlier rival with identical scored entry | Additional row blocked by entry geometry | Independently attainable |
|---|---:|---:|---:|---:|
| Annotated source-native interval | 96 | 22 | 2 | 72 |
| Canonical lexical reply at annotated source | 94 | 20 | 2 | 72 |

The stock election uses the eight scored coordinate words, including one constant. The original token ID and the two additional ABI words do not participate directly in the entry comparison. Bit-identical scored coordinates always have identical margins. An earlier rival wins that tie, while a later rival can lose it.

For one coordinate, the stock margin is the absolute distance from the rival prototype minus the absolute distance from the support prototype. It is monotone in the direction from rival to support. For any such direction vector, an earlier site at least as far as the goal in every coordinate can never score lower than the goal. Conversely, choose support at the goal and the rival at the opposite admitted extreme in each coordinate. Each coordinate margin now caps at the goal and falls strictly for a site on the wrong side. This proves attainability exactly for an independently chosen pair of prototypes when there is a direction with no earlier weakly dominating rival. The implementation enumerates all 128 orientations of the seven nonconstant coordinates. Rows 84 and 86 are blocked despite unique scored vectors.

The terminal score includes the interval length as a coordinate and selects the shortest exact tie. Once the correct start is elected, setting terminal support and rival to the desired length and one below it, with all other coordinates equal, attains every represented length. Both lexical and source-native cohorts yield 14/24 groups where all four rows are independently attainable. Searching every exact lexical copy in the parsed source yields the same 72/96 per-row bound and rescues no row.

One deployed reader uses a common orientation. For each definition of the requested span, intersect the four row masks within each group, then count rows and groups per orientation across the entire roster. When scoring any equivalent lexical copy, union the available orientations across exact occurrences within a row before intersecting at group level. Each definition has 14 groups with a nonempty internal intersection. A single orientation covers at most **60/96 rows** across all definitions and at most **10/24 source-native groups** or **9/24 canonical reply groups**. The maximum row orientation covers 60 rows and nine groups. The maximum source-native group orientation covers 58 rows and ten groups. The any-equivalent reply ceiling equals the annotated reply ceiling. These are necessary conditions because shared breakpoints and terminal coordinates still constrain realizable choices. EOS policy, learned choice and end-to-end emission are outside this census.

On Wick, the same locked Rust build and inputs reproduced the full readback byte for byte at `site-layout-shared.oS8xImPx/` under the 4411 run root. The full readback includes exact masks for every row and every group, and the aggregate receipt includes each group's intersection cardinality. [Aggregate receipt](receipt.json)

```sh
cargo build --locked --release --manifest-path site-layout/Cargo.toml
v4-train-source-site-layout TOKENIZER TRAIN_SOURCE TRAIN_PROJECTION TRAIN_TRUTH
```

Synthetic controls exercise a stock native successful start and endpoint, the earlier tie, a feature-unique but direction-blocked point, both parser outcomes, and the 31-versus-32 release bound. A disjoint-mask fixture reduces four independently eligible rows to two under a common orientation and rules out its only group. Its equivalent-instance control restores all four rows through union before group intersection. Reversing the rows preserves the shared scan results for the fixture and all TRAIN rows. The actual TRAIN census executes the splitter, tokenizer and site geometry only.
