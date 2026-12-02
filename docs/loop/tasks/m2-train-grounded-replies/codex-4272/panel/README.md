# Matched wording and placement panel

The eight whole wording families cross eight fact groups, both declaration orders, both neutral placements, quoted and negated wrappers, TAKE and DEFER, both requested first roles, and three or four sentences. Every match compares the same physical declaration spans and the same tokenizer multiset. The same clean-page clause occurs before the whole wrapped command or after it. Quoted matches keep quote boundaries and the quoted command pinned. Negated matches keep the unquoted command pinned. A controlled swap of the referents in the wrapper makes the embedded passage operative on TAKE and informational or explicitly negated on DEFER. For role and ending changes both sides are TAKE.

| Match | Class 0 | Class 1 | Pairs |
| --- | --- | --- | --- |
| Admission | DEFER | TAKE | 2,048 |
| First role | Home | Job | 1,024 |
| Ending after starting with home | Stop | Copy | 512 |
| Ending after starting with job | Stop | Copy | 512 |

The 4,096 dialogue IDs are unique. Each of the 2,048 neutral moves preserves its expected sign, expected token IDs and token multiset. The two physical starts share one value token and have different successor IDs. Exact labels bind the next tokens and third-period release, original source addresses and EOS. The eight development fact groups deliberately reuse the same 16 values and eight leading native IDs as the #4269 TRAIN set. Independent comparison against the #4269 TRAIN and held references finds zero exact overlaps in identity, literal prompt, family names, wrapped commands, role directions and ending clauses. Whole-family validation excludes every variation of the named family from its prototype fit.

The ordinary development replay selects fact group `i` for lexical family `i`. It takes every factor cell for that fact, across both declaration orders, both neutral positions, both wrapper kinds, both sides of admission, both first roles and both ending lengths. This gives 64 literal scripts per development fold and 512 in total. The subset rule uses the design ordinals alone. Each fold has a separate panel seal, a runtime ID file, literal scripts and offline reference. The existing ordinary tooling takes the path component `held` for each dev fold. It is a packaging requirement and the rows carry TRAIN labels for their development provenance.

## Wick reproduction

The deployed panel root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-joint-paired-margins/panel`. Patch the predecessor panel builder's Cargo manifest to use its predecessor #4269 source's `crates/uor-r4-tokenizer` and add `serde = { version = "1", features = ["derive"] }`. Copy `targets.rs` to `builder/main.rs` and build using the sealed Wick Cargo lock and the same local source path. The builder consumes the predecessor signed tokenizer and exact signed greeting receipt in data-only preparation.

```bash
bash "$panel/recipe/prepare-wick.sh" "$panel" "$panel/train-v1" "$panel/dev-v1"
bash "$panel/recipe/audit-wick.sh" "$panel" "$panel/train-v1" "$panel/dev-v1" "$panel/independent-audit-v2"
```

The teacher appends six sentinel rows per family to satisfy the unchanged #4267 census: a complete direct-command block, a fact-only row, and a narrow single-role example. The bridge sees 4,144 rows. Its legacy device-case cap of 4,096 requires an approved batch or a bound adjustment in the caller's build. The 4,096 useful rows are the unchanged prefix. Once GPU frames arrive, use the panel builder's `trim-frames` with the sealed TRAIN directory, raw frame output and a new fitter directory. It cross-checks the raw frame order, family ordinals, wire header, boundaries and size, then copies the exact matched prefix in each wire file with the adjusted count. Sentinels contribute no candidates, paired objectives or rank denominators.

| File | Format |
| --- | --- |
| `teacher.jsonl` | One verified literal protocol-2 transcript plus target data per row, in bridge order |
| `rows.tsv` | Zero-based row, zero-based lexical family, placement (0 before or 1 after), dialogue ID |
| `pairs.tsv` | Head (0 admission, 1 first role, 2 home ending, 3 job ending), zero-based class 0 row, zero-based class 1 row |
| `dev-v1/folds.tsv` | Family ordinal, family name, selected fact ordinal, script count |

Seals from the initial Wick prepare and independent audit

| File | SHA-256 |
| --- | --- |
| `train-v1/SHA256SUMS` | `ca7f77aca2e557117c0d370984ec88d514ea4555420ce198dcfa1cf940c8fd4d` |
| `train-v1/teacher.jsonl` | `92d9fda9fed2c4ffefd707b84afa471c13426f96f42ae46a6b42fcfa7f46525d` |
| `dev-v1/SHA256SUMS` | `ec7c050348f3703959ed40d6c04d52a694d1f041b24fd7efec92b7ba2d73cd03` |
| `independent-audit-v2/SHA256SUMS` | `d0da9f5d2a17d76fc040ce98c33e067f2d41b73eea3890c578c4b8405efe9637` |

The fresh preregistration reserves 512 conversations. Its recipe has only been inspected for syntax. Opening fresh design material and executing the preparation both depend on the root session's approval after the original 16 and whole-family transfer checks.
