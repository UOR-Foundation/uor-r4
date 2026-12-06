# claude-529 AMENDMENTS [claude]

## Amendment 1 (6 Dec 2026, before any DEV-tune read): development result, frozen read, scorer

Tool at `f73b0be7`, binary sha256 `5397351f6e3300351839631dfd30bba68ddc0a83978f9c1514623c9d1e60fe8a` on Wick; 6 tests pass, `selftest` ok. Stream `S250.tokens.u16` sha256 `afaf9181…`; 176,169 records trained on, the last 500 held out (768,574 targets, of which 629,073 have the true token within 4,096 tokens back). Copy rate = share of those 629,073 where the vote is the true token. Exact match E: 51.26%.

| Training | Flags | Copy rate, trained | Untrained | Seconds | Read file sha256 |
|---|---|---|---|---|---|
| dev1 | defaults (64 wide, 8 back) | 59.51% | 31.22% | 83 | `ebffc7af37a2936b606b43b86a8c9849d58c28f7b9c710a8531c978145a54344` |
| dev2 | `--dim 128` | 61.42% | 32.82% | 184 | `3b42ee52f74dcd52703f65d6d0dbcdc741789dc7ad50b9ea7f2017fbbf6323ba` |
| dev3 | `--w 16` | 56.92% | 25.66% | 97 | `ea207b1fecf3e7caecda192f3c1b2300495dea37a315e1e3cd39be342cf71a1f` |
| d0 | `--examples 0` (64 wide) | 31.22% | 31.22% | 0 | `c40cea1f99f8ffa9e60d9d5b92fda1aba52af7947e31ea7b19fd22b0fd4ef19e` |

Either vote right: 64.9% (dev1), 66.2% (dev2). Three trainings used; no fourth.

**Frozen:** D = `dev2.read` (128 wide, 8 back). The recorded step stops if its sha256 differs.

**D0 for the READ ADDS bar.** The ORDER says "the same read untrained". dev2's untrained start is 128 wide and was not saved; the saved `d0.read` is 64 wide. Before the recorded step one more file is written with `--dim 128 --examples 0` (no training; the start vectors of dev2, same seed) and used as D0. Its hash goes into the REPORT. The 64-wide `d0.read` is not used.

**Scorer.** The binary the ORDER names (`4906d28b…`, claude-506's rebuild) is no longer on Wick. The recorded step uses claude-500's own binary, `/mnt/plexpool/uor-r4-archive/c500/target/release/claude500-q0`, sha256 `fa0f32b46e8b93175e69bdefe217b5259631c584f3d0f1a90aa30b2cf32d2ee4` (same source; claude-506 gate I1 showed the two agree on every number). Gate before any mixed tape is scored: it must give 2,222,007 for `S250-kn3.u64` (sha256 `264de175…`) and 2,298,257 for `full-Z22.u64` (sha256 `1ee35c7c…`), all records. If not, stop.

**Which tapes are scored.** All 18 recorded tapes (2 bases, 3 arms, 3 windows), each paired against both bases; Z22 with ED at 4,096 also paired against Z22 with E at 4,096 and against the D0 run's Z22 with ED at 4,096; the foreign-context run's Z22 with ED at 4,096.
