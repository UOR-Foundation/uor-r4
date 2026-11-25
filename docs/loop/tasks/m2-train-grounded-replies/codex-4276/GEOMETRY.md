# Admission points that could win and points that training selected

Wick's physical RTX 4090 exhausted the original sampled candidate pool and the full class-observed pool. For each of the eight wording families held out in turn, an admission pair consists of one observed point from each class among the other seven families. Every four-way group requires correct decisions for both TAKE and DEFER when the neutral statement appears before the command and when it appears after.

| Who chooses the bank | Quoted / 512 | Negated / 512 | All four-way groups / 1,024 |
| --- | ---: | ---: | ---: |
| Preceding training-selected pair on its excluded family | 0 | 0 | 0 |
| Four-way training on the sampled pool, scored on excluded families | 0 | 0 | 0 |
| Four-way training on the full pool, scored on excluded families | 0 | 0 | 0 |
| Best sampled pair per excluded family in hindsight, same pair for both wrappers | 352 | 320 | 672 |
| Best full-pool pair per excluded family in hindsight, same pair for both wrappers | 448 | 320 | 768 |
| Best sampled pair per excluded family **and wrapper** in hindsight | 448 | 384 | 832 |
| Best full-pool pair per excluded family **and wrapper** in hindsight | 512 | 448 | 960 |

The last line reaches the structural upper bound, using different pairs for different families and wrapper types. The 64 impossible cases all belong to negated catalog-slip with the neutral clause after the command. Full-pool shared winners can handle both wrapper types on every member of dispatch-draft, gallery-proof, notes-copy and office-card. In register-proof the full-pool shared winner took all 64 quoted groups and lost all 64 negated groups even though a separate pair could recover every member of either wrapper. Per-wrapper maxima are diagnostic and those origins have no artifact packaging path. [All family and placement counts](evidence/geometry.json)

There is also a bound on one bank shared across the *entire* development panel. With points from all eight families and all development labels available, exhaustive search selected 176 quoted and 64 negated four-way groups, **240/1,024**. Both pool sizes attained that maximum. The preceding two-sided objective's all-family bank attained 128. No single pair drawn from the registered full pool could attain the 768 made possible by choosing separately for each excluded family. Pool expansion gains 96 in that per-family diagnostic and zero for the all-family fit or for training transfer. This bounds the observed point universe and the frozen reader on these wordings.

The 4,096 literal conversations collapse to 208 distinct geometric query sets and 60 distinct four-way signatures across the two wrappers. The kernel used their exact multiplicities for search, then separately read original rows without compression. The full all-family pool contained 659 DEFER and 663 TAKE candidates. Across all fits and held diagnostics the device exhausted 194,832 sampled pair instances and 5,909,781 full-pool pair instances. The integer search and device readback took 0.38 s. All prior admission score words, including distances and selected slots, matched the frozen physical fit on 4,096 rows for both the excluded-family and all-family rankings. A separately implemented Rust readback decoded the original coordinates for 75 selected pairs, rechecked 1,820 integer counts and margins, and rejected a deliberately corrupted four-way count. [Portable readback](evidence/portable.json)
