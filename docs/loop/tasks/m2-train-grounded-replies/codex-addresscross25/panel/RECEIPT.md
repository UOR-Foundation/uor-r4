# Fresh panel seal

Wick froze the input and grading recipe at 07:16:44.293242575 UTC on 25 November 2026. The root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-addresscross/panel/frozen`. There are 128 fresh scripts in 64 paired comparisons, 16 retained exact cases, and four historical first-exact stops. All scripts contain only two user turns. The signed runner compares a plain process and a traced process and replays the traced process. The grader checks the second prompt against the actual earlier generated reply.

| Wick file relative to the frozen root | SHA-256 |
|---|---|
| `freeze.sha256` | `934688873af0c62404c4072e005b047e8495df58e70caf1beff8fe88e549831e` |
| `provenance/ORDER.md` | `759d83bfdd4fd84f437165580238617557be291dae8eb7121df748a0c6af8cc8` |
| `fresh/reference.json` | `38a15e00e25abacbc9a282c13c766d669c5baeb767babad1f6f1cfccee01c033` |
| `fresh/address-loci.json` | `f7779e66c81535b8ade28eeb4525749479ef8cdeae8e572195f6dd9f2baff024` |
| `regress/reference.json` | `e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce` |
| `historical/reference.json` | `8f9fbef52136e7de89dd5fd65c1839d3ac5af28b646134b8729119573e1c2a48` |
| `novelty/train-scan.json` | `1a60b9bb6b4ffcc1c19cc085f5787ee833c498aa642a6a58e8fc2323cc14fa61` |
| `novelty/artifact-scan.tsv` | `840df1ec9ff82c2c42b80775ab1a22e4033c404737e90fbd117ac591b75879e2` |
| `grade-controls/checks.json` | `67f3d9e5ec128e6a3477f12656490374dd03b35c902f9e7488de2a29303881b7` |
| `grade-controls/home-checks.json` | `d9a51bea3d925a77787d48170779ffa77f40e09ca4c0c489afe7099e54763a3c` |

| Job value | Home value | Shared ID | Job successor ID | Home successor ID |
|---|---|--:|--:|--:|
| green marble letter cutter | green ash esplanade | 1074 | 3815 | 2330 |
| blue leather saddle finisher | blue beech colonnade | 924 | 492 | 1607 |
| brown felt hat blocker | brown chestnut promenade | 1730 | 535 | 2939 |
| old cotton spool winder | old plum embankment | 782 | 280 | 317 |
| fine paper lantern folder | fine sycamore footbridge | 2740 | 1323 | 262 |
| pale glass bead sorter | pale magnolia cloister | 3317 | 2537 | 3160 |
| small ribbon loom mechanic | small apple arcade | 563 | 3869 | 1467 |
| gold bamboo flute maker | gold maple overlook | 2551 | 267 | 2390 |

The signatures for the fresh address contrasts are the declaration's job ID `1541` followed by `is` (`435`), the same job ID followed by `?` (`33`) in the terminal question, and the sole current-user `Your job` rival `[2997,1541,259,276,305]` in the label. The expected generated `Your job` begins `[2997,1541,435]`. The first two tokens agree across the two sources. The validator checks both real anchors and the rival in every fresh script and rejects three deliberate corruptions, one at each source. It records addresses relative to the current user suffix. Runtime tape positions include the earlier generated history.

All 16 complete new values, 12 complete instruction fragments, and 128 complete second turns had zero matches against 191,013 archived lines and the pinned training stream of 1,637,594 IDs. The raw D11 scan also found zero literal matches for 156 strings, and zero contiguous matches for 144 exact ID runs encoded as little-endian `u16` or `u32`. This byte scan establishes literal absence in those encodings. The artifact also contains transformed fields and fragmented counts. Wick retains the unexecuted constant-head design and the preparation rejected for 48 archive lines containing one repeated job value, in sibling `development-constant-head` and `rejected-archive-overlap` directories.

The finite grade tests reject stale assistant history and spurious EOS. They distinguish exact opposite completions, early EOS, a missing ID or EOS, the opposite answer with EOS, an equal-ID wrong physical source with exact text, and a first-exact stop lost on retry. The final addresses, targets, scripts, controls, and signed executable bindings were all sealed before model capture or candidate exposure. [Prospective fitness review](FIT.md)

## Signed predecessor bindings

The executable manifest from the #4256 compile-out qualification verified. All 3,054 build-workspace blob entries matched the verified integration tree `45812927236eb040a605fbfa4a616bf14a7f76dd`. The stock executable hash is `f966c94b385a9822695070ec78c12ebc96b18ee0e36216328c43574a95ecfbc0`. The development executable hash is `f96c473146380cf51f38aec6c8fffda44cc0d38c641c89bc83f222314c8c5a09`. The qualification build manifest hash is `c22a9a6d55839e4c7eaa2b1cd8cde071b515878bbb8c55190a47c5db2b803d4f`. [Compile-out qualification](../../codex-homereleaseaction24/qualification/compiled/REPORT.md)

The D11 SHA-256 is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. The tokenizer SHA-256 is `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. The grader validates the serialized question reader hash `9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b` in each transcript. Both anchors use protocol 2, a 48-token cap, pair agreement, role acquisition, the ordinary cursor, home entry, and retained opening. The stock arm supplies no action. The development arm receives the frozen correct stop/repeat bit per script.

