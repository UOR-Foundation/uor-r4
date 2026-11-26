# Field induction result

The frozen learner missed the exact scope addresses on 488 of 512 leave-one-family-out development prompts and all 128 independent colon-free prompts. On the isolated scope arm it chose TAKE on 120 of 256 known development DEFER prompts and 20 of 64 natural DEFER prompts. Those counts grade the learned field before the ordinary writer receives it.

| Isolated field | Development, 512 | Colon-free, 128 |
|---|---:|---:|
| All three original scope spans exact | 24 | 0 |
| Scope polarity correct | 224 | 44 |
| False TAKE among known DEFER | 120 / 256 | 20 / 64 |
| Scope tied | 88 | 56 |
| First role label correct | 112 | 48 |
| First role correct, with source overlapping annotated phrase | 88 | 0 |
| First role tied | 220 | 32 |
| Pending label correct | 316 | 64 |
| Pending label correct, with source overlapping annotated phrase | 220 | 0 |
| Pending tied | 36 | 0 |
| All three fields exact in the fully learned arm | 0 | 0 |

Development scope on known TAKE returned 144 TAKE, 80 DEFER and 32 ties. On known DEFER it returned 120 TAKE, 80 DEFER and 56 ties. Colon-free scope on known TAKE returned 36 TAKE, 8 DEFER and 20 ties. On known DEFER it returned 20 TAKE, 8 DEFER and 36 ties. The full arm produced a complete three-field set on 246 development and 48 natural examples. The ending label alone exceeded the balanced fixed-choice development comparator. Its 64/128 natural result reached that comparator and had zero supporting source spans overlapping the independently annotated ending. Abstentions remain in the denominators. [Development summary](measured/dev.json) · [Natural summary](measured/natural.json)

TRAIN supplied 4,096 annotated rows, 512 per family, with all three geometry witnesses available on every row. Forty-eight unbound sentinels were excluded. There were 106 distinct coordinate observations within family and head, covering all 56 head/family slots. The source preparation from the matched ACT04 full carrier and the earlier ACT03 carrier had identical observation, annotation, source, and staging bytes. Each fit excluded its whole family at device input. A finite verifier refused a coordinate-identical prototype when its recorded origin was changed to the withheld family.

Wick ran two physical fits with nvcc AOT sm_89 on the RTX 4090 and driver 595.99.02. Their outputs match byte-for-byte at SHA-256 `af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934`. The first and repeated fit wall times were 0.147 and 0.127 seconds including driver startup. The finite device controls agree with all 464 oracle words. The held readbacks agree on 74,240 of 74,240 u32 words across both cohorts and all four arms. Those words cover the selection status, nearest and rival distances, original scope and action witness token addresses, and selected action classes. Portable Rust constructs the byte-to-token tape and Cl(0,6) candidate projections for both device and serving. The device readback took 0.35 seconds for both cohorts including driver startup. These measurements concern the fields. They do not measure reply generation time, complete replies or token accuracy.

The nine packed D11s each contain the exact signed matched ACT04 reader, original 376 row writer and byte-identical D11 parent. The parent digest is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The nine-entry path and digest list `models.sha256` hashes to `1f9d778417c6cd3b6b0936fbc860b498d68450533bbbc5ff9d6de389b7aeb7fe`. The per-fold JSON manifest `manifest.jsonl` hashes to `6d524590e401fa34c7952cdbcf29874c04126de4fd69037a75f7afa2f75667df`. [Per-fold identities](measured/models.jsonl)

Wick preserves complete field selections, coordinates, provenance, exact score words and immutable receipt trees under the run root. The following manifest digests identify the measured records.

| Evidence under the Wick run | SHA-256 |
|---|---|
| `fit-preflight-v1/fit-config-final.sha256` | `5c407264f3c85600b0cd3d2686125004b19f4b981a85e0c21dd5952b08a5c9af` |
| `fit-preflight-v1/matched-bases.jsonl` | `826b76b2a14c517cb60c5cde24dafda9e81808f32cd90fed9d3894ab9a577c35` |
| `fit-preflight-v1/finite/SHA256SUMS` | `cf6aab0732ec343b06d1ca23e8c91d9d34e01b66aef46aff3589218314f6e0c1` |
| `fit-physical-v1/models/PACK.sha256` | `ea2a5bef2f9837749290cd1633327219b8fdd54e5e4509e29f685dac2b0cf5a9` |
| `fit-readback-v1/SHA256SUMS` | `23d8c14efbfa562b2589c1d075e1b82bb39ce224f3d1cd3b68bc81439865571b` |

## Source inventory of the frozen fit

The candidate generator proposed the exact gold scope triple on every development and natural prompt. With gold scope supplied, it proposed a clause overlapping the annotated role and pending phrase on every prompt. The frozen ranking and class choice account for the observed errors on these panels.

| Gold candidate and criterion | Development won / tied / outscored | Natural won / tied / outscored |
|---|---:|---:|
| Exact scope triple | 24 / 24 / 464 | 0 / 16 / 112 |
| Role source overlap | 236 / 60 / 216 | 0 / 32 / 96 |
| Role source overlap and correct class | 88 / 40 / 384 | 0 / 16 / 112 |
| Pending source overlap | 292 / 36 / 184 | 0 / 16 / 112 |
| Pending source overlap and correct class | 220 / 36 / 256 | 0 / 0 / 128 |

A tie in this table means a gold candidate scored at the nearest distance and lost. In the natural pending source row, the 16 equal-distance cases came from stable clause ordering within a winning class. The pending field chose a class in all 128 isolated natural cases. Natural role yielded 24 label matches out of 64 with the requested role mentioned first and 24 out of 64 with it mentioned later, with zero overlapping source winners in either direction.

Every false TAKE had the exact gold triple available. For known development DEFER prompts, false TAKE occurred 56/80 times when the named heading source was mentioned first and 64/176 times when it was mentioned later. The corresponding natural counts were 12/32 and 8/32. The development denominators differ because the original scope frames did not balance mention order within each polarity. [Development inventory](measured/source-inventory-dev.json) · [Natural inventory](measured/source-inventory-natural.json)

The inspection regenerated each original query packet, integer word reply, per-row selection record and aggregate summary byte-for-byte. A separate consistency check compared the new census, false TAKE, label matches, and source winners against the sealed replay totals. The source inventory manifest SHA-256 is `f041d3c007a88633034ac5e0af8b146815a4db34898ab4b481d92c53ee20f013`. The consistency check manifest SHA-256 is `2cb38b8cab252c7c6c9dcb389205f6b77c2b7d4eb45439dd6459b390e04fc22c`. This is a readback of the same 640 frozen cases.

The exact feature census found 0/512 development and 0/128 natural prompts with a different admissible scope triple sharing the gold triple's ordered full integer features. Each action head also had 0/512 and 0/128 prompts with a disjoint wrong clause sharing all feature words with a gold-overlapping clause. This census compares candidate coordinates within a prompt. The distance ties in the table remain, and whether one shared scoring rule can separate the golds across prompts and families is open. The alias inspection reproduced the original query and selection bytes. Its Wick manifest SHA-256 is `8f0ac7cbc1ad72a46c888948e591009fc1d73a9f1e5fbc7b5b79153500b7e2d2`. [Development alias census](measured/feature-aliases-dev.json) · [Natural alias census](measured/feature-aliases-natural.json)
