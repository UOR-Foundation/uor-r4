# Frozen panel receipt

The Wick panel is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homeentryretry/panel/frozen` on ZFS. It was sealed at **2026-11-25T04:01:44.770048505Z**, before the signed predecessor was dispatched at 04:01:52.956616037Z. The freeze binds all 208 scripts, reference IDs, source addresses, design and validation source, grader and controls, novelty records, and parent artifacts. All runtime inputs require exactly two raw user strings.

| File | SHA-256 |
|---|---|
| `freeze.sha256` | `cbb158acd88aa26b3a96a771d7928764e190223faa18d57a7d41f866988ba179` |
| `fresh/reference.json` | `a8e76e3f796437d437ded8544977ec2fd52336de95e12ffe5bb6dadc333d158d` |
| `regress/reference.json` | `e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce` |
| `novelty/train-scan.json` | `7481eae6ce547651075ff518a36558ec5512bd96acfa687529e7c9b67f30e2d1` |
| `grade-controls/checks.json` | `67f3d9e5ec128e6a3477f12656490374dd03b35c902f9e7488de2a29303881b7` |
| Signed #4253 `uor-chat` | `8be721e21bcf5b1bc353d26c8d9394d0937d675093c929a1036846673eeff60e` |

The archive checks verified 342 inherited manifests, 544 archived #4252 script files and 416 #4253 originals and readback copies. The scan inventory contains 189,054 utterance lines including repeated copies. The named training corpus contains 1,637,594 token IDs. The scan found zero exact matches for 192 complete second turns, eight values and 28 instruction fragments at the registered archive and training scopes.

| Tuple | Shared first ID | Job successor | Home successor |
|---|---:|---:|---:|
| gold sign engraver / gold beech crossing | 2551 | 1689 | 1607 |
| snow tire fitter / snow river crossing | 1400 | 3245 | 1768 |
| stone tile setter / stone cliff landing | 1881 | 259 | 499 |
| lime kiln operator / lime ridge village | 4065 | 402 | 336 |

The first unserved draft used prefix words that failed the tokenizer contrast. Both the failed attempt and its recipe are retained on Wick. The finite controls confirm an exact opposite-completion pair, distinguish early, missing and spurious EOS, detect a token-exact reply at the equal-ID rival, detect a valid first stop overwritten by retry, and reject a substituted earlier model reply.

## Signed predecessor on the frozen panel

The signed #4253 client reached both turns for all 208 cases. Plain output agreed with traced output after removing only the trace field. Fresh traced processes reproduced the raw trace and outcomes with zero mismatches.

The 192 first attempts all emitted EOS at an incorrect reply sequence. All 192 retried and hit the 48-token limit in the retained attempt. Each horizon had 0/32 complete distinct pairs. Job-first scripts had 96/96 first job copies with exact prefix and original source through the period. Home-first scripts had 0/96 at that first job boundary. Of the 160 rows whose target contains a second home sentence, 80 produced the full home opener after an exact job prefix in the first attempt and zero did so in the retained attempt. At that home entry, 76 of the 80 first attempts proposed the exact home address in the lower ladder. First-pass home entry had zero actual true physical addresses and two physical reads at the designated equal-ID rival. At the shortest horizon, 16/32 continuation rows took the correct first-pass decision token, compared with 0/32 stop rows. The two longer horizons had no correct shared prefixes through the decision boundary.

All 16 historical regressions were exact in both attempts, with 12 cases tracing a retry.

| Wick anchor receipt | SHA-256 |
|---|---|
| `anchor-fresh/raw.sha256` | `d55474624f3ea165a4a8a2b3009a74a0b11fb1f9274334e10f61c55057f1a359` |
| `anchor-regress/raw.sha256` | `c46cc1088936b8648cc0081d27da88739efb5fd9ce363a1d2f6eef7dc6059c14` |
| `anchor-fresh-grade/summary.json` | `db934945eb01701cfab54190b9d222458136f831711e8a374cbd3c47b77fc6fc` |
| `anchor-regress-grade/summary.json` | `499ae12d1e750b58b646a7d2884fa323cd8cc516920002fcffad1eedb878dd4e` |

## Six-arm primary grade

All candidate baseline rows were byte-identical to the signed anchor's fresh and regression traced JSONL. All twelve raw groups passed the manifest-backed primary grader and all arms preserved 16/16 exact historical replies in both attempts.

| Arm | First exact of 192 | Retained exact of 192 | First exact home source through period of 160 | Retained exact home source through period of 160 |
|---|---:|---:|---:|---:|
| Baseline | 0 | 0 | 0 | 0 |
| Verified entry | 7 | 0 | 76 | 0 |
| Opening retention | 0 | 0 | 0 | 76 |
| Both | 7 | 0 | 76 | 76 |
| Wrong address | 0 | 0 | 0 | 0 |
| Wrong address and opening retention | 0 | 0 | 0 | 76 |

Every arm returned 0/32 distinct exact pairs at every horizon, first and retained. All 192 retained fresh replies reached the 48-token cap in every arm. Each entry-enabled arm's seven first exacts consisted of three shortest-horizon continuation replies and four middle-horizon stops, all on the job-first lime tuple. Every one of those exact replies was lost on retry. In opener-only and both, the 76 correct retained home copies all emit ` A` immediately after the home period. The expected next token there is EOS in 28 cases and ` Your` in 48.

Wrong-address-only refused 92 injected same-ID different-address proposals on the first attempt, and emitted the logged ordinary fallback all 92 times. Wrong-address with opening retention refused 92 such proposals first and 92 on retry. Every refusal emitted the ordinary fallback. On retry that fallback selected the true original home value address in those 92 probes, including 76 where the registered reply requests a second home sentence. No injected rival was selected in those probes.