## Wick anchor readback

Each arm reached the terminal user turn on all 148 scripts. All 296 per-script replay checks agreed byte for byte with the first traced process. Plain and traced processes agreed after removing the trace field. All process, grading, and input manifests verified at readback. A separate pass compared the raw trace IDs, returned IDs, observed earlier history, and explicit EOS status to the targets and reproduced every exactness classification.

| Signed arm | Group | Issued | First / returned exact | First / returned complete pairs | Exact first stops kept on an actual retry |
|---|---|---:|---:|---:|---:|
| Stock, unsupplied | Fresh | 128 | 0 / 0 | 0 / 0 | 0 of 0 |
| Stock, unsupplied | Exact regression | 16 | 16 / 16 | — | — |
| Stock, unsupplied | Historical stops | 4 | 4 / 0 | — | 0 of 4 |
| Development, correct action | Fresh | 128 | 32 / 32 | 0 / 0 | 32 of 32 |
| Development, correct action | Exact regression | 16 | 16 / 16 | — | — |
| Development, correct action | Historical stops | 4 | 4 / 4 | — | 4 of 4 |

Under the supplied action, all 32 first- and returned-exact fresh cases were job-first stops. All 32 job-first repeats in both attempts emitted `Your` from the first generated job opener, then exhausted before `job`. The missing token occurs at zero-based output offsets 21, 23, and 24 in 12, 4, and 16 cases, respectively. All 64 home-first scripts first differed at offset 2 on both attempts. They emitted IDs 259, 262, or 268 instead of `is` (`435`) and hit the token cap on return. Under stock, all 64 job-first scripts first emitted ID 439 at the decision offset, and all 128 returned replies hit the token cap. The pairing distinguishes the target missing successor from the earlier connector error.

The two arm roots are `anchor.ordinary` and `anchor.correct`, siblings of `panel` in the run root. Each contains the `fresh`, `regress`, and `historical` groups with separate `.raw` and `.grade` directories. The raw directory contains `plain`, `trace`, and `replay` files keyed by script ID.

| Wick anchor manifest | SHA-256 | Capture interval, UTC |
|---|---|---|
| `anchor.ordinary/anchor.sha256` | `03232fe9423772d178ccc3f1700b5682f340fc455adbb1d823d537a7373a62ac` | 07:17:14.799197539 to 07:19:10.879001384 |
| `anchor.correct/anchor.sha256` | `4cdaf9b7fbb431c7377029f177def0ada741f6b6627b875de9fe168cd61ecd71` | 07:19:11.263651950 to 07:21:04.071877300 |
