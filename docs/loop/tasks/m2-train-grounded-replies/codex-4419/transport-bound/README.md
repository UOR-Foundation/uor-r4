# Fixed-writer carry reachability

This posthoc calculation uses the eight registered 4419 prompts present in the sealed 4418 TRAIN teacher tape and the first step of one reserved TRAIN prompt from article 15. It makes no model calls, GPU calls or training updates. It uses the unchanged four 512-byte writer heads from the fitted bundles and the frozen Q48 prior at each archived prefix.

**Two fixed banks cannot complete the reference for edited supported TRAIN article 2 at the archived priors.** With the gold prefix supplied, position 9 requires original ID 68 (`b`). Original ID 1000 (`be`) outranks it for every possible effective carry in the 441600 masked and 441601 exposed banks. The smaller original ID wins a tie, so the required margin is zero. The observed source routes both selected an address.

| Fitted bank | Source / current / effective packed carry in the archived diagonal | Best effective carry | Maximum target minus rival margin, Q48 |
|---|---|---:|---:|
| 441600 masked | 34495 / 27997 / 27997 | 47471 | −900,242,669,275 |
| 441601 exposed | 45469 / 27997 / 1089 | 26527 | −13,226,798,808,795 |

The target and rival prior masses are 40,243,821,278,339 and 187,018,333,188,958. At the remaining 562 of 564 bank-position observations, some effective carry beats all recorded rivals jointly. This includes all 32 openings and all 32 EOS positions. The bounds exclude complete teacher-tape reproduction for article 2 in those two banks, leaving six of eight bank/article combinations unresolved. This is an upper bound on reproducing the exact reference ID tape through EOS with fixed priors and writer words.

| Bank | TRAIN article 2 edited qualified opening, winning carries among all 65,536 / local 61 | Minimum changed roots | Reserved TRAIN article 15 original qualified opening, winning carries among all 65,536 / local 61 | Minimum changed roots |
|---|---:|---:|---:|---:|
| 441600 exposed | 3,879 / 8 | 1 | 3,093 / 1 | 1 |
| 441600 masked | 5,837 / 49 | 0 | 5,006 / 46 | 0 |
| 441601 exposed | 3,906 / 0 | 2 | 3,413 / 2 | 1 |
| 441601 masked | 6,149 / 31 | 0 | 5,343 / 53 | 0 |

The local set starts at the archive's effective carry for that bank and includes it and all 60 replacements of one bank's four-bit root. The TRAIN opening uses the union of four known rivals from the identical teacher prefix. The reserved opening has two recoverable scored ID/slot pairs from the identical diagonal prefix, target 287 (` The`) and rival 799 (` We`). Its exposed observed margins were −108,753,483,534,025 and −108,658,994,253,513, with maxima +145,001,774,248,247 and +181,680,794,956,087 respectively. The pool of 3,093 or 3,413 favorable carries therefore contains only one or two favorable one-root changes around the observed exposed carry. A single position-table entry affects one bank's recurrence and thus at most one effective root when the source route, prior and writer are held fixed. A winning hypothetical root does not establish that a legal position-table edit produces it. The bound does not constrain a changed prior, changed lexical words, or a different exact ID sequence. It supplies no evidence about unrecorded rivals, jointly realizable carries across successive positions, internal article completion, or self-fed dialogue.

## Verification and custody

For each observed candidate, invert the 16-entry row of the BFS table using the saved slot and applied carry. All 16 rows are injective. All sightings of a given original ID recover identical four roots. Recompute the stored target, rival and winner scores from native signed i16 bytes, and require target priors and overlapping rival priors to agree across banks at each teacher tape row. The calculation checked 1,692 saved teacher scores, five internal opening scores, consistent roots for 458 distinct original IDs, and 503 unique per-prefix rival instances in each bank. Absolute slots are bank-major. At fixed prior the exact pairwise maximum is its prior difference plus (2^{32}) times the sum of the four independent per-bank maximum weight differences. For positions without a single-rival impossibility, enumerate all 65,536 common carries and require the candidate to beat the complete recorded rival union. Two finite controls, one positive and one negative, reproduced the separated bound by exhaustive enumeration. The internal two-ID maxima also repeated by enumeration. ID tie behavior was checked in both directions.

The pinned Rust BFS constant from source blob `46e5b6483435aeb8d99919ee95a7453282a7de5b` agrees byte for byte with the sealed physical scorer's `lexical-bfs.bin`. The first preparation mistyped one digit of the FIT member-manifest hash and correctly stopped before analysis. The fresh stage required the corrected sealed digest. Wick took 1.29 seconds to compile and 0.29 seconds for the host arithmetic, with 1.68 seconds total and 229,168 KiB maximum build RSS. There was no rental.

Private Wick stage `/mnt/plexpool/uor-r4-corpus/runs/private-4419-transport-bound.sdsYnLCM` verified all 20 sealed files. Manifest SHA-256 is `2a4b943065f7e86a8e88329abd384620dc2f22343f01790f67b3849dd95200d0`, aggregate SHA-256 is `274e4a378959eaf9fc61afec9bf73de85ba9e09c749ad5843e1e644fd21c0a97`, and the raw calculation TSV SHA-256 is `8353fb88a40a33eb0d140cc3a90d2ffe4b84964ad8b3605e7022d5c9f5164933`. The input projections and full per-position results are retained on Wick. Run `bash run.sh` with the three source files in a new private Wick directory to rederive those results. The local aggregate omits prompt IDs and the full teacher tape.
