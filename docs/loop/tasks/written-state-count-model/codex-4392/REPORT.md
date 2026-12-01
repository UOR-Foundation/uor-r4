# [codex] TRAIN role and assertion source qualification

## What did not work

[codex] The historical fixtures did not exercise the full cross. D12's released TRAIN census has 1,824 prompts and 2,304 classified mentions. It includes 192 strict incidental mentions, of which 16 are negated and 16 are missing. None of the 2,304 mentions has quoted-only provenance. D24 has 1,024 TRAIN prompts and 2,048 annotated occurrences per seed with the same census across both seeds. Its released status axis is asserted versus absent, and its unspecified label also covers conditions beyond strict incidental. Those receipts cannot establish a role-by-assertion result on the ordinary V4 client. [D12 census](evidence/d12-train.json) · [D24 census](evidence/d24-train.json)

No model or client writer ran. The largest eligible value has three original tokens. The static 7-, 8- and 9-token comparisons therefore exercise the same 512 eligible sources and do not distinguish the cursor limits. The fixture qualifies a source-label instrument on TRAIN. It supplies no language, cold-serving or held-out capability result.

## What changed

[codex] The producer emitted 3,648 synthetic TRAIN prompts from public D12 and D24 names, values and wording with the authenticated ordinary V4 tokenizer. The 3,072 factorial rows cover every requested, excluded and strict incidental role crossed with direct assertion, denial, unendorsed hypothetical quotation and missing fact. Each of the 12 cells has 256 rows. An additional 64 unresolved-choice, 256 contradictory-only-item and 256 corrective rows test source decisions outside the factorial. The rival fact remains fixed while identity, value, fact order and mention order change independently. Contradictory clauses explicitly claim two different values as a person's only recorded item. Corrections explicitly reject an older entry. [Producer, worked span and reproduction](panel/README.md) · [Panel receipt](evidence/panel.json)

The independent validator recovered all 7,296 original mention ranges from the ordinary message prefixes. It verified the role and assertion wording, original occurrence and value boundaries, physical absence, fixed-rival comparisons and all four matched exchanges. It confirmed that 512 rows license a single complete original value. The same complete value retokenizes after the ordinary assistant marker and reaches EOS in protocol serialization. The other 3,136 rows license no source and leave reply behavior open. Wrong original endpoints, a relabeled hypothetical quote and a wrong group ID each failed at their designated check. [Independent coverage](evidence/coverage.json) · [Corruption results](evidence/corruption-controls.tsv) · [Replay](verify/README.md)

The static admission audit used the released D24 seed-1 word-class and root table with the stock ordered-role candidate enumerator. It found 7,296 of 7,296 exact candidates, including incidental and excluded names. It found zero missing starts and zero competing same-start ends. With the detached gold onset supplied, the stock delimiter test ends every positive source at its gold boundary. Of the 512 positives, 256 have two original token IDs and 256 have three. The longest original prefix has 110 IDs. This measures candidate admission and source capacity before any role selection or copy emission. [Admission receipt](admission/summary.json) · [Audit contract](admission/README.md)

## Measurements

[codex] In the factorial, 64 distinct literal questions and 32 distinct literal fact blocks each occur with both eligibility outcomes. A deterministic decision that sees only one of those two text sections cannot get every row right. With the focal identity supplied, the explicit requested-only rule licenses 1,024 unsupported copies, and the explicit unique-direct-fact-only rule licenses 576. Requiring both conditions agrees with the complete detached source on all 3,648 rows. [Independent coverage](evidence/coverage.json) · [Ceiling receipt](evidence/ceilings.json)

For each signature below, the ceiling picks its most frequent exact gold source token sequence or empty source. The ceiling is a property of this TRAIN roster and the stated input signature.

| Input signature | Maximum correct rows | Unavoidable errors |
| --- | ---: | ---: |
| Focal identity, relation and role | 3,136 | 512 |
| Focal identity, relation and fact truth/value list | 3,392 | 256 |
| Final ten original prefix IDs, including framing | 3,136 | 512 |
| Both focal role and fact signatures | 3,648 | 0 |

On this imbalanced roster, always leaving the source empty also gets 3,136 of 3,648 rows right. The two ceilings at that same count cannot be read as recovery of any source. A streamed control that removed the first licensed source failed the independent complete-source comparison before reporting any results. [Ceiling implementation and reproduction](ceilings.md)

## Checks run at the head

[codex] Wick produced a byte-identical repeat of all three fixture files from the locked offline crate. Invalid tokenizer bytes and an existing output directory were rejected. The retained fixture is `panel-dev.xIOGZJiC/fixture-v3` under `/mnt/plexpool/uor-r4-corpus/runs/codex-4392-role-assertions.AwzItIB8`. Independent raw checks and altered controls are retained under `verify-build.XbgloyVK/verified-v3-final` in the same root. Only the blind role messages are ordinary input. Grade, corruptions and raw TRAIN fixtures stay in Wick custody. [Byte counts, SHA-256 and reproduction](panel/README.md)

## Skills used

[codex] This instrument uses the existing Rust tokenizer, the stock D24 candidate enumerator and a separately authored validator.

## Still open

[codex] Measure which candidate the learned reader selects from blind messages, including false copies on unendorsed quotations and missed copies on direct requests. The ordinary client must also demonstrate useful output when no value qualifies.

## Plain summary

[codex] Every name and every licensed value is physically reachable in this test. A reader can see the right name and still copy a value the user denied or only quoted. The controls now let us measure those two decisions separately.
